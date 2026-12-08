"""Offline reference checks. Frozen UTC/sky and DE440s fixtures are independent of ARCHIMEDES."""
import hashlib
import json
import math
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
BIN = ROOT / "target/release/archimedes"
FIX = ROOT / "tests/fixtures"

def invoke(*words, env=None):
    return subprocess.run([str(BIN),"astronomy",*map(str,words)],text=True,capture_output=True,env=env)
def read(*words):
    p=invoke(*words)
    assert p.returncode == 0,p.stderr
    return json.loads(p.stdout)

class Astronomy(unittest.TestCase):
    def test_ephemeris(self):
        worst_p=(0,"");worst_v=(0,"")
        for row in json.loads((FIX/"astronomy-horizons.json").read_text()):
            for jd,ref in row["reference"]:
                out=read("state",row["name"],jd)["state"]
                worst_p=max(worst_p,(math.dist(out["position_km"],ref[:3]),row["name"]))
                worst_v=max(worst_v,(math.dist(out["velocity_km_s"],ref[3:]),row["name"]))
        print("Horizons held-out position / velocity max",worst_p,worst_v)
        self.assertLess(worst_p[0],2.0)
        self.assertLess(worst_v[0],0.004)
        ref=json.loads((FIX/"astronomy-independent.json").read_text())["de440s"]
        out=read("state","Earth",ref["jd"])["state"]
        err=math.dist(out["position_km"],ref["position"])
        print("DE440s Earth km",err)
        self.assertLess(err,0.01)
    def test_sky(self):
        ref=json.loads((FIX/"astronomy-independent.json").read_text())["erfa"]
        x=read("calculate","planetarium","date="+ref["utc"],"observer=34,-118","star=Sirius")
        arcsec=[abs(x["outputs"]["horizontal"][k]-ref[k])*3600 for k in ("az_deg","alt_deg")]
        seconds=abs(x["jd_tdb"]-ref["jd_tdb"])*86400
        print("ERFA delta TDB seconds, az/alt arcsec",seconds,arcsec)
        self.assertLess(seconds,.0001)
        self.assertLess(max(arcsec),.01)
    def test_transfer_and_conservation(self):
        d=read("calculate","missions","initial=7000","destination=42164")["outputs"]
        self.assertAlmostEqual(d["burn1_km_s"],2.3368,places=3)
        self.assertAlmostEqual(d["propellant_kg"],1000*(1-math.exp(-(abs(d["burn1_km_s"])+abs(d["burn2_km_s"]))*1000/(320*9.80665))),places=8)
        values=[]
        for n,dt in [(1000,600),(2000,300)]:
            g=read("calculate","gravity",f"steps={n}",f"dt={dt}")["outputs"]
            values.append(abs(g["relative_energy_drift"]))
            self.assertLess(g["relative_angular_momentum_drift"],1e-12)
        print("Earth-Moon relative energy errors",values)
        self.assertLess(values[1],values[0]*.3)
    def test_limits(self):
        for args in [("state","Moon","2025-01-01"),("state","Sun","nan"),("calculate","relativity","beta=1"),("calculate","gravity","steps=4097"),("calculate","planetarium","observer=95,0"),("calculate","orbits","e=2","anomaly=180")]:
            self.assertNotEqual(invoke(*args).returncode,0)
    def test_local_dataset_installation(self):
        with tempfile.TemporaryDirectory() as tmp:
            env=dict(os.environ,HOME=tmp,XDG_DATA_HOME=tmp,XDG_CONFIG_HOME=tmp)
            assets=ROOT/"assets/astronomy"
            def call(*words):
                return invoke(*words,env=env)
            self.assertEqual(call("install-dataset","research",assets).returncode,0)
            self.assertNotEqual(call("install-dataset","research",assets).returncode,0)
            self.assertEqual(json.loads(call("coverage","research").stdout)["samples"],745)
            x=json.loads(call("dataset-state","research","Earth","2461380").stdout)
            self.assertEqual(x["state"],read("state","Earth","2461380")["state"])
            path=Path(tmp)
            (path/"vectors.bin").write_bytes(b"bad")
            (path/"ephemeris.json").write_bytes((assets/"ephemeris.json").read_bytes())
            self.assertNotEqual(call("install-dataset","broken",path).returncode,0)
            self.assertNotEqual(call("coverage","broken").returncode,0)
    def test_all_plates(self):
        with tempfile.TemporaryDirectory() as temp:
            for topic in ("solar","planetarium","surface","orbits","gravity","missions","deep-space","relativity","datasets","transit","redshift"):
                p=Path(temp)/(topic+".png")
                r=invoke("render",topic,p)
                self.assertEqual(r.returncode,0,r.stderr)
                self.assertTrue(p.read_bytes().startswith(b"\x89PNG"))
if __name__=="__main__":
    unittest.main()

