"""Run a bounded, seed-matched comparison of the published v630 model and engineered gait."""

import argparse
import json
from pathlib import Path
import statistics
import fly
import fly_world as world


def compare(pack, ms):
    modes = (
        "coupled",
        "controller-only",
        "deprived",
        "freeze-motor",
        "motor-replay",
        "outgoing",
        "incoming",
        "isolated",
        "suppressed",
    )
    rows = []
    for seed in (0, 17):
        commands = []
        for mode in modes:
            trial = world.new_trial(fly, pack, world.DEFAULT, ms, seed, "control")
            try:
                if mode in ("controller-only", "freeze-motor"):
                    trial.controller_mode = mode
                elif mode == "deprived":
                    trial.sensory_enabled = False
                elif mode == "motor-replay":
                    trial.condition, trial.commands = mode, commands
                elif mode != "coupled":
                    trial.overlay(mode, [int(trial.roots[trial.ids[0]])])
                motor_sum = 0.0
                for _ in range(ms * 10):
                    trial.advance(1)
                    motor_sum += trial.action
                    if mode == "coupled":
                        commands.append(trial.action)
                summary = trial.summary()
                rows.append(
                    dict(
                        seed=seed,
                        condition=mode,
                        duration_ms=ms,
                        spikes=summary["spikes"],
                        population_spikes_per_s=summary["spikes"] * 1000 / ms,
                        mean_motor=motor_sum / (ms * 10),
                        distance_mm=trial.path_mm,
                        turn_rad=trial.turn_rad,
                        first_motor_tick=trial.first_motor_tick,
                        digest=world.signature(trial),
                    )
                )
            finally:
                trial.sim.close()
    stats = {}
    for mode in modes:
        pair = [r for r in rows if r["condition"] == mode]
        stats[mode] = {
            k: dict(
                mean=statistics.mean(r[k] for r in pair),
                sample_sd=statistics.stdev(r[k] for r in pair),
            )
            for k in (
                "spikes",
                "population_spikes_per_s",
                "mean_motor",
                "distance_mm",
                "turn_rad",
            )
        }
    return dict(
        model=world.CURRENT_MODEL,
        dt_ms=fly.DT,
        source_sha256=fly.FILES,
        trials=rows,
        statistics=stats,
    )


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("pack", type=Path)
    p.add_argument("--ms", type=int, default=150)
    args = p.parse_args()
    if not 1 <= args.ms <= 400:
        p.error("Use 1–400 ms per trial")
    print(json.dumps(compare(args.pack, args.ms), allow_nan=False, indent=2))
