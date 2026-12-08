"""Independent Dataset 8 edge/geometry and LIF comparisons. No external packages."""

import collections
import json
import math
import os
from pathlib import Path
import subprocess
import shutil
import tempfile
import unittest

BIN = Path(__file__).resolve().parents[1] / "target/release/archimedes"
RAW = os.environ.get("ARCHIMEDES_WITVLIET_RAW")


class CoreOnly(unittest.TestCase):
    def test_optional_explorers_provide_setup_instructions(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            exe = root / "bin" / "archimedes"
            exe.parent.mkdir()
            shutil.copy2(BIN, exe)
            for args, edition in ((["cell", "mouse"], "glif"),
                                  (["adult-worm"], "worm-adult"),
                                  (["recording", "mouse", "--json"], "synphys")):
                with self.subTest(edition=edition):
                    result = subprocess.run([exe, "neuro", *args], cwd=root, capture_output=True,
                                            env=dict(os.environ, HOME=folder), text=True)
                    self.assertNotEqual(result.returncode, 0)
                    self.assertIn(edition, result.stderr)
                    self.assertIn("docs/NEUROSCIENCE.md", result.stderr)


@unittest.skipUnless(RAW, "set ARCHIMEDES_WITVLIET_RAW to the two local original files")
class Connectome(unittest.TestCase):
    def call(self, *args):
        return json.loads(subprocess.check_output([BIN, "neuro", *map(str, args)]))

    def test_original_source(self):
        info = self.call("info")
        raw = Path(RAW)
        syn = json.loads((raw / "synapses.json").read_text())
        cells = set(info["cells"])
        edges = collections.Counter(
            (s["pre"], t)
            for s in syn
            if s["pre"] in cells
            for t in set(s["post"])
            if t in cells
        )
        skeleton = json.loads((raw / "skeletons.json").read_text())
        self.assertEqual((len(edges), sum(edges.values())), (104, 682))
        for name in cells:
            observed = self.call("inspect", name)
            self.assertEqual(
                dict(observed["outgoing"]),
                {b: n for (a, b), n in edges.items() if a == name},
            )
            self.assertEqual(
                dict(observed["incoming"]),
                {a: n for (a, b), n in edges.items() if b == name},
            )
            points = {
                tuple(round(x / 1000, 4) for x in pt)
                for pt in skeleton[name]["coords"].values()
            }
            self.assertTrue(
                all(tuple(pt) in points for path in observed["paths"] for pt in path)
            )

    def test_closed_form_and_paired_trials(self):
        # First threshold at 20 ln(32/17) ms, rounded up to the next 1 ms observation.
        crossing = 20 * math.log(32 / 17)
        first = math.ceil(crossing)
        x = self.call("run", first - 1)
        i = x["cell_order"].index("ASHL")
        v = -65 + 32 * (1 - math.exp(-(first - 1) / 20))
        self.assertAlmostEqual(x["baseline"]["voltage_mv"][i], v, places=11)
        self.assertEqual(self.call("run", first)["baseline"]["counts"][i], 1)
        match = self.call("run", 250)
        self.assertEqual(match["baseline"], match["modified"])
        silent = self.call("run", 250, "ASHL", "ASHL")
        self.assertEqual(silent["baseline"], match["baseline"])
        self.assertEqual(sum(silent["modified"]["counts"]), 0)
        injected = self.call("run", 250, "ASHL", "-", "ASHL")
        self.assertGreater(
            injected["modified"]["counts"][i], match["baseline"]["counts"][i]
        )
        self.assertEqual(self.call("run", 250), match)
        # Separate scalar recurrence, independent event scheduling and source adjacency.
        data = json.loads((Path(RAW) / "synapses.json").read_text())
        names = match["cell_order"]
        for drive, extra, clamp in [("ASHL", None, None), ("AIBL", "RIML", "AVAR")]:
            counts = dict.fromkeys(names, 0)
            voltage = dict.fromkeys(names, -65.0)
            next_active = dict.fromkeys(names, 0)
            pending = collections.Counter()
            for t in range(1, 251):
                fired = set()
                for name in names:
                    if name == clamp or t < next_active[name]:
                        continue
                    equilibrium = -65 + 32 * ((drive == name) + (extra == name))
                    voltage[name] = (
                        equilibrium
                        + (voltage[name] - equilibrium) * math.exp(-0.05)
                        + 1.25 * pending[name]
                    )
                    if voltage[name] >= -50:
                        fired.add(name)
                        counts[name] += 1
                        voltage[name] = -65.0
                        next_active[name] = t + 3
                pending = collections.Counter(
                    to for s in data if s["pre"] in fired for to in set(s["post"])
                )
            out = self.call("run", 250, drive, *([] if not extra else [clamp, extra]))[
                "modified"
            ]
            self.assertEqual(out["counts"], list(counts.values()))
            self.assertLess(
                max(abs(a - b) for a, b in zip(voltage.values(), out["voltage_mv"])),
                1e-10,
            )


if __name__ == "__main__":
    unittest.main()
