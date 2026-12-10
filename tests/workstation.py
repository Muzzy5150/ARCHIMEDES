"""Offline workstation integration and generated scientific-input boundary cases."""
import json
import os
from pathlib import Path
import random
import sqlite3
import subprocess
import tempfile
import unittest

BIN = Path(__file__).resolve().parents[1] / "target/release/archimedes"

class Workstation(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        home = self.directory.name
        self.env = dict(os.environ, HOME=home, XDG_CONFIG_HOME=home, XDG_DATA_HOME=home)
    def run_cli(self,*args):
        return subprocess.run([BIN,*args],env=self.env,text=True,capture_output=True)
    def query(self,*args):
        p=self.run_cli(*args)
        self.assertEqual(p.returncode,0,p.stderr)
        return json.loads(p.stdout)
    def test_unified_search(self):
        for query,category in [("Si","Element"),("Molecule:C₈H₁₀N₄O₂","Molecule"),
                               ("Molecule:Caffiene","Molecule"),("Particle:muon","Particle"),
                               ("Astronomy:saturn","Astronomy"),("π","Workspace")]:
            self.assertIn(category,[r["category"] for r in self.query("search",query)])
        home=Path(self.query("doctor")["storage"])
        with sqlite3.connect(home/"collection.sqlite") as db:
            db.execute("insert into research(id,book,title,tags,markdown) values(9,'Project','Saved beam','#beam','Silicon')")
            db.execute("insert into research_fts(rowid,book,title,tags,markdown) values(9,'Project','Saved beam','#beam','Silicon')")
        self.assertEqual(self.query("search","Notebook:sili")[0]["action"],{"Note":9})
    def test_verified_inventory(self):
        all_items=self.query("datasets")
        self.assertEqual(len(all_items["records"]),72)
        expected = {"CCR-S1-grid", "MIT100-V5", "BodyParts-4", "Trial-register-2",
                    "RIDER-MR-grid", "QIBA-1C-grid", "QIBA-1C-mask"}
        actual = {r["item"]["id"] for r in all_items["records"]}
        self.assertTrue(expected <= actual)
        self.assertEqual(len(actual - expected), 65)
        for edition in ("MCF7-TM-48h","3RFM-coordinates","life-activity-37","life-compounds","life-assays","life-ecg","3RFM","AIN","TYL","IBP","ASC"):
            self.assertEqual(self.query("datasets",edition)["records"][0]["integrity"],"VERIFIED")
        self.assertTrue(all(r["integrity"]=="VERIFIED" for r in all_items["records"]))
        self.assertEqual(self.query("datasets","CMS-300")["records"][0]["provenance"]["license"],"CC0-1.0")
        self.assertNotEqual(self.run_cli("datasets","missing").returncode,0)
    def test_generated_xyz(self):
        rng=random.Random(1841)
        name=Path(self.directory.name)/"points.xyz"
        for i in range(32):
            count=rng.randint(1,96)
            coords=[[round(rng.uniform(-8,8),5) for _ in range(3)] for _ in range(count)]
            name.write_text(f"{count}\ncoordinate fixture {i}\n"+"".join("C "+" ".join(map(str,row))+"\n" for row in coords))
            result=self.query("matter","molecule","open",name,"--json")
            self.assertEqual(coords,[a["position"] for a in result["model"]["atoms"]])
            self.assertEqual(result["model"]["bonds"],[])
            name.write_text(name.read_text().replace("C ","Xx ",1))
            self.assertNotEqual(self.run_cli("matter","molecule","open",name,"--json").returncode,0)

if __name__=="__main__":
    unittest.main()
