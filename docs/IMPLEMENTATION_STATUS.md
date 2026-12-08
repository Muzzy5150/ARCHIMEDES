# Implementation status

For the feature-frozen certification, silicon edition and historical compatibility results, see the [release certification report](FINAL_CERTIFICATION.md).

## 0.8.0 · Electrical engineering and computer architecture

**Tested.** Explicit topology, bounded linear and piecewise-linear models, 18 editable experiments, waveform measurements and FFT, delayed digital logic, two-bit synchronous counter, eight assembler programs, a dipole field and notebook persistence. Independent ngspice, analytical, DFT and instruction-trace comparisons appear in the release report.

**Manually verified.** Schematic creation, probe measurements, scope, frequency response, semiconductor exhibit, digital timing, processor execution, 3D device inspection, notebook reopening, terminal resizing and image cleanup were exercised in native Ghostty. [A–R acceptance](ELECTRICAL_ACCEPTANCE.md)

**Not started in this release.** Full semiconductor transport models, general SPICE compatibility, PCB layout, pipelines and caches, full RISC-V, general electromagnetic solvers and the remaining historical gallery. Physical IBM hardware acceptance remains **Blocked** pending separate operator authorization.

## 0.7.0 · Astronomy and celestial mechanics

**Manually verified.** Solar system, Earth and Saturn atlas, date change, horizon sky, star selection, conics, Earth–Moon integration, transfer, Voyager, relativity, notebook capture and reopening, export, resizing, theme changes and native image cleanup in Ghostty.

**Tested.** Independent JPL, DE440s and ERFA comparisons, convergence diagnostics, additional installed edition, input limits, PTY and photo attachments. Physical IBM acceptance remains **Blocked** pending its separate authorized operator run.

**Not started in this edition.** Arbitrary SPK imports, a topographic atlas, comprehensive mission and stellar collections, an operational apparent-place model and gravity-assist propagation. [Detailed scope and evidence](ASTRONOMY_ACCEPTANCE.md)

## Phase gates

| Phase | Status | Checkpoint or remaining scope |
|---|---|---|
| 0 · Research | Manually verified | Host inventory, pinned source checkout, core license, benchmark image, dependency checks and architecture decisions |
| 1 · Terminal foundation | Manually verified | Seven accessible collections, local settings, search, command register, real artwork and working vertical slice on Ghostty ARM64 |
| 2 · Drafting | In development | 0.3.0 precision milestone manually verified on Ghostty. General conic intersections, associative constraints and secondary platform acceptance remain. |
| 3 · Mathematics | In development | The polygon experiment is usable. Other experiments and numerical validation suites remain. |
| 4 · Mechanics | In development | Fourteen mechanical experiments with independent numerical checks, editable assemblies, plots and notebook replay. See [mechanical acceptance](MECHANICAL_ACCEPTANCE.md). |
| 5 · Historical content | In development | Eleven credited images, four library chapters, seventeen scientific dossiers and a source-based software history. Expanded collection, manuscript facsimiles and interactive upstream architecture map remain. |
| 6 · Scientific archive | In development | Sourced research dossiers and linked experiments. |
| 7 · Experience polish | In development | Five palettes and responsive layouts exist. Discovery journal, advanced gallery controls and wider accessibility validation remain. |
| 8 · Release | Not started | Cross-platform acceptance, release packages, CI and binary distribution notices |

## Development journal

1. Inspected the ARM64 macOS host, stable toolchains, disk capacity and installed terminal applications. Created a new standalone Git repository and a separate temporary upstream checkout.
2. Read the upstream README, core manifest, core license, extension points, line contribution, XML test drawing and development history. Recorded provenance before building the local collection.
3. Installed Ghostty 1.4.0 into the user Applications directory. Sent a real PNG through Kitty graphics, read its success acknowledgement and inspected a window capture. Selected the protocol-aware widget after that experiment.
4. Built the document and polygon models, terminal framework, five editorial records, gallery, SQLite index, preferences and CLI. Added the lever drawing and a three-step drafting tutorial.
5. Exercised the app in Ghostty. A monochrome shell environment suppressed graphics placeholder colours. Added a luminance rendering path and an explicit selected-row marker. Checked resize, mouse input, scene transitions and live output files.
6. Ran the RustSec audit, updated the bundled SQLite dependency, then repeated unit, integration and release checks. The POSIX harness answers device-status requests and checks termios flags after termination. The panic fixture is compiled only in the test build.
7. Installed the verified local binary and captured the application for visual review. The Git repository is local.

## Known limits

Native graphics have only been observed on Ghostty for macOS. The library supplies additional protocols. Secondary terminal and OS combinations still require acceptance runs. Arbitrary image import, upstream XML import, broader machine simulations and backup management remain outside this release.

## Precision engineering checkpoint

| Feature | Status | Evidence |
|---|---|---|
| Camera, mouse placement, group selection, dimensions and snapping | Manually verified | Mouse and typed constructions matched. Wheel and resize measurements recorded in Ghostty |
| Native CAD raster | Manually verified | Image transport, overlay changes and engineering plate captures in Ghostty |
| Multi-tab editing, interrupted-session recovery and measured notebooks | Manually verified | Distinct documents, recovered journal, exported drawing and actual measured record |
| Drawing model, fallback rendering, transactions and documented operation combinations | Tested | Analytical fixtures, resize, rollback and independent history tests |
| Ten version 2 plates, v1 migration, SVG and optional DXF/PDF/PNG | Tested | Each plate round-tripped through SVG and DXF. Independent readers inspected the vector geometry and physical page size |

[0.3.0 acceptance report](PRECISION_ACCEPTANCE.md) · [User guide and operation limits](PRECISION.md)

## Scientific expansion checkpoint

The local tag `phase-1-accepted` preserves 5633c48. Commit 18cef82 records the catalogue migration and the first regression run. The subsequent expansion retained the original model-space drafting module and image transport.

| Feature | Status | Evidence or remaining work |
|---|---|---|
| Scientific archive, indexed divisions and historical plates | Manually verified | Actual Ghostty archive and dossier captures, catalogue integrity and migration tests |
| Quantum simulation and six algorithm preparations | Tested | Analytical tests, numerical limits and independent comparison with Qiskit |
| Quantum terminal editor and knowledge graph | Manually verified | Native application captures and keyboard research workflow |
| Personal research | Tested | Local entries, attachment provenance, FTS search, timestamps and JSON export |
| Cryptography and randomness | Tested | Live local primitives and educational models, plus distinct provenance for random samples |
| Optional IBM physical execution | Blocked | Provider API inspected and circuit transpiled offline. End-to-end physical acceptance requires a configured account and an approved real job. |
| Secondary terminal/platform acceptance | In development | Linux ARM64 Ghostty rendered and captured the 0.4.0 workshop. The original Apple Silicon Ghostty visual acceptance covers 0.3.0. Other terminal backends remain open. |
| Extended library and research collection | In development | The initial ten divisions share eleven scientific records and existing library material. Additional dedicated subject dossiers remain. |

[Scientific acceptance report](QUANTUM_ACCEPTANCE.md)

The 0.4.0 development journal and test matrix record the baseline, CAD hardening checkpoint, model families, whole-workstation regression checks and outstanding platform checks. [Mechanical science](MECHANICAL_ACCEPTANCE.md)

## 0.5.0 · Quantum hardware

**Tested** · Offline compiler fixture, system-store adapter with synthetic credentials, durable submission intent, bounded polling, shot decoding, measurement statistics, circuit studies and notebook export.

**Manually verified** · macOS Ghostty 0.4.0 follow-up and 0.5.0 hardware pages.

**Blocked** · Live IBM account verification, physical dispatch, completed measurement retrieval and actual usage evidence require an existing authorized instance and approval of one exact request. [Acceptance matrix](HARDWARE_ACCEPTANCE.md)

## 0.6.0 · Scientific visualization

**Tested.** CPU rasterization, transforms, mesh validation, independent interchange fixtures, mechanical snapshot alignment, Keplerian invariants, reduced quantum states, archive links and notebook round trips. The degree of verification for each interactive workflow appears in the [Mac acceptance record](VISUALIZATION_ACCEPTANCE.md).

**In development.** Horizontal plane intersections and convex profile generation cover the documented cases. Arbitrary surface intersections, general concave profiles, mesh repair, general Boolean operations and a broader astronomy laboratory remain open. Physical IBM execution still awaits operator configuration and approval.

## 0.9.0 scope

All twelve matter navigation areas have a working entry. Coverage ranges from single verified experiments to multi-record collections. The scope boundary and deferred scientific capabilities are recorded in the acceptance matrix. [Matter acceptance](MATTER_ACCEPTANCE.md) · [1.0 readiness](RELEASE_1_0_READINESS.md)

## 1.0 workstation candidate

RC2 integrates the existing graph, experiment routes, local research store and renderer. A selected book serves as the cross-laboratory project. Six tours persist their current step locally. The Data Manager checks the installed bundle and displays the original registers. Alternate ephemeris tables can be queried from the terminal register. Model calculations and the existing scientific interchange subsets retain their prior scope. See the [candidate decision](RELEASE_1_0_ACCEPTANCE.md), [command reference](COMMANDS.md) and [operator guide](WORKSTATION.md).
