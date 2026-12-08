# Behavioral experiments with an embodied fly

Open `archimedes neuro fly organism workbench 1000` to start a paused one-second trial. The anatomy viewport shows FlyWire reconstructions. The body viewport shows the MuJoCo state. Space runs or pauses both clocks. A period advances one 0.1 ms tick. V changes the number of ticks per displayed frame. The status line reports biological time, wall time and time spent stepping. The two model clocks stay synchronized while the terminal can update less frequently.

## Set up an arena

Press **3** for a dorsal plan of the physical arena. Each grid interval is 1 mm. Tab selects the food marker and odor source, the physical obstacle or the lamp. WASD moves the crosshair by 0.25 mm. Enter or a left click places the selected object. R removes it. Press **9** to save the arrangement for a new trial and **3** to return to the camera views. Edits also enter the current trial's intervention history. Press **@** to inspect thorax pose, velocity, joint positions, distances and recorded contact counts. C cycles body cameras, including the overhead view. Mouse drag or scroll in the body image controls a separate fly-following camera.

For a different enclosure, create a JSON document and import it with `archimedes neuro fly habitat-save corridor corridor.json`. Coordinates and enclosure sizes are millimetres. The model places the fly at a height of 0.2 mm, the odor marker at 0.3 mm, and the walls and clear lid at 5 mm. Up to one object of each kind is supported. Use JSON null for an absent object.

```json
{"version":1,"width_mm":256,"depth_mm":256,"spawn":[0,0],"food":[3,0],"odor_strength":1,"block":null,"lamp":[3,0],"vision":false}
```

Each enclosure dimension can range from 6 to 300 mm. The starting position must leave clearance from the walls. For a long walking experiment use a wide arena. Strong contacts can destabilize the FlyGym controller and physics solver. A failed step stops the run. Ground contact, body orientation, joint positions and the controller's bilateral command are model outputs. This implementation has no feeding physiology or energy budget.

## Run, stop and resume

```sh
archimedes neuro fly world-run corridor 1000 -- --until-ms 250
archimedes neuro fly world-branch corridor independent-copy
archimedes neuro fly world-resume independent-copy
archimedes neuro fly world-resume corridor -- --interactive
```

The duration is a whole number from 1 to 10,000 biological milliseconds. The outer CLI's double dash forwards adapter options. A named trial saves a checkpoint every 250 ms, on **8**, and on **Q** in the interactive workspace. A new run with the same name starts from the saved layout. Use `world-resume` for an existing trial. `world-branch` requires a fresh destination name.

Restart re-executes validated history from the original seed, dataset and starting arena. It checks a SHA-256 digest of membrane and synaptic state, spike counts, refractory clocks, body coordinates, velocities and the complete saved record before continuing. Restart time grows with elapsed biological time. Completion of a checkpoint requires an atomic file replacement. Terminating a worker preserves the preceding completed checkpoint. Scrubbing a recording through **P** loads measured samples directly.

Habitat documents live in the local application data directory under `habitats`. Set `ARCHIMEDES_HABITATS` to use an isolated directory. Imported JSON has size limits. Names are restricted to letters, digits, underscores and hyphens. Template and layout saves update the explicitly named document. A queue refuses to reuse an existing run directory.

## Inspect and intervene

Click a visible reconstructed neurite in the regional view, use **N** to select a neuron or **/** to enter a v630 root. Brackets follow the strongest incoming or outgoing partner by absolute signed model weight. The inspector can follow a root without detailed anatomy. **L** enables schematic links. `archimedes neuro fly inspect ROOT` reports the partner IDs, contact multiplicity and signed model weights.

| Control or protocol operation | Model effect |
|---|---|
| **6**, `outgoing` | Gate all outgoing modeled synaptic deliveries. Incoming drive and spikes remain available. This matches the direction of Shiu's silence operation. |
| **7**, `incoming` | Gate incoming chemical deliveries. Direct drive and transmission from this cell remain available. |
| **,**, `isolated` | Gate both directions of chemical communication. External drive can still trigger spikes. |
| **semicolon**, `suppressed` | Prevent threshold events while continuing subthreshold integration. Releasing suppression can expose an above-threshold voltage. |
| **X**, `clamp` | Reset membrane deviation and synaptic drive at every tick. |
| `pulse`, `poisson`, `current` | Apply a direct pulse, seeded independent Bernoulli drive in Hz, or current in pA with an explicit capacitance in pF. Poisson targets have their refractory eligibility released on stimulated protocol ticks. |
| `edge` | Scale an existing signed edge by 0–4 and set delay to 1–100 ticks. A zero factor disables transmission. An edge rule of factor 1 and 18 ticks restores the original edge. |

Group operations take up to 64 known root IDs. Their protocol lists specify the entire active group for that operation. Empty lists restore transmission. Overrides leave the data pack intact. Directional gates are evaluated at delivery, including pending events. Edge-specific delays and scaled weights are selected when the source spikes. U/Y reconstruct history for undo and redo. The regional anatomy isolation key I controls the view.

## Matched protocols and recordings

```sh
archimedes neuro fly protocol-new study 250 -- --assay recovery
archimedes neuro fly protocol-live study
archimedes neuro fly protocol-run study
archimedes neuro fly protocol-status study
archimedes neuro fly protocol-watch study 0
archimedes neuro fly protocol-note study experimental 0
```

Edit the JSON path returned by `protocol-new`. It contains the hypothesis, starting habitat, seed, replicate count, duration and both timed intervention lists. A row is `[tick, operation, value]`. Tick 500 is 50 ms. `protocol-live` starts the experimental arm paused. Template creation and status inspection perform no simulation. Use a new name to start a second batch.

Assays include `odor`, `deprivation`, `motor`, `obstacle`, `vision`, `visual-motion`, `recovery` and `controller`. The motor assay clamps the designated voltage readout. Outgoing silencing alone would allow its voltage to continue driving the engineered controller. The controller-only condition holds the bilateral command at 0.2 and advances physics with the neural solver off. The existing `fly compare 100` also compares frozen commands and recorded motor replay.

Each replicate uses the same seed in both arms and a new seed in the next pair. The queue saves each completed recording and reports individual paired differences, the mean and sample standard deviation. Counted contacts include occupied physics ticks. Obstacle-contact onsets are recorded separately. Use `protocol-sweep NAME 0.25 0.5 1` to run explicit starting odor-strength levels. Limits are 16 replicates, eight sweep levels and 60 biological seconds across the queue. Control-C stops execution. Completed arms remain inspectable in their run directory.

`protocol-watch` scrubs matched body tracks, leg endpoints, focal voltage and motor measurements on one clock. The recorder retains at most 400 body frames, the last 256 spike identifiers in the receipt, and recent live monitor buffers. The receipt states the recording interval. Detailed joints and contact forces are terminal-state measurements. **W** captures an interactive experiment in the research notebook. `protocol-note` captures a saved queue arm with its hypothesis and protocol digest. Use the reported record number with `fly playback`, `fly replay` or `fly export`.

## Scientific interpretation

The pinned model uses FlyWire snapshot **630**. The connectivity Parquet has SHA-256 `94db8c650533bc36ffa3223f2e62325d5648b8d6bd31c3a4e1c804628c7557b3`. The completeness CSV has SHA-256 `e6b71e17671a9bdb05f55e4bc6774640a1418cb7a05125e0fc994ad40f9bfdfb`. The pair defines all 127,400 cell indices and 14,687,178 directed connections. Version 783 is a different materialization.

In the pinned Brian2 code, membrane deviation obeys dv/dt = (g − v)/20 ms and synaptic drive obeys dg/dt = −g/5 ms between events. Both differential equations carry the refractory qualifier. Rest and reset are −52 mV, threshold is strictly above −45 mV, and intrinsic refractory time is 2.2 ms. Signed contact multiplicity contributes 0.275 mV per contact after a 1.8 ms delay. The reference uses linear integration, threshold detection, delayed synapses, Poisson input and resets in Brian2 scheduling slots. It assigns zero refractory duration to Poisson targets and uses a 68.75 mV unit input. The source's index test in the silence function selects presynaptic cells. [Pinned implementation](https://github.com/philshiu/Drosophila_brain_model/blob/91bdd1e7dcf193f3e7ca5a8933497fcef63b7960/model.py)

ARCHIMEDES preserves its independently tested 0.1 ms clock. It delivers eligible arrivals, integrates with the exact subthreshold kernel, applies direct drives, tests threshold and resets. It schedules spikes for future delivery. Incoming drive to an ineligible postsynaptic target is gated. Its odor-to-spike encoding and voltage-to-bilateral-gait transformation are engineered. The Shiu taste experiments use the published receptor lists and measure the specified readout over one second. Their statistical comparison is separate from the embodied odor experiment. [Shiu et al.](https://doi.org/10.1038/s41586-024-07763-9)

Set `"vision":true` in a habitat and press **5** to inspect FlyGym's two 721-ommatidium sensors. Optical samples refresh at 20 Hz. Measurements are per-eye mean intensity, spatial standard deviation and mean absolute change from the preceding optical sample. Units are relative. The optical-motion assay moves a real simulated barrier across the field of view. Its experimental arm converts bilateral mean intensity change to direct pulses at a selected root, capped at 450 Hz. The gain is an experimental parameter. T4 and T5 in the animal carry direction-selective ON and OFF motion responses. This assay measures unsigned temporal contrast. [NeuroMechFly 2](https://doi.org/10.1038/s41592-024-02497-y) · [Drosophila motion detectors](https://doi.org/10.1038/nature12320)

`archimedes neuro fly plasticity stdp 10 30` applies thirty isolated spike pairs to a separate educational synapse. Positive post-minus-pre lag strengthens it, negative lag weakens it. The coincidence-rule alternative is `hebb`. The output includes fixed and modified unit-impulse responses. These rules operate outside all reference experiments. [Song, Miller and Abbott](https://doi.org/10.1038/78829)

The adult worm explorer retains 473 anatomical nodes, including non-neuronal entries, and 198 name-matched reconstructions from another specimen. Its graded experiment and the two mammalian GLIF models retain their dev.2 scope. OpenWorm c302 provides several levels of NeuroML network model and a separate simulator/toolchain. Embodied worm validation remains open. [c302](https://github.com/openworm/c302) · [Dataset terms and specimen inventory](NEUROSCIENCE_DEV2.md)

## Candidate enclosure physics

Habitat model 5 uses four inward-facing MuJoCo planes at the original inner wall positions. While any fly contact involves an enclosure surface or the movable block, the physics engine integrates four 25 µs substeps with the same actuator command. Neural state and the locomotion controller update every 100 µs. Old habitat records select their original physics model during replay. A warning, nonfinite physical state or clock reset suspends the trial. A named trial writes the last valid measurements to its separate failure document. Checkpoint reconstruction requires an explicit operator action.
