"""Offline checks for the optional pinned Python environment and provider approval gate."""
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from qiskit import qasm2
from qiskit.transpiler import generate_preset_pass_manager
from qiskit_ibm_runtime.fake_provider import FakeManilaV2

ROOT = Path(__file__).resolve().parents[1]
BINARY = ROOT / "target/release/archimedes"


class AdapterTest(unittest.TestCase):
    def test_cryptographic_roundtrips(self):
        expected = [
            "agreement verified", "1088-byte encapsulation", "Altered message rejected",
            "Both parties derived matching keys", hashlib.sha256(b"Bell study").hexdigest(),
        ]
        for mode, marker in enumerate(expected, start=1):
            with self.subTest(mode=mode):
                result = subprocess.check_output(
                    [sys.executable, "-I", ROOT / "tools/crypto.py", str(mode)], input=b"Bell study")
                self.assertIn(marker, result.decode())

    def test_local_transpilation(self):
        backend = FakeManilaV2()
        circuit = qasm2.load(str(ROOT / "examples/quantum/bell.qasm"))
        circuit.measure([0, 1], [0, 1])
        isa = generate_preset_pass_manager(
            backend=backend, optimization_level=1, seed_transpiler=7).run(circuit)
        self.assertEqual(isa.count_ops()["measure"], 2)
        self.assertTrue(set(isa.count_ops()).issubset(backend.operation_names))

    def test_submission_requires_interactive_approval(self):
        with tempfile.TemporaryDirectory() as home:
            env = dict(os.environ, HOME=home, XDG_DATA_HOME=home, XDG_CONFIG_HOME=home,
                       IBM_QUANTUM_TOKEN="fixture", IBM_QUANTUM_INSTANCE="fixture",
                       ARCHIMEDES_PYTHON=str(Path(home) / "missing-interpreter"))
            proc = subprocess.run(
                [BINARY, "quantum", "hardware", "submit", "fixture",
                 ROOT / "examples/quantum/bell.qasm", "2"],
                input=b"SUBMIT fixture 2\n", capture_output=True, env=env)
            self.assertNotEqual(proc.returncode, 0)
            self.assertIn(b"Approval requires an interactive terminal", proc.stderr)


if __name__ == "__main__":
    unittest.main()
