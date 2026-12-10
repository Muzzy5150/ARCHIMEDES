"""Offline, fixed imatinib redocking benchmark; accepts only pinned input bytes."""

import hashlib
import json
import math
import os
import stat
import subprocess
import sys
import tempfile
from pathlib import Path

FILES = {
    "vina": "823c2bbacf26d72183861322345f0a89736aca66c8e81054c66f93af5ad623f1",
    "1iep_ligand.pdbqt": "15fb35648d8c18c70317842f3a0631b73a19429c710a037ab07310084d579bb8",
    "1iep_receptor.pdbqt": "f13cf3b36f61d87c3b58983e0b8ecf1c3456a685eb86dfe9ccfb139c7bdc2586",
    "1iep_receptor.box.txt": "3dff08200b5b9c2ca0932c832c9dffc5823b39caec6c92f76be5f7c5ea49d8de",
    "1IEP.pdb": "577386b4b8bc58a570facba0c8a843386842caef5ed7b60106c685d0f68d4218",
}


def verified(directory, name):
    fd = os.open(directory / name, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    with os.fdopen(fd, "rb") as handle:
        st = os.fstat(handle.fileno())
        if not stat.S_ISREG(st.st_mode) or st.st_size > 1200000:
            raise ValueError("Expected a bounded regular file")
        raw = handle.read(1200001)
    if hashlib.sha256(raw).hexdigest() != FILES[name]:
        raise ValueError("Benchmark edition mismatch for " + name)
    return raw


def xyz(line):
    return tuple(float(line[i : i + 8]) for i in (30, 38, 46))


def heavy(lines):
    return {
        int(s[6:11]): xyz(s)
        for s in lines
        if s.startswith("ATOM  ") and s.split()[-1] != "HD"
    }


def run():
    directory = os.environ.get("ARCHIMEDES_VINA_BENCHMARK")
    if not directory:
        raise ValueError(
            "Set ARCHIMEDES_VINA_BENCHMARK to the official local 1IEP pack; see docs/PHARMA_RESEARCH.md"
        )
    with tempfile.TemporaryDirectory() as temp:
        tmp = Path(temp)
        for name in FILES:
            (tmp / name).write_bytes(verified(Path(directory), name))
        (tmp / "vina").chmod(0o700)
        args = [
            "--ligand",
            "1iep_ligand.pdbqt",
            "--receptor",
            "1iep_receptor.pdbqt",
            "--config",
            "1iep_receptor.box.txt",
            "--cpu",
            "1",
            "--seed",
            "46211",
            "--exhaustiveness",
            "4",
            "--max_evals",
            "100000",
            "--num_modes",
            "3",
            "--out",
            "poses.pdbqt",
        ]
        subprocess.run(
            [str(tmp / "vina"), *args],
            cwd=temp,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            check=True,
            timeout=9,
            env={"PATH": "/usr/bin:/bin", "HOME": temp, "TMPDIR": temp},
        )
        raw = (tmp / "poses.pdbqt").read_bytes()
        if len(raw) > 65536:
            raise ValueError("Unexpected pose output size")
        pdb = (tmp / "1IEP.pdb").read_text().splitlines()
        ref = {
            xyz(s): s
            for s in pdb
            if s.startswith("HETATM") and s[17:26].strip() == "STI A 201"
        }
        template = heavy((tmp / "1iep_ligand.pdbqt").read_text().splitlines())
        order = sorted(template)
        if len(ref) != 37 or set(template.values()) != set(ref):
            raise ValueError("Prepared and deposited ligand atoms do not correspond")
        mapped = [ref[template[i]] for i in order]
        seq = {int(s[6:11]): i for i, s in enumerate(mapped)}
        edges = set()
        for line in pdb:
            if line.startswith("CONECT"):
                a, *neighbors = map(int, line[6:].split())
                for b in neighbors:
                    if a in seq and b in seq:
                        edges.add(tuple(sorted([seq[a], seq[b]])))
        poses = []
        for block in raw.decode("ascii").split("ENDMDL"):
            lines = block.splitlines()
            if not any(s.startswith("MODEL") for s in lines):
                continue
            atoms = heavy(lines)
            if set(atoms) != set(template):
                raise ValueError("Pose atom correspondence failed")
            coords = [atoms[i] for i in order]
            score = float(
                next(s for s in lines if s.startswith("REMARK VINA RESULT:")).split()[3]
            )
            poses.append(
                dict(
                    score_kcal_mol=score,
                    positions=coords,
                    rmsd_angstrom=math.sqrt(
                        sum(math.dist(atoms[i], template[i]) ** 2 for i in order)
                        / len(order)
                    ),
                )
            )
        if not 1 <= len(poses) <= 3:
            raise ValueError("Unexpected pose count")
        backbone = [
            xyz(s)
            for s in pdb
            if s.startswith("ATOM") and s[21] == "A" and s[12:16].strip() == "CA"
        ]
        return dict(
            engine="AutoDock Vina 1.2.7 · ARM64 macOS",
            seed=46211,
            source="PDB 1IEP · chain A · STI 201",
            input_sha256=FILES,
            output_sha256=hashlib.sha256(raw).hexdigest(),
            arguments=args[:-2],
            reference_positions=[xyz(s) for s in mapped],
            atom_names=[s[12:16].strip() for s in mapped],
            bonds=sorted(edges),
            receptor_ca=backbone,
            poses=poses,
            assumption="Rigid prepared c-Abl receptor. Protonation, atom types and rotatable bonds from the upstream prepared benchmark. Fixed-identity heavy-atom RMSD in the receptor frame, without superposition or symmetry correction. Vina score is a computational prediction.",
        )


if __name__ == "__main__":
    try:
        print(json.dumps(run(), allow_nan=False))
    except (OSError, ValueError, subprocess.SubprocessError, StopIteration) as err:
        sys.exit("1IEP benchmark unavailable: " + str(err))
