"""Explore the complete Cook adult hermaphrodite table, including muscles and other cells."""

import argparse
import curses
from pack_io import pinned
import json
from pathlib import Path

import numpy as np
from scipy.sparse import csr_matrix

DIGEST = "98bdafffce1341d3443a83066a6225a977c8218c28c27d69e4bd465782bd4cc8"


def load(path):
    raw = pinned(path, 5843687, DIGEST)
    d = json.loads(raw)
    names = d["nodes"]
    matrices = [
        np.asarray(d["connections"][k], dtype=float)
        for k in ("Generic_CS", "Generic_GJ")
    ]
    if len(names) != 473 or any(m.shape != (473, 473) for m in matrices):
        raise ValueError("Unexpected matrix dimensions")
    return names, *matrices


def experiment(names, gap, clamp):
    # Passive RC educational network with symmetric conductance. Absolute conductance
    # and capacitance are unknown. Keep those choices explicit in the record.
    sym = csr_matrix((gap + gap.T) * 0.5)
    load = np.asarray(sym.sum(axis=1)).ravel()
    v = np.zeros(len(names))
    touch = names.index("ALML")
    frames = []
    for t in range(250):
        dv = (-v + 0.05 * (sym @ v - load * v)) / 20
        if 20 <= t < 120:
            dv[touch] += 0.5
        v += dv
        if clamp is not None:
            v[names.index(clamp)] = 0
        frames.append(v.copy())
    return np.array(frames)


def partners(names, col):
    return sorted(
        [(names[i], float(col[i])) for i in np.flatnonzero(col)],
        key=lambda v: (-v[1], v[0]),
    )


def anatomy(pack):
    raw = pinned(
        pack / "skeletons.json", 27260206,
        "660bbca51439287adcc7cf600de0942e8c2f69d40b1bbd2526f299a08ce7487f",
    )
    return json.loads(raw)


def ui(screen, names, chem, gap, pack):
    cells = None
    anatomical = False
    yaw = 0.0
    idx = names.index("ALML")
    direction = 0
    clamp = None
    base = experiment(names, gap, None)
    mod = base
    t = 119
    while True:
        screen.erase()
        h, w = screen.getmaxyx()

        def line(y, text):
            if y < h - 1:
                screen.addnstr(y, 0, text, max(0, w - 1))

        name = names[idx]
        if anatomical and w > 20 and h > 10:
            line(0, "ARCHIMEDES  /  WITVLIET DATASET 8 ANATOMY")
            line(
                1,
                name
                + "   •   separate adult hermaphrodite specimen matched by cell name",
            )
            cell = cells.get(name, {})
            branch = [
                np.array([cell["coords"][str(n)] for n in path], float) / 1000
                for path in cell.get("branches", [])
                if len(path) > 1
            ]
            if branch:
                pt = np.concatenate(branch)
                u = pt[:, 0] * np.cos(yaw) + pt[:, 2] * np.sin(yaw)
                v = pt[:, 1]
                scale = min(
                    (w - 8) / max(0.1, np.ptp(u)), (h - 8) * 2 / max(0.1, np.ptp(v))
                )
                px = np.clip(
                    ((u - (u.max() + u.min()) / 2) * scale + w / 2).astype(int),
                    0,
                    w - 2,
                )
                py = np.clip(
                    ((v - (v.max() + v.min()) / 2) * scale / 2 + h / 2).astype(int),
                    3,
                    h - 3,
                )
                for y, x in set(zip(py, px)):
                    screen.addch(int(y), int(x), "•")
                line(
                    h - 3,
                    f"{len(cell['coords'])} source samples    {len(branch)} branches    source span {np.ptp(u):.2f} µm",
                )
            else:
                line(4, "No corresponding Dataset 8 reconstruction")
            line(
                h - 2, "A/D rotate    ↑/↓ cell    M return to Cook adjacency    Q exit"
            )
            screen.refresh()
            key = screen.getch()
            if key in (27, ord("q")):
                return
            if key in (ord("a"), ord("d")):
                yaw += 0.17 if key == ord("d") else -0.17
            if key in (curses.KEY_UP, curses.KEY_DOWN):
                idx = (idx + (1 if key == curses.KEY_DOWN else -1)) % len(names)
            if key == ord("m"):
                anatomical = False
            continue
        lines = [
            "ARCHIMEDES  /  ADULT HERMAPHRODITE CONNECTOME",
            "Cook 2019  •  473 anatomical nodes including neurons, muscles and other cells",
            f"{name}     {['Outgoing chemical','Incoming chemical','Electrical adjacency'][direction]}     source matrix weights",
            "Partner              weight",
        ]
        col = [chem[idx], chem[:, idx], gap[idx]][direction]
        data = partners(names, col)
        for i, txt in enumerate(lines):
            line(i, txt)
        for i, (cell, weight) in enumerate(data[: max(0, h - 10)]):
            line(4 + i, f"{cell:17} {weight:8.1f}  " + "━" * min(40, int(weight)))
        line(
            h - 5,
            f"Virtual ALML touch   passive electrical model   {t+1} ms   baseline {base[t,idx]:.5f} mV   trial {mod[t,idx]:.5f} mV above rest",
        )
        line(
            h - 4,
            f"Clamp {clamp or 'off'}    {len(data)} partners   chemical polarity unspecified",
        )
        line(
            h - 2,
            "↑/↓ cell    / find exact name    Tab matrix    M anatomy    [ ] time    X clamp    Q exit",
        )
        screen.refresh()
        key = screen.getch()
        if key in (ord("q"), 27):
            return
        if key in (curses.KEY_UP, curses.KEY_DOWN):
            idx = (idx + (1 if key == curses.KEY_DOWN else -1)) % len(names)
        if key == ord("m"):
            if cells is None:
                cells = anatomy(pack)
            anatomical = True
        if key == 9:
            direction = (direction + 1) % 3
        if key in (91, 93):
            t = min(249, max(0, t + (5 if key == 93 else -5)))
        if key == ord("x"):
            clamp = None if clamp == name else name
            mod = experiment(names, gap, clamp)
        if key == ord("/"):
            line(h - 2, "Find cell: ".ljust(w - 1))
            curses.echo()
            try:
                query = screen.getstr(h - 2, 11, min(24, max(1, w - 13))).decode(
                    "ascii", "ignore"
                )
            finally:
                curses.noecho()
            idx = next(
                (i for i, n in enumerate(names) if n.casefold() == query.casefold()),
                idx,
            )


def main():
    p = argparse.ArgumentParser()
    p.add_argument("pack", type=Path)
    p.add_argument(
        "mode", choices=["view", "info", "inspect", "touch"], default="view", nargs="?"
    )
    p.add_argument("cell", nargs="?")
    a = p.parse_args()
    names, chem, gap = load(a.pack / "cook-herm.json")
    if a.cell and a.cell not in names:
        p.error("Unknown Cook cell")
    if a.mode == "view":
        curses.wrapper(ui, names, chem, gap, a.pack)
        return
    data = {
        "edition": "Cook 2019 adult hermaphrodite, ConnectomeToolbox ffe5702",
        "digest": DIGEST,
        "nodes": len(names),
        "chemical_matrix_entries": int(np.count_nonzero(chem)),
        "electrical_matrix_entries": int(np.count_nonzero(gap)),
    }
    if a.mode == "inspect":
        name = a.cell or "ALML"
        i = names.index(name)
        data.update(
            cell=name,
            incoming=partners(names, chem[:, i]),
            outgoing=partners(names, chem[i]),
            electrical=partners(names, gap[i]),
        )
    if a.mode == "touch":
        b = experiment(names, gap, None)
        m = experiment(names, gap, a.cell)
        data.update(
            source="ALML",
            clamp=a.cell,
            model="passive gap-coupled surrogate v1",
            dt_ms=1,
            tau_ms=20,
            gap_per_weight=0.05,
            drive_mV_per_ms=0.5,
            pulse_interval_ms=[20, 120],
            cell_order=names,
            baseline_peak_mV=b.max(axis=0).tolist(),
            modified_peak_mV=m.max(axis=0).tolist(),
        )
    print(json.dumps(data))


if __name__ == "__main__":
    main()
