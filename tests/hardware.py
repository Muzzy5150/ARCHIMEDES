"""Offline acceptance. All provider identities, jobs and counts in this file are test doubles."""

import hashlib
import io
import json
import math
import os
from pathlib import Path
import pty
import select
import subprocess
import sys
import tempfile
import time
import unittest
from unittest import mock
from types import SimpleNamespace

from qiskit.quantum_info import Statevector
from qiskit import qasm2
from qiskit_ibm_runtime.fake_provider import FakeManilaV2
import qiskit_ibm_runtime

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import provider

BIN = ROOT / "target/release/archimedes"
CRN = "crn:v1:offline:public:quantum-computing:us-east:a/test:test::"
BELL = (ROOT / "examples/quantum/bell.qasm").read_text()


class CircuitTest(unittest.TestCase):
    def request(self, qasm=BELL, shots=64, level=1):
        return dict(
            version=1, action="fixture", qasm=qasm, shots=shots, optimization=level
        )

    def test_compilation_and_binding(self):
        b = FakeManilaV2()
        results = []
        for shots, lvl in [(64, 1), (32, 1), (64, 2), (64, 1)]:
            isa, r = provider.prepare(
                b, self.request(shots=shots, level=lvl), "fixture", "fixture"
            )
            results.append(r["digest"])
            binding = r["binding"]
            self.assertEqual(binding["original_qasm"], BELL)
            self.assertEqual(
                binding["logical_to_physical"], binding["cbit_to_physical"]
            )
            self.assertEqual(isa.count_ops()["measure"], 2)
            self.assertIn("physical_qasm", binding)
            self.assertEqual(len(r["backend_metadata"]["nodes"]), 5)
            self.assertTrue(r["backend_metadata"]["edges"])
        self.assertEqual(results[0], results[-1])
        self.assertEqual(len(set(results)), 3)

    def test_order_and_refusal(self):
        b = FakeManilaV2()
        for hot in (0, 1):
            circuit = (
                BELL.split("h q[0]")[0]
                + f"x q[{hot}];\nmeasure q[0] -> c[0];\nmeasure q[1] -> c[1];"
            )
            isa, r = provider.prepare(b, self.request(circuit), "fixture", "fixture")
            dist = Statevector.from_instruction(
                isa.remove_final_measurements(inplace=False)
            ).probabilities()
            physical = int(dist.argmax())
            mapping = r["binding"]["cbit_to_physical"]
            self.assertEqual(
                sum(((physical >> v) & 1) << i for i, v in enumerate(mapping)), 1 << hot
            )
        for tail in [
            "measure q[0] -> c[0];",
            "measure q[0] -> c[1];",
            "measure q[0] -> c[0];x q[0];",
        ]:
            with self.assertRaises(ValueError):
                provider.prepare(b, self.request(BELL + tail), "fixture", "fixture")

    def test_discovery_result_and_no_early_result(self):
        class Device:
            name = "mock_test"
            num_qubits = 2
            is_mock = False

            def configuration(self):
                return SimpleNamespace(simulator=False)

            def status(self):
                return SimpleNamespace(operational=True, pending_jobs=None)

        device = Device()
        job = mock.Mock(instance=CRN)
        job.backend.return_value = device
        job.job_id.return_value = "fixture-job"
        job.status.return_value = "RUNNING"
        job.metrics.return_value = {"usage": {"quantum_seconds": 0.25}}
        service = mock.Mock()
        service.backends.return_value = [device]
        service.instances.return_value = [dict(crn=CRN, plan="fixture", name="test")]
        service.job.return_value = job
        with (
            mock.patch.object(
                qiskit_ibm_runtime, "QiskitRuntimeService", return_value=service
            ),
            mock.patch.object(
                provider, "get_token", return_value="SYNTHETIC_TEST_VALUE"
            ),
            mock.patch.object(provider, "transport_limits"),
        ):
            r = provider.run(dict(version=1, action="backends", instance=CRN))
            self.assertIsNone(r["backends"][0]["pending_jobs"])
            req = dict(
                version=1,
                instance=CRN,
                backend=device.name,
                job="fixture-job",
                action="results",
            )
            with self.assertRaises(provider.BridgeError):
                provider.run(req)
            job.result.assert_not_called()
            job.status.return_value = "DONE"
            bits = mock.Mock(num_shots=4, num_bits=2)
            bits.get_counts.return_value = {"00": 3, "11": 1}
            job.result.return_value = [SimpleNamespace(data=SimpleNamespace(c=bits))]
            self.assertEqual(provider.run(req)["counts"], {"00": 3, "11": 1})
            device.is_mock = True
            with self.assertRaises(ValueError):
                provider.run(req)

    def test_dispatch_revalidates_and_requires_independent_paid_approval(self):
        device = FakeManilaV2()
        service = mock.Mock()
        service.instances.return_value = [{"crn": CRN, "plan": "pay-as-you-go"}]
        service.backend.return_value = device
        with (
            mock.patch.object(
                qiskit_ibm_runtime, "QiskitRuntimeService", return_value=service
            ),
            mock.patch.object(qiskit_ibm_runtime, "Sampler") as sampler,
            mock.patch.object(provider, "get_token", return_value="TEST"),
            mock.patch.object(provider, "transport_limits"),
            mock.patch.object(
                device,
                "configuration",
                return_value=SimpleNamespace(simulator=False),
                create=True,
            ),
            mock.patch.object(device, "is_mock", False, create=True),
        ):
            req = dict(
                self.request(), action="prepare", instance=CRN, backend=device.name
            )
            binding = provider.run(req)["digest"]
            req.update(action="submit", tag="case", approval=binding)
            with self.assertRaises(ValueError):
                provider.run(req)
            sampler.assert_not_called()
            req["paid_approval"] = binding
            for change in (
                {"shots": 32},
                {"optimization": 3},
                {"qasm": BELL.replace("h q[0]", "x q[0]")},
            ):
                with self.assertRaises(provider.BridgeError):
                    provider.run(req | change)
            sampler.assert_not_called()
            sampler.return_value.run.return_value.job_id.return_value = "test-only"
            self.assertEqual(provider.run(req)["job"], "test-only")
            sampler.return_value.run.assert_called_once()

    def test_secret_store_and_diagnostics(self):
        with (
            mock.patch.object(provider, "vault") as vault,
            mock.patch("builtins.open", mock.mock_open()),
            mock.patch.object(
                provider.getpass, "getpass", return_value="UNIT-TEST-ONLY"
            ),
        ):
            r = provider.run(dict(version=1, action="configure", instance=CRN))
            vault.return_value.set_password.assert_called_once_with(
                provider.SERVICE, CRN, "UNIT-TEST-ONLY"
            )
            self.assertNotIn("UNIT-TEST-ONLY", str(r))
            provider.run(dict(version=1, action="remove", instance=CRN))
            vault.return_value.delete_password.assert_called_once()
        with self.assertRaises(ValueError):
            provider.run(dict(version=97, action="doctor"))

    def test_optional_local_science(self):
        with tempfile.TemporaryDirectory() as tmp:
            env = {
                **os.environ,
                "HOME": tmp,
                "XDG_DATA_HOME": tmp,
                "XDG_CONFIG_HOME": tmp,
            }

            def run(*argv):
                return json.loads(
                    subprocess.check_output(
                        [BIN, "quantum", "hardware", *argv], env=env
                    )
                )

            for name, title, explanation in run("studies"):
                p = run("compare", name)["ideal_probability"]
                self.assertAlmostEqual(sum(p), 1)
                if name == "ghz":
                    self.assertAlmostEqual(p[0], 0.5)
                    self.assertAlmostEqual(p[7], 0.5)
                if name == "syndrome":
                    self.assertAlmostEqual(p[29], 1)
                if name == "interference":
                    self.assertAlmostEqual(p[1], 1)
                if name == "repetition":
                    self.assertAlmostEqual(sum(p[1::2]), 1)
            for theta in (-90, 0, 45, 90, 135):
                r = run("variational", str(theta), "1", "0")
                self.assertAlmostEqual(
                    r["expectation_eV"], -1 - math.sin(math.radians(theta))
                )
                self.assertGreaterEqual(r["expectation_eV"] + 1e-12, r["ground_eV"])
            self.assertEqual(
                run("reconstruct", "5", "5", "5", "5", "10", "0")["purity"], 1.0
            )
            self.assertAlmostEqual(
                run("relaxation", "10", "10", "10")["bloch"][0], math.exp(-1)
            )

    def test_durable_ambiguous_submission(self):
        # An isolated bridge substitutes a fault after dispatch. No SDK network calls.
        with tempfile.TemporaryDirectory() as tmp:
            home = Path(tmp)
            helper = home / "fixture-python"
            helper.write_text("""#!/usr/bin/env python3
import json,sys,os
from pathlib import Path
r=json.load(sys.stdin);b=r.get("backend");a=r["action"];d="a"*64
if a=="prepare":
 v={"origin":"TEST PREPARATION","digest":d,"binding":{"plan":"fixture-paid","instance":r["instance"],"backend":b,"shots":r["shots"],"original_qasm":r["qasm"],"qubits":2,"depth":3,"original_depth":2,"logical_digest":d}}
elif a=="submit":
 with open(Path(os.environ["HOME"])/"dispatch","a") as f:f.write("once\\n")
 sys.exit(1)
elif a=="reconcile":v={"job":"test-receipt"}
elif a=="status":v={"status":"QUEUED","job":r["job"],"backend":b}
elif a=="results":v={"status":"DONE","job":r["job"],"backend":b,"origin":"PHYSICAL QUANTUM HARDWARE","counts":{"00":32,"11":32}}
else:sys.exit(1)
print(json.dumps({"version":1,"data":v}))
""")
            helper.chmod(0o700)
            env = {
                **os.environ,
                "HOME": tmp,
                "XDG_DATA_HOME": tmp,
                "XDG_CONFIG_HOME": tmp,
                "ARCHIMEDES_PYTHON": str(helper),
                "IBM_QUANTUM_TOKEN": "TEST_SECRET_REDACT",
                "IBM_QUANTUM_INSTANCE": CRN,
            }
            base = [str(BIN), "quantum", "hardware"]
            d = "a" * 64

            def call(*args):
                return json.loads(subprocess.check_output([*base, *args], env=env))

            def submit(paid, confirm):
                master, slave = pty.openpty()
                try:
                    with subprocess.Popen(
                        [*base, "submit", "fixture", "bell", "64"],
                        env=env,
                        stdin=slave,
                        stdout=slave,
                        stderr=slave,
                    ) as proc:
                        os.write(master, (paid + "\n" + confirm + "\n").encode())
                        log = b""
                        end = time.monotonic() + 6
                        while proc.poll() is None and time.monotonic() < end:
                            if select.select([master], [], [], 0.1)[0]:
                                log += os.read(master, 65536)
                        if proc.poll() is None:
                            proc.kill()
                            self.fail("approval timeout")
                        self.assertNotIn(b"TEST_SECRET_REDACT", log)
                        return proc.returncode
                finally:
                    os.close(master)
                    os.close(slave)

            self.assertNotEqual(submit("no", "no"), 0)
            self.assertEqual(call("jobs"), [])
            self.assertNotEqual(submit("ALLOW PAID " + d, "SUBMIT wrong"), 0)
            self.assertEqual(call("jobs"), [])
            self.assertNotEqual(submit("ALLOW PAID " + d, "SUBMIT " + d), 0)
            self.assertEqual(call("jobs")[0]["state"], "UNRECONCILED")
            self.assertNotEqual(submit("ALLOW PAID " + d, "SUBMIT " + d), 0)
            self.assertEqual((home / "dispatch").read_text(), "once\n")
            self.assertEqual(call("reconcile", d)["job"], "test-receipt")
            self.assertEqual(call("status", "test-receipt")["status"], "QUEUED")
            r = call("results", "test-receipt")
            self.assertAlmostEqual(r["comparison"]["physical_vs_ideal"]["hellinger"], 0)
            call("disconnect")
            self.assertEqual(call("results", "test-receipt")["counts"], r["counts"])
            for fmt in ["json", "csv", "svg", "qasm", "md"]:
                out = home / ("e." + fmt)
                call("export", "test-receipt", fmt, str(out))
                self.assertGreater(out.stat().st_size, 0)
                self.assertNotIn("TEST_SECRET_REDACT", out.read_text())


if __name__ == "__main__":
    unittest.main()
