# Experimental Neuroscience · 1.1.0-dev.2

## Start at the fly

Run `archimedes neuro fly habitat` in Ghostty. The left view opens on ten antennal-lobe reconstructions registered to the FlyWire neuropil surfaces. The right view shows the live FlyGym body. Space advances both clocks. A period advances one 0.1 ms tick. V changes steps per frame. The status line gives biological time, elapsed wall time and time spent advancing the simulation.

| Task | Controls |
|---|---|
| Explore anatomy | G advances through 16 Codex connectivity groups. N selects the next reconstruction. I isolates it. M marks or unmarks up to six additional cells. B switches between the regional atlas, whole-brain landmarks and the original six-cell circuit. Slash accepts a decimal root ID. |
| Change perspective | A/D orbit the brain. Drag to orbit, right-drag to pan and scroll to zoom in the regional view. The body has a separate free camera with the same mouse gestures. C returns to preset body cameras. F cycles split and full views. |
| Inspect evidence | T switches predicted neurotransmitter, class and recent model activity. O toggles projected template-surface edges. Z selects a 20 µm slab about the region's center in specimen Z. L draws outgoing connections to other visible roots. These lines join reconstruction centroids. |
| Change the experiment | 1/2 move the odor target. E enables or disables modeled sensory input. H places, moves or removes a physical barrier in the habitat preset. J toggles a lamp. X clamps the selected cell, K sends a single pulse, and 4 toggles 20 pA into an assumed 20 pF. S increases the engineered sensory drive. |
| Branch and record | U undoes an intervention, Y redoes it, and 0 clears interventions. Each rebuilds from the same start. P scrubs the current recording. W saves a new notebook entry and returns. |

The atlas contributes **160 skeletons, 313,999 vertices and 313,839 edges**. The six previously verified skeletons bring the detailed total to **166**. The overview has one review coordinate per modeled cell. The optional 1.08 MB archive contains 78 registered surface meshes. Regional views load the relevant surfaces on demand. The renderer caches up to 16 skeletons and eight regional surface sets. The model graph has 127,400 neurons and 14,687,178 directed pairs.

Neuropil group labels describe connection distributions. The template surfaces approximate anatomical boundaries. The skeletons supply centerlines and source radii. This viewer draws centerlines. A review coordinate can lie anywhere on a cell. Compartment polarity, soma positions and individual synapse coordinates remain unverified for this atlas. Color by class uses the pinned Codex class field. Scale bars use physical micrometres. [Regional source inventory](../content/flywire630-atlas.json) · [FlyWire reconstruction methods](https://www.nature.com/articles/s41586-024-07558-y)

## Separate neural activity from locomotion

Run `archimedes neuro fly compare 100` for the interactive control table or `archimedes neuro fly causal 100` for its JSON. Each arm starts at the same pose and seed. The reference arm uses the odor-driven sugar input, readout neuron and bilateral stepping controller from dev.1. The other arms disable sensory transduction, clamp the readout, freeze the motor amplitude at 0.2, replay the exact motor commands with neural simulation off, or disable the source→readout edge. The table reports 1 ms sampled planar path length and yaw change. The stored trajectory, commands and onset tick permit direct comparisons.

The body controller supplies coordinated stepping, including locomotion at the baseline command of 0.2. Simulated spikes modulate an engineered scalar command. The odor-to-sugar transformation and the readout-to-gait transformation are explicit experimental choices. The habitat lamp affects illumination. It has no modeled retinal pathway. [FlyGym](https://github.com/NeLy-EPFL/flygym) · [NeuroMechFly 2](https://doi.org/10.1038/s41592-024-02497-y)

## Stimulation and intervention recipes

`archimedes neuro fly sensory` runs six published source populations with a selectable random seed. All trials use one second of 100 Hz independent receptor drive. The input is sampled each 0.1 ms. Sugar, water and bitter use MN9 as the feeding readout. Three Johnston's organ groups use aBN1 as the grooming readout. The workstation retains its discrete event ordering. Output agreement with the published 30-trial sugar example is a statistical comparison. The paired odor-arena experiments use a separate deterministic input. [Shiu et al.](https://doi.org/10.1038/s41586-024-07763-9) · [Source root lists](https://github.com/philshiu/Drosophila_brain_model/blob/91bdd1e7dcf193f3e7ca5a8933497fcef63b7960/figures.ipynb) · [Published spike output](https://github.com/philshiu/Drosophila_brain_model/blob/91bdd1e7dcf193f3e7ca5a8933497fcef63b7960/results/example/sugarR_100Hz.parquet)

```sh
archimedes neuro fly sugar 0
archimedes neuro fly mechanosensory-ce 0
archimedes neuro fly overlay trial.json
```

The final numeric argument to a named sensory protocol is its seed. An overlay recipe has a duration in ticks and a time-ordered list of changes. This example halves one signed edge, changes its delay to 0.6 ms, injects current and reversibly silences a cell.

```json
{
  "ticks": 400,
  "actions": [
    [0, "edge", [720575940617937543, 720575940623210445, 0.5, 6]],
    [0, "current", [720575940617937543, 20, 20]],
    [20, "pulse", [720575940623210445]],
    [80, "ablate", [720575940623210445]],
    [150, "ablate", []],
    [200, "current", [720575940617937543, 0, 20]]
  ]
}
```

Each edge change uses the source root, destination root, gain and delay in ticks. A gain of zero disables delivery. A gain of one and delay of 18 restore source behavior. A pulse or ablation accepts a group of up to 64 roots. The ablation list replaces the previous list. Current entries use pA and pF. Pending edge deliveries keep the gain and delay assigned at emission. Overlays operate in memory. Each new recipe capture preserves the prior notebook entry.

## Record, inspect and reproduce

```sh
archimedes neuro fly capture 100
archimedes neuro fly playback 1
archimedes neuro fly replay 1
archimedes neuro fly export 1 csv > samples.csv
archimedes neuro fly export 1 svg > motor-command.svg
```

Replace 1 with the notebook ID. Playback reads the stored samples and renders a dorsal schematic from the recorded thorax and six leg-tip positions. Use brackets to scrub. Replay creates a fresh simulation and checks its outputs against the receipt. Export supports JSON, CSV, PNG, SVG and Markdown. Samples carry both clocks through their common tick, cumulative spikes, six focal voltages, sensory intensity, motor command, body position, yaw, contact count and foot positions. The live activity strip shows the selected neuron's voltage, sensory and motor histories and spike raster. The regional rate averages the displayed region's sampled cells over the trial. Receipts retain the most recent 256 spike events, up to 400 one-millisecond frames and a maximum of 128 intervention records.

## Adult worm and mammalian experiments

`archimedes neuro adult-worm` opens the published Cook adult hermaphrodite table with 473 labeled nodes, including muscles and other non-neuronal cells. It contains 4,879 nonzero chemical entries and 2,883 electrical matrix entries. Use slash to find a cell, Tab to change direction or connection class, and X to clamp the selected cell. M opens the independently acquired Witvliet Dataset 8 morphology where the name matches. There are 198 shared names with 142,019 source coordinate samples. A/D rotate the projection. The datasets represent distinct specimens.

`archimedes neuro adult-worm touch ALML` compares a virtual 100 ms ALML pulse with the clamped condition. This passive, graded model uses a 20 ms time constant and symmetric electrical conductance proportional to the average of the two directed gap weights. Chemical polarity is unspecified and chemical inputs are excluded from the dynamics. Outputs are deviations above model rest. Whole-worm behavior, muscle mechanics and c302 conductance-model equivalence remain unvalidated. [Cook et al.](https://doi.org/10.1038/s41586-019-1352-7) · [Source table](https://github.com/openworm/ConnectomeToolbox/tree/ffe570268b7cffb9329cd009a1bb37d60db2d465) · [OpenWorm c302 models](https://github.com/openworm/c302)

`archimedes neuro cell mouse` and `archimedes neuro cell human` compare five actual long-square current-clamp sweeps per specimen with its Allen GLIF1 model. Left/right select a current level. Z magnifies stimulus onset and M opens the same specimen's reconstructed SWC point cloud. Mouse specimen 515524026 has 2,643 morphology samples and model 516421835. Human specimen 571427524 has 29,538 samples and model 573430216. The membrane equations are point-neuron models. Geometry is an anatomical companion. Measured spikes use rising −20 mV crossings within the stimulus window. The model omits the action-potential waveform during each spike cut. `info` provides the frequency–current table and spike times. `csv` exports current and measured and modeled voltages. [Allen GLIF methods](https://alleninstitute.github.io/AllenSDK/glif_models.html)

## Optional data and verification

Use the extracted archive as your local prefix and install the optional dependencies as described in the [laboratory guide](NEUROSCIENCE.md). Run these explicit acquisition commands only for the packs you need.

```sh
python3.11 scripts/neuro_data.py fly-atlas "$prefix/packs/flywire630"
python3.11 scripts/neuro_data.py worm-adult "$prefix/packs/worm-adult"
python3.11 scripts/neuro_data.py glif "$prefix/packs/glif"
```

Preparing GLIF packs requires NumPy and h5py in the acquisition environment. The optional fly runtime already provides NumPy. The installer checks free space and file digests. All experiments and notebook replays use local files after installation. The regional pack downloads 7,535,976 bytes of skeletons plus 1,081,524 bytes of neuropil meshes. A whole-brain skeleton installation was not attempted.

| Source | Local usage and rights review |
|---|---|
| FlyWire v630, Codex, MaleCNS | Versioned operator-acquired data. The Shiu implementation carries MIT terms. Cell and surface data retain upstream attribution. Rights to redistribute these exact inputs remain unresolved. |
| Neuropil surfaces | The pinned fafbseg repository uses GPL-3.0. Upstream mesh rights are tracked separately. No mesh files are bundled in Git. |
| Cook / Witvliet | ConnectomeToolbox and c302 code carry MIT terms. Cook's publication tables and Witvliet's actual GitHub JSON require their own rights determinations. |
| FlyGym / MuJoCo / Brian2 | The installed FlyGym and MuJoCo releases declare Apache-2.0. Brian2 declares CeCILL-2.1. Third-party model assets and datasets retain their own terms. |
| Allen data and models | Exact NWB, reconstruction and GLIF config IDs and SHA-256 digests are pinned. The Allen terms apply. Specimen packs remain operator-acquired. |
| Larval fly and zebrafish | The established larval fly specimen is a Virtual Fly Brain reconstruction. The selected zebrafish deposit declares CC BY 4.0. See the original per-specimen records. |

[Pack manifests](../content/neuro-sources.json) · [Original morphology catalog](../content/neuro-morphology.json) · [Allen terms](https://alleninstitute.org/legal/terms-of-use/)

Run `adapters/neuroscience/validate.py` with the optional Python environment to compare signed recurrent dynamics with Brian2. Run `adapters/neuroscience/check_experiments.py PACKS` for the six-arm causal comparison and anatomical import checks. Its optional `--dev1-receipt PATH` checks a historical notebook. With AllenSDK 2.16.2 in the validation environment, `--allen-sdk` independently checks GLIF traces for all ten sweeps.
