"""Exercise released converters using independent XML, DXF, PDF and PNG readers."""

import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
import xml.etree.ElementTree as ET

import ezdxf
import pymupdf
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
EXE = ROOT / "target/release/archimedes"
SVG = "{http://www.w3.org/2000/svg}"


class Exchange(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.env = {
            **os.environ,
            "HOME": temp.name,
            "XDG_DATA_HOME": temp.name,
            "XDG_CONFIG_HOME": temp.name,
        }

    def convert(self, source, dest, ok=True):
        output = subprocess.run(
            [EXE, "cad", "convert", source, dest, "--force"],
            env=self.env,
            capture_output=True,
        )
        if ok:
            self.assertEqual(output.returncode, 0, output.stderr.decode())
        else:
            self.assertNotEqual(output.returncode, 0, output.stderr.decode())
        return output.stderr.decode()

    def test_ten_editable_plates(self):
        for path in sorted((ROOT / "examples/cad").glob("[0-9]*.arc")):
            with self.subTest(plate=path.stem):
                original = json.loads(path.read_text())
                for fmt in ("svg", "dxf"):
                    foreign = self.root / ("sheet." + fmt)
                    self.convert(path, foreign)
                    if fmt == "svg":
                        tree = ET.parse(foreign)
                        self.assertEqual(
                            len(tree.findall(".//" + SVG + "g[@id]")),
                            len(original["entities"]),
                        )
                        self.assertTrue(tree.getroot().get("width").endswith("mm"))
                    else:
                        doc = ezdxf.readfile(foreign)
                        self.assertEqual(doc.units, 4)
                        self.assertFalse(doc.audit().has_errors)
                        self.assertEqual(
                            len(doc.modelspace()), len(original["entities"])
                        )
                        self.assertTrue(doc.modelspace().query("DIMENSION"))
                    dest = self.root / "reopened.arc"
                    self.convert(foreign, dest)
                    recovered = json.loads(dest.read_text())
                    self.assertEqual(recovered["entities"], original["entities"])
                    self.assertEqual(recovered["layers"], original["layers"])
                    self.assertEqual(recovered["source"], original["source"])

    def test_untrusted_entity_metadata(self):
        foreign, dest = self.root / "plate.dxf", self.root / "plate.arc"
        self.convert(ROOT / "examples/cad/03-lever.arc", foreign)
        doc = ezdxf.readfile(foreign)
        entity = next(iter(doc.modelspace()))
        app = "ARCHIMEDES_CAD"
        ident, _, digest = json.loads(
            "".join(tag.value for tag in entity.get_xdata(app))
        )
        entity.set_xdata(
            app, [(1000, json.dumps([ident, {"Point": [9182, 7232]}, digest]))]
        )
        doc.saveas(foreign)
        self.convert(foreign, dest)
        recovered = next(
            e for e in json.loads(dest.read_text())["entities"] if e["id"] == ident
        )
        self.assertNotEqual(recovered["shape"], {"Point": [9182, 7232]})

    def test_independent_primitives(self):
        dest = self.root / "import.arc"
        svg = self.root / "cad.svg"
        svg.write_text(
            '<svg xmlns="http://www.w3.org/2000/svg" width="2cm" height="1cm" viewBox="0 0 20 10"><g id="Trace" transform="translate(2,3)" fill="none" stroke="#336699"><g transform="translate(-1 1)"><ellipse cx="2" cy="3" rx="2" ry="1"/><polyline points="0,0 1,0 1,1"/></g></g></svg>'
        )
        self.convert(svg, dest)
        d = json.loads(dest.read_text())
        self.assertEqual(d["entities"][0]["shape"], {"Ellipse": [[3, -7], 2, 1, 0]})
        self.assertEqual(
            d["entities"][1]["shape"], {"Polyline": [[1, -4], [2, -4], [2, -5]]}
        )
        self.assertEqual(d["layers"][-1]["color"], [51, 102, 153])
        doc = ezdxf.new("R2010")
        doc.units = 5
        layer = doc.layers.new("Guide")
        layer.rgb = (7, 19, 112)
        layer.lock()
        m = doc.modelspace()
        m.add_arc((2, -3), 5, 330, 30, dxfattribs={"layer": "Guide"})
        m.add_ellipse((0, 0), major_axis=(0, 8, 0), ratio=0.25)
        m.add_lwpolyline([(0, 0), (1, 3), (2, -2)])
        path = self.root / "foreign.dxf"
        doc.saveas(path)
        self.convert(path, dest)
        d = json.loads(dest.read_text())
        self.assertEqual(d["units"], "cm")
        self.assertEqual(d["entities"][0]["shape"], {"Arc": [[2, -3], 5, 330, 60]})
        self.assertEqual(d["entities"][1]["shape"], {"Ellipse": [[0, 0], 8, 2, 90]})
        self.assertEqual(
            d["entities"][2]["shape"], {"Polyline": [[0, 0], [1, 3], [2, -2]]}
        )
        layer = next(l for l in d["layers"] if l["name"] == "Guide")
        self.assertTrue(layer["locked"])
        self.assertEqual(layer["color"], [7, 19, 112])
        saved = dest.read_bytes()
        for content in [
            b"<svg><g>",
            b"<svg><g transform='scale(3)'><g transform='rotate(30)'/></g></svg>",
            b"x" * 8_000_001,
        ]:
            svg.write_bytes(content)
            self.convert(svg, dest, False)
            self.assertEqual(dest.read_bytes(), saved)

    def test_print_and_raster(self):
        src = ROOT / "examples/cad/03-lever.arc"
        png, pdf, svg = [self.root / ("lever." + ext) for ext in ("png", "pdf", "svg")]
        for dest in [png, pdf, svg]:
            self.convert(src, dest)
        with Image.open(png) as img:
            self.assertEqual(img.format, "PNG")
            self.assertEqual(max(img.size), 1200)
            self.assertGreater(len(img.convert("RGB").getcolors(2_000_000)), 50)
        with pymupdf.open(pdf) as doc:
            self.assertEqual(len(doc), 1)
            self.assertGreater(len(doc[0].get_drawings()), 10)
            width_mm = float(ET.parse(svg).getroot().get("width")[:-2])
            self.assertAlmostEqual(doc[0].rect.width, width_mm * 72 / 25.4, places=3)

    def test_foreign_files_and_refusals(self):
        foreign = self.root / "foreign.dxf"
        dest = self.root / "foreign.arc"
        doc = ezdxf.new("R2010")
        doc.units = 1
        doc.modelspace().add_line((-2, 4), (6, -8))
        doc.saveas(foreign)
        self.convert(foreign, dest)
        original = dest.read_bytes()
        data = json.loads(original)
        self.assertEqual(data["units"], "in")
        self.assertEqual(data["entities"][0]["shape"], {"Line": [[-2, 4], [6, -8]]})
        doc.modelspace().add_spline([(0, 0), (1, 2), (3, 0)])
        doc.saveas(foreign)
        self.assertIn("SPLINE", self.convert(foreign, dest, False))
        self.assertEqual(dest.read_bytes(), original)
        svg = self.root / "unknown.svg"
        svg.write_text('<svg><image href="remote"/></svg>')
        self.assertIn("Unsupported SVG", self.convert(svg, dest, False))
        self.assertEqual(dest.read_bytes(), original)


if __name__ == "__main__":
    unittest.main()
