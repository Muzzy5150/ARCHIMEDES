"""Fixed flexible isolated water benchmark. Output units are nm, ps and kJ/mol."""

import hashlib
import json
import math
import sys
from pathlib import Path

import numpy as np
import openmm as mm
from openmm import app, unit as u


def simulate(steps, backend):
    if (
        mm.__version__ != "8.6.1"
        or backend not in ("CPU", "Reference")
        or steps not in (40, 200, 400)
    ):
        raise ValueError(
            "Requires OpenMM 8.6.1, Reference or CPU, and 40, 200 or 400 steps"
        )
    ff = app.ForceField("tip3p.xml")
    top = app.Topology()
    residue = top.addResidue("HOH", top.addChain())
    atoms = [
        top.addAtom(n, e, residue)
        for n, e in [
            ("O", app.element.oxygen),
            ("H1", app.element.hydrogen),
            ("H2", app.element.hydrogen),
        ]
    ]
    for h in atoms[1:]:
        top.addBond(atoms[0], h)
    system = ff.createSystem(
        top,
        constraints=None,
        rigidWater=False,
        removeCMMotion=False,
        nonbondedMethod=app.NoCutoff,
    )
    for group, force in enumerate(system.getForces()):
        force.setForceGroup(group)
    dt = 0.0001
    initial = np.array([[0.0, 0.0, 0.0], [0.101, 0.0, 0.0], [-0.025, 0.094, 0.0]])
    integrator = mm.VerletIntegrator(dt * u.picoseconds)
    platform = mm.Platform.getPlatformByName(backend)
    ctx = mm.Context(
        system, integrator, platform, {"Threads": "1"} if backend == "CPU" else {}
    )
    ctx.setPositions(initial * u.nanometer)
    ctx.setVelocities(np.zeros((3, 3)) * u.nanometer / u.picosecond)
    masses = np.array(
        [system.getParticleMass(i).value_in_unit(u.dalton) for i in range(3)]
    )

    def frame():
        st = ctx.getState(getEnergy=True, getPositions=True)
        pos = st.getPositions(asNumpy=True).value_in_unit(u.nanometer)
        potential = st.getPotentialEnergy().value_in_unit(u.kilojoule_per_mole)
        kinetic = st.getKineticEnergy().value_in_unit(u.kilojoule_per_mole)
        return dict(
            time_ps=st.getTime().value_in_unit(u.picosecond),
            xyz_nm=pos.tolist(),
            potential=potential,
            kinetic=kinetic,
            total=potential + kinetic,
            temperature_internal_K=2 * kinetic / (6 * 0.00831446261815324),
            rms_displacement_nm=math.sqrt(
                np.mean(np.sum((pos - initial) ** 2, axis=1))
            ),
            rg_nm=math.sqrt(
                np.average(
                    np.sum(
                        (pos - np.average(pos, axis=0, weights=masses)) ** 2, axis=1
                    ),
                    weights=masses,
                )
            ),
        )

    frames = [frame()]
    contributions = {
        f.getName(): ctx.getState(getEnergy=True, groups={i})
        .getPotentialEnergy()
        .value_in_unit(u.kilojoule_per_mole)
        for i, f in enumerate(system.getForces())
    }
    forces = (
        ctx.getState(getForces=True)
        .getForces(asNumpy=True)
        .value_in_unit(u.kilojoule_per_mole / u.nanometer)
    )
    for _ in range(40):
        integrator.step(steps // 40)
        frames.append(frame())
    ctx.setPositions(initial * u.nanometer)
    mm.LocalEnergyMinimizer.minimize(ctx, tolerance=0.01, maxIterations=100)
    minimized = ctx.getState(getEnergy=True, getPositions=True)
    return dict(
        engine="OpenMM " + mm.__version__,
        backend=backend,
        system="One flexible HOH in vacuum",
        force_field="OpenMM tip3p.xml; flexible bonded terms",
        forcefield_sha256=hashlib.sha256(
            (Path(app.__file__).parent / "data/tip3p.xml").read_bytes()
        ).hexdigest(),
        steps=steps,
        dt_ps=dt,
        mass_Da=masses.tolist(),
        initial_forces_kJ_mol_nm=forces.tolist(),
        initial_terms_kJ_mol=contributions,
        minimized_potential=minimized.getPotentialEnergy().value_in_unit(
            u.kilojoule_per_mole
        ),
        minimized_xyz_nm=minimized.getPositions(asNumpy=True)
        .value_in_unit(u.nanometer)
        .tolist(),
        frames=frames,
        curve=[[f["time_ps"], f["total"]] for f in frames],
        axes=["simulated ps", "total kJ/mol"],
        assumption="NVE Verlet, zero input velocities, no constraints or thermostat. Six COM-subtracted kinetic degrees of freedom; instantaneous educational temperature. Separate minimization of the initial geometry. Recorded frames are sampled uniformly.",
    )


if __name__ == "__main__":
    req = json.load(sys.stdin)
    print(json.dumps(simulate(req["steps"], req["backend"]), allow_nan=False))
