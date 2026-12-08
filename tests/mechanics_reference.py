"""Independent mechanical reference cases through the installed-format JSON CLI."""

import json
import math
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

EXE = Path(__file__).resolve().parents[1] / "target/release/archimedes"
G = 9.80665


class ScientificTest(unittest.TestCase):
    def setUp(self):
        home = tempfile.TemporaryDirectory()
        self.addCleanup(home.cleanup)
        self.env = {
            **os.environ,
            "HOME": home.name,
            "XDG_DATA_HOME": home.name,
            "XDG_CONFIG_HOME": home.name,
        }

    def run_model(self, kind, steps=0, **settings):
        cmd = [EXE, "mechanics", kind, "--steps", str(steps), "--json"]
        for k, v in settings.items():
            cmd.extend(["--param", f"{k}={v}"])
        return json.loads(subprocess.check_output(cmd, env=self.env))

    def values(self, kind, steps=0, **params):
        return {
            v["name"]: v["value"]
            for v in self.run_model(kind, steps, **params)["outputs"]
        }

    def test_force_and_work(self):
        for effort, load, ful, kind in [
            (-0.4, 0.8, 0, 1),
            (2, 0.8, 0, 2),
            (0.4, 0.8, 0, 3),
        ]:
            v = self.values(
                "lever",
                effort_x=effort,
                load_x=load,
                fulcrum=ful,
                extra=4,
                extra_x=-0.1,
            )
            self.assertEqual(v["lever class"], kind)
            self.assertAlmostEqual(
                v["balance effort"] * (effort - ful)
                - 10 * (load - ful)
                + 4 * (-0.1 - ful),
                0,
            )
        p = self.values("pulley", 90, strands=5, mass=18, efficiency=0.78)
        self.assertAlmostEqual(
            p["required effort"] * p["rope travel"] * 0.78, 18 * G * p["block lift"]
        )

    def test_transmission(self):
        for train, ratio, meshes in [
            (1, -21 / 50, 1),
            (2, 21 / 50, 2),
            (3, (21 / 50) * (24 / 38), 2),
        ]:
            d = self.values(
                "gears",
                180,
                driver=21,
                driven=50,
                third=24,
                fourth=38,
                torque=10,
                rpm=24,
                train=train,
            )
            self.assertAlmostEqual(d["output speed"], 24 * ratio)
            self.assertAlmostEqual(d["output angle"], 3 * 360 * 24 * ratio / 60)
            self.assertAlmostEqual(
                d["output torque magnitude"] * abs(d["output speed"]),
                10 * 24 * (0.95**meshes),
            )

    def test_flow_and_fluid_equilibrium(self):
        s = self.values("screw", 120)
        self.assertAlmostEqual(
            s["delivered volume"],
            math.pi
            * (0.4**2 - 0.1**2)
            / 4
            * 0.25
            * 20
            / 60
            * 0.5
            * math.cos(math.pi / 6)
            * 2000,
        )
        for step in (0, 60, 125):
            c = self.values("columns", step)
            self.assertAlmostEqual(
                4 * c["left surface"] + 8 * c["right surface"], 12 * 0.4
            )
            self.assertAlmostEqual(
                c["surface pressure"] + G * 1000 * c["left surface"],
                G * 1000 * c["right surface"],
            )
        f = self.values("buoyancy", 5, mass=2)
        self.assertAlmostEqual(f["downward travel"], 0.25 * G * (5 / 60) ** 2)
        f = self.values("buoyancy", 180, mass=2)
        self.assertAlmostEqual(f["sinking speed"], 0)
        self.assertAlmostEqual(f["floor reaction"], G)
        h = self.values("hydraulics", 100)
        self.assertAlmostEqual(
            h["input stroke"] * 100, h["output stroke"] * h["output force"]
        )

    def test_mechanism_positions(self):
        t = 0.75
        for branch in [-1, 1]:
            p = self.values("fourbar", 45, branch=branch)
            crank = complex(
                20 * math.cos(math.radians(25) + t * math.pi / 3),
                20 * math.sin(math.radians(25) + t * math.pi / 3),
            )
            joint = complex(p["coupler X"], p["coupler Y"])
            self.assertAlmostEqual(abs(joint - crank), 75)
            self.assertAlmostEqual(abs(joint - 80), 60)
        for name in ["linkage", "cam", "eccentric", "fourbar"]:
            r = self.run_model(name, 60)
            rows = r["series"]
            k = 30
            dt = 1 / 60
            a, b, c, d, e = [n["values"] for n in rows[k - 2 : k + 3]]
            v = (a[0] - 8 * b[0] + 8 * d[0] - e[0]) / (12 * dt)
            acc = (-e[0] + 16 * d[0] - 30 * c[0] + 16 * b[0] - a[0]) / (12 * dt**2)
            self.assertAlmostEqual(v, c[2 if name == "fourbar" else 1], delta=2e-5)
            self.assertAlmostEqual(acc, c[4 if name == "fourbar" else 2], delta=2e-5)

    def test_beam_by_virtual_work(self):
        # Integrate M(x) times the unit-load moment m(x) over EI, independent of the polynomial deflection implementation.
        length, force, load, ei = 2, 100, 100, 200e9 * 16e-8
        for case in range(1, 5):
            n = 20000
            dx = length / n
            integral = 0
            for k in range(n):
                x = (k + 0.5) * dx
                m = min(x, length - x) / 2 if case <= 2 else length - x
                moment = [
                    force * min(x, length - x) / 2,
                    load * x * (length - x) / 2,
                    force * (length - x),
                    load * (length - x) ** 2 / 2,
                ][case - 1]
                integral += moment * m * dx / ei
            v = self.values("beam", case=case)
            self.assertAlmostEqual(v["peak deflection"], integral * 1000, delta=2e-7)

    def test_robot_and_controller(self):
        r = self.values("robotics", links=3, q1=90, q2=-90, q3=90, sweep=0)
        self.assertAlmostEqual(r["tool X"], 60)
        self.assertAlmostEqual(r["tool Y"], 115)
        # Constant load with all controller gains zero is an exact first-order step response.
        for step in [1, 180, 600]:
            motor = self.values(
                "control", step, kp=0, ki=0, kd=0, load=2, drag=0.4, inertia=0.5
            )
            self.assertAlmostEqual(
                motor["shaft speed"], -5 * (1 - math.exp(-0.8 * step / 60)), places=10
            )
        controlled = self.run_model("control", 1800)
        self.assertAlmostEqual(controlled["outputs"][0]["value"], 6.0, delta=0.001)
        self.assertTrue(
            all(abs(row["values"][3]) <= 12 for row in controlled["series"])
        )

    def test_validation_and_bounded_recording(self):
        for args in [
            ["linkage", "--param", "rod=20"],
            ["fourbar", "--param", "branch=0"],
            ["robotics", "--param", "q1=169"],
            ["screw", "--param", "shaft=NaN"],
            ["columns", "--param", "pressure=5000", "--param", "height=0.02"],
            ["gears", "--param", "driver=20.5"],
            ["beam", "--param", "inertia=0.01", "--param", "load=100000"],
            ["control", "--steps", "36001"],
        ]:
            self.assertNotEqual(
                subprocess.run(
                    [EXE, "mechanics", *args, "--json"],
                    env=self.env,
                    capture_output=True,
                ).returncode,
                0,
            )
        r = self.run_model("control", 36000)
        self.assertLessEqual(len(r["series"]), 602)
        self.assertEqual(r["series"][-1]["t_s"], 600)
        self.assertEqual(r, self.run_model("control", 36000))


if __name__ == "__main__":
    unittest.main()
