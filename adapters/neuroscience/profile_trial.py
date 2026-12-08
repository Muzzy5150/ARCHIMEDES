"""Measure computation on the local operator's machine, excluding terminal presentation."""

import argparse
import json
import time
from pathlib import Path
from fly import Trial

parser = argparse.ArgumentParser()
parser.add_argument("pack", type=Path)
args = parser.parse_args()
begin = time.perf_counter()
trial = Trial(args.pack)
loaded = time.perf_counter()
try:
    trial.advance(600)
    end = time.perf_counter()
    print(
        json.dumps(
            {
                "setup_seconds": loaded - begin,
                "coupled_steps": 600,
                "simulation_seconds": end - loaded,
                "steps_per_wall_second": 600 / (end - loaded),
                "simulated_ms": trial.brain.t * 0.1,
                "spikes": int(trial.brain.counts.sum()),
            }
        )
    )
finally:
    trial.sim.close()
