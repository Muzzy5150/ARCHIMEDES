"""Independent little-endian state-vector comparison against Qiskit."""
import json
from pathlib import Path
import random
import subprocess
import tempfile
import numpy as np
from qiskit import QuantumCircuit
from qiskit.quantum_info import Statevector

BINARY = Path(__file__).resolve().parents[1] / "target/release/archimedes"
rng = random.Random(1927)
with tempfile.TemporaryDirectory() as folder:
    path = Path(folder) / "reference.json"
    for n in range(1, 7):
        for trial in range(5):
            model = QuantumCircuit(n)
            ops = []
            names = "x y z h s t rx ry rz p".split()
            if n >= 2:
                names += ["cx", "cz", "swap"]
            if n >= 3:
                names += ["ccx"]
            for _ in range(32):
                gate = rng.choice(names)
                wires = rng.sample(range(n), {"cx":2,"cz":2,"swap":2,"ccx":3}.get(gate, 1))
                theta = rng.uniform(-4, 4) if gate in ("rx","ry","rz","p") else 0.0
                getattr(model, gate)(*([theta] if gate in ("rx","ry","rz","p") else []), *wires)
                ops.append(dict(gate=gate, wires=wires, angle=theta))
            path.write_text(json.dumps(dict(version=1,qubits=n,ops=ops)))
            actual = json.loads(subprocess.check_output([BINARY,"quantum","run",path,"--json"]))
            values = [complex(*v) for v in actual["amplitudes"]]
            np.testing.assert_allclose(values, Statevector.from_instruction(model).data, atol=2e-12, rtol=0)
print("30 circuits × 32 gates, 1–6 wires: all complex amplitudes agree within 2e-12.")
