"""Extract two pinned multipatch experiments and their measured mean response traces."""

import argparse
import hashlib
import io
import json
import os
import stat
import tempfile
from contextlib import closing
from pathlib import Path
import sqlite3

import numpy as np

SHA = "e95ccfde13bce9191d1a5ba63691b2b4460bec868215a5a22d5f05e697cf3fe0"
SIZE = 73129984


def build(original, output):
    flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
    with tempfile.TemporaryDirectory(dir=output) as tmp:
        snapshot = Path(tmp) / "source.sqlite"
        with os.fdopen(os.open(original, flags), "rb") as stream, snapshot.open("xb") as out:
            info = os.fstat(stream.fileno())
            if not stat.S_ISREG(info.st_mode) or info.st_size != SIZE:
                raise ValueError("Wrong Allen SynPhys edition")
            sha = hashlib.sha256()
            count = 0
            while chunk := stream.read(1024**2):
                count += len(chunk)
                if count > SIZE:
                    raise ValueError("SynPhys source grew during verification")
                sha.update(chunk)
                out.write(chunk)
        if count != SIZE or sha.hexdigest() != SHA:
            raise ValueError("Unrecognized SynPhys source digest")
        with closing(sqlite3.connect(snapshot.resolve().as_uri() + "?mode=ro&immutable=1", uri=True)) as db:
            extract(db, output)


def extract(db, output):
    db.execute("pragma trusted_schema=off")
    db.row_factory = sqlite3.Row
    for region, exp_id in [("mouse", 2858), ("human", 1647)]:
        exp = db.execute(
            "select ext_id,project_name from experiment where id=?", [exp_id]
        ).fetchone()
        cells = [
            dict(
                id=r["id"],
                electrode=r["ext_id"],
                xyz_um=[v * 1e6 for v in json.loads(r["position"])],
            )
            for r in db.execute(
                "select id,ext_id,position from cell where experiment_id=? order by id",
                [exp_id],
            )
        ]
        pairs = [
            dict(r)
            for r in db.execute(
                """select p.id,p.pre_cell_id,p.post_cell_id,p.has_synapse,
               p.has_electrical,s.synapse_type,s.psp_amplitude as psp_v,s.latency as latency_s
               from pair p left join synapse s on s.pair_id=p.id
               where p.experiment_id=? order by p.id""",
                [exp_id],
            )
        ]
        traces = []
        for r in db.execute(
            """select f.id,f.pair_id,f.holding,f.n_averaged_responses,f.avg_data_start_time,f.avg_data
                  from avg_response_fit f join pair p on p.id=f.pair_id where p.experiment_id=?
                  and f.clamp_mode='ic' and f.manual_qc_pass=1 and f.avg_data is not null order by f.id""",
            [exp_id],
        ):
            arr = np.load(io.BytesIO(r["avg_data"]), allow_pickle=False)
            if arr.ndim != 1 or len(arr) > 2000 or not np.isfinite(arr).all():
                raise ValueError("Unsupported response array")
            traces.append(
                dict(
                    id=r["id"],
                    pair=r["pair_id"],
                    holding_mv=r["holding"],
                    responses=r["n_averaged_responses"],
                    start_s=r["avg_data_start_time"],
                    mv=(arr * 1000.0).tolist(),
                )
            )
        record = dict(
            source_sha256=SHA,
            file_id=937779595,
            version="r1.0 2019-08-29 small",
            species=region,
            experiment_id=exp_id,
            experiment=str(exp["ext_id"]),
            project=exp["project_name"],
            cells=cells,
            pairs=pairs,
            traces=traces,
            classification="recorded multipatch response averages",
        )
        raw = (
            json.dumps(record, separators=(",", ":"), allow_nan=False) + "\n"
        ).encode()
        with (output / (region + ".json")).open("xb") as stream:
            stream.write(raw)
        print(
            region,
            len(cells),
            len(pairs),
            len(traces),
            len(raw),
            hashlib.sha256(raw).hexdigest(),
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("original", type=Path)
    parser.add_argument("output_dir", type=Path)
    args = parser.parse_args()
    build(args.original, args.output_dir)
