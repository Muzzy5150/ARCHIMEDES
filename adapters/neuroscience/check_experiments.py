"""Optional offline checks on the installed development packs and archived model data."""

import argparse
import json
from pathlib import Path
import numpy as np
from fly import Trial, apply_history, causal, Lens, skeleton, sensory, SUGAR_REFERENCE
from adult_worm import load, experiment
from glif_cell import trials


def compare_sugar(pack, reference):
    """Compare independent one-second trial distributions at the published MN9 root."""
    import pyarrow.parquet as pq
    from scipy.stats import ttest_ind
    import io
    from pack_io import pinned

    raw = pinned(reference, 2_000_000, SUGAR_REFERENCE["source_sha256"])
    table = pq.read_table(
        io.BytesIO(raw),
        columns=["trial"],
        filters=[("flywire_id", "=", SUGAR_REFERENCE["root"])],
    )
    runs = table["trial"].to_numpy()
    assert len(runs) and np.all((runs >= 0) & (runs < 30))
    published = np.bincount(runs, minlength=30)
    observed = [sensory(pack, "sugar", seed)["readout_rate_hz"] for seed in range(30)]
    ci = ttest_ind(observed, published, equal_var=False).confidence_interval()
    return {
        "source_sha256": SUGAR_REFERENCE["source_sha256"],
        "observed_hz": observed,
        "published_hz": published.tolist(),
        "observed_sample_sd_hz": float(np.std(observed, ddof=1)),
        "published_sample_sd_hz": float(np.std(published, ddof=1)),
        "welch_mean_difference_ci95_hz": list(ci),
    }


def main():
    p = argparse.ArgumentParser()
    p.add_argument("packs", type=Path)
    p.add_argument("--dev1-receipt", type=Path)
    p.add_argument("--allen-sdk", action="store_true")
    p.add_argument(
        "--published-sugar",
        type=Path,
        help="Run 30 one-second trials against the pinned example Parquet",
    )
    args = p.parse_args()
    if args.published_sugar:
        print(
            json.dumps(compare_sugar(args.packs / "flywire630", args.published_sugar))
        )
        return
    pack = args.packs / "flywire630"
    fly = Trial(pack)
    try:
        for row in fly.atlas.cells:
            i = fly.atlas.roots[int(row["root"])]
            xyz, edges = fly.atlas.cell(i)
            assert (len(xyz), len(edges)) == (row["vertices"], row["edges"])
        for group in range(len(fly.atlas.groups)):
            lens = Lens()
            lens.group = group
            lens.draw(fly, 0.8, 520, 360)
        if args.dev1_receipt:
            r = json.loads(args.dev1_receipt.read_text())
            apply_history(fly, r["interventions"], r["ticks"])
            fly.advance(r["ticks"] - fly.brain.t)
            assert fly.summary(legacy=True) == r
    finally:
        fly.sim.close()
    for malformed in (bytes(8), b"\xff" * 8):
        try:
            skeleton(malformed)
        except ValueError:
            pass
        else:
            raise AssertionError("Unexpected skeleton accepted")
    table = causal(pack, 100)["trials"]
    base = table["coupled"]
    replay = table["motor-replay"]
    assert replay["spikes"] == 0 and replay["command_sha256"] == base["command_sha256"]
    assert np.array_equal(
        np.array(base["samples"])[:, 4:8], np.array(replay["samples"])[:, 4:8]
    )
    assert (
        len(
            {
                table[k]["command_sha256"]
                for k in ("no-sensory", "freeze-motor", "clamp-output", "disconnect")
            }
        )
        == 1
    )
    cells, chemical, gap = load(args.packs / "worm-adult/cook-herm.json")
    assert np.count_nonzero(chemical) == 4879 and np.count_nonzero(gap) == 2883
    control = experiment(cells, gap, None)
    silenced = experiment(cells, gap, "ALML")
    assert (
        np.isfinite(control).all()
        and np.max(control) > 0
        and np.max(np.abs(silenced)) == 0
    )
    print("Atlas, bounded imports, six causal arms and graded touch controls passed.")
    if args.allen_sdk:
        from allensdk.model.glif.glif_neuron import GlifNeuron

        for species in ("mouse", "human"):
            path = args.packs / "glif"
            cfg = json.loads((path / (species + "-config.json")).read_text())
            for row, _, _, sim, stim in trials(path, species):
                v = (
                    np.asarray(GlifNeuron.from_dict(cfg).run(stim)["voltage"])
                    + cfg["El_reference"]
                )
                assert np.array_equal(np.isnan(sim), np.isnan(v))
                err = np.nanmax(np.abs(sim - v)) * 1000
                assert err < 1e-9
                print(species, row["sweep"], f"{err:.4g} mV")


if __name__ == "__main__":
    main()
