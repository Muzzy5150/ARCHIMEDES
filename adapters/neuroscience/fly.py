"""Offline ARCHIMEDES adapter for the Shiu v630 graph and NeuroMechFly 2."""

import argparse
import base64
import csv
import gzip
import hashlib
import io
import json
import math
import os
from pathlib import Path
import select
from collections import deque
import time
import struct
from pack_io import pinned
from fly_atlas import Atlas, Lens, skeleton, CATALOG_SHA, MESH_SHA
import sys
import fly_world as world

import numpy as np
import pyarrow.parquet as pq
from scipy.sparse import csr_matrix

REV = "91bdd1e7dcf193f3e7ca5a8933497fcef63b7960"
FILES = {
    "2023_03_23_completeness_630_final.csv": "e6b71e17671a9bdb05f55e4bc6774640a1418cb7a05125e0fc994ad40f9bfdfb",
    "2023_03_23_connectivity_630_final.parquet": "94db8c650533bc36ffa3223f2e62325d5648b8d6bd31c3a4e1c804628c7557b3",
}
SKELETONS = {
    720575940617937543: "d36a15008b8e64520aeefde078f08ffbdb827cc418a48394d521a6cfd6b3ae71",
    720575940623210445: "b1bd0ba0e3167bea4c0b16bbd46c81845f925290ed596c9412e9c81c9b8b4a28",
    720575940628114684: "cbc46b2e8f5d2ae1325d0456facc5203da1b69f763f1f0915e5e3f2385fd95f9",
    720575940627383685: "861f3fcb2a1c8e5aca2f52fa8c0da3a6e8177200feaeb9f4290dc83fdc8d99ae",
    720575940625867056: "e4770520a6085de93589020cdd239e55ee9f6b702a7048d01a60f2b4ca10931d",
    720575940631349335: "b3120d29f078ea395ad9f23eaf02341ac6e8c2927f3671b04d4b72a965f2ce1f",
}
FILE_COLS = ["Presynaptic_Index", "Postsynaptic_Index", "Excitatory x Connectivity"]
DT = 0.1  # milliseconds, shared with the body
LEAK, DECAY = math.exp(-DT / 20), math.exp(-DT / 5)
KERNEL = (LEAK - DECAY) / 3
MAX_STEPS = 4000


def load(pack):
    csv_name, graph_name = FILES
    raw = pinned(pack / csv_name, 90_000_000, FILES[csv_name])
    roots = np.array(
        [int(row[""]) for row in csv.DictReader(io.StringIO(raw.decode("ascii")))],
        dtype=np.int64,
    )
    graph_bytes = pinned(pack / graph_name, 90_000_000, FILES[graph_name])
    table = pq.read_table(io.BytesIO(graph_bytes), columns=FILE_COLS)
    rows, cols, weights = (table[k].to_numpy().astype(np.int32) for k in FILE_COLS)
    graph = csr_matrix((weights, (rows, cols)), shape=(len(roots), len(roots)))
    skeletons = []
    for root, digest in SKELETONS.items():
        path = pack / f"{root}.skel"
        skeletons.append(skeleton(pinned(path, 512_000, digest)))
    return roots, graph, skeletons


COORD_SHA = "d2c874401be8a4c68b23b461107ede9d3ae3e32f4e993ed2fa06b04cc7996038"


def positions(pack, roots):
    path = pack / "coordinates.csv.gz"
    with gzip.GzipFile(fileobj=io.BytesIO(pinned(path, 5_000_000, COORD_SHA))) as f:
        raw = f.read(24_000_001)
    if len(raw) > 24_000_000:
        raise ValueError("Coordinate table exceeds limit")
    index = {int(root): i for i, root in enumerate(roots)}
    xyz = np.full((len(roots), 3), np.nan)
    for row in csv.DictReader(io.StringIO(raw.decode("ascii"))):
        i = index.get(int(row["root_id"]))
        if i is not None and np.isnan(xyz[i, 0]):
            values = row["position"].strip("[]").split()
            xyz[i] = [int(n) / 1000 for n in values]
    return xyz


def inspect_root(pack, root):
    csv_name, table_name = FILES
    raw = pinned(pack / csv_name, 90_000_000, FILES[csv_name])
    if not any(
        int(r[""]) == root for r in csv.DictReader(io.StringIO(raw.decode("ascii")))
    ):
        raise ValueError("Unknown v630 root ID")
    graph = pinned(pack / table_name, 90_000_000, FILES[table_name])
    result = {
        "root_id": root,
        "revision": REV,
        "units": "annotated synaptic contacts",
        "model_weight_units": "signed count × 0.275 mV",
        "dataset_sha256": FILES,
    }
    for label, key, other in [
        ("incoming", "Postsynaptic_ID", "Presynaptic_ID"),
        ("outgoing", "Presynaptic_ID", "Postsynaptic_ID"),
    ]:
        table = pq.read_table(
            io.BytesIO(graph),
            columns=[other, "Connectivity", "Excitatory x Connectivity"],
            filters=[(key, "=", root)],
        )
        result[label] = sorted(
            table.to_pylist(), key=lambda r: (-r["Connectivity"], r[other])
        )
        for edge in result[label]:
            edge["model_weight_mV"] = 0.275 * edge["Excitatory x Connectivity"]
    print(json.dumps(result, indent=2))


class Brain:
    """Exact subthreshold integration with discrete events and finite delay."""

    def __init__(self, graph, sparse_rest=False):
        self.graph = graph
        self.sparse_rest = sparse_rest
        self.active = np.empty(0, dtype=np.intp)
        self.awake = np.zeros(graph.shape[0], dtype=bool)
        self.outgoing, self.incoming, self.isolated, self.suppressed = (
            set(),
            set(),
            set(),
            set(),
        )
        self.disabled = None
        self.delivered = 0
        self.positive = self.negative = 0
        self.pulse_inputs = None
        self.injected = {}
        self.ablated = set()
        self.edge_rules = {}
        self.arrivals = [[] for _ in range(101)]
        n = graph.shape[0]
        self.v = np.zeros(n)  # deviation from -52 mV
        self.g = np.zeros(n)
        self.ready = np.zeros(n, dtype=np.int32)
        self.counts = np.zeros(n, dtype=np.int32)
        self.delay = [[] for _ in range(18)]
        self.t = 0

    def wake(self, cells):
        if self.sparse_rest and len(cells):
            fresh = cells[~self.awake[cells]]
            if len(fresh):
                self.awake[fresh] = True
                self.active = np.concatenate((self.active, np.unique(fresh)))

    def step(self, external, silence):
        tick = self.t
        slot = tick % len(self.delay)
        for source, target, weight in self.arrivals[tick % 101]:
            if (
                source not in self.outgoing
                and source not in self.isolated
                and target not in self.incoming
                and target not in self.isolated
                and target != silence
                and target not in self.ablated
                and self.ready[target] <= tick
            ):
                self.wake(np.asarray([target]))
                self.g[target] += weight * 0.275
                self.positive += weight > 0
                self.negative += weight < 0
                self.delivered += 1
        self.arrivals[tick % 101].clear()
        for source, excluded in self.delay[slot]:
            if source in self.outgoing or source in self.isolated:
                continue
            lo, hi = self.graph.indptr[source : source + 2]
            dest = self.graph.indices[lo:hi]
            keep = (self.ready[dest] <= tick) & (dest != silence)
            if self.incoming or self.isolated:
                keep &= ~np.isin(dest, tuple(self.incoming | self.isolated))
            if excluded:
                keep &= ~np.isin(dest, excluded)
            if self.disabled is not None and source == self.disabled[0]:
                keep &= dest != self.disabled[1]
            weights = self.graph.data[lo:hi][keep]
            receivers = dest[keep]
            self.wake(receivers)
            self.g[receivers] += weights * 0.275
            self.delivered += len(weights)
            self.positive += np.count_nonzero(weights > 0)
            self.negative += np.count_nonzero(weights < 0)
        self.delay[slot].clear()
        # Cells at exact rest remain at rest until their first event or drive.
        # Once active, a cell stays active even for arbitrarily small residuals.
        cells = self.active if self.sparse_rest else slice(None)
        self.v[cells] *= LEAK
        self.v[cells] += KERNEL * self.g[cells]
        self.g[cells] *= DECAY
        if (
            external is not None
            and external != silence
            and self.ready[external] <= tick
        ):
            self.wake(np.asarray([external]))
            self.v[external] += 68.75
        for target, drive in self.injected.items():
            if self.ready[target] <= tick:
                self.wake(np.asarray([target]))
                self.v[target] += drive * 20 * (1 - LEAK)
        if self.pulse_inputs is not None:
            targets = self.pulse_inputs[self.ready[self.pulse_inputs] <= tick]
            self.wake(targets)
            self.v[targets] += 68.75
        if silence is not None:
            self.v[silence] = self.g[silence] = 0
        for target in self.ablated:
            self.v[target] = self.g[target] = 0.0
        if self.sparse_rest:
            ids = self.active
            spikes = np.sort(ids[(self.v[ids] > 7) & (self.ready[ids] <= tick)])
        else:
            spikes = np.flatnonzero((self.v > 7) & (self.ready <= tick))
        if self.suppressed:
            spikes = spikes[~np.isin(spikes, tuple(self.suppressed))]
        self.counts[spikes] += 1
        self.v[spikes] = self.g[spikes] = 0.0
        self.ready[spikes] = tick + 23  # 22 complete refractory intervals
        for src in spikes:
            rules = self.edge_rules.get(src, {})
            self.delay[slot].append((src, tuple(rules)))
            for dst, (weight, delay) in rules.items():
                if weight:
                    self.arrivals[(tick + delay) % 101].append((src, dst, weight))
        self.t += 1
        return spikes


class Trial:
    def __init__(
        self,
        pack,
        condition="coupled",
        commands=None,
        cached=True,
        habitat_spec=None,
        duration_ms=400,
        seed=0,
        habitat_model=world.CURRENT_MODEL,
    ):
        from flygym import Camera, Fly
        from flygym.arena import OdorArena
        from flygym.examples.locomotion import HybridTurningController

        self.world = world.validate(habitat_spec) if habitat_spec is not None else None
        if type(duration_ms) != int or not 1 <= duration_ms <= (
            10000 if self.world else 400
        ):
            raise ValueError("Unsupported biological duration")
        if type(seed) != int or not 0 <= seed < 2**32:
            raise ValueError("Expected unsigned 32-bit seed")
        if habitat_model not in world.HABITAT_MODELS:
            raise ValueError("Unknown physical habitat model")
        self.habitat_model = habitat_model
        self.failure = None
        self.seed, self.max_ticks = seed, duration_ms * 10
        self.stride = max(10, 10 * math.ceil(duration_ms / 400))
        self.rng = np.random.default_rng(seed)
        self.poisson = {}
        self.path_mm = self.turn_rad = 0.0
        self.contact_ticks = self.barrier_ticks = 0
        self.last_contact = False
        self.barrier_encounters = 0
        self.eyes = []
        self.previous_eye = None
        self.optical_root = None
        self.optical_gain = self.optical_phase = 0.0
        self.optical_pulses = 0
        self.roots, graph, self.skeletons = load(pack)
        self.pack = pack
        self.lookup = {int(root): i for i, root in enumerate(self.roots)}
        self.atlas = Atlas(pack) if (pack / "atlas.json").exists() else None
        self.condition = condition
        self.commands = commands
        self.motor_log = []
        self.pending_pulses = None
        self.watch = None
        self.watch_history = deque(maxlen=100)
        self.frames = []
        self.spike_log = deque(maxlen=4096)
        self.controller_mode = "coupled"
        self.sensory_enabled = condition != "no-sensory"
        self.elapsed = 0.0
        self.body_view = None
        self.body_pose = [6.0, 75.0, -23.0, 0.0, 0.0]
        self.use_free_camera = False
        self.first_motor_tick = None
        self.ids = [int(np.flatnonzero(self.roots == k)[0]) for k in SKELETONS]
        self.landmarks = positions(pack, self.roots)
        self.last_spike = np.full(len(self.roots), -1000, dtype=np.int32)
        self.brain = Brain(graph, sparse_rest=True)
        legs = ("LF", "LM", "LH", "RF", "RM", "RH")
        sensors = [
            leg + seg
            for leg in legs
            for seg in ("Tibia", "Tarsus1", "Tarsus2", "Tarsus3", "Tarsus4", "Tarsus5")
        ]

        class ObservedFly(Fly):
            # HybridTurningController asks for the observation just returned by step().
            # With vision off, no process changes body or sensors between these reads.
            def get_observation(self, sim):
                stamp = float(sim.physics.data.time)
                if cached and getattr(self, "_arch_stamp", None) == stamp:
                    return self._arch_observation
                obs = super().get_observation(sim)
                self._arch_stamp, self._arch_observation = stamp, obs
                return obs

        self.fly = ObservedFly(
            spawn_pos=(*(self.world["spawn"] if self.world else (0, 0)), 0.2),
            contact_sensor_placements=sensors,
            enable_olfaction=True,
            enable_vision=bool(self.world and self.world.get("vision")),
            vision_refresh_rate=20,
            enable_adhesion=True,
        )
        self.cameras = [
            Camera(self.fly.model.worldbody, "camera_" + side, self.fly.name)
            for side in ("left", "top_right", "top")
        ]
        self.arena = OdorArena(
            odor_source=[[3.0, 0.0, 0.3]], peak_odor_intensity=[[1.0]]
        )
        self.food_x = 3.0
        self.habitat = condition == "habitat"
        self.obstacle_x = None
        self.lamp = True
        if self.habitat:
            obstacle = self.arena.root_element.worldbody.add(
                "body", name="habitat_block", pos=[20, 0, 0.2], mocap=True
            )
            obstacle.add(
                "geom",
                name="block_surface",
                type="box",
                size=[0.2, 0.6, 0.2],
                rgba=[0.53, 0.46, 0.32, 1],
                friction=[1, 0.005, 0.0001],
            )
            self.arena.root_element.worldbody.add(
                "light",
                name="habitat_lamp",
                pos=[3, 0, 4],
                dir=[0, 0, -1],
                diffuse=[0.7, 0.62, 0.43],
                castshadow=False,
            )
        if self.world:
            world.construct(self.arena, self.world, self.habitat_model)
        self.sim = HybridTurningController(
            fly=self.fly,
            cameras=self.cameras,
            timestep=DT / 1000,
            arena=self.arena,
            seed=seed,
        )
        self.obs, _ = self.sim.reset(seed=seed)
        if self.world:
            world.apply_objects(self, self.world)
            self.block_id = self.sim.physics.model.name2id("block_surface", "geom")
            if self.habitat_model == world.CURRENT_MODEL:
                world.configure_contact_steps(self.sim.physics)
        self.phase = 0.0
        self.input_events = 0
        self.action = 0.0
        self.silence = self.ids[1] if condition == "clamp-output" else None
        if condition == "disconnect":
            self.brain.disabled = (self.ids[0], self.ids[1])
        self.extra = False
        self.focal = np.zeros(6, dtype=int)
        self.actions = []
        self.schedule = []
        self.focal_history = deque(maxlen=80)

    def history(self, actions, end):
        apply_history(self, actions, end)

    def move_food(self, x):
        if not math.isfinite(x) or not 1.5 <= x <= 8:
            raise ValueError("Odor target must be within 1.5–8 mm")
        self.food_x = x
        self.arena.odor_source[0, 0] = x
        self.arena._odor_source_repeated[..., 0] = x
        self.sim.physics.named.data.mocap_pos["odor_source_marker_0", "x"] = x
        self.fly._arch_stamp = None
        self.obs = self.fly.get_observation(self.sim)

    def overlay(self, action, value):
        b = self.brain
        if action in (
            "ablate",
            "pulse",
            "outgoing",
            "incoming",
            "isolated",
            "suppressed",
        ):
            if (
                not isinstance(value, list)
                or len(value) > 64
                or any(type(r) != int or r not in self.lookup for r in value)
            ):
                raise ValueError("Expected at most 64 known v630 roots")
            indices = [self.lookup[r] for r in set(value)]
            if action == "ablate":
                b.ablated = set(indices)
            elif action != "pulse":
                setattr(b, action, set(indices))
            else:
                self.pending_pulses = np.asarray(indices, dtype=int)
        elif action == "optical-drive":
            root, gain = value
            if (
                not (self.world and self.world.get("vision"))
                or type(root) != int
                or root not in self.lookup
                or type(gain) not in (int, float)
                or not 0 <= gain <= 10000
            ):
                raise ValueError(
                    "Optical drive needs enabled eyes, a known root and a gain within 0–10000 Hz/intensity"
                )
            self.optical_root = self.lookup[root] if gain else None
            self.optical_gain = gain
            self.optical_phase = 0.0
        elif action == "poisson":
            root, hz = value
            if (
                root not in self.lookup
                or type(hz) not in (int, float)
                or not 0 <= hz <= 500
            ):
                raise ValueError("Expected v630 root and 0–500 Hz")
            i = self.lookup[root]
            if hz:
                if i not in self.poisson and len(self.poisson) >= 64:
                    raise ValueError("Poisson group limit")
                self.poisson[i] = hz
            else:
                self.poisson.pop(i, None)
        elif action == "current":
            root, pa, cap = value
            if (
                root not in self.lookup
                or not math.isfinite(pa)
                or abs(pa) > 1000
                or not 1 <= cap <= 1000
            ):
                raise ValueError(
                    "Current must be within ±1000 pA and capacitance within 1–1000 pF"
                )
            i = self.lookup[root]
            if pa:
                if i not in b.injected and len(b.injected) >= 64:
                    raise ValueError("Current overlay limit")
                b.injected[i] = pa / cap
            else:
                b.injected.pop(i, None)
        elif action == "edge":
            src, dst, factor, delay = value
            if (
                src not in self.lookup
                or dst not in self.lookup
                or not 0 <= factor <= 4
                or type(delay) != int
                or not 1 <= delay <= 100
            ):
                raise ValueError("Expected two roots, scale 0–4 and delay 1–100 ticks")
            i, j = self.lookup[src], self.lookup[dst]
            weight = b.graph[i, j]
            if not weight:
                raise ValueError("No signed source edge for this pair")
            if sum(map(len, b.edge_rules.values())) >= 64 and j not in b.edge_rules.get(
                i, {}
            ):
                raise ValueError("Edge overlay limit")
            if (factor, delay) == (1, 18):
                if i in b.edge_rules:
                    b.edge_rules[i].pop(j, None)
            else:
                b.edge_rules.setdefault(i, {})[j] = (float(weight) * factor, delay)
        else:
            raise ValueError("Unsupported overlay")

    def habitat_change(self, action, value):
        if not self.habitat:
            raise ValueError("Requires habitat arena")
        if action == "block" and value in (None, 1.5, 2.5):
            self.obstacle_x = value
            self.sim.physics.named.data.mocap_pos["habitat_block", "x"] = (
                20 if value is None else value
            )
        elif action == "lamp" and type(value) is bool:
            self.lamp = value
            self.sim.physics.named.model.light_active["habitat_lamp"] = value
        else:
            raise ValueError("Unknown habitat edit")
        self.sim.physics.forward()
        self.fly._arch_stamp = None
        self.obs = self.fly.get_observation(self.sim)

    def advance(self, n):
        if self.failure is not None:
            raise ValueError("Failed trial is suspended; restore a valid checkpoint")
        if type(n) != int or n < 0 or self.brain.t + n > self.max_ticks:
            raise ValueError("Requested step exceeds trial duration")
        started = time.perf_counter()
        for _ in range(n):
            concentration = float(self.obs["odor_intensity"].mean())
            self.phase += (
                DT / 1000 * min(450.0, 1000 * concentration + 100 * self.extra)
            )
            source = None
            if self.phase >= 1:
                self.phase -= 1
                if (
                    self.sensory_enabled
                    and self.condition != "motor-replay"
                    and self.controller_mode != "controller-only"
                ):
                    self.input_events += 1
                    source = self.ids[0]
            if (
                self.condition == "motor-replay"
                or self.controller_mode == "controller-only"
            ):
                self.brain.t += 1
                spikes = np.empty(0, dtype=np.intp)
            else:
                self.brain.pulse_inputs = self.pending_pulses
                if self.poisson:
                    self.brain.ready[list(self.poisson)] = 0
                    stimulated = [
                        i
                        for i, hz in self.poisson.items()
                        if self.rng.random() < hz * DT / 1000
                    ]
                    if self.pending_pulses is not None:
                        stimulated.extend(self.pending_pulses)
                    self.brain.pulse_inputs = np.unique(
                        np.asarray(stimulated, dtype=int)
                    )
                if (
                    self.optical_root is not None
                    and self.sensory_enabled
                    and self.eyes
                    and self.eyes[-1][3] is not None
                ):
                    rate = min(450, self.optical_gain * sum(self.eyes[-1][3]) / 2)
                    self.optical_phase += rate * DT / 1000
                    if self.optical_phase >= 1:
                        self.optical_phase -= 1
                        self.optical_pulses += 1
                        extra = np.array([self.optical_root], dtype=int)
                        old = self.brain.pulse_inputs
                        self.brain.pulse_inputs = (
                            extra if old is None else np.union1d(old, extra)
                        )
                self.pending_pulses = None
                spikes = self.brain.step(source, self.silence)
                self.brain.pulse_inputs = None
            motor = float(np.clip(self.brain.v[self.ids[1]] / 7, 0.0, 1.0))
            self.action = 0.2 + motor
            if self.condition == "freeze-motor" or self.controller_mode in (
                "freeze-motor",
                "controller-only",
            ):
                self.action = 0.2
            elif self.condition == "motor-replay":
                self.action = self.commands[self.brain.t - 1]
            last_pose = self.obs["fly"] if self.world else None
            try:
                obs, _, terminated, truncated, info = self.sim.step(
                    np.full(2, self.action)
                )
                if terminated or truncated:
                    raise ValueError(
                        "Body simulation ended before the requested duration"
                    )
                data = self.sim.physics.data
                if (
                    data.warning.number.any()
                    or not np.isfinite(data.qpos).all()
                    or not np.isfinite(obs["fly"]).all()
                    or not np.isfinite(data.qvel).all()
                    or not np.isfinite(data.qacc).all()
                    or abs(data.time - self.brain.t * DT / 1000) > 1e-9
                ):
                    raise ValueError(
                        "Physics warning, nonfinite state or divergent clocks"
                    )
            except Exception as exc:
                self.failure = {
                    "status": "failed",
                    "exception_type": type(exc).__name__,
                    "attempted_tick": self.brain.t,
                    "last_completed_tick": self.brain.t - 1,
                    "last_valid_position_mm": self.obs["fly"][0].tolist(),
                    "warnings": self.sim.physics.data.warning.number.tolist(),
                    "samples": list(self.frames),
                }
                if getattr(self, "world_name", None):
                    world.write(
                        world.path_for(self.world_name, "failure"), self.failure
                    )
                raise
            self.obs = obs
            if len(spikes):
                self.spike_log.extend((self.brain.t, int(i)) for i in spikes)
            self.last_spike[spikes] = self.brain.t
            if len(spikes):
                self.focal[np.isin(self.ids, spikes)] = self.brain.t
            if self.brain.t % 10 == 0:
                if self.watch is not None:
                    self.watch_history.append(float(self.brain.v[self.watch]) - 52)
                self.focal_history.append(self.brain.v[self.ids].copy())
            if self.action > 0.2 and self.first_motor_tick is None:
                self.first_motor_tick = self.brain.t
            if not self.world:
                self.motor_log.append(self.action)

            if (
                self.world
                and self.world.get("vision")
                and (info.get("vision_updated") or self.previous_eye is None)
            ):
                eye = self.obs["vision"]
                # Each ommatidium uses one of two receptor channels in this model.
                intensity = eye.sum(axis=2)
                change = (
                    None
                    if self.previous_eye is None
                    else np.abs(intensity - self.previous_eye).mean(axis=1).tolist()
                )
                self.eyes.append(
                    [
                        self.brain.t,
                        intensity.mean(axis=1).tolist(),
                        intensity.std(axis=1).tolist(),
                        change,
                    ]
                )
                self.previous_eye = intensity.copy()
            if self.world:
                pose = self.obs["fly"]
                if not np.isfinite(pose).all():
                    raise ValueError("Nonfinite fly state")
                self.path_mm += math.dist(pose[0, :2], last_pose[0, :2])
                self.turn_rad += math.remainder(
                    float(pose[2, 0]) - float(last_pose[2, 0]), 2 * math.pi
                )
                self.contact_ticks += int(self.sim.physics.data.ncon > 0)
                if self.objects["block"] is not None:
                    contact = self.sim.physics.data.contact
                    touched = bool(
                        np.any(contact.geom1 == self.block_id)
                        or np.any(contact.geom2 == self.block_id)
                    )
                else:
                    touched = False
                self.barrier_ticks += touched
                self.barrier_encounters += touched and not self.last_contact
                self.last_contact = touched
            if self.brain.t % self.stride == 0 or (
                self.world and self.brain.t == self.max_ticks
            ):
                pose = self.obs["fly"]
                self.frames.append(
                    [
                        round(float(value), 7)
                        for value in [
                            self.brain.t,
                            int(self.brain.counts.sum()),
                            self.action,
                            float(self.obs["odor_intensity"].mean()),
                            *map(float, pose[0]),
                            float(pose[2, 0 if self.world else 2]),
                            *map(float, self.brain.v[self.ids] - 52),
                            self.sim.physics.data.ncon,
                            *map(float, self.obs["end_effectors"].ravel()),
                        ]
                    ]
                )
        self.elapsed += time.perf_counter() - started

    def summary(self, legacy=False):
        if self.failure is not None:
            raise ValueError("Cannot capture a failed trial as a completed experiment")
        import importlib.metadata as md

        result = {
            "model": "archimedes-fly-loop/1" if legacy else "archimedes-fly-loop/2",
            "ticks": self.brain.t,
            "skeleton_sha256": {str(k): v for k, v in SKELETONS.items()},
            "edition": "FlyWire 630",
            "revision": REV,
            "dataset_sha256": FILES,
            "neurons": len(self.roots),
            "directed_pairs": self.brain.graph.nnz,
            "rendered_skeletons": len(self.skeletons),
            "root_ids": list(SKELETONS),
            "time_ms": self.brain.t * DT,
            "body_time_ms": self.sim.curr_time * 1000,
            "dt_ms": DT,
            "seed": self.seed,
            "spikes": int(self.brain.counts.sum()),
            "cells_fired": int(np.count_nonzero(self.brain.counts)),
            "focal_spikes": self.brain.counts[self.ids].tolist(),
            "focal_voltage_mv": (self.brain.v[self.ids] - 52).tolist(),
            "position_mm": self.obs["fly"][0].tolist(),
            "sensor_mean": float(self.obs["odor_intensity"].mean()),
            "motor_amplitude": self.action,
            "sensory_pulses": self.input_events,
            "interventions": self.actions,
            "versions": {
                p: md.version(p)
                for p in ("flygym", "mujoco", "numpy", "pyarrow", "scipy")
            },
        }
        if not legacy:
            result.update(
                condition=self.condition,
                food_x_mm=self.food_x,
                samples=self.frames,
                columns=FRAME_COLUMNS,
                positive_events=int(self.brain.positive),
                negative_events=int(self.brain.negative),
                first_motor_tick=self.first_motor_tick,
                recording_interval_ms=1,
                spike_tail=[list(event) for event in list(self.spike_log)[-256:]],
                anatomy_sha256={
                    "coordinates": COORD_SHA,
                    "atlas": CATALOG_SHA if self.atlas else None,
                    "surfaces": MESH_SHA if self.atlas else None,
                },
                spike_tail_units="tick and v630 zero-based source table index",
            )
        if self.world:
            result.update(
                model=self.habitat_model,
                habitat=self.world,
                max_ticks=self.max_ticks,
                scheduled=self.schedule,
                path_mm=self.path_mm,
                turn_rad=self.turn_rad,
                contact_ticks=self.contact_ticks,
                barrier_contact_ticks=self.barrier_ticks,
                barrier_contact_onsets=self.barrier_encounters,
                recording_interval_ms=self.stride * DT,
            )
            result["body_state"] = {
                "orientation_vector": self.obs["fly_orientation"].tolist(),
                "linear_velocity_mm_s": self.obs["fly"][1].tolist(),
                "angular_velocity_rad_s": self.obs["fly"][3].tolist(),
                "joint_position_rad": dict(
                    zip(self.fly.monitored_joints, map(float, self.obs["joints"][0]))
                ),
                "contact_force_magnitudes": np.linalg.norm(
                    self.obs["contact_forces"], axis=1
                ).tolist(),
            }
            if self.world.get("vision"):
                result["eyes"] = {
                    "columns": [
                        "tick",
                        "mean_L_R",
                        "spatial_sd_L_R",
                        "mean_abs_frame_change_L_R",
                    ],
                    "samples": self.eyes,
                    "rate_hz": 20,
                    "neural_mapping": (
                        "engineered bilateral temporal contrast drive"
                        if any(a[1] == "optical-drive" for a in self.actions)
                        else "none"
                    ),
                    "engineered_pulses": self.optical_pulses,
                }
        return result


FRAME_COLUMNS = (
    ["tick", "spikes", "motor", "odor", "x_mm", "y_mm", "z_mm", "yaw_rad"]
    + [f"v_{root}_mV" for root in SKELETONS]
    + ["contacts"]
    + [
        f"{leg}_{axis}_mm"
        for leg in ("LF", "LM", "LH", "RF", "RM", "RH")
        for axis in "xyz"
    ]
)


def plate(trial, selected, yaw, camera, overview=False, lens=None, full=0):
    from PIL import Image, ImageDraw

    width, height = 520, 360
    if lens is not None:
        img, _ = lens.draw(trial, yaw, width, height)
    elif overview:
        visible = np.flatnonzero(np.isfinite(trial.landmarks[:, 0]))
        xyz = trial.landmarks[visible]
        center = (xyz.max(axis=0) + xyz.min(axis=0)) / 2
        x, y, z = (xyz - center).T
        u = math.cos(yaw) * x + math.sin(yaw) * z
        scale = 0.92 * min(width / max(np.ptp(u), 1), height / max(np.ptp(y), 1))
        px = np.clip(
            (width / 2 + (u - (u.max() + u.min()) / 2) * scale).astype(int),
            0,
            width - 1,
        )
        py = np.clip((height / 2 + y * scale).astype(int), 0, height - 1)
        density = np.bincount(py * width + px, minlength=width * height).reshape(
            height, width
        )
        intensity = np.clip(np.log1p(density) / 2.8, 0, 1)
        base = np.array([16, 18, 16])
        img = Image.fromarray(
            (base + intensity[:, :, None] * [100, 152, 165]).astype("uint8")
        )
        draw = ImageDraw.Draw(img)
        for a, b in zip(
            px[trial.brain.t - trial.last_spike[visible] < 35],
            py[trial.brain.t - trial.last_spike[visible] < 35],
        ):
            draw.ellipse((a - 2, b - 2, a + 2, b + 2), fill=(246, 195, 103))
        selected_mask = visible == trial.ids[selected]
        if selected_mask.any():
            a, b = int(px[selected_mask][0]), int(py[selected_mask][0])
            draw.ellipse((a - 5, b - 5, a + 5, b + 5), outline=(232, 223, 201))
    else:
        img = Image.new("RGB", (width, height), (16, 18, 16))
        draw = ImageDraw.Draw(img)
        xyz = np.concatenate([v for v, _ in trial.skeletons])
        center = (xyz.max(axis=0) + xyz.min(axis=0)) / 2
        span = np.linalg.norm(xyz.max(axis=0) - xyz.min(axis=0))
        order = [i for i in range(6) if i != selected] + [selected]
        for i in order:
            vertices, edges = trial.skeletons[i]
            x, y, z = (vertices - center).T
            px = (
                width / 2
                + 1.3 * height * (math.cos(yaw) * x + math.sin(yaw) * z) / span
            )
            py = height / 2 - 1.3 * height * y / span
            xy = np.column_stack((px, py))[edges].astype(int)
            color = (204, 168, 99) if i == selected else (105, 155, 165)
            if trial.focal[i] and trial.brain.t - trial.focal[i] < 35:
                color = (255, 217, 143)
            for a, b in xy:
                draw.line((int(a[0]), int(a[1]), int(b[0]), int(b[1])), fill=color)
    if full == 1:
        return img
    if trial.use_free_camera:
        from dm_control.mujoco.engine import MovableCamera

        if trial.body_view is None:
            trial.body_view = MovableCamera(trial.sim.physics, height, width)
        dist, az, el, dx, dy = trial.body_pose
        trial.body_view.set_pose(trial.obs["fly"][0] + [dx, dy, 0], dist, az, el)
        body = trial.body_view.render()
    else:
        body = trial.sim.physics.render(height, width, camera_id=camera)
    if full == 2:
        return Image.fromarray(body)
    out = Image.new("RGB", (width * 2, height))
    out.paste(img)
    out.paste(Image.fromarray(body), (width, 0))
    return out


class FlyViewport:
    def __init__(self, first_id):
        self.ids = (first_id, first_id + 1)
        self.visible = None
        self.native = (
            os.environ.get("TERM_PROGRAM", "").lower() in ("ghostty", "kitty")
            or "kitty" in os.environ.get("TERM", "")
        )

    def display(self, img, cols, rows):
        if not self.native:
            grey = np.asarray(img.convert("L").resize((cols, rows)))
            chars = " .:-=+*#%@"
            sys.stdout.write(
                "\r\n".join("".join(chars[int(x) * 9 // 255] for x in row) for row in grey)
            )
            return

        # Transfer to the hidden slot. Large PNGs can span many terminal refreshes.
        target = self.ids[1] if self.visible == self.ids[0] else self.ids[0]
        buf = io.BytesIO()
        img.save(buf, format="PNG")
        data = base64.b64encode(buf.getvalue()).decode("ascii")
        for start in range(0, len(data), 4096):
            head = f"a=t,f=100,i={target},q=2," if start == 0 else ""
            more = int(start + 4096 < len(data))
            sys.stdout.write(f"\033_G{head}m={more};{data[start:start+4096]}\033\\")

        # Place before deleting so even terminals without synchronized output
        # always have one complete placement. Both slots belong to this viewport.
        swap = f"\033_Ga=p,i={target},p=1,c={cols},r={rows},C=1,q=2\033\\"
        if self.visible is not None:
            swap += f"\033_Ga=d,d=I,i={self.visible},q=2\033\\"
        sys.stdout.write("\033[?2026h" + swap + "\033[?2026l")
        self.visible = target

    def clear(self):
        if self.native:
            for slot in self.ids:
                sys.stdout.write(f"\033_Ga=d,d=I,i={slot},q=2\033\\")
        self.visible = None


def activity_panel(image, trial, selected):
    from PIL import Image, ImageDraw

    w = image.width
    result = Image.new("RGB", (w, image.height + 90), (25, 28, 25))
    result.paste(image)
    draw = ImageDraw.Draw(result)
    frames = trial.frames[-100:]
    for j, (title, k, col, low, high) in enumerate(
        [
            ("Membrane  mV", 8 + selected, "#e1bf7e", -52, -45),
            ("Odor  relative", 3, "#82a5b0", 0, 0.5),
            ("Motor  command", 2, "#a4b08f", 0, 1.2),
        ]
    ):
        start = j * w // 4 + 8
        draw.text((start, image.height + 4), title, fill="#e7dfc9")
        samples = (
            list(trial.watch_history)
            if j == 0 and trial.watch is not None
            else [f[k] for f in frames]
        )
        pts = [
            (
                start + i * (w // 4 - 16) / 99,
                image.height + 78 - 50 * max(0, min(1, (v - low) / (high - low))),
            )
            for i, v in enumerate(samples)
        ]
        if len(pts) > 1:
            draw.line(pts, fill=col, width=2)
    start = 3 * w // 4 + 8
    draw.text((start, image.height + 4), "Raster  /  active roots", fill="#e7dfc9")
    since = max(0, trial.brain.t - 1000)
    points = [(t, i) for t, i in trial.spike_log if t >= since]
    cells = {c: i for i, c in enumerate(sorted({i for _, i in points}))}
    for tick, cell in points:
        x = start + (w // 4 - 18) * (tick - since) / 1000
        y = image.height + 25 + 52 * cells[cell] / max(1, len(cells) - 1)
        draw.line((x, y - 1, x, y + 1), fill="#d8bb85")
    return result


def playback(record, paired=None):
    """View stored samples directly. No graph, physics or random generator is started."""
    from PIL import Image, ImageDraw
    import termios, tty

    for item in (record, paired) if paired is not None else (record,):
        frames = item.get("samples", [])
        if item.get("columns") != FRAME_COLUMNS or not frames or len(frames) > 400:
            raise ValueError("This record has no supported sample stream")
        if any(
            len(f) != len(FRAME_COLUMNS)
            or not all(
                type(x) in (int, float) and math.isfinite(x) and abs(x) < 1e8 for x in f
            )
            for f in frames
        ):
            raise ValueError("Invalid sample values")
    frames = record["samples"]
    if paired is not None and (
        [f[0] for f in frames] != [f[0] for f in paired["samples"]]
        or record["seed"] != paired["seed"]
    ):
        raise ValueError("Comparison requires matched clocks and seeds")
    for item in (record, paired) if paired is not None else (record,):
        if item.get("model") in world.HABITAT_MODELS:
            world.validate(item["habitat"])
            world.validate_schedule(
                [a for a in item["interventions"] if a[1] != "ablate"],
                world.duration(item["max_ticks"]) * 10,
            )
            tail = item.get("spike_tail", [])
            if (
                not isinstance(tail, list)
                or len(tail) > 256
                or any(
                    type(t) != int
                    or not 0 <= t <= 100000
                    or type(c) != int
                    or not 0 <= c < 127400
                    for t, c in tail
                )
            ):
                raise ValueError("Invalid spike recording")
    if not sys.stdin.isatty():
        raise ValueError("Use a terminal for recorded playback")
    fd = sys.stdin.fileno()
    old = termios.tcgetattr(fd)
    viewport = FlyViewport(82121)
    idx = 0
    run = False
    try:
        tty.setcbreak(fd)
        sys.stdout.write("\033[?1049h\033[?25l")
        while True:
            w, h = os.get_terminal_size()
            if w < 42 or h < 12:
                raise ValueError("Playback needs 42 × 12 cells")
            f = frames[idx]
            im = Image.new("RGB", (840, 340), "#101210")
            d = ImageDraw.Draw(im)
            d.text(
                (15, 12),
                "RECORDED TRAJECTORY   /   thorax and six distal leg positions, dorsal projection",
                fill="#e7dfc9",
            )
            for i in range(6):
                p = f[15 + 3 * i : 18 + 3 * i]
                x = 210 + (p[0] - f[4]) * 72
                y = 165 + (p[1] - f[5]) * 72
                d.line((210, 165, x, y), fill="#718d92")
                d.ellipse((x - 3, y - 3, x + 3, y + 3), fill="#d2b273")
            d.text((420, 44), "Motor command   0 – 1.2", fill="#e7dfc9")
            pts = [
                (420 + i * 390 / max(1, len(frames) - 1), 170 - r[2] * 85)
                for i, r in enumerate(frames)
            ]
            if len(pts) > 1:
                d.line(pts, fill="#9dab87", width=2)
            x = pts[idx][0]
            d.line((x, 68, x, 180), fill="#bea16d")
            d.text(
                (420, 210), f"Odor {f[3]:.4f}    Contacts {int(f[14])}", fill="#e7dfc9"
            )
            if paired is not None:
                im = Image.new("RGB", (840, 340), "#101210")
                d = ImageDraw.Draw(im)
                for side, arm in enumerate((record, paired)):
                    offset = 420 * side
                    row = arm["samples"][idx]
                    d.text(
                        (offset + 16, 12),
                        ("CONTROL", "EXPERIMENTAL")[side] + "   /   RECORDED",
                        fill="#e7dfc9",
                    )
                    # Same world coordinates, extent and clock in both panels.
                    spec = arm["habitat"]

                    def project(p):
                        return (
                            offset + 210 + p[0] * 380 / spec["width_mm"],
                            165 - p[1] * 215 / spec["depth_mm"],
                        )

                    path = [project(r[4:6]) for r in arm["samples"][: idx + 1]]
                    if len(path) > 1:
                        d.line(path, fill="#7295a3", width=2)
                    x, y = path[-1]
                    d.ellipse((x - 4, y - 4, x + 4, y + 4), fill="#b39a68")
                    for leg in range(6):
                        d.line(
                            (x, y, *project(row[15 + 3 * leg : 17 + 3 * leg])),
                            fill="#e7dfc9",
                        )
                    # Timeline for the first focal root, on a common voltage scale.
                    trace = [
                        (
                            offset + 16 + j * 380 / max(1, len(arm["samples"]) - 1),
                            232 - (r[8] + 52) * 2,
                        )
                        for j, r in enumerate(arm["samples"])
                    ]
                    if len(trace) > 1:
                        d.line(trace, fill="#929d78")
                    d.line((trace[idx][0], 212, trace[idx][0], 242), fill="#b39a68")
                    for j, txt in enumerate(
                        (
                            f"{int(row[1])} spikes     {row[8]:.2f} mV",
                            f"Motor {row[2]:.4f}    Odor {row[3]:.3f}",
                            f"Contacts {int(row[14])}    Yaw {row[7]:.3f} rad",
                        )
                    ):
                        d.text((offset + 16, 265 + j * 18), txt, fill="#c4cebb")
            if paired is None and record.get("model") in world.HABITAT_MODELS:
                actions = [a for a in record.get("interventions", []) if a[0] <= f[0]]
                if actions:
                    last = actions[-1]
                    label = (
                        last[1]
                        if last[1]
                        in (
                            "objects",
                            "sensory",
                            "poisson",
                            "current",
                            "suppressed",
                            "isolated",
                            "outgoing",
                            "incoming",
                            "pulse",
                            "edge",
                            "controller",
                            "clamp",
                            "extra",
                        )
                        else "edit"
                    )
                    d.text(
                        (420, 234),
                        f"Last intervention   {label} at {last[0]*DT:.1f} ms",
                        fill="#b39a68",
                    )
                tail = [
                    (t, c)
                    for t, c in record.get("spike_tail", [])
                    if f[0] - 500 < t <= f[0]
                ]
                roots = {r: i for i, r in enumerate(sorted({c for _, c in tail}))}
                for tick, cell in tail:
                    x = 420 + (tick - f[0] + 500) * 0.78
                    y = 279 + roots[cell] * 45 / max(1, len(roots) - 1)
                    d.line((x, y - 1, x, y + 1), fill="#e7dfc9")
                d.text(
                    (420, 256), "Saved spike tail   /   preceding 50 ms", fill="#7295a3"
                )
            sys.stdout.write("\033[HARCHIMEDES  /  RECORDED FLY EXPERIMENT\033[K\r\n")
            rows = min(h - 5, max(4, w // 4))
            viewport.display(im, min(w - 1, 140), rows)
            sys.stdout.write(
                f"\033[{rows+3};1H{f[0]*DT:.1f} ms   {int(f[1])} spikes   {f[8]:.3f} mV    [ ] scrub    Space play    Q return\033[K"
            )
            sys.stdout.flush()
            ready = select.select([fd], [], [], 0.04 if run else None)[0]
            ch = os.read(fd, 1).lower() if ready else b""
            if ch in (b"q", b"\x1b"):
                break
            if ch == b" ":
                run = not run
            if ch == b"[":
                idx = max(0, idx - 1)
                run = False
            if ch == b"]" or run:
                idx = min(len(frames) - 1, idx + 1)
            if idx == len(frames) - 1:
                run = False
    finally:
        termios.tcsetattr(fd, termios.TCSADRAIN, old)
        viewport.clear()
        sys.stdout.write("\033[?25h\033[?1049l")
        sys.stdout.flush()


def key_event(fd):
    ch = os.read(fd, 1).lower()
    if ch != b"\x1b" or not select.select([fd], [], [], 0.015)[0]:
        return ch, None
    seq = b""
    while len(seq) < 40 and select.select([fd], [], [], 0.015)[0]:
        seq += os.read(fd, 1)
        if seq.endswith((b"M", b"m")):
            break
    import re

    m = re.fullmatch(rb"\[<(\d{1,3});(\d{1,4});(\d{1,4})([Mm])", seq)
    if m:
        return b"mouse", (int(m[1]), int(m[2]), int(m[3]), m[4] == b"M")
    return b"", None


def interactive(trial):
    viewport = FlyViewport(82119)
    import termios, tty, signal

    if not sys.stdin.isatty() or not sys.stdout.isatty():
        raise ValueError("Interactive fly view needs a terminal")
    fd = sys.stdin.fileno()
    prev = termios.tcgetattr(fd)
    selected = 0
    yaw = 0.8
    camera = 0
    full = 0
    speed = 25
    playing = False
    prior = None
    mode = 2 if trial.atlas else 0
    lens = Lens()
    wall_start = time.perf_counter()
    redo = []
    eye_view = False
    inspecting = False
    editing = False
    tool = "food"
    cursor = [0.0, 0.0]
    manual_root = None
    message = ""
    cameras = [c.camera_id for c in trial.cameras]

    def stop(*_):
        raise KeyboardInterrupt

    original_trial = trial
    old = signal.signal(signal.SIGTERM, stop)
    try:
        tty.setcbreak(fd)
        sys.stdout.write("\033[?1049h\033[?25l\033[?1002h\033[?1006h")
        while True:
            w, h = os.get_terminal_size()
            if w < 42 or h < 12:
                raise ValueError("Fly viewport needs at least 42 × 12 cells")
            rows = max(3, min(h - 10, w // 3))
            cols = min(w - 1, 170)
            atlas = trial.atlas
            if mode == 2:
                group = atlas.groups[lens.group]
                members = atlas.regions[group]
                cell = atlas.cells[members[lens.index % len(members)]]
                root = int(cell["root"])
                title = f"{group}  /  {cell['cell_type'] or cell['cell_class'] or 'unclassified'}  /  predicted {cell['nt'] or 'unknown'}"
            else:
                root = list(SKELETONS)[selected]
                title = (
                    "127,400 root landmarks"
                    if mode == 0
                    else "six circuit reconstructions"
                )
            if manual_root is not None:
                root = manual_root
                title += "   /   inspected root"
            idx = trial.lookup[root]
            if trial.watch != idx:
                trial.watch = idx
                trial.watch_history.clear()
            title = f"FlyWire v630   {title}     |     NeuroMechFly 2   odor habitat"
            sys.stdout.write(
                "\033[HARCHIMEDES   /   EMBODIED BIOLOGICAL INTELLIGENCE\033[K\r\n"
                + title[: w - 1]
                + "\033[K\r\n"
            )
            if editing:
                img = world.plan_view(trial, tool, cursor)
            elif inspecting:
                img = world.state_view(trial)
            elif eye_view:
                img = world.retina_view(trial)
            else:
                img = plate(
                    trial,
                    selected,
                    yaw,
                    cameras[camera],
                    mode == 0,
                    lens if mode == 2 else None,
                    full,
                )

            viewport.display(
                (
                    img
                    if editing or eye_view or inspecting
                    else activity_panel(img, trial, selected)
                ),
                cols,
                rows,
            )
            t = trial.brain.t
            obs = trial.obs
            distal = math.dist(obs["fly"][0], [trial.food_x, 0, 0.3])
            motor = trial.action
            reg = ""
            if mode == 2 and t:
                ids = [trial.lookup[int(atlas.cells[i]["root"])] for i in members]
                reg = f"   region sample {trial.brain.counts[ids].sum()*1000/(len(ids)*t*DT):.2f} Hz/cell"
            pop = trial.brain.counts.sum() * 1000 / (max(t, 1) * DT * len(trial.roots))
            status = [
                f"{t*DT:5.1f} ms biological   {time.perf_counter()-wall_start:.1f} s wall / {trial.elapsed:.3f} s stepping   {int(trial.brain.counts.sum())} spikes   {pop:.4f} Hz/cell{reg}",
                f"Root {root}   {trial.brain.v[idx]-52:.3f} mV   {trial.brain.counts[idx]} spikes   input {'on' if trial.sensory_enabled else 'off'}   clamp {int(trial.roots[trial.silence]) if trial.silence is not None else 'off'}",
                f"Food {trial.food_x:.2f} mm   distance {distal:.3f} mm   contacts {trial.sim.physics.data.ncon}   motor {motor:.3f}   synaptic events +{trial.brain.positive} / −{trial.brain.negative}",
                "Space run  . step  V speed  B view  G region  N neuron  I isolate  M mark  T color  O mesh  L links",
                "A/D orbit  +/- zoom  Z section  C body camera  F fullscreen  X clamp  S drive  E input  1/2 food",
                "/ root  K pulse  4 inject  U/Y undo/redo  P playback  W save  Q exit  "
                + (
                    "H place/move/remove barrier  J lamp"
                    if trial.habitat
                    else "1/2 move odor target"
                )
                + "",
            ]
            if trial.world:
                status[-1] = (
                    "3 habitat   @ state   5 eyes   8 checkpoint   9 save arena   [ ] partners   P playback   W notebook   Q exit"
                )
                if editing:
                    status[-2] = (
                        f"{tool.upper()}   cursor {cursor[0]:.1f}, {cursor[1]:.1f} mm   Tab object   WASD move   Enter/click place   R remove"
                    )
                if trial.objects["food"] is None:
                    status[2] = (
                        "Food absent   "
                        + status[2].split("contacts", 1)[-1]
                        + " (contact count / motor / events)"
                    )
                else:
                    distance = math.dist(obs["fly"][0], [*trial.objects["food"], 0.3])
                    status[2] = (
                        f"Speed {np.linalg.norm(obs['fly'][1,:2]):.2f} mm/s   food {distance:.3f} mm   path {trial.path_mm:.3f} mm   yaw change {trial.turn_rad:.3f} rad   contacts {trial.sim.physics.data.ncon}   motor {motor:.3f}"
                    )
            if trial.schedule:
                status[
                    1
                ] += (
                    f"   next {trial.schedule[0][1]} @ {trial.schedule[0][0]*DT:.1f} ms"
                )
            if message:
                status[-1] = message
            sys.stdout.write(
                f"\033[{rows+4};1H"
                + "\r\n".join("\033[2K" + v[: w - 1] for v in status)
            )
            sys.stdout.flush()
            ready = select.select([fd], [], [], 0 if playing else None)[0]
            ch, mouse = key_event(fd) if ready else (b"", None)
            if ch in (b"q", b"\x1b"):
                if trial.world:
                    world.checkpoint(trial)
                break
            if trial.world:
                if ch == b"@":
                    inspecting = not inspecting
                    eye_view = False
                    editing = False
                    message = (
                        "Organism inspector    @ returns to brain and body"
                        if inspecting
                        else ""
                    )
                    continue
                if ch == b"5":
                    inspecting = False
                    eye_view = not eye_view if trial.world.get("vision") else False
                    message = (
                        "FlyGym bilateral optical readout"
                        if eye_view
                        else "Enable vision in the saved habitat to inspect compound eyes"
                    )
                    continue
                if ch == b"3":
                    editing = not editing
                    playing = False
                    message = ""
                    continue
                if ch == b"9":
                    world.write(
                        world.path_for(trial.world_name, "habitat"), trial.objects
                    )
                    message = "Habitat saved. 3 returns to brain and body."
                    continue
                if ch == b"8":
                    world.checkpoint(trial)
                    message = f"Checkpoint saved at tick {t}."
                    continue
                if editing:
                    message = ""
                    if ch == b"\t":
                        tool = {"food": "block", "block": "lamp", "lamp": "food"}[tool]
                    if ch in (b"w", b"a", b"s", b"d"):
                        cursor[0] += 0.25 * ((ch == b"d") - (ch == b"a"))
                        cursor[1] += 0.25 * ((ch == b"w") - (ch == b"s"))
                    click = (
                        mouse
                        and mouse[0] == 0
                        and mouse[3]
                        and 1 <= mouse[1] <= cols
                        and 3 <= mouse[2] < 3 + rows
                    )
                    if click:
                        cursor = [
                            ((mouse[1] - 0.5) / cols - 0.5) * trial.world["width_mm"],
                            (0.5 - (mouse[2] - 2.5) / rows) * trial.world["depth_mm"],
                        ]
                    for dim, k in enumerate(("width_mm", "depth_mm")):
                        bound = trial.world[k] / 2 - 0.65
                        cursor[dim] = max(-bound, min(bound, cursor[dim]))
                    if (ch in (b"\r", b"\n", b"r") or click) and len(
                        trial.actions
                    ) + len(trial.schedule) < 128:
                        obj = dict(trial.objects)
                        obj[tool] = None if ch == b"r" else cursor.copy()
                        world.apply_objects(trial, obj)
                        trial.actions.append([t, "objects", obj])
                        redo.clear()
                    continue
                if ch in (b"[", b"]"):
                    graph = trial.brain.graph
                    edges = (
                        graph.getrow(idx) if ch == b"]" else graph.getcol(idx).T.tocsr()
                    )
                    if edges.nnz:
                        j = int(np.argmax(abs(edges.data)))
                        manual_root = int(trial.roots[edges.indices[j]])
                        message = f"{root}   {'to' if ch==b']' else 'from'}   {manual_root}   signed model weight {edges.data[j]*.275:.3f} mV"
                    else:
                        message = "No connections in selected direction."
                    continue
                if (
                    ch in (b"6", b"7", b",", b";")
                    and len(trial.actions) + len(trial.schedule) < 128
                ):
                    op = {
                        b"6": "outgoing",
                        b"7": "incoming",
                        b",": "isolated",
                        b";": "suppressed",
                    }[ch]
                    group = set(getattr(trial.brain, op))
                    group.symmetric_difference_update({idx})
                    if len(group) > 64:
                        message = "Intervention group limit is 64 roots"
                    else:
                        values = sorted(int(trial.roots[i]) for i in group)
                        trial.overlay(op, values)
                        trial.actions.append([t, op, values])
                        redo.clear()
                        message = f"{op}   root {root}   {'on' if idx in group else 'off'}   {len(group)} selected"
                    continue
                if ch in (b"h", b"j", b"1", b"2"):
                    message = "Press 3 to edit the persistent habitat."
                    continue
            if ch == b"w":
                save_receipt(trial)
                break
            if ch == b"/":
                playing = False
                sys.stdout.write(f"\033[{rows+9};1H\033[2KRoot ID (Enter): ")
                sys.stdout.flush()
                typed = b""
                while True:
                    val = os.read(fd, 1)
                    if val in (b"\r", b"\n", b"\x1b"):
                        break
                    if val in (b"\x7f", b"\x08"):
                        typed = typed[:-1]
                    if val.isdigit() and len(typed) < 18:
                        typed += val
                    sys.stdout.write(f"\rRoot ID (Enter): {typed.decode()}\033[K")
                    sys.stdout.flush()
                if val != b"\x1b" and typed and int(typed) in trial.lookup:
                    manual_root = int(typed)
                    message = ""
                    if atlas and manual_root in atlas.roots:
                        i = atlas.roots[manual_root]
                        g = atlas.cells[i]["group"]
                        lens.group = atlas.groups.index(g)
                        lens.index = atlas.regions[g].index(i)
                        mode = 2
                else:
                    message = "Unknown or cancelled root selection"
            if ch in (b"u", b"y", b"0") and (trial.actions or redo):
                actions = trial.actions.copy()
                if ch == b"u" and actions:
                    redo.append(actions.pop())
                elif ch == b"y" and redo:
                    actions.append(redo.pop())
                elif ch == b"0":
                    actions = []
                    redo = []
                keep = trial
                trial = Trial(
                    keep.pack,
                    keep.condition,
                    habitat_spec=keep.world,
                    duration_ms=keep.max_ticks // 10,
                    seed=keep.seed,
                    habitat_model=keep.habitat_model,
                )
                if keep.world:
                    trial.schedule = keep.schedule.copy()
                    trial.world_name = keep.world_name
                keep.sim.close()
                apply_history(trial, actions, t)
                trial.advance(t - trial.brain.t)
                playing = False
                message = f"{len(actions)} interventions applied   U undo   Y redo   0 clear   W save branch"
                continue
            if ch in (b"x", b"s", b"e", b"1", b"2", b"h", b"j", b"k", b"4"):
                redo.clear()
                message = ""
            if ch in (b"g", b"n", b"b"):
                manual_root = None
            if ch == b"p" and trial.frames:
                viewport.clear()
                playback(trial.summary())
                sys.stdout.write("\033[?1049h\033[?25l\033[?1002h\033[?1006h")
                playing = False
            if ch == b" ":
                playing = not playing
            if ch == b"v":
                speed = {5: 25, 25: 100, 100: 5}[speed]
            if ch == b"b":
                mode = (mode + 1) % (3 if atlas else 2)
            if ch == b"g" and atlas:
                lens.group = (lens.group + 1) % len(atlas.groups)
                lens.index = 0
                mode = 2
            if ch == b"n":
                if mode == 2:
                    lens.index = (lens.index + 1) % len(members)
                else:
                    selected = (selected + 1) % 6
            if ch == b"i":
                lens.isolate = not lens.isolate
            if ch == b"m" and mode == 2:
                i = members[lens.index % len(members)]
                if i in lens.marked:
                    lens.marked.remove(i)
                elif len(lens.marked) < 6:
                    lens.marked.add(i)
            if ch == b"t":
                lens.color = {"NT": "class", "class": "activity", "activity": "NT"}[
                    lens.color
                ]
            if ch == b"o":
                lens.boundary = not lens.boundary
            if ch == b"l":
                lens.connect = not lens.connect
            if ch == b"z":
                lens.section = not lens.section
            if ch in (b"+", b"=", b"-"):
                lens.zoom = min(8, max(0.25, lens.zoom * (0.8 if ch == b"-" else 1.25)))
            if ch in (b"a", b"d"):
                yaw += 0.17 if ch == b"d" else -0.17
            if ch == b"c":
                camera = (camera + 1) % len(cameras)
                trial.use_free_camera = False
            if ch == b"f":
                full = (full + 1) % 3
            if mouse:
                btn, x, y, down = mouse
                body_side = full == 2 or (full == 0 and x > cols / 2)
                if (
                    not body_side
                    and mode == 2
                    and not eye_view
                    and down
                    and btn == 0
                    and y >= 3
                ):
                    px = (x - 0.5) * img.width / cols
                    py = (y - 2.5) * (img.height + 90) / rows
                    hit = lens.pick(px, py, max(4, img.width / cols))
                    if hit is not None:
                        group = atlas.cells[hit]["group"]
                        lens.group = atlas.groups.index(group)
                        lens.index = atlas.regions[group].index(hit)
                        manual_root = None
                        message = "Picked reconstructed neurite. [ / ] follows its strongest incoming / outgoing signed connection."
                if body_side and (btn in (64, 65) or down and prior and btn & 32):
                    trial.use_free_camera = True
                    pose = trial.body_pose
                    if btn in (64, 65):
                        pose[0] = min(
                            30, max(1, pose[0] * (0.9 if btn == 64 else 1 / 0.9))
                        )
                    elif btn & 3 == 0:
                        pose[1] += (x - prior[0]) * 2
                        pose[2] = max(-85, min(85, pose[2] + (y - prior[1]) * 2))
                    else:
                        pose[3] = max(-8, min(8, pose[3] + (x - prior[0]) * 0.06))
                        pose[4] = max(-8, min(8, pose[4] + (y - prior[1]) * 0.06))
                elif btn in (64, 65):
                    lens.zoom = min(
                        8, max(0.25, lens.zoom * (1.15 if btn == 64 else 1 / 1.15))
                    )
                elif down and prior and btn & 32:
                    dx = x - prior[0]
                    dy = y - prior[1]
                    if btn & 3 == 0:
                        yaw += dx * 0.04
                        lens.pitch += dy * 0.04
                    else:
                        lens.pan[0] += dx * 3
                        lens.pan[1] += dy * 3
                prior = (x, y) if down else None
            if (
                ch == b"h"
                and trial.habitat
                and len(trial.actions) + len(trial.schedule) < 128
            ):
                value = {None: 1.5, 1.5: 2.5, 2.5: None}[trial.obstacle_x]
                trial.habitat_change("block", value)
                trial.actions.append([t, "block", value])
            if (
                ch == b"j"
                and trial.habitat
                and len(trial.actions) + len(trial.schedule) < 128
            ):
                value = not trial.lamp
                trial.habitat_change("lamp", value)
                trial.actions.append([t, "lamp", value])
            if len(trial.actions) + len(trial.schedule) < 128:
                if ch == b"k":
                    trial.overlay("pulse", [root])
                    trial.actions.append([t, "pulse", [root]])
                if ch == b"4":
                    val = [root, 0 if idx in trial.brain.injected else 20, 20]
                    trial.overlay("current", val)
                    trial.actions.append([t, "current", val])

                if ch == b"x":
                    trial.silence = None if trial.silence == idx else idx
                    trial.actions.append(
                        [t, "clamp", None if trial.silence is None else root]
                    )
                if ch == b"s":
                    trial.extra = not trial.extra
                    trial.actions.append([t, "extra", trial.extra])
                if ch == b"e":
                    trial.sensory_enabled = not trial.sensory_enabled
                    trial.actions.append([t, "sensory", trial.sensory_enabled])
                if ch in (b"1", b"2"):
                    trial.move_food(
                        min(8, max(1.5, trial.food_x + (0.5 if ch == b"2" else -0.5)))
                    )
                    trial.actions.append([t, "food", trial.food_x])
            if playing or ch == b".":
                # Check input between small lockstep batches; render from completed ticks.
                end = min(trial.max_ticks, t + (speed if playing else 1))
                deadline = time.perf_counter() + 0.08
                while trial.brain.t < end:
                    world.advance_scheduled(trial, min(5, end - trial.brain.t))
                    if (
                        time.perf_counter() >= deadline
                        or select.select([fd], [], [], 0)[0]
                    ):
                        break
                if trial.world and trial.brain.t // 2500 != t // 2500:
                    world.checkpoint(trial)
                if trial.brain.t == trial.max_ticks:
                    playing = False
    finally:
        if trial is not original_trial:
            trial.sim.close()
        termios.tcsetattr(fd, termios.TCSADRAIN, prev)
        signal.signal(signal.SIGTERM, old)
        viewport.clear()
        sys.stdout.write("\033[?1006l\033[?1002l\033[?25h\033[?1049l")
        sys.stdout.flush()


def save_receipt(trial):
    target = os.environ.get("ARCHIMEDES_FLY_RECEIPT")
    if target is None:
        raise ValueError(
            "Notebook capture requires launching the installed ARCHIMEDES adapter"
        )
    data = json.dumps(trial.summary(), allow_nan=False, separators=(",", ":")).encode()
    if len(data) > 250000:
        raise ValueError("Notebook receipt exceeds the 250 KB capture budget")
    Path(target).write_bytes(data)


def apply_history(trial, actions, end):
    for t, action, value in actions:
        if type(t) is not int or not trial.brain.t <= t <= end:
            raise ValueError("Invalid intervention time")
        trial.advance(t - trial.brain.t)
        if action == "clamp" and (value is None or value in trial.lookup):
            trial.silence = None if value is None else trial.lookup[value]
        elif action in (
            "optical-drive",
            "ablate",
            "pulse",
            "current",
            "edge",
            "poisson",
            "outgoing",
            "incoming",
            "isolated",
            "suppressed",
        ):
            trial.overlay(action, value)
        elif (
            action == "controller"
            and trial.world
            and value in ("freeze-motor", "controller-only", "coupled")
        ):
            if value == "controller-only" and t != 0:
                raise ValueError(
                    "Controller-only baseline must start at the initial tick"
                )
            if (
                trial.controller_mode == "controller-only"
                and value != "controller-only"
            ):
                raise ValueError("Controller-only baseline has no evolved brain state")
            trial.controller_mode = value
        elif action == "objects" and trial.world:
            world.apply_objects(trial, world.validate(value))
        elif action in ("block", "lamp"):
            trial.habitat_change(action, value)
        elif action == "food":
            trial.move_food(value)
        elif action == "sensory" and isinstance(value, bool):
            trial.sensory_enabled = value
        elif action == "extra" and isinstance(value, bool):
            trial.extra = value
        else:
            raise ValueError("Invalid saved intervention")
        trial.actions.append([t, action, value])


def reproduce(trial):
    path = Path(os.environ["ARCHIMEDES_FLY_RECEIPT"])
    with path.open("rb") as stream:
        raw = stream.read(262145)
    if len(raw) > 262144:
        raise ValueError("Receipt size limit exceeded")
    record = json.loads(raw)
    if (
        record["model"]
        not in (
            "archimedes-fly-loop/1",
            "archimedes-fly-loop/2",
            *world.HABITAT_MODELS,
        )
        or record["dataset_sha256"] != FILES
    ):
        raise ValueError("Original experiment requires a different model or dataset")
    end = record["ticks"]
    if (
        type(end) is not int
        or not 0 <= end <= trial.max_ticks
        or len(record["interventions"]) > 4096
    ):
        raise ValueError("Invalid saved duration or action count")
    apply_history(trial, record["interventions"], end)
    trial.advance(end - trial.brain.t)
    if trial.world:
        trial.schedule = world.validate_schedule(
            record.get("scheduled", []), trial.max_ticks, end
        )
    expected = dict(record)
    if trial.world:
        expected.pop(
            "study", None
        )  # Notebook catalog metadata never drives the solver.
    if trial.summary(legacy=record["model"].endswith("/1")) != expected:
        raise ValueError("Recomputed record differs; original notebook preserved")
    print(json.dumps({"verified": True, "ticks": end, "spikes": record["spikes"]}))


# The original notebook is an optional local data file. Only named literal
# integer lists are extracted; notebook cells never execute in ARCHIMEDES.
PROTOCOLS = {
    "sugar": (4, "neu_sugar"),
    "bitter": (23, "neu_bitter"),
    "water": (32, "neu_water"),
    "mechanosensory-ce": (50, "neu_JON_CE"),
    "mechanosensory-f": (50, "neu_JON_F"),
    "mechanosensory-d": (50, "neu_JON_D_m"),
}
PROTOCOL_SHA = "33cd73c0b4b4a291c51b7bab639c4fa28978e49e111ff0d6adbca5687addb84c"


def protocol_inputs(pack, name):
    import ast

    try:
        document = json.loads(pinned(pack / "figures.ipynb", 33229, PROTOCOL_SHA))
    except FileNotFoundError as exc:
        raise ValueError(
            "Install the pinned Shiu protocol notebook using scripts/neuro_data.py shiu-protocols in the v630 pack directory"
        ) from exc
    index, variable = PROTOCOLS[name]
    cell = document["cells"][index]
    for node in ast.parse("".join(cell["source"])).body:
        if (
            isinstance(node, ast.Assign)
            and len(node.targets) == 1
            and isinstance(node.targets[0], ast.Name)
            and node.targets[0].id == variable
        ):
            roots = ast.literal_eval(node.value)
            if (
                type(roots) == list
                and 0 < len(roots) <= 128
                and all(type(r) == int for r in roots)
            ):
                return roots
    raise ValueError("Published stimulation list unavailable")


SUGAR_REFERENCE = {
    "root": 720575940660219265,
    "trials": 30,
    "mean_hz": 67.03333333333333,
    "sd_hz": 6.708118258849693,
    "source_sha256": "93722ec03c3faa5a85790d77ed16bdd7f1e38a7c847ed0bc3af3dc2e4d0c3d34",
    "file": "results/example/sugarR_100Hz.parquet",
}


def causal(pack, ms):
    """Six seed-matched closed-loop and open-loop counterfactuals."""
    if not 1 <= ms <= 400:
        raise ValueError("Causal trials require 1–400 ms")
    rows = {}
    commands = None
    for condition in (
        "coupled",
        "no-sensory",
        "clamp-output",
        "freeze-motor",
        "motor-replay",
        "disconnect",
    ):
        trial = Trial(pack, condition, commands)
        try:
            initial = trial.obs["fly"].copy()
            previous = initial[0, :2].astype(float)
            path = 0.0
            headings = []
            for _ in range(ms):
                trial.advance(10)
                headings.append(float(trial.obs["fly"][2, 0]))
                xy = trial.obs["fly"][0, :2].astype(float)
                path += float(np.linalg.norm(xy - previous))
                previous = xy
            if condition == "coupled":
                commands = trial.motor_log.copy()
            record = trial.summary()
            for frame, heading in zip(record["samples"], headings):
                frame[7] = round(heading, 7)
            record.update(
                angular_measurement="FlyGym ZYX Euler component 0, radians",
                path_mm=path,
                xy_displacement_mm=float(np.linalg.norm(previous - initial[0, :2])),
                initial_position_mm=initial[0].tolist(),
                yaw_change_rad=float(
                    math.remainder(
                        float(trial.obs["fly"][2, 0]) - float(initial[2, 0]),
                        2 * math.pi,
                    )
                ),
                command_sha256=hashlib.sha256(
                    np.asarray(trial.motor_log, dtype="<f8").tobytes()
                ).hexdigest(),
            )
            rows[condition] = record
        finally:
            trial.sim.close()
        del trial
    return {
        "model": "archimedes-fly-loop/2",
        "dt_ms": DT,
        "seed": 0,
        "samples": "1 ms",
        "motor_replay_uses_brain": False,
        "trials": rows,
    }


def sensory(pack, name, seed):
    if not 0 <= seed < 2**32:
        raise ValueError("Seed out of range")
    roots, graph, _ = load(pack)
    ids = {int(r): i for i, r in enumerate(roots)}
    stimulated = protocol_inputs(pack, name)
    inputs = np.asarray([ids[k] for k in stimulated], dtype=int)
    readout = (
        720575940630907434 if name.startswith("mechanosensory") else 720575940660219265
    )
    brain = Brain(graph)
    rng = np.random.default_rng(seed)
    sent = 0
    for _ in range(10000):
        # A single Bernoulli draw per receptor and timestep (Brian2 PoissonInput N=1).
        brain.pulse_inputs = inputs[rng.random(len(inputs)) < 0.01]
        brain.ready[inputs] = 0
        brain.step(None, None)
        sent += len(brain.pulse_inputs)
    return {
        "source": "Shiu et al., figures.ipynb at " + REV,
        "edition": "FlyWire 630",
        "model": "ARCHIMEDES pulse LIF; independent discrete scheduling",
        "protocol": name,
        "stimulated_roots": stimulated,
        "readout_root": readout,
        "readout_name": (
            "aBN1 antennal grooming interneuron"
            if name.startswith("mechanosensory")
            else "MN9 feeding motor neuron"
        ),
        "seed": seed,
        "input_hz": 100,
        "duration_ms": 1000,
        "dt_ms": DT,
        "stimulus_pulses": sent,
        "total_spikes": int(brain.counts.sum()),
        "readout_rate_hz": int(brain.counts[ids[readout]]),
        "reference_sugar_100Hz": SUGAR_REFERENCE if name == "sugar" else None,
    }


def compare_view(results):
    import curses

    def view(sc):
        ix = 0
        cursor = -1
        keys = list(results["trials"])
        while True:
            sc.erase()
            h, w = sc.getmaxyx()

            def line(y, text):
                if 0 <= y < h - 1:
                    sc.addnstr(y, 0, text, max(0, w - 1))

            line(0, "ARCHIMEDES   /   BRAIN–BODY CAUSAL COMPARISON")
            line(2, "Six matched odor arenas   •   seed 0   •   0.1 ms timestep")
            line(
                4,
                "Condition         Neural spikes     XY path (mm)      Yaw change (rad)      Motor latency",
            )
            for i, k in enumerate(keys):
                v = results["trials"][k]
                latency = (
                    "—"
                    if v["first_motor_tick"] is None
                    else f"{v['first_motor_tick']*DT:.1f} ms"
                )
                line(
                    6 + i,
                    f"{'>' if ix==i else ' '} {k:15} {v['spikes']:9}       {v['path_mm']:9.5f}         {v['yaw_change_rad']:9.5f}         {latency}",
                )
            v = results["trials"][keys[ix]]
            frames = v["samples"]
            b = results["trials"]["coupled"]["samples"]
            frame = frames[cursor]
            base = b[cursor]
            line(14, f"Time {frame[0]*DT:.1f} ms    {'Coupled':>14}    {keys[ix]:>16}")
            for i, (k, title) in enumerate(
                [
                    (1, "Cumulative spikes"),
                    (2, "Motor command"),
                    (3, "Odor"),
                    (4, "X position (mm)"),
                    (5, "Y position (mm)"),
                ]
            ):
                line(16 + i, f"{title:20}  {base[k]:12.5f}    {frame[k]:16.5f}")
            line(
                h - 2,
                "↑/↓ trial   [ ] measurement time   Q exit    Replay arm uses stored motor commands",
            )
            sc.refresh()
            ch = sc.getch()
            if ch in (27, ord("q")):
                return
            if ch in (curses.KEY_UP, curses.KEY_DOWN):
                ix = (ix + (1 if ch == curses.KEY_DOWN else -1)) % len(keys)
            if ch in (91, 93):
                cursor = max(
                    0,
                    min(
                        len(frames) - 1,
                        (cursor % len(frames)) + (1 if ch == 93 else -1),
                    ),
                )

    curses.wrapper(view)


def export_record(record, fmt):
    frames = record.get("samples", [])
    if (
        record.get("columns") != FRAME_COLUMNS
        or not frames
        or len(frames) > 400
        or any(
            len(f) != len(FRAME_COLUMNS)
            or not all(
                type(v) in (float, int) and math.isfinite(v) and abs(v) < 1e8 for v in f
            )
            for f in frames
        )
    ):
        raise ValueError("Unsupported stored sample stream")
    if fmt == "json":
        print(json.dumps(record, allow_nan=False))
    elif fmt == "csv":
        writer = csv.writer(sys.stdout)
        writer.writerow(FRAME_COLUMNS)
        writer.writerows(frames)
    elif fmt == "markdown":
        seed = record.get("seed", 0)
        if type(seed) != int or not 0 <= seed < 2**32:
            raise ValueError("Invalid recorded seed")
        interval = world.number(record.get("recording_interval_ms", 1), DT, 10000)
        print(
            f"# Embodied fly experiment\n\nFlyWire 630, seed {seed}, {frames[-1][0]*DT:.1f} ms. Samples every {interval} ms.\n\n| Time (ms) | Spikes | Motor command | Odor |\n|---:|---:|---:|---:|"
        )
        for row in frames:
            print(f"| {row[0]*DT:.1f} | {int(row[1])} | {row[2]:.5f} | {row[3]:.5f} |")
    else:
        pts = [
            (50 + i * 680 / max(1, len(frames) - 1), 200 - 130 * r[2])
            for i, r in enumerate(frames)
        ]
        title = f"Recorded motor command, 0–{frames[-1][0]*DT:.1f} ms"
        if fmt == "svg":
            coord = " ".join(f"{x:.2f},{y:.2f}" for x, y in pts)
            print(
                f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 760 240"><rect width="760" height="240" fill="#101210"/><text x="45" y="25" fill="#e7dfc9">{title}</text><polyline points="{coord}" fill="none" stroke="#a4b08f" stroke-width="2"/></svg>'
            )
        else:
            from PIL import Image, ImageDraw

            im = Image.new("RGB", (760, 240), "#101210")
            d = ImageDraw.Draw(im)
            d.text((45, 12), title, fill="#e7dfc9")
            if len(pts) > 1:
                d.line(pts, fill="#a4b08f", width=2)
            im.save(sys.stdout.buffer, format="PNG")


def sensory_view(pack):
    import curses

    def view(sc):
        populations = {name: protocol_inputs(pack, name) for name in PROTOCOLS}
        modes = list(populations)
        i = 0
        seed = 0
        result = None
        while True:
            h, w = sc.getmaxyx()
            sc.erase()
            lines = [
                "ARCHIMEDES   /   SENSORY PHYSIOLOGY",
                "Shiu et al.   •   FlyWire v630   •   one-second neural trial",
                "",
                f"Protocol    {modes[i]}     {len(populations[modes[i]])} source neurons",
                f"Stimulus    Independent 100 Hz Bernoulli inputs at 0.1 ms    Seed {seed}",
            ]
            if result:
                lines.extend(
                    [
                        "",
                        f"Readout     {result['readout_name']}    {result['readout_root']}",
                        f"Response    {result['readout_rate_hz']} Hz",
                        f"Network     {result['total_spikes']:,} threshold events from {result['stimulus_pulses']:,} input pulses",
                    ]
                )
                if result["reference_sugar_100Hz"]:
                    lines.append(
                        "Published example    MN9 mean 67.03 Hz    SD 6.71 Hz    30 trials"
                    )
            lines += [
                "",
                "Source root IDs",
                *[str(k) for k in populations[modes[i]][:5]],
                "",
                "←/→ protocol    +/- seed    Enter run    Q exit",
            ]
            for y, v in enumerate(lines[: max(0, h - 1)]):
                sc.addnstr(y, 0, v, max(0, w - 1))
            sc.refresh()
            key = sc.getch()
            if key in (27, ord("q")):
                return
            if key in (curses.KEY_LEFT, curses.KEY_RIGHT):
                i = (i + (1 if key == curses.KEY_RIGHT else -1)) % len(modes)
                result = None
            if key in (ord("+"), ord("-")):
                seed = max(0, min(999, seed + (1 if key == ord("+") else -1)))
                result = None
            if key in (10, 13):
                sc.addnstr(6, 0, "Computing 10,000 model steps…", max(0, w - 1))
                sc.refresh()
                result = sensory(pack, modes[i], seed)

    curses.wrapper(view)


def main():
    if len(sys.argv) == 2:
        world.cli(
            Path(sys.argv[1]), ["organism", "workbench", "1000"], sys.modules[__name__]
        )
        return
    if sys.argv[2:3] == ["plasticity"]:
        parser = argparse.ArgumentParser(prog="archimedes neuro fly plasticity")
        parser.add_argument("rule", choices=("hebb", "stdp"))
        parser.add_argument("offset_ms", type=int)
        parser.add_argument("pairs", type=int)
        p = parser.parse_args(sys.argv[3:])
        print(json.dumps(world.plasticity(p.rule, p.offset_ms, p.pairs)))
        return
    if len(sys.argv) > 2 and sys.argv[2] in world.COMMANDS:
        world.cli(Path(sys.argv[1]), sys.argv[2:], sys.modules[__name__])
        return
    if (
        len(sys.argv) == 4
        and sys.argv[2] == "export"
        and sys.argv[3] in ("json", "csv", "markdown", "png", "svg")
    ):
        with Path(os.environ["ARCHIMEDES_FLY_RECEIPT"]).open("rb") as f:
            raw = f.read(262145)
        if len(raw) > 262144:
            raise ValueError("Receipt limit")
        export_record(json.loads(raw), sys.argv[3])
        return
    if len(sys.argv) >= 3 and sys.argv[2] == "overlay":
        parser = argparse.ArgumentParser()
        parser.add_argument("pack", type=Path)
        parser.add_argument("mode")
        parser.add_argument("recipe", type=Path)
        a = parser.parse_args()
        spec = world.read(a.recipe, 65536)
        end = spec["ticks"]
        actions = spec["actions"]
        if (
            type(end) != int
            or not 0 <= end <= MAX_STEPS
            or not isinstance(actions, list)
            or len(actions) > 128
        ):
            raise ValueError("Invalid overlay bounds")
        trial = Trial(a.pack)
        try:
            for tick, op, value in actions:
                if type(tick) != int or not trial.brain.t <= tick <= end:
                    raise ValueError("Invalid action time")
                trial.advance(tick - trial.brain.t)
                trial.overlay(op, value)
                trial.actions.append([tick, op, value])
            trial.advance(end - trial.brain.t)
            save_receipt(trial)
            print(json.dumps(trial.summary(), allow_nan=False))
        finally:
            trial.sim.close()
        return
    parser = argparse.ArgumentParser()
    parser.add_argument("pack", type=Path)
    parser.add_argument(
        "mode",
        choices=[
            "view",
            "run",
            "capture",
            "replay",
            "playback",
            "habitat",
            "compare",
            "sensory",
            "causal",
            *PROTOCOLS,
            "inspect",
        ],
        default="view",
        nargs="?",
    )
    parser.add_argument("milliseconds", type=int, nargs="?", default=60)
    parser.add_argument("clamp", type=int, nargs="?", choices=list(SKELETONS))
    args = parser.parse_args()
    if args.mode == "sensory":
        sensory_view(args.pack)
        return
    if args.mode in PROTOCOLS:
        print(json.dumps(sensory(args.pack, args.mode, args.milliseconds)))
        return
    if args.mode == "compare":
        compare_view(causal(args.pack, args.milliseconds))
        return
    if args.mode == "causal":
        print(json.dumps(causal(args.pack, args.milliseconds), allow_nan=False))
        return
    if args.mode == "playback":
        path = Path(os.environ["ARCHIMEDES_FLY_RECEIPT"])
        with path.open("rb") as stream:
            raw = stream.read(262145)
        if len(raw) > 262144:
            raise ValueError("Notebook receipt exceeds limit")
        playback(json.loads(raw))
        return
    if args.mode == "inspect":
        inspect_root(args.pack, args.milliseconds)
        return
    if not 0 <= args.milliseconds <= 400:
        parser.error("Duration must be 0–400 ms")
    condition = "habitat" if args.mode == "habitat" else "coupled"
    if args.mode == "replay":
        with Path(os.environ["ARCHIMEDES_FLY_RECEIPT"]).open("rb") as f:
            raw = f.read(262145)
        if len(raw) > 262144:
            raise ValueError("Receipt size limit")
        condition = json.loads(raw).get("condition", "coupled")
        if condition not in ("habitat", "coupled"):
            raise ValueError("Unsupported notebook condition")
    if args.mode == "replay" and json.loads(raw).get("model") in world.HABITAT_MODELS:
        rec = json.loads(raw)
        trial = Trial(
            args.pack,
            condition,
            habitat_spec=rec["habitat"],
            duration_ms=world.duration(rec["max_ticks"]),
            seed=rec["seed"],
            habitat_model=rec["model"],
        )
    else:
        trial = Trial(args.pack, condition)
    try:
        if args.clamp:
            trial.silence = trial.ids[list(SKELETONS).index(args.clamp)]
            trial.actions.append([0, "clamp", args.clamp])
        if args.mode in ("view", "habitat"):
            interactive(trial)
        elif args.mode == "replay":
            reproduce(trial)
        else:
            trial.advance(args.milliseconds * 10)
            if args.mode == "capture":
                save_receipt(trial)
            print(json.dumps(trial.summary(), indent=2))
    finally:
        trial.sim.close()


if __name__ == "__main__":
    main()
