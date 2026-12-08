# Embodied fly milestone acceptance

Private Apple M5 development build, 24 GB unified memory, macOS ARM64 and Ghostty. Development started at `67dce34f2d2f14fe44e57ea70c69c4eb892b183b`. The v630 graph, 166 detailed reconstructions and 354,423 anatomical vertices use the pinned dev.2 packs. The simulation includes all 127,400 cell states and 14,687,178 directed connections. Detailed reconstructions cover a subset of those cells.

## Duration and stability

Each row is a fresh seed-zero brain and body trial in a 256 × 256 mm enclosure. Olfaction is enabled and vision is off. Both clocks advance 0.1 ms per step. Stepping time excludes setup, checkpoint serialization and terminal presentation. RSS is the peak of the headless process including loading.

| Biological time | Stepping time | Speed relative to biological time | Peak RSS | Population spikes | Thorax path |
|---:|---:|---:|---:|---:|---:|
| 100 ms | 1.571 s | 0.064× | 1.513 GiB | 67 | 0.7064 mm |
| 1 s | 19.781 s | 0.051× | 1.502 GiB | 957 | 9.0899 mm |
| 5 s | 94.118 s | 0.053× | 1.569 GiB | 3,306 | 41.3628 mm |
| 10 s | 181.570 s | 0.055× | 1.434 GiB | 3,322 | 61.2157 mm |

The 10 s run delivered 558,763 signed synaptic events, about 3,077 per stepping second. Seventy cells crossed threshold. The final thorax position was (23.069, −15.903, 1.075) mm. Neural and body clocks agreed within 10⁻⁸ ms. All reported pose samples were finite. The 400 retained frames are spaced 25 ms apart. The installed executable independently re-executed the full 100,000 ticks in 171.019 stepping seconds. All recorded samples and the state digest matched (SHA-256 `cb862116444fbba35b8af72ebcbfc9ec64d0cf091eaafeb265a536b7ae03a70f`). The results establish a completed trajectory for this configuration and seed.

**Observed physical failure.** The initial low-wall design allowed the fly to cross a wall. The resulting enclosure has 5 mm walls and a lid. In the 16 × 12 mm version, MuJoCo detected invalid acceleration at DOF 15 near a wall at 4.0525 s. The completed 4.000 s checkpoint survived. The wider arena tests long execution without the same wall encounter. Sustained contact stability across seeds and arena shapes remains open.

## Matched interventions

Two independent seeds, 250 ms per arm, identical initial conditions within each pair. The first value in each pair is seed 0. For the transient conditions, on and off occur at 62.5 and 187.5 ms. The path integrates planar displacement every physics tick. The pair counts describe these trials only.

| Condition | Population spikes | Path, mm |
|---|---:|---:|
| Closed-loop baseline | 267 / 225 | 2.330 / 2.494 |
| Temporary sensory deprivation | 60 / 60 | 1.786 / 1.972 |
| Temporary outgoing synaptic silencing of the sensory root | 101 / 99 | 1.786 / 1.972 |
| Temporary resting clamp of the motor readout | 181 / 150 | 1.429 / 1.461 |
| Controller only | 0 / 0 | 0.880 / 0.808 |
| Physical obstacle | 242 / 238 | 3.622 / 2.216 |

Deprivation reduced distance by 0.5333 mm on average, paired sample SD 0.0156 mm. Its paired spike differences were −207 and −165. Silencing outgoing synapses left the stimulated source excitable, giving different neural counts even when these particular paths coincided. Barrier contact began 43 and 44 times in the obstacle arms. The locomotion controller generated a baseline gait with the neural simulation disabled.

FlyGym 1.2.1 supplied actual bilateral optical output. With no visual drive, extinguishing the lamp changed the optical assay and preserved the paired body paths. In the moving-barrier experiment, the engineered contrast interface supplied 56 and 55 direct pulses. Control spike counts of 267 and 295 became 241 and 251. The direction of the path change differed across the two seeds. A Drosophila visual motion circuit or naturally occurring behavioral response cannot be inferred from these measurements.

New habitat turns use component zero of FlyGym's ZYX Euler angles, unwrapped across consecutive physics ticks. The old dev.2 sample field labeled yaw contained component two. Historical notebook values and their replay are preserved. New six-arm causal comparisons also use component zero. Measurements from the old angular column need the original convention when interpreted.

## Scientific validation and regression

- Brian2 matched 17 and 16 spikes, including identities and ticks, in two four-cell recurrent protocols at matched event ordering. The maximum voltage differences were 1.208 × 10⁻¹³ and 4.974 × 10⁻¹⁴ mV. The passive trace differed by at most 7.78 × 10⁻¹⁶ mV.
- Directional intervention tests independently drove each side of a three-cell graph at 0.7 and 1.8 ms delays. They exercised all four semantics, pending-event release and suppression, and exact sparse/dense state agreement over 500 ticks. The sparse path skips only cells that have always been at their exact resting state.
- The 30 one-second sugar trials gave MN9 68.57 ± 5.43 Hz versus 67.03 ± 6.71 Hz in the pinned Shiu example (mean ± sample SD). The Welch 95% interval for the difference in means was −1.62 to +4.69 Hz. Both trial distributions are retained. No equivalence margin was prespecified. Run `adapters/neuroscience/check_experiments.py PACKS --published-sugar PARQUET` to reproduce the comparison.
- AllenSDK independently reproduced ten GLIF1 sweep voltage arrays and spike-cut locations. Maximum finite-pair difference was 0.0 mV. The source recordings still have measured-versus-model residuals. The adult worm matrix and graded touch controls passed. There is no new c302 or embodied worm acceptance.
- A 1,500-tick scheduled intervention trial restarted at tick 651 with an identical final state digest. A separate operating-system kill interrupted an active process group. A fresh worker reconstructed tick 2,500 and a branched trial reached tick 10,000 with the uninterrupted control's digest. The original checkpoint remained readable. A deliberately changed expected digest was rejected.
- Rust formatting, warnings-denied Clippy, 80 workspace tests, both release profiling tests, the locked release build, Cargo audit and Cargo deny passed. Cargo deny used the same local license configuration as release certification. Its existing duplicate-dependency warnings remain visible. The complete network-denied Python suite passed, including historical persistence, SVG validation, all 30 Qiskit circuits, ngspice, CAD, mechanics, JPL, ERFA, RDKit, Gemmi and the CMS mass calculation. The standalone terminal suite skips the panic test exercised by Rust. Two PTY screen assertions timed out during an earlier concurrent run. The complete repeat passed with the original expectations and timeouts.

## Performance and native acceptance

In alternating dev.2 and dev.3 runs of the original 60 ms arena, median stepping time was 0.652 and 0.586 s across five fresh processes per version. The complete numerical recordings had identical digests. At 400 ms the three-run medians were 5.403 and 5.196 s. Median first rasterization at 60 ms took 0.206 and 0.247 s respectively. The stepping gain and the slower first raster measurement are reported separately.

In an instrumented one-second habitat trial, 20.74 of 21.40 s were inside the body controller, including 7.89 s in MuJoCo stepping and 10.57 s in FlyGym observation. Neural stepping took 0.40 s. These are nested cumulative profile times. There is one Python worker per interactive trial and no cross-language messaging per physics tick. Checkpoint restart replays from the beginning. Multicore or Metal acceleration has no acceptance evidence here.

Genuine macOS Ghostty captures cover the named habitat, mouse and keyboard placement, connected-root inspection, reversible outgoing gates, scheduled intervention, live state, compound eyes, matched playback, the adult worm and human cell screens, notebook reopening, resize and exit. The isolated terminal ran with network access denied. The captured 120 ms notebook reproduced 88 spikes and its saved body and neural measurements. A captured moving-barrier queue arm independently replayed 241 spikes and 56 engineered visual pulses in 250 ms. A separate operator-profile window opened the installed habitat. Measured presentation was 11 distinct body-viewport changes per second over a four-second interval of native recording. The installed paused process used 0.0009% of one core across three seconds. The median key-to-completed-screenshot measurement was 1.07 s across three region changes, including automation and capture overhead.

## Data rights and candidate scope

This milestone adds code, protocol definitions and operator-generated simulation records. FlyWire connectivity, skeletons and surfaces, Cook/Witvliet anatomy, mammalian recordings, model meshes and physics assets remain optional, local packs. The original manifests and attribution apply to their exact editions. Public redistribution of unresolved packs remains blocked. FlyGym and MuJoCo declare Apache-2.0 and the Shiu code declares MIT. Tool licenses do not confer rights to every scientific input. [Source inventory](../content/neuro-sources.json) · [Dataset and asset conditions](NEUROSCIENCE_DEV2.md)

For a 1.1.0 candidate, prioritize stable physical contact across seeds, repeated long-run checks on the intended release environment, and review of exact data and mesh rights. Preserve the distinction between the engineered gait/optical mappings and published biological circuits. Full physics snapshots, richer food and habitat object inventories, directional visual circuitry, physiological feeding, whole-worm embodiment and generalization beyond the validated fly configurations remain future work.
