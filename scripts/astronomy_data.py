"""Explicit operator acquisition. Run from repository root; never called by ARCHIMEDES."""
import argparse
import csv
import datetime
import hashlib
import json
import math
from pathlib import Path
import struct
import tempfile
import urllib.parse
import urllib.request

ROOT = Path("assets/astronomy")
BODIES = [(10,"Sun"), (199,"Mercury"), (299,"Venus"), (399,"Earth"), (301,"Moon"),
          (499,"Mars"), (599,"Jupiter"), (699,"Saturn"), (799,"Uranus"), (899,"Neptune"),
          (999,"Pluto"), (501,"Io"), (502,"Europa"), (503,"Ganymede"), (504,"Callisto"),
          (606,"Titan"), (602,"Enceladus"), (801,"Triton")]
START, END = "2026-12-01", "2027-01-01"
URL = "https://ssd.jpl.nasa.gov/api/horizons.api"
def horizons(start, end, hours, dest):
    first = datetime.date.fromisoformat(start)
    last = datetime.date.fromisoformat(end)
    span = (last - first).days * 24
    if span <= 0 or hours not in (1,2,3,6,12,24) or span // hours >= 8192:
        raise ValueError("Use 1–8191 full intervals of 1, 2, 3, 6, 12 or 24 hours")
    if dest.exists():
        raise FileExistsError("Choose a new output directory")
    count = 1 + span // hours
    jd = first.toordinal() + 1721424.5

    payload = bytearray()
    records = []
    for target, name in BODIES:
        params = dict(COMMAND=str(target),CENTER="500@0",START_TIME=start,STOP_TIME=end,
            STEP_SIZE=f"{hours} h",REF_SYSTEM="ICRF",REF_PLANE="FRAME",OUT_UNITS="KM-S",
            EPHEM_TYPE="VECTORS",VEC_TABLE="2",VEC_CORR="NONE",CSV_FORMAT="YES",
            OBJ_DATA="NO",TIME_TYPE="TDB")
        url = URL + "?" + urllib.parse.urlencode(dict(format="text",**{k:f"'{v}'" for k,v in params.items()}))
        with urllib.request.urlopen(url,timeout=90) as f:
            raw = f.read(2_000_000).decode()
        if "$$SOE\n" not in raw or "$$EOE" not in raw:
            raise ValueError(f"Incomplete Horizons response for {name}")
        rows = list(csv.reader(raw.split("$$SOE\n")[1].split("$$EOE")[0].splitlines()))
        if len(rows) != count or "GEOMETRIC cartesian states" not in raw or "ICRF" not in raw:
            raise ValueError(f"Unexpected row count or coordinate conventions for {name}")
        for i,row in enumerate(rows):
            if abs(float(row[0]) - jd - i*hours/24) >= 1e-8:
                raise ValueError("Nonuniform time grid")
            v = list(map(float,row[2:8]))
            if len(v) != 6 or not all(map(math.isfinite,v)):
                raise ValueError("Invalid state vector")
            payload.extend(struct.pack("<6d",*v))
        records.append(dict(id=target,name=name,url=url,solution=next(l.strip() for l in raw.splitlines() if l.startswith("Target body name"))))
        print(name,flush=True)
    digest=hashlib.sha256(payload).hexdigest()
    meta=dict(version=1,start_jd_tdb=jd,end_jd_tdb=jd+span/24,step_seconds=hours*3600,
        samples=count,bodies=records,sha256=digest,retrieved_utc=datetime.datetime.now(datetime.UTC).isoformat(),
        frame="ICRF",origin="Solar system barycenter (0)",units="km and km/s",corrections="geometric",
        interpolation="cubic Hermite, derivative for velocity",source=URL)
    with tempfile.TemporaryDirectory(dir=dest.parent) as tmp:
        folder=Path(tmp)/"validated"
        folder.mkdir()
        (folder/"vectors.bin").write_bytes(payload)
        (folder/"ephemeris.json").write_text(json.dumps(meta,indent=2)+"\n")
        folder.rename(dest)
def stars(path):
    selected=[]
    for s in csv.DictReader(Path(path).open()):
        if s["hip"] and float(s["mag"])<=5:
            selected.append([int(s["hip"]),s["proper"],s["con"],float(s["ra"])*15,float(s["dec"]),float(s["mag"])])
    selected.sort(key=lambda s:s[-1])
    (ROOT/"bright-stars.json").write_text(json.dumps(selected,ensure_ascii=True,separators=(",",":"))+"\n")
if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action",required=True)
    fetch = commands.add_parser("horizons", help="Explicitly request geometric vectors from JPL")
    fetch.add_argument("directory",type=Path)
    fetch.add_argument("--start",default=START)
    fetch.add_argument("--end",default=END)
    fetch.add_argument("--hours",type=int,default=1)
    catalog = commands.add_parser("stars", help="Derive the bundled subset from a local HYG v4.1 CSV")
    catalog.add_argument("csv")
    args = parser.parse_args()
    if args.action == "horizons":
        horizons(args.start,args.end,args.hours,args.directory)
    else:
        stars(args.csv)
