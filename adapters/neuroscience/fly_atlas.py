"""Edition-bound, lazily loaded anatomy in FlyWire FAFB physical coordinates (µm)."""

import io
from pack_io import pinned
import json
import math
import re
import struct
import zipfile
from functools import lru_cache
import numpy as np
from PIL import Image, ImageDraw

CATALOG_SHA = "4c9a7bf736bd1f12389efe1d15f184eb978d6b8dee644cc8ee8dfd889d43c764"
MESH_SHA = "75637dc4aee119211ab20788da0cb6c5a0495cc4bdaf9ae09cd17a7a44cf34b1"
PALETTE = {
    "ACH": "#a8bbb0",
    "GABA": "#b790b3",
    "GLUT": "#cc9672",
    "DA": "#d0b85b",
    "SER": "#839cca",
    "OCT": "#8cbdb8",
    "": "#95958c",
}


def skeleton(data):
    n, m = struct.unpack_from("<II", data)
    if not 0 < n <= 100000 or not 0 < m <= 100000 or 8 + 12 * n + 8 * m > len(data):
        raise ValueError("Skeleton exceeds supported dimensions")
    xyz = np.frombuffer(data, "<f4", 3 * n, 8).reshape(-1, 3) / 1000
    edges = np.frombuffer(data, "<u4", 2 * m, 8 + 12 * n).reshape(-1, 2)
    if not np.isfinite(xyz).all() or edges.max() >= n:
        raise ValueError("Invalid skeleton coordinates or endpoints")
    return xyz, edges


class Atlas:
    def __init__(self, pack):
        self.pack = pack
        self.cells = json.loads(pinned(pack / "atlas.json", 150000, CATALOG_SHA))[
            "cells"
        ]
        self.groups = list(dict.fromkeys(r["group"] for r in self.cells))
        self.roots = {int(r["root"]): i for i, r in enumerate(self.cells)}
        self.regions = {
            g: [i for i, r in enumerate(self.cells) if r["group"] == g]
            for g in self.groups
        }
        # The small atlas archive has a pinned 2.3 MB expanded inventory.
        self.surface_archive = pinned(pack / "neuropils.zip", 1200000, MESH_SHA)

    @lru_cache(maxsize=16)
    def cell(self, i):
        r = self.cells[i]
        return skeleton(
            pinned(self.pack / (r["root"] + ".skel"), r["bytes"], r["sha256"])
        )

    @lru_cache(maxsize=8)
    def surface(self, group):
        meshes = []
        with zipfile.ZipFile(io.BytesIO(self.surface_archive)) as z:
            names = set(z.namelist())
            for region in group.split("."):
                for name in (region, region + "_L", region + "_R"):
                    fn = name + ".ply"
                    if fn not in names:
                        continue
                    if z.getinfo(fn).file_size > 300000:
                        raise ValueError("Neuropil surface limit")
                    raw = z.read(fn)
                    head, body = raw.split(b"end_header\n", 1)
                    n = int(re.search(rb"element vertex (\d+)", head)[1])
                    m = int(re.search(rb"element face (\d+)", head)[1])
                    if n > 20000 or m > 40000 or len(body) != 12 * n + 16 * m:
                        raise ValueError("Unexpected triangular PLY")
                    xyz = np.frombuffer(body, "<f4", 3 * n).reshape(-1, 3) / 1000
                    faces = np.frombuffer(body, "<i4", 4 * m, 12 * n).reshape(-1, 4)
                    if (
                        not (faces[:, 0] == 3).all()
                        or faces[:, 1:].min() < 0
                        or faces[:, 1:].max() >= n
                        or not np.isfinite(xyz).all()
                    ):
                        raise ValueError("Invalid surface geometry")
                    meshes.append((xyz, faces[:, 1:]))
        return meshes


class Lens:
    def __init__(self):
        self.group = 0
        self.index = 0
        self.isolate = False
        self.marked = set()
        self.zoom = 1.0
        self.pan = [0, 0]
        self.pitch = 0.0
        self.section = False
        self.boundary = True
        self.color = "NT"
        self.connect = False
        self.hit_lines = {}

    def pick(self, x, y, radius):
        """Pick the nearest displayed projected neurite segment within the cell footprint."""
        best = None
        for i, lines in self.hit_lines.items():
            if not len(lines):
                continue
            start = lines[:, 0]
            delta = lines[:, 1] - start
            rel = np.asarray([x, y]) - start
            along = np.clip(
                np.sum(rel * delta, axis=1) / np.sum(delta * delta, axis=1), 0, 1
            )
            dist2 = np.min(np.sum((rel - delta * along[:, None]) ** 2, axis=1))
            if dist2 <= radius**2 and (best is None or dist2 < best[0]):
                best = (dist2, i)
        return None if best is None else best[1]

    def draw(self, trial, yaw, width, height):
        a = trial.atlas
        group = a.groups[self.group]
        ids = a.regions[group]
        focus = ids[self.index % len(ids)]
        visible = sorted(
            ({focus} | self.marked) if self.isolate else (set(ids) | self.marked)
        )
        geom = [(i, *a.cell(i)) for i in visible]
        xyz = np.concatenate([p for _, p, _ in geom])
        lower, upper = xyz.min(axis=0), xyz.max(axis=0)
        mid = (upper + lower) / 2
        scale = (
            min(width, height) * 0.9 / max(1, np.linalg.norm(upper - lower)) * self.zoom
        )

        def project(points):
            x, y, z = (points - mid).T
            u = math.cos(yaw) * x + math.sin(yaw) * z
            v = math.cos(self.pitch) * y + math.sin(self.pitch) * (
                -math.sin(yaw) * x + math.cos(yaw) * z
            )
            return np.column_stack(
                (
                    width / 2 + self.pan[0] + u * scale,
                    height / 2 + self.pan[1] + v * scale,
                )
            )

        img = Image.new("RGB", (width, height), (16, 18, 16))
        draw = ImageDraw.Draw(img)
        if self.boundary:
            # Draw thin, translucent contours of projected source triangles.
            overlay = Image.new("RGBA", img.size)
            od = ImageDraw.Draw(overlay)
            for vertices, faces in a.surface(group):
                pts = project(vertices)
                for tri in pts[faces[::4]].astype(int):
                    od.line(
                        [tuple(p) for p in tri] + [tuple(tri[0])],
                        fill=(114, 149, 163, 49),
                    )
            img.paste(overlay, mask=overlay.getchannel("A"))
        centers = {}
        self.hit_lines.clear()
        for i, p, edges in sorted(geom, key=lambda row: row[0] == focus):
            row = a.cells[i]
            if self.section:
                edges = edges[(abs(p[edges, 2] - mid[2]) <= 10).all(axis=1)]
            xy = project(p).astype(int)
            centers[i] = tuple(project(np.array([p.mean(axis=0)]))[0])
            root_index = trial.lookup[int(row["root"])]
            color = PALETTE.get(row["nt"], "#ababab")
            if self.color == "activity":
                color = (
                    "#ffd080"
                    if trial.brain.t - trial.last_spike[root_index] < 35
                    else "#78969b"
                )
            elif self.color == "class":
                palette = ["#89a9a6", "#b0987a", "#a1ad83", "#b38b99", "#a098bd"]
                color = palette[sum(row["cell_class"].encode()) % len(palette)]
            # LOD retains every edge that crosses a pixel, including branch tips.
            lines = xy[edges]
            lines = lines[np.any(lines[:, 0] != lines[:, 1], axis=1)]
            self.hit_lines[i] = lines
            for x, y in lines:
                draw.line(
                    (int(x[0]), int(x[1]), int(y[0]), int(y[1])),
                    fill=color,
                    width=2 if i == focus else 1,
                )
        if self.connect:
            src = trial.lookup[int(a.cells[focus]["root"])]
            for i in visible:
                dst = trial.lookup[int(a.cells[i]["root"])]
                if i != focus and trial.brain.graph[src, dst] != 0:
                    draw.line([centers[focus], centers[i]], fill="#ddb661", width=2)
        bar = 10 if scale * 50 > width / 3 else 50
        draw.line(
            (14, height - 17, 14 + bar * scale, height - 17), fill="#e7dfc9", width=2
        )
        draw.text((14, height - 34), f"{bar} µm", fill="#e7dfc9")
        draw.text(
            (12, 8),
            f"{group}   {len(visible)} reconstructions   {self.color}",
            fill="#e7dfc9",
        )
        return img, focus
