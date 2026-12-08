"""Replay released writers, including interrupted updates, in isolated profiles."""
from contextlib import closing
import gzip
import hashlib
import json
import os
from pathlib import Path
import select
import shutil
import sqlite3
import subprocess
import tempfile
import time
import unittest

import terminal

ROOT = Path(__file__).resolve().parents[1]
BIN = ROOT / "target/release/archimedes"
FIX = ROOT / "tests/fixtures/release-writers"
TABLES = ("bookmark", "recent", "research", "research_bookmark", "research_fts", "hardware_job",
          "quantum_intent", "provider_cache", "cad_recent", "workstation_state")


def environment(home):
    return dict(HOME=str(home), XDG_CONFIG_HOME=str(home), XDG_DATA_HOME=str(home),
                PATH=os.environ["PATH"], ARCHIMEDES_PYTHON="/nonexistent/disabled-test-transport")


def cli(home, *args, check=True):
    return subprocess.run([BIN, *args], env=environment(home), cwd=home, text=True,
                          capture_output=True, check=check)


def rows(db):
    with closing(sqlite3.connect(db)) as connection:
        names = {r[0] for r in connection.execute("select name from sqlite_master")}
        return {table: connection.execute(f"select rowid,* from {table} order by rowid").fetchall()
                for table in TABLES if table in names}


def setup_profile(home, source):
    info = json.loads(cli(home, "doctor").stdout)
    store = Path(info["storage"])
    db = store / "collection.sqlite"
    db.write_bytes(gzip.decompress(source.read_bytes()))
    return store, db, Path(info["config_file"])


class Compatibility(unittest.TestCase):
    def terminal(self):
        t = terminal.TerminalTest()
        t.setUp()
        self.addCleanup(t.doCleanups)
        return t

    def cmd(self, t, text, marker=None):
        os.write(t.master, (":" + text + "\r").encode())
        if marker:
            t.expect_screen(marker)

    def saved(self, t, command, file):
        path = Path(t.directory.name) / file
        self.cmd(t, command + " " + file)
        until = time.monotonic() + 4
        while not path.is_file() and time.monotonic() < until:
            if select.select([t.master], [], [], .04)[0]:
                chunk = os.read(t.master, 65536)
                t.transcript.extend(chunk)
        self.assertTrue(path.is_file(), (command, bytes(t.transcript[-500:])))
        return json.loads(path.read_text())

    def test_each_release_writer(self):
        for folder in sorted(FIX.iterdir()):
            if not folder.is_dir():
                continue
            with self.subTest(folder=folder.name):
                t = self.terminal()
                home = Path(t.directory.name)
                store, db, cfg = setup_profile(home, folder / "collection.sqlite.gz")
                original = rows(db)
                shutil.copyfile(folder / "config.json", cfg)
                for _ in range(2):
                    cli(home, "doctor")
                    self.assertEqual(json.loads(cli(home,"config","--json").stdout)["preferences"],json.loads(cfg.read_bytes()))
                    after = rows(db)
                    for table, contents in original.items():
                        if table == "workstation_state":
                            # Generated catalogue digest is a cache field.
                            contents = [r for r in contents if r[1] != "catalog-digest"]
                        for row in contents:
                            self.assertIn(row, after[table], table)
                for i, journal in enumerate(sorted(folder.glob("cad-*.json"))):
                    d = store / "drawings-recovery"
                    d.mkdir(exist_ok=True)
                    shutil.copyfile(journal, d / f"a-{i}.json")
                if (folder / "single.arc").exists():
                    shutil.copyfile(folder / "single.arc", store / "recovery.arc")
                t.launch("cad")
                t.expect(b"LOCAL")
                for i, journal in enumerate(sorted(folder.glob("cad-*.json"))):
                    self.cmd(t, f"recover a-{i}")
                    doc = self.saved(t,"saveas",f"restored-{i}.arc")
                    expected = json.loads(journal.read_bytes())["drawing"]
                    for field in ("entities","layers","units","next_id"):
                        if field in expected:
                            self.assertEqual(doc[field], expected[field], field)
                if (folder / "single.arc").exists():
                    self.cmd(t,"recover")
                    doc=self.saved(t,"saveas","legacy.arc")
                    self.assertEqual([e["shape"] for e in doc["entities"]], json.loads((folder/"single.arc").read_bytes())["entities"])
                    self.assertEqual((store/"recovery.arc").read_bytes(), (folder/"single.arc").read_bytes())
                if (folder / "electrical.json").exists():
                    d=store/"electrical-recovery";d.mkdir(exist_ok=True)
                    shutil.copyfile(folder/"electrical.json", d/"1-2.json")
                    self.cmd(t,"electrical circuit divider")
                    self.cmd(t,"el recover 1-2")
                    doc=self.saved(t,"el save","electrical-copy.json")
                    self.assertEqual(doc,json.loads((folder/"electrical.json").read_bytes()))
                t.stop()

    def test_mock_provider_preservation_and_interruption(self):
        for source in sorted(FIX.glob("*/mock-jobs.sqlite.gz")):
            with self.subTest(source=source), tempfile.TemporaryDirectory() as tmp:
                home=Path(tmp);store,db,_=setup_profile(home,source)
                initial=rows(db)
                read_lock=sqlite3.connect(db)
                read_lock.execute("begin")
                read_lock.execute("select * from hardware_job").fetchall()
                child=subprocess.Popen([BIN,"doctor"],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,env=environment(home))
                try:
                    until=time.monotonic()+4
                    while not (db.with_suffix(".sqlite-journal").exists() and list(store.glob("collection-before-v*"))):
                        self.assertIsNone(child.poll())
                        self.assertLess(time.monotonic(),until)
                        time.sleep(.01)
                finally:
                    child.kill();child.wait();read_lock.close()
                self.assertEqual(rows(db),initial)
                for _ in range(2):
                    cli(home,"doctor")
                    result=cli(home,"quantum","hardware","jobs")
                    self.assertIn("mock-job",result.stdout)
                    after=rows(db)
                    for key in ("hardware_job","provider_cache","quantum_intent"):
                        if key in initial:self.assertEqual(after[key],initial[key])
                    blocked=cli(home,"quantum","hardware","submit","mock-prepared","bell","8",check=False)
                    self.assertNotEqual(blocked.returncode,0)
                    self.assertIn("interactive terminal",blocked.stderr)
                if "quantum_intent" in initial:
                    with closing(sqlite3.connect(db)) as c:
                        states={r[0] for r in c.execute("select state from quantum_intent")}
                        self.assertEqual(states,{"SUBMITTED","QUEUED","RUNNING","DONE","ERROR","CANCELLED","UNRECONCILED"})
                        self.assertEqual(c.execute("select count(*) from quantum_intent where job is null").fetchone(),(1,))

    def test_invalid_inputs_preserve_originals(self):
        t=self.terminal();home=Path(t.directory.name)
        src=FIX/"v0.3.0"
        store,db,cfg=setup_profile(home,src/"collection.sqlite.gz")
        for bad in [b'{', b'{"version":99}', b'{"theme":"missing"}',b'{"unknown":true}', b'{"down":"q"}']:
            cfg.write_bytes(bad)
            self.assertNotEqual(cli(home,"config","--json",check=False).returncode,0)
            self.assertEqual(cfg.read_bytes(),bad)
        cfg.write_text('{"theme":"blueprint","down":"f","up":"g"}')
        config=json.loads(cli(home,"config","--json").stdout)["preferences"]
        self.assertEqual(config,dict(theme="blueprint",down="f",up="g",version=1))
        d=store/"drawings-recovery";d.mkdir()
        base=json.loads((src/"cad-0.json").read_bytes())
        bad=d/"ab.json"
        t.launch("cad");t.expect(b"LOCAL")
        for doc in [b"{",json.dumps(dict(base,version=66)).encode(),json.dumps(dict(base,drawing={})).encode()]:
            bad.write_bytes(doc)
            self.cmd(t,"recover ab")
            current=self.saved(t,"saveas",f"untouched-{hashlib.sha256(doc).hexdigest()[:8]}.arc")
            self.assertFalse(current["entities"]);self.assertEqual(bad.read_bytes(),doc)
        untouched=home/"other.arc";untouched.write_bytes(b"private unrelated document")
        bad.write_text(json.dumps(dict(base,path=str(untouched))))
        self.cmd(t,"recover ab")
        self.cmd(t,"save","Use save FILE.arc")
        self.assertEqual(untouched.read_bytes(),b"private unrelated document")
        self.saved(t,"saveas","safe-copy.arc")
        t.stop()
        old=db.read_bytes(); db.rename(home/"sentinel.db");db.symlink_to(home/"sentinel.db")
        self.assertNotEqual(cli(home,"doctor",check=False).returncode,0)
        self.assertEqual((home/"sentinel.db").read_bytes(),old)

if __name__=="__main__":
    unittest.main()
