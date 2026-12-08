# Experimental neuroscience milestone acceptance

Tested on Apple M5, 24 GiB unified memory, ARM64 macOS and Ghostty. The instrument runs locally. The private source tree contains acquisition manifests, code and educational protocol identifiers. The optional anatomical, electrophysiological and connectivity packs reside outside Git.

## Measured experiments

| Controlled 100 ms fly trial | Simulated spikes | Planar path, mm | Yaw change, rad |
|---|---:|---:|---:|
| Coupled brain, sensory input and motor output | 67 | 0.703732 | −0.042992 |
| Sensory drive disabled | 0 | 0.379668 | +0.009126 |
| Readout neuron clamped | 25 | 0.379668 | +0.009126 |
| Motor command held at 0.2 | 57 | 0.379668 | +0.009126 |
| Coupled motor commands replayed with brain off | 0 | 0.703732 | −0.042992 |
| Sensory→readout edge disabled | 25 | 0.379668 | +0.009126 |

The coupled command first departed from 0.2 at 7.2 ms. Replayed commands had the same SHA-256 as the coupled commands and reproduced the recorded coordinates and yaw at every 1 ms sample. The controller moved the body when sensory input was disabled. Neural modulation increased planar travel by 0.324064 mm under this initial condition. The result concerns this seeded model, body and engineered mapping.

Across 30 seeds of the one-second, 100 Hz sugar experiment, MN9 fired at **68.57 ± 5.43 Hz** (sample SD). The archived 30-trial Shiu output gave **67.03 ± 6.71 Hz**. Independent seeds, input scheduling and refractory conventions limit a trial-by-trial comparison. At seed zero the modeled sugar, water and bitter readouts were 73, 0 and 0 Hz. The three mechanosensory groups CE, F and D produced 27, 0 and 0 Hz in aBN1 at the same input frequency. These values describe one frequency and one readout per assay.

Brian2 agreed on all 17 and 16 spike identities and times in two four-cell, signed, recurrent protocols. Maximum voltage discrepancies were 1.21 × 10⁻¹³ and 4.98 × 10⁻¹⁴ mV over 300 ticks per neuron. The independent passive trace and 1.8 ms delivery check also passed.

AllenSDK 2.16.2 reproduced all ten GLIF1 voltage traces and spike-cut windows at the numerical precision of the comparison (maximum difference 0.0 mV). The measured versus predicted voltage RMSE ranged from 0.36 to 12.77 mV over finite sample pairs. For human sweep 51, the experiment yielded 50 Hz and the model 80 Hz. This discrepancy is preserved in the instrument.

## Performance

Five alternating fresh-process runs per version used the same 127,400-neuron graph, six focal skeletons, body, seed, timestep and 60 ms workload. The measured median fell from **0.7022 s** to **0.6194 s**. Biological time advanced at 0.0854 and 0.0969 s per wall second respectively. The final focal voltages, spike counts and body position agreed exactly across versions. The optimized adapter reuses the observation that the body controller requests twice at the same simulation time. Habitat edits invalidate that cache.

The measured dev.2 trial delivered 2,836 signed source→target events, about 4,579 per wall second including body physics. The matched harness additionally rendered a whole-brain and body frame. Median first-frame rasterization was 0.1974 s in dev.1 and 0.1669 s in dev.2. Peak RSS including that render was 1.86 and 1.94 GiB. The dev.1 instrumented profile attributed 0.747 s of 0.820 s total stepping to the body controller, including physics. Neural updates occupied 0.062 s. Sim and presentation ran in one adapter process with no per-step Rust/Python messaging.

A separate macOS window recording showed 62 visible body updates during four seconds of continuous play, **15.5 updates/s** at this window size. The measurement sampled the body viewport at 30 Hz and counted frames where more than 1% of grayscale samples changed by over 5/255. It includes rendering, transfer and display. No direct terminal-transfer-only timing or Metal acceptance was performed.

## Native Ghostty evidence

| Workflow | Result |
|---|---|
| A–C · detailed anatomy, root selection, regional inspection | Observed the registered regional atlas, region changes, single-cell isolation, class coloring and root inspector. CLI inspection independently reports signed source connectivity. The link mode was exercised. Identification of a specific multi-hop biological pathway in the viewport remains unverified. |
| D–F · live activity, virtual habitat, sensory experiment | Recorded brain and body, stimulated and clamped a cell, moved the odor source, placed a physical barrier and toggled illumination. Executed sugar stimulation and inspected MN9. |
| G–I · matched controls, silencing and causality | Ran the six-arm interactive comparison. Its input, readout and edge controls retained equal starting conditions. |
| J–K · playback and notebooks | Scrubbed a stored recording and reopened it from its notebook. Deterministic recomputation reproduced 110 spikes in 1,100 ticks. Automated checks also reproduced a historical dev.1 receipt, group and edge overlays, the 400 ms capture boundary, and five export formats. |
| L–M · adult worm and mammalian measurements | Opened the Cook matrix, clamped ALML, switched to a named Witvliet neurite, and inspected human long-square traces and same-specimen morphology. |
| N · resize and cleanup | Resized the fly viewport, refreshed the layout, exited and inspected the shell. Canonical input, echo and signal handling were restored and the native image cleared. |

## Local regression and scope

The Rust format check, Clippy with warnings denied, 80 workspace tests, both profiling tests, release build and Cargo audit passed. The network-denied regression suite included the SVG safeguards, 30 Qiskit references, analog comparisons, CAD interchange, astronomical comparisons, RDKit, Gemmi and CMS checks. The standalone terminal runner skipped the panic case provided by the Rust test harness, which passed it. No hardware jobs ran.

Data ingestion uses pinned digests and byte limits before parsing. Regional anatomy enforces finite coordinates, valid edge endpoints and mesh dimension limits. The exact surface archive expands to about 2.25 MB. Simulation bounds are 4,000 coupled steps or 10,000 neural steps per sensory trial. Group interventions are capped at 64 roots, edge overlays at 64 connections, and delay edits at 100 ticks. The 1 ms recorded body track and recent spike buffer are bounded. Import tests exercised malformed skeleton dimensions, all 160 added reconstructions and all 16 regional views. These checks cover the implemented paths.

Open work includes compartment-resolved full-brain morphology, verified fly soma and synapse-site overlays, a validated visual-motion input, physiological descending motor control, embodied worm mechanics, complete untruncated spike-train recording, and public redistribution clearance for the exact packs. The adult worm model is passive and graded. Mammalian models cover two identified cells. Interpreting locomotion or GLIF output as animal behavior or patient prediction exceeds the validation.

[Controls, source editions and licensing](NEUROSCIENCE_DEV2.md)
