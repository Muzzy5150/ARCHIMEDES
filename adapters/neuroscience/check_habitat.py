"""Offline checks for interventions, original v630 file identities and physical restart."""

import argparse
from contextlib import redirect_stdout
import io
from unittest.mock import patch
import json
import os
from pathlib import Path
import tempfile
import unittest
import numpy as np
from scipy.sparse import csr_matrix
import fly
import fly_world as world


class Interventions(unittest.TestCase):
    def test_visible_image_survives_chunked_transfer(self):
        from PIL import Image

        image = Image.fromarray(np.random.default_rng(3).integers(0, 256, (100, 100, 3), dtype=np.uint8))
        with patch.dict(os.environ, {"TERM_PROGRAM": "ghostty"}):
            viewport = fly.FlyViewport(82119)
        previous = None
        for target in (82119, 82120, 82119):
            output = io.StringIO()
            with redirect_stdout(output):
                viewport.display(image, 60, 15)
            commands = output.getvalue()
            self.assertIn(f"a=t,f=100,i={target},q=2,m=1", commands)
            self.assertLess(commands.rindex("m=0;"), commands.index(f"a=p,i={target}"))
            if previous is not None:
                self.assertLess(commands.index(f"a=p,i={target}"), commands.index(f"a=d,d=I,i={previous},"))
            self.assertNotIn(f"a=d,d=I,i={target},", commands)
            previous = target
        with redirect_stdout(output):
            viewport.clear()
        self.assertIsNone(viewport.visible)
        self.assertIn("a=d,d=I,i=82120,", output.getvalue())

    def test_direction_independent_of_threshold(self):
        # Edges into and out of cell 1. Separate runs eliminate refractory effects.
        g = csr_matrix(([4, 6], ([0, 1], [1, 2])), shape=(3, 3))
        cases = {
            "outgoing": (True, True, False),
            "incoming": (False, True, True),
            "isolated": (False, True, False),
            "suppressed": (True, False, False),
        }
        for op, expected in cases.items():
            for delay in (7, 18):
                for source in (0, 1):
                    with self.subTest(op=op, delay=delay, source=source):
                        b = fly.Brain(g, sparse_rest=True)
                        if delay == 7:
                            b.edge_rules = {0: {1: (4, delay)}, 1: {2: (6, delay)}}
                        setattr(b, op, {1})
                        fired = b.step(source, None)
                        for _ in range(delay):
                            b.step(None, None)
                        if source == 0:
                            self.assertEqual(b.g[1] > 0, expected[0])
                        else:
                            self.assertEqual(1 in fired, expected[1])
                            self.assertEqual(b.g[2] > 0, expected[2])
                        self.assertEqual(g[0, 1], 4)
                        self.assertEqual(g[1, 2], 6)

    def test_gate_at_delivery(self):
        for delay in (8, 18):
            b = fly.Brain(csr_matrix(([5], ([0], [1])), shape=(2, 2)))
            if delay == 8:
                b.edge_rules = {0: {1: (5, delay)}}
            b.step(0, None)
            b.outgoing = {0}
            for _ in range(delay):
                b.step(None, None)
            self.assertEqual(b.delivered, 0)
            while b.t < 24:
                b.step(None, None)
            b.step(0, None)
            b.outgoing.clear()
            for _ in range(delay):
                b.step(None, None)
            self.assertEqual(b.delivered, 1)

    def test_overlays_on_known_directed_graph(self):
        trial = fly.Trial.__new__(fly.Trial)
        trial.lookup = {100: 0, 200: 1, 300: 2}
        g = csr_matrix(([8], ([0], [1])), shape=(3, 3))
        trial.brain = fly.Brain(g)
        trial.poisson = {}
        trial.overlay("poisson", [100, 125])
        self.assertEqual(trial.poisson, {0: 125})
        trial.overlay("poisson", [100, 0])
        self.assertFalse(trial.poisson)
        trial.overlay("current", [300, 20, 10])
        trial.brain.step(None, None)
        self.assertAlmostEqual(
            trial.brain.v[2], 40 * (1 - np.exp(-0.1 / 20)), places=13
        )
        trial.overlay("current", [300, 0, 10])
        self.assertFalse(trial.brain.injected)
        trial.overlay("pulse", [100, 300, 300])
        trial.brain.pulse_inputs = trial.pending_pulses
        trial.overlay("ablate", [300])
        np.testing.assert_array_equal(trial.brain.step(None, None), [0])
        trial.brain.pulse_inputs = None
        trial.overlay("ablate", [])
        self.assertFalse(trial.brain.ablated)
        for scale in (0, 0.5, 1.75):
            trial.brain = fly.Brain(g, sparse_rest=True)
            trial.overlay("edge", [100, 200, scale, 4])
            trial.brain.step(0, None)
            for _ in range(3):
                trial.brain.step(None, None)
            self.assertEqual(trial.brain.g[1], 0)
            trial.brain.step(None, None)
            self.assertAlmostEqual(
                trial.brain.g[1], 8 * scale * 0.275 * np.exp(-0.1 / 5), places=14
            )
            trial.overlay("edge", [100, 200, 1, 18])
            self.assertFalse(trial.brain.edge_rules.get(0))
            self.assertEqual(g[0, 1], 8)

    def test_active_and_dense_state(self):
        g = csr_matrix(
            ([630, -250, 70, 945], ([0, 0, 1, 2], [1, 3, 2, 1])), shape=(5, 5)
        )
        a, b = (fly.Brain(g, mode) for mode in (False, True))
        for t in range(500):
            for brain in (a, b):
                brain.pulse_inputs = np.asarray([4], dtype=int) if t == 231 else None
                if t == 210:
                    brain.injected[3] = 2.3
            x = 0 if t % 27 == 0 else None
            np.testing.assert_array_equal(a.step(x, None), b.step(x, None))
            for k in ("v", "g", "ready", "counts"):
                np.testing.assert_array_equal(getattr(a, k), getattr(b, k))

    def test_bounded_inputs(self):
        for change in (
            {"width_mm": float("nan")},
            {"block": [99, 0]},
            {"spawn": [0]},
            {"vision": "on"},
            {"x": 1},
        ):
            with self.assertRaises(ValueError):
                world.validate(dict(world.DEFAULT, **change))
        for name in ("../x", "bad\x1b", "a" * 49):
            with self.assertRaises(ValueError):
                world.path_for(name, "habitat")
        with tempfile.TemporaryDirectory() as tmp:
            dst = Path(tmp) / "test"
            dst.symlink_to(Path(tmp) / "original")
            with self.assertRaises(ValueError):
                world.write(dst, {})
            with self.assertRaises(OSError):
                world.read(dst)

    def test_enclosure_faces_and_historical_geometry(self):
        from flygym.arena import OdorArena

        for model, shape in zip(
            world.HABITAT_MODELS, ("box", "plane", "plane"), strict=True
        ):
            arena = OdorArena()
            world.construct(arena, world.DEFAULT, model)
            walls = [
                arena.root_element.find("geom", f"enclosure_{i}") for i in range(4)
            ]
            self.assertEqual([g.type for g in walls], [shape] * 4)
            if shape == "plane":
                for g, distance in zip(walls, (7.9, 7.9, 5.9, 5.9)):
                    self.assertAlmostEqual(-np.dot(g.pos, g.zaxis), distance)
            self.assertEqual(
                arena.root_element.find("geom", "enclosure_lid").type, "box"
            )
        with self.assertRaises(ValueError):
            world.validate(dict(world.DEFAULT, blocks=[[1, 1], [2, 2]]))

    def test_plasticity(self):
        for lag, sign in [(10, 1), (-10, -1)]:
            r = world.plasticity("stdp", lag, 1)
            self.assertAlmostEqual(
                r["plastic_test_response_mV"],
                0.5 + (0.01 if sign == 1 else -0.0105) * np.exp(-0.5),
            )
        self.assertEqual(
            world.plasticity("hebb", 5, 100)["plastic_test_response_mV"], 1
        )
        self.assertEqual(
            world.plasticity("hebb", 20, 50)["plastic_test_response_mV"], 0.5
        )


def restart(pack):
    with tempfile.TemporaryDirectory() as tmp:
        os.environ["ARCHIMEDES_HABITATS"] = tmp
        t = world.new_trial(fly, pack, world.DEFAULT, 150, 291, "sample")
        root = int(t.roots[t.ids[0]])
        obj = dict(t.world, block=[1.5, 0])
        history = [
            [0, "objects", obj],
            [10, "poisson", [root, 200]],
            [60, "outgoing", [root]],
            [130, "outgoing", []],
            [140, "incoming", [root]],
            [160, "isolated", [root]],
            [200, "suppressed", [root]],
            [220, "pulse", [root]],
        ]
        try:
            fly.apply_history(t, history, 651)
            t.advance(651 - t.brain.t)
            world.checkpoint(t)
            t.advance(t.max_ticks - t.brain.t)
            expected = world.signature(t)
        finally:
            t.sim.close()
        t = world.restore(fly, pack, "sample")
        try:
            assert t.brain.t == 651
            t.advance(t.max_ticks - t.brain.t)
            assert world.signature(t) == expected
            print(
                json.dumps(
                    {
                        "restart_tick": 651,
                        "final_tick": t.brain.t,
                        "digest": expected,
                        "spikes": int(t.brain.counts.sum()),
                    }
                )
            )
        finally:
            t.sim.close()
        path = world.path_for("sample", "checkpoint")
        record = world.read(path)
        record["digest"] = "0" * 64
        world.write(path, record)
        try:
            world.restore(fly, pack, "sample")
        except ValueError:
            pass
        else:
            raise AssertionError("Mismatched checkpoint accepted")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("pack", type=Path, nargs="?")
    args = parser.parse_args()
    result = unittest.TextTestRunner().run(
        unittest.defaultTestLoader.loadTestsFromTestCase(Interventions)
    )
    if not result.wasSuccessful():
        raise SystemExit(1)
    if args.pack:
        restart(args.pack)
