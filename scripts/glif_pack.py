"""Extract identified long-square sweeps on their measured timebase. Requires h5py."""

import json
from pathlib import Path
import h5py
import numpy as np


def build(stage, dest):
    for species in ("mouse", "human"):
        model = json.loads((stage / (species + "-config.json")).read_text())
        (dest / (species + "-config.json")).write_text(json.dumps(model))
        (stage / (species + ".swc")).replace(dest / (species + ".swc"))
        with h5py.File(stage / (species + ".nwb"), "r") as f:
            sweeps = []
            for key, g in f["acquisition/timeseries"].items():
                if g["aibs_stimulus_name"][()] != b"Long Square":
                    continue
                pa = float(g["aibs_stimulus_amplitude_pa"][()])
                if pa > 0:
                    sweeps.append((pa, int(key.split("_")[1]), key))
            sweeps.sort()
            chosen = [sweeps[i] for i in np.linspace(0, len(sweeps) - 1, 5, dtype=int)]
            index = []
            for pa, sweep, key in chosen:
                a = f["acquisition/timeseries"][key]
                b = f["stimulus/presentation"][key]
                rate = float(b["starting_time"].attrs["rate"])
                if (
                    a["data"].attrs["unit"] != b"Volts"
                    or b["data"].attrs["unit"] != b"Amps"
                    or not 1000 <= rate <= 100000
                    or a["data"].size > 1000000
                ):
                    raise ValueError("Unsupported NWB units or sampling")
                current = np.asarray(b["data"], float) * b["data"].attrs["conversion"]
                measured = np.asarray(a["data"], float) * a["data"].attrs["conversion"]
                active = np.flatnonzero(
                    np.isclose(current * 1e12, pa, atol=0.1, rtol=0)
                )
                groups = np.split(active, np.flatnonzero(np.diff(active) > 1) + 1)
                pulse = max(groups, key=len)
                if not 0.95 < len(pulse) / rate < 1.05:
                    raise ValueError("Expected one-second stimulus")
                start = int(pulse[0]) - int(rate * 0.1)
                end = int(pulse[-1]) + 1 + int(rate * 0.1)
                if start < 0 or end > len(measured):
                    raise ValueError("Incomplete sweep window")
                name = f"{species}-{sweep}.bin"
                np.column_stack((current[start:end], measured[start:end])).astype(
                    "<f8"
                ).tofile(dest / name)
                index.append(
                    dict(
                        sweep=sweep,
                        amplitude_pA=pa,
                        rate_hz=rate,
                        first_sample=start,
                        pulse_start=int(pulse[0]) - start,
                        pulse_samples=len(pulse),
                        file=name,
                    )
                )
            (dest / (species + "-sweeps.json")).write_text(json.dumps(index))
