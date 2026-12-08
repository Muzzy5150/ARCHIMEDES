"""Independent mesh and scientific export checks. Requires only Python's standard library."""
import json
import math
from pathlib import Path
import struct
import subprocess
import tempfile
import unittest
from xml.etree import ElementTree

ROOT = Path(__file__).resolve().parents[1]
BIN = ROOT / "target/release/archimedes"


class GeometryExchange(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)

    def cli(self, *args, ok=True):
        result = subprocess.run([BIN, "visualize", *args], capture_output=True)
        self.assertEqual(result.returncode == 0, ok, result.stderr.decode())
        return result.stdout

    def test_stl_coordinates_and_winding(self):
        out = self.root / "torus.stl"
        self.cli("render", "torus", out, "samples=24")
        raw = out.read_bytes()
        count, = struct.unpack_from("<I", raw, 80)
        self.assertEqual(count, 24 * 12 * 2)
        self.assertEqual(len(raw), 84 + 50 * count)
        for normal_x, normal_y, normal_z, *v, attribute in struct.iter_unpack("<12fH", raw[84:]):
            self.assertEqual(attribute, 0)
            self.assertAlmostEqual(normal_x ** 2 + normal_y ** 2 + normal_z ** 2, 1, places=5)
            for i in range(0, 9, 3):
                x, y, z = v[i:i+3]
                self.assertAlmostEqual((math.hypot(x, y)-1)**2 + z*z, 0.28**2, places=6)
        self.cli("render", "torus", out, ok=False)

    def test_projection_and_frame(self):
        svg = self.root / "frame.svg"
        self.cli("render", "fourbar", svg, "ticks=75")
        tree = ElementTree.parse(svg)
        paths = tree.findall("{http://www.w3.org/2000/svg}path")
        self.assertGreater(len(paths), 3)
        self.assertTrue(all("M" in p.attrib["d"] and "L" in p.attrib["d"] for p in paths))
        png = self.root / "frame.png"
        self.cli("render", "fourbar", png)
        self.assertEqual(struct.unpack_from(">II", png.read_bytes(), 16), (1000, 680))

    def test_independent_binary_fixture_and_limits(self):
        f = self.root / "external.stl"
        f.write_bytes(bytes(80) + struct.pack("<I12fH", 1, 0, 0, 1, -2, 1, 0, 4, 1, 0, -2, 5, 0, 0))
        report = json.loads(self.cli("inspect", f))
        self.assertEqual(report["bounds"], [[-2, 1, 0], [4, 5, 0]])
        self.assertEqual(report["mesh"], [3, 1])
        f.write_bytes(f.read_bytes()[:-1])
        self.cli("inspect", f, ok=False)
        self.cli("inspect", "saddle", "samples=65535", ok=False)

    def test_portable_model(self):
        f = self.root / "study.json"
        self.cli("render", "orbit", f, "ticks=75", "inclination=60", "parameter=1.3")
        study = json.loads(f.read_text())
        self.assertEqual((study["ticks"],study["incline"]), (75,60))
        self.assertEqual(json.loads(self.cli("inspect", f))["mesh"], json.loads(self.cli("inspect", "orbit", "ticks=75", "inclination=60", "parameter=1.3"))["mesh"])
        study["camera"]["rotation"] = [0, [0, 0, 0]]
        f.write_text(json.dumps(study))
        self.cli("inspect", f, ok=False)


if __name__ == "__main__":
    unittest.main()
