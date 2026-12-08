"""Exercise all released SQLite schema levels with DDL copied from their source commits."""
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import tempfile
import time
import unittest

ROOT = Path(__file__).resolve().parents[1]
BIN = ROOT / "target/release/archimedes"
FIXTURES = ROOT / "tests/fixtures/migrations"


class HistoricalSchemas(unittest.TestCase):
    def test_interruption_before_commit(self):
        with tempfile.TemporaryDirectory() as home:
            env = dict(os.environ, HOME=home, XDG_DATA_HOME=home, XDG_CONFIG_HOME=home)
            cmd = [BIN, "doctor"]
            folder = Path(json.loads(subprocess.check_output(cmd, env=env))["storage"])
            db = folder / "collection.sqlite"
            db.unlink()
            with sqlite3.connect(db) as conn:
                for step in range(1, 6):
                    conn.executescript((FIXTURES / f"{step}.sql").read_text())
                conn.execute("insert into bookmark values (4)")
            conn.close()
            # A reader prevents the candidate from acquiring the final exclusive lock.
            reader = sqlite3.connect(db)
            reader.execute("begin")
            reader.execute("select * from bookmark").fetchall()
            proc = subprocess.Popen(cmd, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
            try:
                deadline = time.monotonic() + 4
                while not (db.with_name(db.name + "-journal").exists() and list(folder.glob("collection-before-v5-*"))):
                    self.assertIsNone(proc.poll())
                    self.assertLess(time.monotonic(), deadline)
                    time.sleep(0.01)
            finally:
                proc.kill()
                proc.communicate()
                reader.close()
            with sqlite3.connect(db) as conn:
                self.assertEqual(conn.execute("pragma user_version").fetchone()[0], 5)
                self.assertEqual(conn.execute("select * from bookmark").fetchall(), [(4,)])
            conn.close()
            subprocess.run(cmd, env=env, stdout=subprocess.DEVNULL, check=True)

    def test_upgrade_preserves_record_and_backup(self):
        for version in range(1, 6):
            with self.subTest(version=version), tempfile.TemporaryDirectory() as home:
                env = dict(os.environ, HOME=home, XDG_DATA_HOME=home, XDG_CONFIG_HOME=home)

                def doctor():
                    return subprocess.run([BIN, "doctor"], env=env, capture_output=True, text=True)

                initial = doctor()
                self.assertEqual(initial.returncode, 0, initial.stderr)
                folder = Path(json.loads(initial.stdout)["storage"])
                path = folder / "collection.sqlite"
                path.unlink()
                with sqlite3.connect(path) as conn:
                    for step in range(1, version + 1):
                        conn.executescript((FIXTURES / f"{step}.sql").read_text())
                    conn.execute("insert into bookmark values (4)")
                    if version >= 3:
                        conn.execute("insert into research(title,attachment) values(?,?)",
                                     ("Historical result", '{"measurement":4.25}'))
                conn.close()
                self.assertEqual(doctor().returncode, 0)
                backups = list(folder.glob("collection-before-*.sqlite"))
                self.assertEqual(len(backups), 1)
                for filename, expected in [(backups[0], version), (path, 6)]:
                    with sqlite3.connect(filename) as conn:
                        self.assertEqual(conn.execute("pragma user_version").fetchone()[0], expected)
                        self.assertEqual(conn.execute("pragma integrity_check").fetchone()[0], "ok")
                        self.assertEqual(conn.execute("select id from bookmark").fetchall(), [(4,)])
                        if version >= 3:
                            stored = conn.execute("select title,attachment from research").fetchone()
                            self.assertEqual(stored, ("Historical result", '{"measurement":4.25}'))
                    conn.close()
                self.assertEqual(doctor().returncode, 0)
                self.assertEqual(list(folder.glob("collection-before-*.sqlite")), backups)
                with sqlite3.connect(path) as conn:
                    conn.execute("pragma user_version=99")
                conn.close()
                before = path.read_bytes()
                self.assertNotEqual(doctor().returncode, 0)
                self.assertEqual(path.read_bytes(), before)


if __name__ == "__main__":
    unittest.main()
