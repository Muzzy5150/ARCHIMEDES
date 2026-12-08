"""Private habitat documents, reproducible checkpoints and paired behavioral protocols."""

import argparse
import copy
import hashlib
import json
import math
import os
from pathlib import Path
import re
import stat
import statistics
import tempfile
import sys

CURRENT_MODEL = "archimedes-fly-loop/5"
HABITAT_MODELS = ("archimedes-fly-loop/3", "archimedes-fly-loop/4", CURRENT_MODEL)


COMMANDS = {
    "organism",
    "world-branch",
    "protocol-live",
    "protocol-note",
    "habitat-save",
    "habitat-show",
    "world-run",
    "world-resume",
    "protocol-new",
    "protocol-run",
    "protocol-status",
    "protocol-sweep",
    "protocol-watch",
}
DEFAULT = {
    "version": 1,
    "width_mm": 16,
    "depth_mm": 12,
    "spawn": [0, 0],
    "food": [3, 0],
    "odor_strength": 1,
    "block": None,
    "lamp": [3, 0],
}


def number(value, lo, hi):
    if type(value) not in (float, int) or not lo <= value <= hi:
        raise ValueError(f"Expected finite number within {lo}–{hi}")
    return value


def point(value, x, y):
    if type(value) != list or len(value) != 2:
        raise ValueError("Expected a pair of millimeter coordinates")
    return [number(value[0], -x, x), number(value[1], -y, y)]


def validate(spec):
    if (
        type(spec) != dict
        or spec.keys() - {"vision"} != DEFAULT.keys()
        or type(spec.get("vision", False)) != bool
        or type(spec["version"]) != int
        or spec["version"] != 1
    ):
        raise ValueError("Unsupported habitat schema")
    x = number(spec["width_mm"], 6, 300) / 2
    y = number(spec["depth_mm"], 6, 300) / 2
    point(spec["spawn"], x - 1.5, y - 1.5)
    for key in ("food", "block", "lamp"):
        if spec[key] is not None:
            point(spec[key], x - 0.65, y - 0.65)
    number(spec["odor_strength"], 0, 4)
    return copy.deepcopy(spec)


def construct(arena, spec, model=CURRENT_MODEL):
    x, y = spec["width_mm"] / 2, spec["depth_mm"] / 2
    for i, (a, b, dx, dy) in enumerate(
        [(-x, 0, 0.1, y), (x, 0, 0.1, y), (0, -y, x, 0.1), (0, y, x, 0.1)]
    ):
        wall = dict(type="box", pos=[a, b, 2.5], size=[dx, dy, 2.5])
        if model != HABITAT_MODELS[0]:
            # MuJoCo collides with the inward half-space even after deep
            # penetration. Preserve the original box's inner contact face.
            nx, ny = ((1, 0), (-1, 0), (0, 1), (0, -1))[i]
            wall = dict(
                type="plane",
                zaxis=[nx, ny, 0],
                pos=[a + nx * 0.1, b + ny * 0.1, 2.5],
                size=[2.5, y, 0.1] if nx else [x, 2.5, 0.1],
            )
        arena.root_element.worldbody.add(
            "geom",
            name=f"enclosure_{i}",
            rgba=[0.36, 0.38, 0.34, 0.30],
            friction=[1, 0.005, 0.0001],
            **wall,
        )
    arena.root_element.worldbody.add(
        "geom",
        name="enclosure_lid",
        type="box",
        pos=[0, 0, 5.1],
        size=[x, y, 0.1],
        rgba=[0.5, 0.6, 0.6, 0.035],
    )


def configure_contact_steps(physics):
    # FlyGym calls physics.step once after setting actuators and advances its
    # controller clock by that interval. Hold the command across substeps.
    boundaries = {
        physics.model.name2id(name, "geom")
        for name in (
            "enclosure_0",
            "enclosure_1",
            "enclosure_2",
            "enclosure_3",
            "enclosure_lid",
            "block_surface",
        )
    }
    step = physics.step
    interval = physics.model.opt.timestep

    def contact_step():
        if any(geom in boundaries for geom in physics.data.contact.geom.ravel()):
            physics.model.opt.timestep = interval / 4
            try:
                for _ in range(4):
                    step()
            finally:
                physics.model.opt.timestep = interval
        else:
            step()

    physics.step = contact_step


def apply_objects(trial, spec):
    for k in ("width_mm", "depth_mm", "spawn", "vision"):
        if spec.get(k) != trial.world.get(k):
            raise ValueError(
                "Enclosure and spawn changes require restarting the habitat"
            )
    arena, phy = trial.arena, trial.sim.physics
    food, block, lamp = (spec[k] for k in ("food", "block", "lamp"))
    xyz = [*(food or [50, 50]), 0.3]
    trial.food_x = xyz[0]
    arena.odor_source[0] = xyz
    arena._odor_source_repeated[...] = xyz
    peak = spec["odor_strength"] if food else 0
    arena.peak_odor_intensity[0, 0] = peak
    arena._peak_intensity_repeated[...] = peak
    phy.named.data.mocap_pos["odor_source_marker_0"] = xyz
    phy.named.data.mocap_pos["habitat_block"] = [*(block or [50, 50]), 0.2]
    trial.obstacle_x = None if block is None else block[0]
    phy.named.model.light_active["habitat_lamp"] = lamp is not None
    phy.named.model.light_pos["habitat_lamp"] = [*(lamp or [0, 0]), 4]
    trial.lamp = lamp is not None
    phy.forward()
    trial.fly._arch_stamp = None
    trial.obs = trial.fly.get_observation(trial.sim)
    trial.objects = copy.deepcopy(spec)


def duration(ticks):
    if type(ticks) != int or not 10 <= ticks <= 100000 or ticks % 10:
        raise ValueError("Expected 1–10000 whole biological milliseconds")
    return ticks // 10


def store():
    root = Path(
        os.environ.get(
            "ARCHIMEDES_HABITATS",
            Path.home()
            / "Library/Application Support/org.Archimedes.archimedes/habitats",
        )
    )
    root.mkdir(mode=0o700, parents=True, exist_ok=True)
    if root.is_symlink() or not root.is_dir():
        raise ValueError("Expected local habitat directory")
    return root


def path_for(name, kind):
    if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_-]{0,47}", name):
        raise ValueError(
            "Invalid study name (1–48 letters, digits, underscores or dashes)"
        )
    return store() / f"{name}.{kind}.json"


def read(path, limit=262144):
    with os.fdopen(
        os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb"
    ) as f:
        if not stat.S_ISREG(os.fstat(f.fileno()).st_mode):
            raise ValueError("Expected a regular JSON document")
        raw = f.read(limit + 1)
    if len(raw) > limit:
        raise ValueError("Study document too large")
    return json.loads(raw)


def write(path, data, exclusive=False):
    raw = json.dumps(data, allow_nan=False, separators=(",", ":")).encode()
    if len(raw) > 262144 or path.is_symlink():
        raise ValueError("Unsupported document size or linked destination")
    fd, name = tempfile.mkstemp(dir=path.parent, prefix=".trial-")
    try:
        with os.fdopen(fd, "wb") as f:
            f.write(raw)
            f.flush()
            os.fsync(f.fileno())
        if exclusive:
            os.link(name, path)
        else:
            os.replace(name, path)
    finally:
        Path(name).unlink(missing_ok=True)


def signature(trial, *, legacy_no_schedule=False):
    h = hashlib.sha256()
    for a in (
        trial.brain.v,
        trial.brain.g,
        trial.brain.counts,
        trial.brain.ready,
        trial.sim.physics.data.qpos,
        trial.sim.physics.data.qvel,
    ):
        h.update(a.tobytes())
    if trial.habitat_model != HABITAT_MODELS[0]:
        controller = trial.sim
        cpg = controller.cpg_network
        data = controller.physics.data
        for a in (
            data.qacc_warmstart,
            data.act,
            data.ctrl,
            data.mocap_pos,
            data.mocap_quat,
            trial.brain.active,
            trial.last_spike,
            cpg.curr_phases,
            cpg.curr_magnitudes,
            controller.retraction_correction,
            controller.stumbling_correction,
            controller.retraction_persistence_counter,
        ):
            h.update(a.tobytes())
        state = (
            trial.brain.delay,
            trial.brain.arrivals,
            trial.rng.bit_generator.state,
            cpg.random_state.get_state(),
            trial.phase,
            trial.optical_phase,
            trial.objects,
            trial.previous_eye,
            trial.pending_pulses,
            data.time,
        )
        h.update(
            json.dumps(
                state, default=lambda a: a.tolist(), sort_keys=True, allow_nan=False
            ).encode()
        )
    record = trial.summary()
    if legacy_no_schedule:
        if trial.habitat_model != HABITAT_MODELS[0] or trial.schedule:
            raise ValueError("Unsupported historical checkpoint schedule")
        del record["scheduled"]
    h.update(json.dumps(record, sort_keys=True, allow_nan=False).encode())
    return h.hexdigest()


def checkpoint(trial):
    write(
        path_for(trial.world_name, "checkpoint"),
        {"version": 1, "record": trial.summary(), "digest": signature(trial)},
    )


def new_trial(fly, pack, spec, ms, seed, name, model=CURRENT_MODEL):
    trial = fly.Trial(
        pack,
        "habitat",
        habitat_spec=spec,
        duration_ms=ms,
        seed=seed,
        habitat_model=model,
    )
    trial.world_name = name
    return trial


def restore(fly, pack, name):
    saved = read(path_for(name, "checkpoint"))
    rec = saved["record"]
    if (
        saved["version"] != 1
        or rec["model"] not in HABITAT_MODELS
        or rec["dataset_sha256"] != fly.FILES
        or type(rec["ticks"]) != int
        or not 0 <= rec["ticks"] <= rec["max_ticks"]
        or len(rec["interventions"]) > 128
    ):
        raise ValueError("Unsupported checkpoint")
    trial = new_trial(
        fly,
        pack,
        rec["habitat"],
        duration(rec["max_ticks"]),
        rec["seed"],
        name,
        rec["model"],
    )
    try:
        fly.apply_history(trial, rec["interventions"], rec["ticks"])
        trial.advance(rec["ticks"] - trial.brain.t)
        trial.schedule = validate_schedule(
            rec.get("scheduled", []), rec["max_ticks"], rec["ticks"]
        )
        historical = rec["model"] == HABITAT_MODELS[0] and "scheduled" not in rec
        regenerated = trial.summary()
        if historical:
            del regenerated["scheduled"]
        if (
            regenerated != rec
            or signature(trial, legacy_no_schedule=historical) != saved["digest"]
        ):
            raise ValueError("Checkpoint reconstruction differs from saved state")
    except BaseException:
        trial.sim.close()
        raise
    return trial


def run_until(trial, end):
    while trial.brain.t < end:
        advance_scheduled(trial, min(2500, end - trial.brain.t))
        checkpoint(trial)


def template(spec, ms, assay="deprivation"):
    recipe = {
        "version": 1,
        "hypothesis": "Feedback changes the engineered motor command.",
        "habitat": spec,
        "duration_ms": ms,
        "seed": 0,
        "replicates": 2,
        "baseline": [],
        "experimental": [
            [ms * 10 // 4, "sensory", False],
            [ms * 10 * 3 // 4, "sensory", True],
        ],
    }

    on, off = ms * 10 // 4, ms * 10 * 3 // 4
    root = 720575940617937543
    readout = 720575940623210445
    if assay in ("odor", "obstacle", "vision"):
        item = dict(spec)
        if assay == "odor":
            item["odor_strength"] = 0.25
        if assay == "obstacle":
            item["block"] = [1.5, 0]
        if assay == "vision":
            recipe["habitat"] = dict(spec, vision=True)
            item = dict(recipe["habitat"], lamp=None)
        recipe["experimental"] = [
            [on, "objects", item],
            [off, "objects", recipe["habitat"]],
        ]
        recipe["hypothesis"] = {
            "odor": "Changing the source strength changes the modeled drive.",
            "obstacle": "A physical barrier changes contact and travel.",
            "vision": "Removing the lamp changes the bilateral optical measurements.",
        }[assay]
    if assay in ("motor", "recovery"):
        op, target = ("clamp", readout) if assay == "motor" else ("outgoing", root)
        recipe["experimental"] = [
            [on, op, target if op == "clamp" else [target]],
            [off, op, None if op == "clamp" else []],
        ]
        recipe["hypothesis"] = (
            "Transient intervention changes the engineered motor readout during or after the intervention."
        )
    if assay == "visual-motion":
        base = dict(spec, vision=True, block=[2.0, -1.0])
        moved = dict(base, block=[2.0, 1.0])
        recipe["habitat"] = base
        recipe["baseline"] = [[on, "objects", moved], [off, "objects", base]]
        recipe["experimental"] = [
            [0, "optical-drive", [root, 6000]],
            *recipe["baseline"],
        ]
        recipe["hypothesis"] = (
            "A defined contrast-to-pulse mapping changes the model response to moving a barrier. The target is an experimental port."
        )
    if assay == "controller":
        recipe["experimental"] = [[0, "controller", "controller-only"]]
        recipe["hypothesis"] = (
            "The locomotion controller can move the physical body with no neural simulation."
        )
    return recipe


def validate_schedule(actions, end, start=0):
    ops = (
        "optical-drive",
        "controller",
        "sensory",
        "objects",
        "current",
        "poisson",
        "outgoing",
        "incoming",
        "isolated",
        "suppressed",
        "pulse",
        "edge",
        "clamp",
        "extra",
    )
    if type(actions) != list or len(actions) > 128:
        raise ValueError("Intervention count limit")
    for tick, op, value in actions:
        if type(tick) != int or not start <= tick <= end or op not in ops:
            raise ValueError("Invalid intervention or biological tick")
        start = tick
    return copy.deepcopy(actions)


def advance_scheduled(trial, n):
    end = trial.brain.t + n
    if end > trial.max_ticks or n < 0:
        raise ValueError("Invalid scheduled step")
    while trial.schedule and trial.schedule[0][0] <= end:
        action = trial.schedule[0]
        trial.history([action], end)
        trial.schedule.pop(0)
    trial.advance(end - trial.brain.t)


def protocol(fly, pack, name, recipe):
    if set(recipe) != set(template(DEFAULT, 100)) or recipe["version"] != 1:
        raise ValueError("Unsupported protocol schema")
    spec = validate(recipe["habitat"])
    ms = recipe["duration_ms"]
    if (
        type(ms) != int
        or not 1 <= ms <= 10000
        or type(recipe["replicates"]) != int
        or not 1 <= recipe["replicates"] <= 16
    ):
        raise ValueError("Trial or replicate limit")
    if (
        2 * ms * recipe["replicates"] > 60000
        or type(recipe["seed"]) != int
        or not 0 <= recipe["seed"] <= 2**32 - 16
    ):
        raise ValueError("Queue exceeds 60 biological seconds or seed range")
    if type(recipe["hypothesis"]) != str or not 1 <= len(recipe["hypothesis"]) <= 512:
        raise ValueError("Expected a hypothesis up to 512 characters")
    for arm in ("baseline", "experimental"):
        validate_schedule(recipe[arm], ms * 10)
    # Exclusive run name keeps completed arms available on cancellation.
    directory = store() / (path_for(name, "run").stem + ".trials")
    directory.mkdir(mode=0o700)
    write(directory / "protocol.json", recipe)
    metrics = ("spikes", "path_mm", "turn_rad", "motor_amplitude", "contact_ticks")
    diffs = {k: [] for k in metrics}
    for rep in range(recipe["replicates"]):
        pair = []
        for arm in ("baseline", "experimental"):
            trial = new_trial(fly, pack, spec, ms, recipe["seed"] + rep, name)
            try:
                fly.apply_history(trial, recipe[arm], ms * 10)
                trial.advance(ms * 10 - trial.brain.t)
                r = trial.summary()
                write(directory / f"{rep}-{arm}.json", r)
                pair.append(r)
            finally:
                trial.sim.close()
            print(
                f"Completed replicate {rep+1} {arm}",
                file=sys.stderr,
                flush=True,
            )
        for k in metrics:
            diffs[k].append(pair[1][k] - pair[0][k])
    stats = {
        k: {
            "paired_differences": v,
            "mean": statistics.mean(v),
            "sample_sd": statistics.stdev(v) if len(v) > 1 else None,
        }
        for k, v in diffs.items()
    }
    write(directory / "paired.json", stats)
    print(json.dumps(stats))


def cli(pack, args, fly):
    # A physics error can arrive between the neural and body phases of a tick.
    # Only previous completed chunks are safe restart points.
    from dm_control.rl.control import PhysicsError

    try:
        return run_command(pack, args, fly)
    except PhysicsError as exc:
        raise SystemExit(
            "MuJoCo reported an unstable body state. The trial stopped. Use world-resume to inspect the last completed checkpoint, or change the starting arena."
        ) from exc


def run_command(pack, args, fly):
    parser = argparse.ArgumentParser(prog="archimedes neuro fly " + args[0])
    cmd = args[0]
    parser.add_argument("name")
    if cmd in ("organism", "world-run", "protocol-new"):
        parser.add_argument("milliseconds", nargs="?", type=int, default=1000)
    if cmd in ("habitat-save", "protocol-run"):
        parser.add_argument("document", nargs="?", type=Path)
    if cmd == "protocol-new":
        parser.add_argument(
            "--assay",
            choices=(
                "deprivation",
                "odor",
                "motor",
                "obstacle",
                "vision",
                "visual-motion",
                "recovery",
                "controller",
            ),
            default="deprivation",
        )
    if cmd == "world-resume":
        parser.add_argument("--interactive", action="store_true")
    if cmd == "world-run":
        parser.add_argument("--until-ms", type=int)
    if cmd == "protocol-sweep":
        parser.add_argument("odor_strengths", type=float, nargs="+")
    if cmd == "world-branch":
        parser.add_argument("destination")
    if cmd == "protocol-note":
        parser.add_argument("arm", choices=("baseline", "experimental"))
    if cmd in ("protocol-watch", "protocol-live", "protocol-note"):
        parser.add_argument("replicate", type=int, nargs="?", default=0)
    a = parser.parse_args(args[1:])
    file = path_for(a.name, "habitat")
    if cmd == "habitat-save":
        spec = validate(read(a.document, 8192) if a.document else DEFAULT)
        write(file, spec)
        print(json.dumps(spec))
        return
    if cmd == "protocol-status":
        directory = store() / (path_for(a.name, "run").stem + ".trials")
        if directory.is_symlink():
            raise ValueError("Linked experiment directory")
        recipe = read(directory / "protocol.json", 65536)
        print(
            json.dumps(
                {
                    "replicates": recipe["replicates"],
                    "completed": [
                        f"{n}-{arm}"
                        for n in range(16)
                        for arm in ("baseline", "experimental")
                        if (directory / f"{n}-{arm}.json").is_file()
                    ],
                    "finished": (directory / "paired.json").is_file(),
                }
            )
        )
        return
    if cmd in ("protocol-watch", "protocol-note"):
        if not 0 <= a.replicate < 16:
            raise ValueError("Invalid replicate")
        directory = store() / (path_for(a.name, "run").stem + ".trials")
        if directory.is_symlink():
            raise ValueError("Linked experiment directory")
        if cmd == "protocol-note":
            rec = read(directory / f"{a.replicate}-{a.arm}.json")
            recipe = read(directory / "protocol.json", 65536)
            rec["study"] = {
                "hypothesis": recipe["hypothesis"],
                "arm": a.arm,
                "replicate": a.replicate,
                "protocol_sha256": hashlib.sha256(
                    json.dumps(recipe, sort_keys=True, separators=(",", ":")).encode()
                ).hexdigest(),
            }

            target = Path(os.environ["ARCHIMEDES_FLY_RECEIPT"])
            raw = json.dumps(rec, allow_nan=False, separators=(",", ":")).encode()
            if len(raw) > 250000:
                raise ValueError("Notebook receipt exceeds limit")
            target.write_bytes(raw)
            return
        fly.playback(
            read(directory / f"{a.replicate}-baseline.json"),
            read(directory / f"{a.replicate}-experimental.json"),
        )
        return
    if cmd == "protocol-sweep":
        recipe = read(path_for(a.name, "protocol"), 65536)
        levels = a.odor_strengths
        if (
            not 1 <= len(levels) <= 8
            or len(levels) * 2 * recipe["duration_ms"] * recipe["replicates"] > 60000
        ):
            raise ValueError(
                "Sweep exceeds eight levels or total 60 biological seconds"
            )
        for v in levels:
            number(v, 0, 4)
        for i, v in enumerate(levels):
            design = copy.deepcopy(recipe)
            design["habitat"]["odor_strength"] = v
            protocol(fly, pack, f"{a.name}-{i}", design)
        return
    if cmd == "protocol-run":
        protocol(
            fly, pack, a.name, read(a.document or path_for(a.name, "protocol"), 65536)
        )
        return
    if cmd == "world-branch":
        trial = restore(fly, pack, a.name)
        try:
            saved = {
                "version": 1,
                "record": trial.summary(),
                "digest": signature(trial),
            }
            write(path_for(a.destination, "checkpoint"), saved, exclusive=True)
        finally:
            trial.sim.close()
        return
    if cmd == "protocol-live":
        spec = read(path_for(a.name, "protocol"), 65536)
        if (
            type(spec["replicates"]) != int
            or not 0 <= a.replicate < spec["replicates"] <= 16
        ):
            raise ValueError("Invalid replicate")
        ms = spec["duration_ms"]
        if type(ms) != int:
            raise ValueError("Invalid duration")
        duration(ms * 10)
        schedule = validate_schedule(spec["experimental"], ms * 10)
        trial = new_trial(
            fly, pack, spec["habitat"], ms, spec["seed"] + a.replicate, a.name
        )
        trial.schedule = schedule
    elif cmd == "world-resume":
        trial = restore(fly, pack, a.name)
    else:
        spec = validate(read(file, 8192)) if file.exists() else validate(DEFAULT)
        if cmd == "habitat-show":
            if not file.exists():
                raise ValueError("Habitat has not been saved")
            print(json.dumps(spec, indent=2))
            return
        duration(a.milliseconds * 10)
        if cmd == "protocol-new":
            write(path_for(a.name, "protocol"), template(spec, a.milliseconds, a.assay))
            print(path_for(a.name, "protocol"))
            return
        if not file.exists():
            write(file, spec)
        trial = new_trial(fly, pack, spec, a.milliseconds, 0, a.name)
    try:
        if cmd in ("organism", "protocol-live") or getattr(a, "interactive", False):
            fly.interactive(trial)
        else:
            until = getattr(a, "until_ms", None)
            end = trial.max_ticks if until is None else until * 10
            if not trial.brain.t <= end <= trial.max_ticks:
                raise ValueError("Invalid stop time")
            run_until(trial, end)
            print(
                json.dumps(
                    {
                        "record": trial.summary(),
                        "step_wall_s": trial.elapsed,
                        "digest": signature(trial),
                    },
                    allow_nan=False,
                )
            )
    finally:
        trial.sim.close()


def plan_view(trial, tool, cursor):
    from PIL import Image, ImageDraw

    im = Image.new("RGB", (850, 360), "#101210")
    d = ImageDraw.Draw(im)
    spec = trial.objects

    def xy(p):
        return (
            (p[0] / spec["width_mm"] + 0.5) * 849,
            (0.5 - p[1] / spec["depth_mm"]) * 359,
        )

    for axis, size in enumerate((spec["width_mm"], spec["depth_mm"])):
        for mm in range(math.ceil(-size / 2), math.ceil(size / 2)):
            u, v = xy((mm, mm))
            d.line((u, 0, u, 360) if axis == 0 else (0, v, 850, v), fill="#2c3534")
    d.rectangle((1, 1, 848, 358), outline="#b39a68", width=2)
    for key, color, r in (
        ("food", "#97b78c", 6),
        ("block", "#b39a68", 8),
        ("lamp", "#e9d59d", 5),
        ("spawn", "#7295a3", 3),
    ):
        if spec[key] is None:
            continue
        x, y = xy(spec[key])
        if key == "block":
            a, b = spec[key]
            d.rectangle((*xy([a - 0.2, b + 0.6]), *xy([a + 0.2, b - 0.6])), fill=color)
        else:
            d.ellipse((x - r, y - r, x + r, y + r), fill=color)
        d.text((x + 10, y + 1), key.upper(), fill=color)
    trail = [xy(f[4:6]) for f in trial.frames]
    if len(trail) > 1:
        d.line(trail, fill="#7295a3")
    x, y = xy(trial.obs["fly"][0, :2])
    d.ellipse((x - 4, y - 4, x + 4, y + 4), fill="#e7dfc9")
    x, y = xy(cursor)
    d.line((x - 9, y, x + 9, y), fill="white")
    d.line((x, y - 9, x, y + 9), fill="white")
    d.text(
        (10, 8),
        f"DORSAL PLAN   /   {spec['width_mm']} x {spec['depth_mm']} mm   /   {tool.upper()}",
        fill="#e7dfc9",
    )
    return im


def retina_view(trial):
    from PIL import Image, ImageDraw
    import numpy as np

    img = Image.new("RGB", (850, 360), "#101210")
    draw = ImageDraw.Draw(img)
    for i, eye in enumerate(trial.obs["vision"]):
        scalar = trial.fly.retina.hex_pxls_to_human_readable(
            eye.sum(axis=1), color_8bit=True
        )
        view = Image.fromarray(np.squeeze(scalar)).resize((400, 280))
        img.paste(view, (12 + 425 * i, 48))
        draw.text(
            (16 + 425 * i, 15),
            ("LEFT", "RIGHT")[i] + "   /   MODELED OMMATIDIAL INTENSITY",
            fill="#e7dfc9",
        )
    return img


def plasticity(rule, offset, pairs):
    """Driven spike pairs and a passive exponential synapse; independent of fly packs."""
    if (
        rule not in ("hebb", "stdp")
        or type(offset) != int
        or not 1 <= abs(offset) <= 50
        or type(pairs) != int
        or not 1 <= pairs <= 100
    ):
        raise ValueError("Use a nonzero offset within ±50 ms and 1–100 pairs")
    # Isolated pairs. Explicit separation prevents cross-pair trace interactions in this exercise.
    delta = (
        (0.01 if abs(offset) <= 10 else 0.0)
        if rule == "hebb"
        else ((0.01 if offset > 0 else -0.0105) * math.exp(-abs(offset) / 20))
    )
    w = 0.5
    trace = []
    for n in range(pairs):
        w = max(0.0, min(1.0, w + delta))
        trace.append(w)
    return {
        "classification": "educational paired-spike synapse",
        "reference": "https://doi.org/10.1038/78829",
        "rule": rule,
        "post_minus_pre_ms": offset,
        "fixed_weight": 0.5,
        "plastic_weight_per_pair": trace,
        "fixed_test_response_mV": 0.5,
        "plastic_test_response_mV": w,
        "test": "one presynaptic impulse with a 1 mV unit-weight postsynaptic response",
        "model": "Independent spike pairs; dimensionless bounded weights. Hebb uses a 10 ms coincidence window. STDP uses a 20 ms exponential window.",
    }


def state_view(trial):
    from PIL import Image, ImageDraw
    import numpy as np

    img = Image.new("RGB", (900, 375), "#101210")
    d = ImageDraw.Draw(img)
    obs = trial.obs
    d.text(
        (18, 12),
        "ORGANISM STATE   /   MEASURED AT THE CURRENT PHYSICS TICK",
        fill="#e7dfc9",
    )
    fmt = lambda v: "   ".join(f"{n:+.3f}" for n in v)
    rows = [
        ("Thorax XYZ  mm", fmt(obs["fly"][0])),
        ("Velocity XYZ  mm/s", fmt(obs["fly"][1])),
        ("Euler ZYX  rad", fmt(obs["fly"][2])),
        ("Angular velocity  rad/s", fmt(obs["fly"][3])),
        ("Path  mm", f"{trial.path_mm:.4f}"),
        ("Turn  rad", f"{trial.turn_rad:+.4f}"),
        ("Odor receptor mean", f"{obs['odor_intensity'].mean():.4f}"),
        ("Motor command L/R", f"{trial.action:.4f}   {trial.action:.4f}"),
        ("Barrier contact onsets", str(trial.barrier_encounters)),
        ("Population spikes", str(trial.brain.counts.sum())),
    ]
    for k, z in (("food", 0.3), ("block", 0.2), ("lamp", 4.0)):
        obj = trial.objects[k]
        rows.append(
            (
                k.capitalize() + " distance  mm",
                "absent" if obj is None else f"{math.dist(obs['fly'][0],[*obj,z]):.4f}",
            )
        )
    for i, (key, val) in enumerate(rows):
        d.text((18, 44 + i * 23), key, fill="#aebfa4")
        d.text((185, 44 + i * 23), val, fill="#e7dfc9")
    d.line((420, 40, 420, 355), fill="#7295a3")
    d.text((440, 44), "JOINT POSITIONS   /   radians", fill="#b39a68")
    joints = dict(zip(trial.fly.monitored_joints, obs["joints"][0]))
    for i, leg in enumerate(("LF", "LM", "LH", "RF", "RM", "RH")):
        vals = [v for name, v in joints.items() if name.startswith("joint_" + leg)]
        d.text((440, 78 + i * 41), leg + "   " + fmt(vals), fill="#e7dfc9")
    d.text(
        (440, 340),
        f"{len(joints)} monitored joints    {np.count_nonzero(np.linalg.norm(obs['contact_forces'],axis=1))} loaded contact sensors",
        fill="#7295a3",
    )
    return img
