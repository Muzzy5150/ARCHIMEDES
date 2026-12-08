"""Bounded contact acceptance trial, including sampled MuJoCo diagnostics. Run offline."""

import argparse
import json
import resource
import time
from pathlib import Path
import numpy as np
import mujoco
from collections import deque

import fly

world = fly.world

a = argparse.ArgumentParser()
a.add_argument("pack", type=Path)
a.add_argument("output", type=Path)
a.add_argument("ms", type=int)
a.add_argument(
    "--legacy", action="store_true", help="Reproduce the archived dev.3 physics"
)
a.add_argument("--yaw", type=float, help="Starting yaw in radians")
a.add_argument("--spawn", type=float, nargs=2, metavar=("X", "Y"))
a.add_argument("--seed", type=int, default=0)
a.add_argument(
    "--case",
    choices=(
        "original",
        "open",
        "front",
        "oblique",
        "corner",
        "obstacle",
        "multi",
        "passage",
        "repeat",
        "controller",
        "deprived",
    ),
    default="original",
)
a = a.parse_args()
pack = a.pack
if not 1 <= a.ms <= 10000 or a.output.exists():
    raise ValueError("Use 1–10000 ms and a new output file")
spec = world.DEFAULT.copy()
if a.case == "open":
    spec.update(width_mm=256, depth_mm=256)
if a.case in (
    "front",
    "oblique",
    "corner",
    "controller",
    "deprived",
    "passage",
    "repeat",
    "obstacle",
):
    spec.update(spawn=[6.4, 4.4 if a.case == "corner" else 0.0])
    if a.case in ("obstacle", "repeat", "passage"):
        spec.update(spawn=[0, 0], block=[1.5, 0.0])
    if a.case == "passage":
        spec.update(depth_mm=6)
if a.case == "multi":
    # Test-only arena assembly. The serialized v1 editor supports one movable block.
    spec.update(block=[1.5, 0], spawn=[0, 0])
    construct = world.construct

    def add_second(arena, config, model):
        construct(arena, config, model)
        arena.root_element.worldbody.add(
            "geom",
            name="second_block",
            type="box",
            pos=[1.6, 1.3, 0.2],
            size=[0.2, 0.6, 0.2],
        )

    world.construct = add_second
if a.spawn:
    spec["spawn"] = a.spawn
from flygym import Fly

orig = Fly.__init__


def init(self, *args, **kwargs):
    if a.case in ("corner", "oblique") or a.seed:
        kwargs["spawn_orientation"] = (
            0,
            0,
            {"corner": 0.65, "oblique": 0.4}.get(a.case, 0) + 0.08 * a.seed,
        )
    if a.yaw is not None:
        kwargs["spawn_orientation"] = (0, 0, world.number(a.yaw, -3.142, 3.142))
    orig(self, *args, **kwargs)


Fly.__init__ = init
t = fly.Trial(
    pack,
    "habitat",
    habitat_spec=spec,
    duration_ms=a.ms,
    seed=a.seed,
    habitat_model=world.HABITAT_MODELS[0] if a.legacy else world.CURRENT_MODEL,
)
if a.case == "controller":
    t.controller_mode = "controller-only"
if a.case == "deprived":
    t.sensory_enabled = False
phy = t.sim.physics
m = phy.model.ptr
d = phy.data.ptr
ids = m.pair_geom1
ids2 = m.pair_geom2
name = lambda i: mujoco.mj_id2name(m, mujoco.mjtObj.mjOBJ_GEOM, int(i)) or str(i)
wall = np.array(
    [
        name(i).startswith("enclosure") or name(j).startswith("enclosure")
        for i, j in zip(ids, ids2)
    ]
)
geom_names = [name(i) for i in range(m.ngeom)]


def floats(x):
    return np.asarray(x).tolist()


summary = dict(
    case=a.case,
    seed=a.seed,
    model=t.habitat_model,
    ms=a.ms,
    integrator=int(m.opt.integrator),
    timestep=m.opt.timestep,
    solver=int(m.opt.solver),
    iterations=m.opt.iterations,
    wall_pairs=int(wall.sum()),
    pair_solref=np.unique(m.pair_solref[wall], axis=0).tolist(),
    qvel_max=0.0,
    qacc_max=0.0,
    penetration_mm=0.0,
    wall_samples=0,
    block_samples=0,
    second_block_samples=0,
    solver_niter_max=0,
    trajectory=[],
    tail=[],
)
ring = deque(maxlen=14)
start = time.perf_counter()


def monitor(detail=False):
    cs = d.contact
    g = cs.geom
    dist = cs.dist
    hits = [
        i
        for i, pair in enumerate(g)
        if any(geom_names[j].startswith("enclosure") for j in pair)
    ]
    blocks = [
        i
        for i, pair in enumerate(g)
        if any(geom_names[j] == "block_surface" for j in pair)
    ]
    summary["wall_samples"] += bool(hits)
    summary["block_samples"] += bool(blocks)
    summary["second_block_samples"] += any(
        geom_names[j] == "second_block" for pair in g for j in pair
    )
    acc = np.abs(d.qacc)
    vel = np.abs(d.qvel)
    summary["qacc_max"] = max(summary["qacc_max"], float(np.max(acc)))
    summary["qvel_max"] = max(summary["qvel_max"], float(np.max(vel)))
    summary["penetration_mm"] = max(
        summary["penetration_mm"], -float(min(dist, default=0))
    )
    summary["solver_niter_max"] = max(
        summary["solver_niter_max"], int(d.solver_niter.max())
    )
    if not all(
        np.isfinite(v).all()
        for v in (d.qpos, d.qvel, d.qacc, d.ctrl, d.qfrc_constraint)
    ):
        raise RuntimeError("nonfinite physical state")
    if detail:
        c = []
        for i, pair in enumerate(g):
            f = np.zeros(6)
            mujoco.mj_contactForce(m, d, i, f)
            c.append(
                [geom_names[pair[0]], geom_names[pair[1]], float(dist[i]), f.tolist()]
            )
        dof = int(np.argmax(acc))
        j = int(m.dof_jntid[dof])
        ring.append(
            dict(
                time=d.time,
                tick=t.brain.t,
                thorax=t.obs["fly"][0].tolist(),
                euler=t.obs["fly"][2].tolist(),
                motor=t.action,
                ctrl=floats(d.ctrl),
                qpos=floats(d.qpos),
                qvel=floats(d.qvel),
                qacc=floats(d.qacc),
                qfrc_constraint=floats(d.qfrc_constraint),
                contacts=c,
                max_acc_dof=dof,
                joint=mujoco.mj_id2name(m, mujoco.mjtObj.mjOBJ_JOINT, j),
                solver_niter=floats(d.solver_niter),
                efc_force=floats(d.efc_force),
                warnings=floats(d.warning.number),
            )
        )


try:
    while t.brain.t < a.ms * 10:
        near = a.case == "original" and 40200 <= t.brain.t <= 40540
        if a.case == "repeat" and t.brain.t in (1000, 2000):
            world.apply_objects(
                t, dict(spec, block=None if t.brain.t == 1000 else [1.5, 0.0])
            )
        t.advance(min(1 if near else 10, a.ms * 10 - t.brain.t))
        monitor(near)
        if t.brain.t % 500 == 0:
            summary["trajectory"].append(
                [
                    t.brain.t,
                    *floats(t.obs["fly"][0]),
                    t.action,
                    int(t.brain.counts.sum()),
                ]
            )
    summary["status"] = "completed"
    required = {
        "multi": "second_block_samples",
        "front": "wall_samples",
        "oblique": "wall_samples",
        "corner": "wall_samples",
        "controller": "wall_samples",
        "deprived": "wall_samples",
        "passage": "block_samples",
        "repeat": "block_samples",
        "obstacle": "block_samples",
    }
    if a.case in required and summary[required[a.case]] == 0:
        summary["status"] = "contact not observed"
except Exception as ex:
    summary["status"] = "failed"
    summary["exception"] = repr(ex)
summary["digest"] = world.signature(t) if summary["status"] == "completed" else None
summary.update(
    time_s=d.time,
    ticks=t.brain.t,
    warnings=floats(d.warning.number),
    wall_s=time.perf_counter() - start,
    peak_rss=resource.getrusage(resource.RUSAGE_SELF).ru_maxrss,
    spikes=int(t.brain.counts.sum()),
    last_pose=floats(t.obs["fly"]),
    distance=t.path_mm,
    tail=list(ring),
)
with a.output.open("x") as f:
    json.dump(summary, f, allow_nan=False)
print(
    {k: v for k, v in summary.items() if k not in ("trajectory", "tail", "last_pose")},
    flush=True,
)
t.sim.close()
if summary["status"] != "completed" or any(summary["warnings"]):
    raise SystemExit(1)
