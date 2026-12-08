"""Read files extracted byte-for-byte from accepted release trees."""
from pathlib import Path
import gzip
import sqlite3
import hashlib
import json
import os
import subprocess
import tempfile
import unittest
import xml.etree.ElementTree as ET

import terminal

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "tests/fixtures/historical"
BINARY = ROOT / "target/release/archimedes"


class HistoricalDocuments(unittest.TestCase):
    maxDiff = None
    def test_reopen_and_export_real_09_captures(self):
        harness = terminal.TerminalTest()
        harness.setUp()
        self.addCleanup(harness.doCleanups)
        home = harness.directory.name
        env = dict(os.environ, HOME=home, XDG_DATA_HOME=home, XDG_CONFIG_HOME=home)
        storage = json.loads(subprocess.check_output([BINARY, "doctor"], env=env))["storage"]
        database = Path(storage) / "collection.sqlite"
        database.write_bytes(gzip.decompress((FIXTURES / "accepted-v09.sqlite.gz").read_bytes()))
        with sqlite3.connect(database) as connection:
            original = connection.execute("select id,attachment from research order by id").fetchall()
        self.assertEqual(len(original), 9)
        harness.launch()
        harness.expect(b"SCIENTIFIC DISCOVERY ATLAS")
        output = Path(home) / "old-captures.json"
        os.write(harness.master, b":project Field notes\r")
        harness.expect_screen("Collision")
        os.write(harness.master, b":export-project old-captures.json\r")
        harness.expect_screen("exported")
        records = json.loads(output.read_text())["records"]
        self.assertEqual([(r["id"], r["attachment"]) for r in records],
                         [(i, json.loads(value)) for i, value in original])
        for route, heading in [("run-note 1", "MECHANICAL WORKSHOP"),
                               ("drawing-note 2", "DRAFTING STUDIO"),
                               ("model-note 4", "SCIENTIFIC VISUALIZATION"),
                               ("model-note 5", "ASTRONOMICAL OBSERVATORY"),
                               ("electrical-note 6", "ELECTRICAL LABORATORY"),
                               ("model-note 8", "CAFFEINE"),
                               ("model-note 9", "DIMUON MOMENTA")]:
            os.write(harness.master, (":" + route + "\r").encode())
            harness.expect_screen(heading)
        os.write(harness.master, b":v export reopened.json\r")
        harness.expect_screen("Visualization exported")
        snapshot = json.loads(original[-1][1])
        expected = snapshot["study"]
        expected["framing"] = [snapshot["camera_center"], snapshot["camera_radius"]]
        self.assertEqual(json.loads((Path(home) / "reopened.json").read_text()), expected)
        with sqlite3.connect(database) as connection:
            self.assertEqual(connection.execute("select id,attachment from research order by id").fetchall(), original)

    def test_preserved_documents(self):
        with tempfile.TemporaryDirectory() as home:
            env = dict(os.environ, HOME=home, XDG_DATA_HOME=home, XDG_CONFIG_HOME=home)
            for item in json.loads((FIXTURES / "sources.json").read_text()):
                source = FIXTURES / item["file"]
                with self.subTest(checkpoint=item["checkpoint"], file=source.name):
                    if source.suffix == ".arc":
                        out = Path(home) / (source.stem + ".svg")
                        subprocess.run([BINARY, "cad", "convert", source, out], env=env, check=True)
                        self.assertTrue(list(ET.parse(out).getroot()))
                    elif source.suffix == ".qasm":
                        result = json.loads(subprocess.check_output(
                            [BINARY, "quantum", "run", source, "--json"], env=env))
                        self.assertAlmostEqual(abs(result["amplitudes"][0][0]), 2**-0.5)
                        self.assertAlmostEqual(abs(result["amplitudes"][3][0]), 2**-0.5)
                    elif source.suffix == ".obj":
                        out = Path(home) / "sphere.svg"
                        subprocess.run([BINARY, "visualize", "render", source, out], env=env, check=True)
                        edges = set()
                        for line in source.read_text().splitlines():
                            if line.startswith("f "):
                                face = line.split()[1:]
                                edges.update(tuple(sorted(edge)) for edge in zip(face, face[1:] + face[:1]))
                        projected = ET.parse(out).getroot().findall("{http://www.w3.org/2000/svg}path")
                        self.assertEqual(sum(path.attrib["d"].count("M") for path in projected), len(edges))
                    self.assertEqual(hashlib.sha256(source.read_bytes()).hexdigest(), item["sha256"])


if __name__ == "__main__":
    unittest.main()
