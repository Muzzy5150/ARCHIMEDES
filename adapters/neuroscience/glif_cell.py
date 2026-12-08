"""Same-specimen GLIF1 and recorded current-clamp comparisons, in SI internally."""

import argparse
import curses
from pack_io import pinned
import json
from pathlib import Path
import numpy as np

DIGESTS = {
    "human-60.bin": "ca1e4ab056301a7214f4aec5c4dc896451180fd176278fd5c508e60d89c8cd98",
    "human-sweeps.json": "17462326f3b5f50165a5c7bdc4cb14bd2beda8689fa22d4f2606507a8548d4c6",
    "mouse-35.bin": "c7070826543ab0469d12044e08c8b8a1f85eba9b564a12b493f7dbe1b4177c41",
    "mouse-45.bin": "ce006811aab6b40612eab9a1f3f269961b5fb6e48bbf38d39effe3a17dc0c8fc",
    "human-config.json": "dd3611b8046be5427f04573d92c5e1edce65b3334ded958fe637acd7229d3839",
    "mouse-43.bin": "f7054f9b5e4a9809c8f1f51ab4bb0b5ddc020277b4db4324c621dba1b6253154",
    "mouse.swc": "1c494b9b43e99e0325918aefa0d93e116873f839483ebd176af74036c7f517e5",
    "mouse-config.json": "4fea99303cded7db9e2a3137bf79b0b359d3c2d9d0717f707c9efe88275a9129",
    "mouse-49.bin": "b4dbd07f7983faf004ea49b5d8e4829f1675257c7444870e6bfceaa7b88f3b0c",
    "human.swc": "85a7526cce5b0495fd237c8842965446b04fd87735581ed94a02582f64801c0b",
    "mouse-38.bin": "d5e8600755e25c84f37df245165742f070c6dcafe48cdfeddbfee26af944cb42",
    "human-42.bin": "4ed370742eade54b7adbf21c434790b9126028a06f4e87d7fd3203eb6389f2d8",
    "mouse-sweeps.json": "df98b1e7943afc83b7e25eccdbd8949766282022aa32941c7129fdb350cd98c0",
    "human-53.bin": "8ac49662bbe4841b2f6f9667455c89db8dfbb4e0671c72e40d71e143a8652079",
    "human-45.bin": "326bba75cbed8b7952e2a766d3e12c85aef98584f4aa23e3eb5dc0ca2497b0e3",
    "human-51.bin": "552ca363632063106b1b281a56aae9add3e43550c550582e7e9afc13b01e6410",
}
SPECIMENS = {"human": (571427524, 573430216), "mouse": (515524026, 516421835)}


def read(directory, name, limit):
    return pinned(directory / name, limit, DIGESTS[name])


def simulate(p, stim):
    v = p["init_voltage"]
    out = np.full(len(stim), np.nan)
    spikes = []
    i = 0
    cap = p["C"] * p["coeffs"]["C"]
    g = p["coeffs"]["G"] / p["R_input"]
    thresh = p["th_inf"] * p["coeffs"]["th_inf"]
    while i < len(stim):
        v += p["dt"] * (stim[i] - g * (v - p["El"])) / cap
        if v > thresh:
            spikes.append(i)
            i += p["spike_cut_length"]
            v = 0.0
        if i < len(stim):
            out[i] = v
        i += 1
    return out, np.asarray(spikes, dtype=int)


def trials(pack, species):
    p = json.loads(read(pack, species + "-config.json", 10000))
    read(pack, species + ".swc", 2_000_000)
    rows = json.loads(read(pack, species + "-sweeps.json", 5000))
    result = []
    for row in rows:
        raw = np.frombuffer(read(pack, row["file"], 2_000_000), "<f8").reshape(-1, 2)
        rate = row["rate_hz"]
        dt = p["dt"]
        times = np.arange(round(len(raw) / rate / dt)) * dt
        t = np.arange(len(raw)) / rate
        stimulus = np.interp(times, t, raw[:, 0])
        recorded = np.interp(times, t, raw[:, 1])
        v, spikes = simulate(p, stimulus)
        v += p["El_reference"]
        # Threshold is a stated AP detection rule, independent of the GLIF threshold.
        observed = np.flatnonzero((raw[:-1, 1] < -0.02) & (raw[1:, 1] >= -0.02)) + 1
        on = row["pulse_start"] / rate
        end = on + row["pulse_samples"] / rate
        ap = observed[(observed / rate >= on) & (observed / rate < end)]
        predicted = spikes[(times[spikes] >= on) & (times[spikes] < end)]
        result.append(
            (
                dict(
                    **row,
                    observed_count=len(ap),
                    model_count=len(predicted),
                    measured_spike_ms=(1000 * ap / rate).tolist(),
                    model_spike_ms=(1000 * times[predicted]).tolist(),
                    observed_hz=len(ap) / (end - on),
                    simulated_hz=len(predicted) / (end - on),
                    subthreshold_rmse_mV=float(
                        np.sqrt(np.nanmean((v - recorded) ** 2)) * 1000
                    ),
                ),
                times,
                recorded,
                v,
                stimulus,
            )
        )
    return result


def ui(sc, data, species, xyz):
    morph = False
    angle = 0.0
    idx = 2
    zoom = False
    while True:
        r, t, a, b, stim = data[idx]
        h, w = sc.getmaxyx()
        sc.erase()

        def line(y, text):
            if y < h - 1:
                sc.addnstr(y, 0, text, max(0, w - 1))

        line(0, "ARCHIMEDES   /   CELLULAR ELECTROPHYSIOLOGY")
        line(
            1,
            f"Allen {species} specimen {SPECIMENS[species][0]}   GLIF1 model {SPECIMENS[species][1]}   Sweep {r['sweep']}",
        )
        line(
            3,
            f"Long square {r['amplitude_pA']:.1f} pA    recorded {r['observed_hz']:.1f} Hz    simulated {r['simulated_hz']:.1f} Hz",
        )
        if morph and w >= 20 and h >= 12:
            x, y, z = xyz.T
            u = x * np.cos(angle) + z * np.sin(angle)
            scale = min((w - 4) / max(np.ptp(u), 1), 2 * (h - 8) / max(np.ptp(y), 1))
            px = np.clip(
                ((u - (u.max() + u.min()) / 2) * scale + w / 2).astype(int), 0, w - 2
            )
            py = np.clip(
                ((y - (y.max() + y.min()) / 2) * scale / 2 + h / 2).astype(int),
                4,
                h - 4,
            )
            for row, col in set(zip(py, px)):
                sc.addch(int(row), int(col), "·")
            line(
                h - 2,
                f"{len(xyz)} SWC samples    A/D rotate    M return to traces    Q exit",
            )
            sc.refresh()
            key = sc.getch()
            if key in (27, ord("q")):
                return
            if key == ord("m"):
                morph = False
            if key in (ord("a"), ord("d")):
                angle += 0.15 if key == ord("d") else -0.15
            continue
        mask = (t >= 0.08) & (t < 0.23) if zoom else t >= 0
        for j, (title, arr, mark) in enumerate(
            [
                ("Recorded membrane potential", a, "•"),
                ("Simulated GLIF1 potential, spike intervals omitted", b, "·"),
            ]
        ):
            base = 5 + j * max(4, (h - 9) // 2)
            height = max(2, (h - 11) // 2)
            line(base, title + "   −90…+40 mV")
            if w < 10 or base + height >= h - 2:
                continue
            values = arr[mask] * 1000
            for x, chunk in enumerate(np.array_split(values, w - 2)):
                finite = chunk[np.isfinite(chunk)]
                if not len(finite):
                    continue
                ends = np.clip(
                    (40 - np.array([finite.max(), finite.min()])) / 130 * (height - 1),
                    0,
                    height - 1,
                ).astype(int)
                for y in range(ends[0], ends[1] + 1):
                    sc.addstr(base + 1 + y, x, mark)
        line(
            h - 2,
            "←/→ current sweep    Z onset detail    M same-cell anatomy    Q return    Measured AP criterion: −20 mV rising crossing",
        )
        sc.refresh()
        key = sc.getch()
        if key in [ord("q"), 27]:
            return
        if key in (curses.KEY_RIGHT, curses.KEY_LEFT):
            idx = (idx + (1 if key == curses.KEY_RIGHT else -1)) % len(data)
        if key == ord("m"):
            morph = True
        if key == ord("z"):
            zoom = not zoom


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("pack", type=Path)
    parser.add_argument("species", choices=SPECIMENS)
    parser.add_argument(
        "mode", nargs="?", choices=["view", "info", "csv"], default="view"
    )
    a = parser.parse_args()
    result = trials(a.pack, a.species)
    if a.mode == "view":
        import io

        xyz = np.loadtxt(
            io.BytesIO(read(a.pack, a.species + ".swc", 2_000_000)), usecols=(2, 3, 4)
        )
        curses.wrapper(ui, result, a.species, xyz)
    elif a.mode == "info":
        print(
            json.dumps(
                dict(
                    specimen=SPECIMENS[a.species][0],
                    model=SPECIMENS[a.species][1],
                    protocol="Allen long-square current clamp",
                    sweeps=[r[0] for r in result],
                )
            )
        )
    else:
        import csv, sys

        w = csv.writer(sys.stdout)
        w.writerow(["sweep", "time_s", "injected_A", "recorded_V", "simulated_V"])
        for row, t, v, sim, current in result:
            w.writerows(
                (row["sweep"], ti, ci, vi, si if np.isfinite(si) else "")
                for ti, ci, vi, si in zip(t, current, v, sim)
            )


if __name__ == "__main__":
    main()
