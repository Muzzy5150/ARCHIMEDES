"""Map the pinned Combocat reference example to a local research plate document."""

import argparse
import csv
import hashlib
import io
import json
import os
import stat
import tempfile
from statistics import mean, stdev
from pathlib import Path

EDITION = "d658ed87305a1f31504ade1706b07282fd35155e"


def table(path, digest):
    with os.fdopen(
        os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb"
    ) as f:
        if not stat.S_ISREG(os.fstat(f.fileno()).st_mode):
            raise ValueError("Expected regular file")
        data = f.read(65537)
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError("Source file differs from pinned edition")
    return io.StringIO(data.decode("ascii"))


def convert(raw, meta, published_controls=False):
    digest = "d8eb51907a0aa56d3591884e1934fd0028f98907e75e33cee4da7377764ace73"
    rows = list(csv.reader(table(raw, digest)))
    doses = list(
        csv.DictReader(
            table(
                meta, "96e522c7a92725e228a2f4ef37aabb330b640c70ada10c73257f29935d22adc0"
            )
        )
    )
    wells = []
    for y, row in enumerate(rows):
        for x, cell in enumerate(row):
            a = b = 0.0
            rep = None
            role = "sample"
            if y < 10:
                ai, bi, rep = x // 3, y, 1 + x % 3
            elif x < 10:
                ai, bi, rep = 8 + (y - 10) // 3, x, 1 + (y - 10) % 3
            elif x < 20:
                ai = x - 10 if y < 13 else None
                bi = x - 10 if y >= 13 else None
                rep = 1 + (y - 10) % 3
            else:
                ai = bi = None
                role = "vehicle" if x < 22 else "positive"
            if ai is not None:
                a = float(doses[ai]["drug1_conc"])
            if bi is not None:
                b = float(doses[bi]["drug2_conc"])
            wells.append(
                dict(role=role, raw=int(cell), a=a, b=b, technical=rep, excluded=None)
            )
    if published_controls:
        for role in ("vehicle", "positive"):
            controls = [w["raw"] for w in wells if w["role"] == role]
            avg, sd = mean(controls), stdev(controls)
            for w in wells:
                if w["role"] == role and abs(w["raw"] - avg) > 1.5 * sd:
                    w["excluded"] = (
                        "Combocat dense-mode control rule: absolute within-control z > 1.5"
                    )
    return dict(
        schema=1,
        plate=raw.stem,
        source="https://github.com/wcwr/combocat/tree/"
        + EDITION
        + "/example_data/dense_mode",
        edition=EDITION,
        source_sha256=digest,
        cell_line=doses[0]["sample_name"],
        signal_unit="luminescence readout",
        compounds=[doses[0]["drug1_name"], doses[0]["drug2_name"]],
        dose_unit=doses[0]["units"],
        biological_run=None,
        rows=16,
        cols=24,
        wells=wells,
    )


def write_result(path, result):
    # Serialize in a private sibling file; publish only the completed document.
    with tempfile.NamedTemporaryFile(
        mode="w", encoding="utf-8", dir=path.parent, prefix=".plate-"
    ) as out:
        json.dump(result, out, allow_nan=False)
        out.flush()
        os.fsync(out.fileno())
        os.link(out.name, path)


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    for field in ("raw", "metadata", "output"):
        p.add_argument(field, type=Path)
    p.add_argument(
        "--published-controls",
        action="store_true",
        help="Flag the reference control exclusions and retain original readings",
    )
    args = p.parse_args()
    result = convert(args.raw, args.metadata, args.published_controls)
    write_result(args.output, result)
