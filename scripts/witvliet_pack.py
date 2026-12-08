"""Build the offline Dataset 8 pack from the authors' two unmodified JSON files."""

import argparse
import hashlib
import json
import os
import stat
from collections import Counter
from pathlib import Path

REV = "0646af9d25896ae660f97d462eab2d67282f5625"
DIGESTS = {
    "skeletons": "660bbca51439287adcc7cf600de0942e8c2f69d40b1bbd2526f299a08ce7487f",
    "synapses": "234ff5d5e88d004329898330ad17548afa9cfd66b11c6496d812e1a7798b4282",
}
CLASSES = "ASH AIA AIB AVA AVB AVD AVE RIM RIA RIB AIZ AIY".split()


def load_original(kind, path):
    limit = 32 * 1024**2
    with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb") as stream:
        info = os.fstat(stream.fileno())
        if not stat.S_ISREG(info.st_mode) or info.st_size > limit:
            raise ValueError("Expected a bounded regular Witvliet source file")
        raw = stream.read(limit + 1)
    if hashlib.sha256(raw).hexdigest() != DIGESTS[kind]:
        raise ValueError(f"Unrecognized {kind} edition")
    return json.loads(raw)


def build(skeletons, synapses):
    names = sorted(base + side for base in CLASSES for side in "LR")
    ids = {name: i for i, name in enumerate(names)}
    cells = []
    for name in names:
        cell = skeletons[name]
        paths = []
        for branch in cell["branches"]:
            if len(branch) < 2:
                continue
            indices = sorted({0, len(branch) - 1, *range(0, len(branch), 8)})
            paths.append(
                [
                    [round(x / 1000, 4) for x in cell["coords"][str(branch[i])]]
                    for i in indices
                ]
            )
        cells.append({"name": name, "paths": paths})
    edges = Counter()
    for site in synapses:
        if site["pre"] in ids:
            for partner in set(site["post"]) & ids.keys():
                edges[ids[site["pre"]], ids[partner]] += 1
    return {
        "schema": 1,
        "id": "witvliet-d8-head24-v1",
        "revision": REV,
        "cells": cells,
        "edges": [[a, b, w] for (a, b), w in sorted(edges.items())],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("skeletons", "synapses", "output"):
        parser.add_argument(arg, type=Path)
    args = parser.parse_args()
    pack = build(*(load_original(k, getattr(args, k)) for k in DIGESTS))
    raw = (json.dumps(pack, separators=(",", ":")) + "\n").encode()
    with args.output.open("xb") as f:
        f.write(raw)
    print(hashlib.sha256(raw).hexdigest(), len(raw), "bytes")


if __name__ == "__main__":
    main()
