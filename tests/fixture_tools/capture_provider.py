"""Record mock lifecycle states through the released provider command and SQLite writer."""
import argparse
import gzip
import json
import os
from pathlib import Path
import pty
import re
import select
import sqlite3
import subprocess
import tempfile
import time

root = Path(__file__).resolve().parents[2]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("checkouts", type=Path)
hist = parser.parse_args().checkouts
for tag in ["phase-2-baseline-0.2.0","v0.5.0"]:
    with tempfile.TemporaryDirectory() as work:
        exe = hist / tag / "old"
        env = dict(PATH=os.environ["PATH"],HOME=work,XDG_CONFIG_HOME=work,XDG_DATA_HOME=work,
                   ARCHIMEDES_PYTHON=str(root/"tests/fixture_tools/mock_transport.py"),
                   IBM_QUANTUM_TOKEN="mock-only",IBM_QUANTUM_INSTANCE="crn:mock:historical")
        prefix = [exe,"quantum","hardware"]
        def cmd(*args):
            return subprocess.run([*prefix,*args],env=env,cwd=work,capture_output=True,text=True,check=True)
        def submit(*args, uncertain=False):
            master,slave=pty.openpty()
            proc=subprocess.Popen([*prefix,"submit",*args],env=env,cwd=work,stdin=slave,stdout=slave,stderr=slave)
            try:
                buf=b"";end=time.monotonic()+6
                while time.monotonic()<end and proc.poll() is None:
                    if select.select([master],[],[],.15)[0]:buf+=os.read(master,65536)
                    phrase=re.search(rb"Type (SUBMIT [^\r\n]+)",buf)
                    if phrase:
                        os.write(master,phrase[1].split(b" to approve")[0]+b"\n");buf=b""
                assert (proc.wait(timeout=1)!=0)==uncertain,(args,buf)
            finally:
                if proc.poll() is None:proc.kill();proc.wait()
                os.close(slave);os.close(master)
        if tag.startswith("phase"):
            submit("mock-legacy",str(root/"examples/quantum/bell.qasm"),"8")
            cmd("result","mock-job-mock-legacy")
        else:
            cmd("connect","crn:mock:historical")
            cmd("prepare","mock-prepared","bell","8")
            for state in ["submitted","queued","running","done","error","cancelled","uncertain"]:
                backend="mock-"+state
                submit(backend,"bell","8",uncertain=state=="uncertain")
                if state not in ["submitted","uncertain"]:
                    env["ARCH_TEST_STATUS"]=state.upper()
                    cmd("results" if state=="done" else "status","mock-job-"+backend)
            cmd("prepare","mock-prepared","bell","8")
        db=next(Path(work).rglob("collection.sqlite"))
        with sqlite3.connect(db) as c:
            c.execute("delete from article");c.commit()
            snapshot=Path(work)/"jobs.sqlite";c.execute("vacuum into ?",(str(snapshot),))
        out=root/"tests/fixtures/release-writers"/tag/"mock-jobs.sqlite.gz"
        out.write_bytes(gzip.compress(snapshot.read_bytes(),mtime=0))
        print(tag,out.stat().st_size)
