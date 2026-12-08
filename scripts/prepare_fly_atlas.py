"""Reconstruct the pinned optional regional catalog from operator-acquired v630 data."""

import csv
import gzip
import hashlib
import io
import json
import struct


GROUPS = "AL ME LO LOP MB_CA.MB_ML LH FB EB LAL AMMC GNG SMP AOTU AVLP SAD SLP".split()
SKELETONS = "https://flyem.mrc-lmb.cam.ac.uk/flyconnectome/flywire_skeletons_630/"
ANNOTATION_BYTES = {"neurons": 1572661, "classification": 1011550}


def inputs(editions, base_files):
    """Identify the 160 regional skeletons and two annotations in the pinned manifest."""
    base = {row["name"] for row in base_files}
    catalog = next(row for row in editions if row["file"] == "atlas.json")
    files = [
        dict(name=row["file"], bytes=row["bytes"], **row["sources"][0])
        for row in editions
        if row["file"].endswith(".skel") and row["file"] not in base
    ]
    annotations = {}
    for source in catalog["sources"]:
        name = source["url"].rsplit("/", 1)[-1].removesuffix(".csv.gz")
        annotations[name] = source
        files.append(dict(name=name + ".csv.gz", bytes=ANNOTATION_BYTES[name], **source))
    if len(files) != 162 or set(annotations) != ANNOTATION_BYTES.keys():
        raise ValueError("Incorrect v630 regional input inventory")
    return files, annotations


def build(directory, files, annotations):
    cells = {}
    for item in files:
        if not item["name"].endswith(".skel"):
            continue
        root = item["name"].removesuffix(".skel")
        with (directory / item["name"]).open("rb") as stream:
            vertices, edges = struct.unpack("<II", stream.read(8))
        cells[root] = dict(
            vertices=vertices, edges=edges, bytes=item["bytes"], sha256=item["sha256"]
        )

    indexed = {}
    for label in annotations:
        with gzip.open(directory / (label + ".csv.gz"), "rb") as stream:
            raw = stream.read(8_000_001)
        if len(raw) > 8_000_000:
            raise ValueError("Regional annotation exceeds the pinned expansion bound")
        indexed[label] = {
            row["root_id"]: row
            for row in csv.DictReader(io.StringIO(raw.decode("utf-8")))
            if row["root_id"] in cells
        }

    rows = []
    for root, detail in cells.items():
        neuron = indexed["neurons"][root]
        annotation = indexed["classification"].get(root, {})
        rows.append(
            dict(
                root=root,
                group=neuron["group"],
                nt=neuron["nt_type"],
                cell_class=annotation.get("class", ""),
                **detail,
                cell_type=annotation.get("cell_type", ""),
            )
        )
    rows.sort(
        key=lambda row: (GROUPS.index(row["group"]), hashlib.sha256(row["root"].encode()).digest())
    )
    catalog = dict(
        edition="FlyWire FAFB v630",
        source=SKELETONS,
        annotations=annotations,
        selection="First ten model roots per selected Codex group ordered by SHA-256 of decimal root ID; available skeletons up to 2 MB each.",
        attribution="FlyWire Consortium, Schlegel and Jefferis; Codex FAFB v630",
        terms="Operator-acquired local data. Redistribution of these exact files is uncleared.",
        cells=rows,
    )
    return (json.dumps(catalog, indent=2) + "\n").encode()
