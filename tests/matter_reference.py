"""Release CLI comparisons. Optional independent readers: RDKit and Gemmi."""
import csv
import hashlib
import json
import math
from pathlib import Path
import statistics
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
BIN = ROOT / "target/release/archimedes"
DATA = ROOT / "assets/matter"

def run(*args):
    return subprocess.run([BIN, "matter", *map(str, args), "--json"], capture_output=True, text=True)

def read(*args):
    p = run(*args)
    assert p.returncode == 0, p.stderr
    return json.loads(p.stdout)

class References(unittest.TestCase):
    def test_catalog(self):
        manifest = read("datasets")
        for item in manifest:
            b = (DATA / item["file"]).read_bytes()
            self.assertEqual((len(b),hashlib.sha256(b).hexdigest()), (item["bytes"],item["sha256"]))
        elements = read("elements")
        self.assertEqual(list(range(1,119)),[e["number"] for e in elements])
        self.assertEqual(elements[0]["standard_atomic_weight"],"[1.00784,1.00811]")
        self.assertIsNone(elements[-1]["standard_atomic_weight"])
        self.assertEqual(len(read("particles")["particles"]),19)

    def test_structure_reader(self):
        try:
            from rdkit import Chem
            from rdkit.Chem import rdMolTransforms, AllChem, Descriptors
        except ImportError:
            self.skipTest("RDKit required for independent interchange checks")
        errors = []
        mass_errors = []
        for file in sorted((DATA/"ccd").glob("*.sdf")):
            mol = Chem.MolFromMolFile(str(file),removeHs=False)
            conf = mol.GetConformer()
            report = read("molecules", file.stem)
            model = report["model"]
            mass_errors.append(abs(report["dataset"]["mass"] - Descriptors.MolWt(mol)))
            self.assertEqual(len(model["atoms"]),mol.GetNumAtoms())
            self.assertEqual(len(model["bonds"]),mol.GetNumBonds())
            for i, atom in enumerate(model["atoms"]):
                self.assertEqual(mol.GetAtomWithIdx(i).GetSymbol(),atom["symbol"])
                errors.append(math.dist(atom["position"],list(conf.GetAtomPosition(i))))
        for ids,fn in [([1,2],rdMolTransforms.GetBondLength),([1,2,3],rdMolTransforms.GetAngleDeg),([1,2,3,4],rdMolTransforms.GetDihedralDeg)]:
            conf=Chem.MolFromMolFile(str(DATA/"ccd/EOH.sdf"),removeHs=False).GetConformer()
            reference=fn(conf,*(i-1 for i in ids))
            self.assertAlmostEqual(read("measure","EOH",*ids)["measurement"][0],reference,places=9)
        with tempfile.TemporaryDirectory() as tmp:
            f=Path(tmp)/"independent.sdf"
            mol=Chem.AddHs(Chem.MolFromSmiles("CO"));AllChem.EmbedMolecule(mol,randomSeed=14)
            Chem.MolToMolFile(mol,str(f));self.assertEqual(read("molecule","open",f)["original"],f.read_text())
        self.assertLess(max(errors), 1e-10)
        self.assertLess(max(mass_errors), 0.005)
        print("Maximum formula mass discrepancy (Da)", max(mass_errors))
        print("Maximum coordinate discrepancy (Å)", max(errors))

    def test_crystal(self):
        try:
            import gemmi
        except ImportError:
            self.skipTest("Gemmi required for independent symmetry expansion")
        ref=gemmi.make_small_structure_from_block(gemmi.cif.read(str(DATA/"mp-149.cif")).sole_block())
        result=read("crystals","open",DATA/"mp-149.cif")
        self.assertAlmostEqual(result["volume_angstrom3"],ref.cell.volume,places=10)
        self.assertEqual({tuple(v) for _,v in result["fractional_sites"]},{tuple(s.fract) for s in ref.get_all_unit_cell_sites()})
        m=next(i for i in json.loads((DATA/"manifest.json").read_text()) if i["id"]=="MP-149")
        # The primitive FCC cell has one quarter of the conventional volume.
        u,v,w=m["source_lattice"]
        primitive_volume=abs(sum(u[i]*(v[(i+1)%3]*w[(i+2)%3]-v[(i+2)%3]*w[(i+1)%3]) for i in range(3)))
        edge=(4*primitive_volume)**(1/3)
        self.assertAlmostEqual(result["axes_angstrom"][0][0],edge,places=10)
        self.assertEqual(ref.spacegroup.number,227)
        self.assertEqual(len(result["fractional_sites"]),8)
        self.assertEqual(m["classification"],"COMPUTED STRUCTURE")
        for hkl in [(1,1,1),(2,2,0),(4,0,0)]:
            actual=read("crystals","diamond",m["a"],*hkl,1.54)
            d=ref.cell.calculate_d(hkl)
            self.assertAlmostEqual(actual["geometric_2theta_deg"],2*math.degrees(math.asin(1.54/(2*d))),places=9)
        print("MP-149 edge vs primitive volume (Å)",abs(edge-m["a"]),"Gemmi sites",len(result["fractional_sites"]))
        bragg=read("crystals","fcc",4,1,1,1,1)
        self.assertAlmostEqual(bragg["geometric_2theta_deg"],2*math.degrees(math.asin(math.sqrt(3)/8)))

    def test_events(self):
        diffs=[]
        for i,row in enumerate(csv.DictReader((DATA/"dimuon.csv").read_text().splitlines())):
            pair=read("collisions",i)["pair"]
            values={k:float(row[k+"1"])+float(row[k+"2"]) for k in ["E","px","py","pz"]}
            m=math.sqrt(values["E"]**2-sum(values[k]**2 for k in ["px","py","pz"]))
            self.assertAlmostEqual(m,pair["mass"],places=11)
            self.assertEqual(pair["event"],int(row["Event"]))
            diffs.append(abs(pair["mass"]-float(row["M"])))
        print("Max pair mass difference from CERN rounded CSV (GeV)",max(diffs))
        self.assertLess(max(diffs),0.003)
        candidate=read("collisions","candidate")["event"]
        self.assertEqual(candidate["event"][:2],[199319,641436592])
        self.assertEqual(len(candidate["tracks"]),130)

    def test_models(self):
        errors=[]
        for n,dt in [(40,1),(80,0.5),(160,0.25)]:
            r=read("dynamics",n,dt);errors.append(abs(r["displacement_angstrom"]-r["analytical_angstrom"]))
            self.assertLess(abs(r["drift_eV"]),0.00002)
        self.assertGreater(errors[0]/errors[1],3.9)
        print("Verlet displacement errors after 40 fs (Å)",errors)
        self.assertEqual(read("thermo",0)["speeds_m_per_s"],read("thermo",4)["speeds_m_per_s"])
        gas=read("thermo",0,300,64,123)
        self.assertAlmostEqual(gas["ideal_pressure_Pa"],64*1.380649e-23*300/1e-24)
        remain=[read("nuclear",100,10,64,seed)["remaining"] for seed in range(32)]
        self.assertLess(abs(statistics.mean(remain)-32),2.5)
        print("Mean surviving out of 64 at one half-life, 32 seeds",statistics.mean(remain))
        self.assertAlmostEqual(read("spectra")["lines"][0]["nm"],656.47,places=2)

    def test_input_limits(self):
        with tempfile.TemporaryDirectory() as tmp:
            f=Path(tmp)/"bad.xyz"
            for text in ["999999\na\n","1\na\nC nan 0 0","1\na\nXx 1 2 3","2\na\nC 0 0 0","1\n\033[H\nC 0 0 0","1\na\nC 1 2 3\n1\nb\nC 2 3 4","x"*70000]:
                f.write_text(text);self.assertNotEqual(run("molecule","open",f).returncode,0)

if __name__ == "__main__":
    unittest.main()
