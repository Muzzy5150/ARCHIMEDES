# ARCHIMEDES 1.0 release decision

For the feature-frozen certification, silicon edition and historical compatibility results, see the [release certification report](FINAL_CERTIFICATION.md).

**Baseline** · 6 December 2026, Apple M5 arm64, macOS 27.2. Local main and v0.9.0 both resolved to `6b0c995d8cdd4b9b325919bfac1d107e7083a048`. The working tree was clean. All 14 earlier tags were present, including phase-1-accepted and the 0.2–0.9 checkpoints. Git had no configured remote.

## Baseline reproduced before editing

Format, Clippy with warnings denied, 75 workspace tests, two separately invoked release-profile tests, optimized build and Cargo audit passed. The original Python comparisons ran with the network denied by macOS. Astronomy (6), CAD interchange (5), electrical (8), provider safeguards (7), matter (6), mechanics (7), quantum adapters (3), visualization (4) and the ordinary terminal cases (11) passed. The release PTY suite skips its panic-injection case, which Cargo exercises separately. All 30 Qiskit circuits of 32 gates agreed to 2×10⁻¹². The independent readers ran, including RDKit and Gemmi.

| Scientific comparison | Result on accepted checkpoint |
|---|---:|
| Horizons held-out maximum position / velocity residual | 0.847573 km / 0.000233451 km/s |
| Earth barycentric position vs DE440s | 0.000036818 km |
| ERFA azimuth / altitude discrepancy | 0.000709 / 0.000584 arcsec |
| ngspice divider / AC sweep gain discrepancy | 0 V / 1.56×10⁻¹⁵ |
| Max RC transient discrepancy at 1,024 samples | 0.007163 V |
| Molecular coordinates vs RDKit / formula weights | 0 Å / 0.004 Da |
| Silicon unit cell vs Gemmi | Same eight fractional positions |
| 32 dimuon masses vs rounded CMS column | Maximum 0.000815490 GeV/c² |

## Release-readiness matrix

P0 gates certification. P1 affects correctness or reliability. P2 denotes a usability or compatibility limitation. P3 denotes an extension. The linked earlier acceptance records give the model equations, measurement setups, supported ranges and limitations for each subsystem.

| Priority | Gate or laboratory | Baseline evidence and remaining work |
|---|---|---|
| P0 | Persistence | SQLite schemas 1–5, FTS, journals, versioned drawings, circuits and study snapshots exist. Need a pre-migration backup, historical upgrade and downgrade fixtures, interruption and retention checks. |
| P0 | Redistribution and installation | 33 asset manifest entries and 21 matter records. Source terms vary, including a restricted silicon file header. Require item-level redistribution decisions, package exclusions, verified clean install/upgrade and checksums. NIST local-only sources stay outside packages. |
| P0 | Security, offline regressions and science | Accepted numerical suites pass. A serious confirmed defect, unauthorized provider action, broken offline use or failed mandatory regression blocks certification. The baseline Gitleaks scan reported zero detections in 29 commits. |
| P1 | Search, notebook projects and recovery | The baseline searches dossiers and notes separately. Book membership, immutable measurement attachments and recovery exist. Unified discovery, scoped export and large-project verification are needed. |
| P1 | Astronomy | Embedded geometric ephemerides cover 1 December 2026 through 1 January 2027 TDB. Surface coverage and make alternate editions accessible. Time conversion, interpolation and observer corrections have documented bounds. [Models and data](ASTRONOMY_ACCEPTANCE.md) |
| P2 | Drafting and mathematics | Conic intersections, associative dimensions, general DXF/SVG importer and complex profiles have limits. Drawings use teaching dimensions. Check keyboard dimensions and small-screen plots. [Drafting](PRECISION_ACCEPTANCE.md) |
| P2 | Mechanical engineering | Fourteen models. Root curves and flow estimates are approximations. Linkages have singular configurations. PID and beams assume the documented operating ranges. [Model contracts](MECHANICS.md) |
| P2 | Visualization | Convex extrusion and bounded mesh formats. Selection of thin lines and compact layouts require care. [Evidence](VISUALIZATION_ACCEPTANCE.md) |
| P2 | Electronics and computation | Eighteen analog models, oscilloscope, FFT, logic, ARC16. Restricted SPICE, simplified device laws and bounded integration. General device transport and CPU timing are outside current scope. [Evidence](ELECTRICAL_ACCEPTANCE.md) |
| P2 | Matter | Seven real hydrogen states, ideal gas, harmonic dimer, curated PDB backbones, limited CIF/XYZ/MOL/SDF and small CMS samples. Extended material grades, isotope charts and arbitrary event selections are future work. [Detailed matrix](MATTER_ACCEPTANCE.md) |
| P2 | Quantum and cryptography | Bounded state vectors, toy educational algorithms and local crypto demonstrations. IBM adapter is IMPLEMENTED — PHYSICAL EXECUTION NOT VERIFIED. Separate optional acceptance. [Quantum](QUANTUM_ACCEPTANCE.md) · [Provider](HARDWARE_ACCEPTANCE.md) |
| P2 | Terminal and accessibility | Native Apple Silicon Ghostty and fallback PTY evidence exists for prior versions. New atlas, reduced motion, keyboard search, compact layouts and assistive technology require individual evidence. Secondary terminal and OS support depends on actual runtime tests. |
| P2 | Library, Intelligence Archive, Historical Gallery and research | Sourced articles, linked experiments and image plates. Verify current citations, file conditions, snapshot upgrades, project export and personal-data boundaries. [Sources](HISTORICAL_SOURCES.md) |
| P2 | Performance and release evidence | Measure startup, search, exports and terminal presentation separately. Captures from earlier releases are historical evidence. Record the current candidate and build in independent directories. |
| P3 | Optional expansion | Broader chemistry, additional historical dossiers, apparent-place astronomy, planetary surfaces, full SPICE, advanced CAD Booleans, extra terminals and physical IBM acceptance. [Readiness review](RELEASE_1_0_READINESS.md) |

Each row remains open until superseded by explicitly dated candidate evidence below. A previous release's manual acceptance is not a manual acceptance of this candidate.

## Candidate decision · 6 December 2026

**ARCHIMEDES 1.0.0-rc.2 is available for local scientific review on Apple Silicon macOS. Final 1.0.0 certification is BLOCKED.** The application and packaging source checkpoint is `c48dae7f2a4db1cffd5367d1cc47f9915aa8e1f9`. The subsequent evidence commit adds this report, screenshots and recording. The local release receipt identifies that commit and the working-tree check. The 14 accepted tags remain intact.

| Gate | Candidate result | Evidence or remaining decision |
|---|---|---|
| P0 · Local installation and offline operation | AUTOMATED VERIFIED | Both separately built packages extracted successfully on the native ARM64 host. Internal checksums, a new profile, an upgrade from 0.9, local integrity queries and binary removal were exercised. Removing the executable preserved the research database digest. |
| P0 · Historical research | AUTOMATED VERIFIED for tested formats | All five historical SQLite schemas upgraded to schema 6 with an individually verified backup. A forced stop during migration rolled back and retry succeeded. Unknown future schema refused without a write. The 0.9 executable rejected schema 6. Nine real 0.9 captures were upgraded, exported and compared with their original payloads. |
| P0 · Rights for unrestricted delivery | BLOCKED | The original silicon CIF specifies scientific-community use and attribution. The COD site states CC0 for the collection. Resolve unrestricted distribution of these exact bytes, or ship a separately validated substitute and keep historical datasets identifiable. The local scientific review package preserves the file and citation. NIST multi-element ASD is excluded. [Individual terms and review](ASSET_LICENSES.md) |
| P0 · Historical document matrix | Partial | Exact tagged original CAD, QASM and OBJ files, all SQLite schema levels and a real 0.9 multi-laboratory database were tested. A complete matrix of standalone recovery journals, optional provider job lifecycles and configuration files written by each introducing release has yet to be certified. |
| P0 · Accepted science and mandatory regressions | AUTOMATED VERIFIED and INDEPENDENTLY VALIDATED within the ranges below | Baseline and candidate ran with the original independent tolerances. No physical IBM resources were requested. |
| P1 · Security and failure recovery | AUTOMATED VERIFIED for exercised cases | Three findings fixed. Interrupted migration, refusal to replace an export and PTY restoration exercised. SIGKILL permits SQLite recovery on restart but gives a terminal process no opportunity to restore the terminal at the instant of termination. [Assessment](../SECURITY.md) |
| P1 · Data Manager | IMPLEMENTED | 54 bundled science/image records, 5,327,181 bytes. Size, hash, source, rights and integrity are visible. Named local vector editions can be inspected interactively. The 3D planetary scene still uses the historical bundled table. General import, removal and version selection for every dataset class are DEFERRED. |
| P1 · Atlas, tours, search and projects | IMPLEMENTED and AUTOMATED VERIFIED | 34 nodes and 35 relationships in the original graph, direct routes, six resumable tours, local search across catalogues and notes, command history and completion, selected-project export. Search remembers the last query. Documentation and equation indexing is selective. Bookmarks and attachments use the existing notebook machinery. |
| P2 · Access and compatibility | Partial | Keyboard, compact layout, reduced motion, theme switching and fallback have recorded evidence. VoiceOver usage with an actual assistive-technology operator and a full accessibility conformance audit are UNTESTED. |
| P3 · Physical provider execution | DEFERRED, optional | IMPLEMENTED — PHYSICAL EXECUTION NOT VERIFIED. Fixture, compilation, intent binding, reconciliation and duplicate-submission safeguards were tested offline. |

### Scientific and data inventory

| Laboratory | Scientific contracts and independent comparison |
|---|---|
| Precision Drafting and mathematics | Cartesian primitives, transforms, constraints, dimensions, restricted CAD interchange, inner/outer bounds on π and sampled surfaces. Independent interchange tests exercised external tooling. Curved intersections, associative dimensions and unsupported drawing entities retain their published limits. [Precision evidence](PRECISION_ACCEPTANCE.md) |
| Mechanical Workshop | Fourteen engineering experiments. Equations, units, input bounds and approximations are in each model's equations panel. Checks include equilibrium, kinematics, beams, control and fixed-step behavior. [Model register](MECHANICS.md) · [References](MECHANICAL_ACCEPTANCE.md) |
| Visualization | CPU projection, fitted bounds, depth, bounded meshes, convex extrusion and revolution. Projection, OBJ and STL tests ran. Historical CAD and mesh files were opened independently. [Rendering and geometry](VISUALIZATION_ACCEPTANCE.md) |
| Quantum and cryptography | State-vector evolution, seeded measurements, reduced states, educational algorithms and local cryptographic experiments. All 30 seeded Qiskit circuits (32 gates, 1–6 wires) met a 2×10⁻¹² absolute tolerance. Physical IBM execution is separate. [Scientific models](QUANTUM_ACCEPTANCE.md) · [Hardware boundary](HARDWARE_ACCEPTANCE.md) |
| Astronomy | Pinned JPL geometric vectors, HYG bright stars, interpolated states, Kepler and N-body teaching models, sky projection and relativity. Halving the Earth–Moon integration step reduced relative energy error from 8.55×10⁻⁹ to 2.14×10⁻⁹. Held-out and ERFA discrepancies matched the baseline table. [Reference calculations](ASTRONOMY_ACCEPTANCE.md) |
| Electrical, logic and ARC16 | Eighteen analog experiments, DC/AC/transient MNA, scope, FFT, digital propagation and bounded instruction retirement. The largest reported ngspice RC transient difference was 0.007163 V. Restricted SPICE and simplified devices retain their stated operating limits. [Independent comparisons](ELECTRICAL_ACCEPTANCE.md) · [ARC16](ARC16.md) |
| Matter and particles | 118 elements, CCD/PDB structure geometry, seven hydrogenic states, spectroscopy, cubic diffraction, material elasticity, ideal gas, harmonic dimer, decay, PDG particles and recorded CMS reconstructed objects. RDKit coordinates agreed to the reported precision, Gemmi recovered the same eight silicon sites. Dimer displacement error at 40 fs fell from 2.15×10⁻⁵ to 1.34×10⁻⁶ Å across two step halvings. Average survivors among 64 particles at one half-life were 31.71875 over 32 seeds. [Model and test inventory](MATTER_ACCEPTANCE.md) |
| Research and history | Library of Syracuse, Intelligence Archive, Historical Gallery, personal notes, graph, tours and reference sources. Captures retain the original measurements and dataset information supplied by their model. The release does not backfill missing uncertainties into old records. [Historical sources](HISTORICAL_SOURCES.md) |

The data manager joins the original image/astronomy manifest and matter manifest to per-item rights evidence. Its embedded editions include the December 2026 Horizons interval, HYG v4.1, CIAAW 2021 weights, the pinned element compilation, CCD structures, PDB 1CRN and 1BNA, COD 9008565 revision 291735, the 2024 PDG MC register and CMS records 300/301. The collider sample includes a derived display of a recorded diphoton candidate and 32 dimuon rows. The maximum absolute discrepancy from the rounded CMS dimuon mass column was 0.000815490 GeV/c². The sample does not establish a discovery. Each dataset keeps its individual terms. [Asset inventory](../assets/manifest.json) · [Matter versions](../assets/matter/manifest.json) · [CMS provenance and coordinate conventions](COLLISION_DATA.md)

### Persistence and release security

The accepted 0.9 executable captured a beam, CAD document, Bell state, mechanical assembly, solar scene, analog circuit, ARC16 program, caffeine and a recorded collision into a new private test profile. The migrated project export reproduced all nine saved attachments. Reopening the dimuon study reproduced the recorded dataset, event index, camera, transforms and simulation parameters. Its historical camera center and radius became explicit working-copy framing. Original database attachments remained byte-identical. Old tagged drawings converted to SVG, the tagged Bell QASM ran, and the tagged icosphere projected all its original edges. [Historical sources and fixtures](../tests/fixtures/historical/README.md) · [Upgrade contract](UPGRADE.md)

The baseline audit reported two medium findings and one low finding. The candidate protects profile directory permissions, neutralizes spreadsheet-active exported text and publishes notebook exports only to unused paths. Cargo audit checked 216 locked dependencies. Cargo-deny passed advisory, license, ban and source checks for the ARM64 target with duplicate-version warnings. Redacted Gitleaks history inspection found no secrets. Static diagnostics, supported file readers, seeded parser boundary cases, migrations and the network-denied provider tests complement that review. A legal opinion, exhaustive parser fuzzing and live provider verification are outside the recorded evidence. [Security review](../SECURITY.md) · [Dependency credits](DEPENDENCY_LICENSES.md)

### Performance and terminal compatibility

Measured on Apple M5, macOS 27.2. Startup to the first character-mode Atlas was 123 ms. An end-to-end search of a 10,000-note collection took a median 7.14 ms. The 1,976,783-byte project export completed in 29.09 ms. The paused process sampled at 0.0% CPU and 37,376 KiB RSS eight seconds after export. This is one process sample. Cold filesystem caches and peak memory were not measured. The 1,000 × 650 molecular CPU raster was 1.220 ms compared with 1.217 ms on 0.9. The active Ghostty mechanical scene had median 6.44 ms raster, 0.28 ms protocol setup, 15.56 ms draw/flush and 83.92 ms between application presentations across 88 frames. The oscilloscope had 11.47 ms draw/flush and 83.84 ms intervals over 85 frames. These are application-side measurements. The display compositor's presented frame rate was not instrumented. [Matched measurements](measurements/workstation.json)

| Environment | Build / tests | Interactive status |
|---|---|---|
| Apple Silicon macOS, Ghostty 1.4.0 | BUILT, AUTOMATED TESTS PASSED | INTERACTIVE ACCEPTANCE PASSED for the workflows below. NATIVE GRAPHICS VERIFIED. |
| Apple Silicon macOS, Terminal.app | Same native binary | FALLBACK VERIFIED for an actual character-mode Atlas and a local search. Other Terminal.app workflows remain UNTESTED. |
| Darwin xterm-compatible PTY | AUTOMATED TESTS PASSED | FALLBACK VERIFIED, including resize, raw-mode restoration and panic cleanup. |
| Linux ARM64 musl | Cross-check BLOCKED at bundled SQLite because the host lacks aarch64-linux-musl-gcc | UNTESTED |
| Linux x86_64, macOS x86_64 and Windows | No candidate build evidence | UNTESTED |
| Kitty, iTerm2, WezTerm, remote SSH and multiplexers | No candidate-specific runtime evidence | UNTESTED |

### Real Ghostty evidence

These observations used the running RC2 application, an isolated research profile, real keyboard and pointer events and window captures. The first illustration is a frame from the actual launch. The remaining numbered images are still captures. The links document an observed native session operated through macOS automation. Independent human usability and assistive-technology acceptance remain separate.

| Workflow | Real observation |
|---|---|
| A–C | Historical portrait and readiness line, Atlas, local scientific search and result selection. [Frontispiece](screenshots/workstation/01-frontispiece.png) · [Atlas](screenshots/workstation/02-atlas.png) · [Search](screenshots/workstation/search.png) |
| D–F | Opened and edited a lever drawing, ran a transmission and dragged a 3D assembly. [Drawing](screenshots/workstation/03-drafting.png) · [Transmission](screenshots/workstation/04-transmission.png) · [Rotated assembly](screenshots/workstation/assembly-rotated.png) |
| G–J | Built and sampled H/CX locally, opened the idle hardware control center, inspected sourced planetary positions and opened the planetarium. [Circuit](screenshots/workstation/06-quantum.png) · [Provider](screenshots/workstation/08-provider.png) · [Solar system](screenshots/workstation/09-solar.png) · [Sky](screenshots/workstation/12-planetarium.png) |
| K–M | Opened the low-pass circuit, inspected acquired scope traces and retired an ARC16 instruction. [Circuit](screenshots/workstation/13-electrical.png) · [Scope](screenshots/workstation/14-oscilloscope.png) · [Processor](screenshots/workstation/cpu-stepped.png) |
| N–Q | Inspected CCD caffeine, analytical orbital, sourced silicon and a genuine CMS candidate. Selected a dimuon record for the notebook calculation. [Molecule](screenshots/workstation/17-molecule.png) · [Orbital](screenshots/workstation/18-orbital.png) · [Crystal](screenshots/workstation/19-crystal.png) · [CMS](screenshots/workstation/20-collision.png) |
| R–T | Captured silicon, its crystal and a dimuon pair into one project, reopened it, exported the three records and opened the migrated schema-5 note. [Notebook](screenshots/workstation/22-notebook.png) · [Migrated entry](screenshots/workstation/migration.png) |
| U–Z | Changed theme, navigated by keys, blocked continuous ARC16 playback under reduced motion, retired one instruction explicitly, resized, left the image workspace and exited. Exact terminal settings were checked separately by PTY. [Theme](screenshots/workstation/theme.png) · [Reduced motion](screenshots/workstation/reduced-motion.png) · [Step](screenshots/workstation/reduced-motion-step.png) · [Resize](screenshots/workstation/resize.png) · [Cleanup](screenshots/workstation/cleanup.png) · [Exit](screenshots/workstation/terminal-restored.png) |

[Watch the native overview](screenshots/workstation/overview.mp4) · [Browse all 22 showcase subjects and supporting captures](screenshots/workstation)

### Full regression receipt

Formatting, workspace Clippy with warnings denied, 77 ordinary Rust tests, both separately run optimized profiling tests, release build and Cargo audit passed. The network-denied Python run passed astronomy (6), CAD interchange (5), electrical (8), provider safeguards (7), historical documents (2), matter (6), mechanics (7), migrations (2), quantum adapter (3), terminal (11), visualization (4) and workstation (3). The main PTY driver skips its panic injection when run standalone. Cargo executes that case with the dedicated test binary. The 30-circuit Qiskit comparison is a separate program. No scientific tolerance changed for this candidate.

The primary release work remaining is to close the two P0 rows above. Secondary platform certification, screen-reader user testing, expansion of the dataset manager, broader model cataloguing, additional scientific datasets and physical IBM verification retain independent status. Distribution to a public repository or registry requires a separate operator decision.

### Packaging and installed build

Two independent Git archives of the candidate source were compiled in clean directories with distinct Cargo target directories. The pinned rustc was 1.98.0 (88d9e12ae 2026-08-18), the deployment target was macOS 12.0 and the target triple was aarch64-apple-darwin. The build script used the lockfile, offline compilation and path remapping. The package tool generated deterministic tar/gzip output, a 179-component CycloneDX 1.5 inventory, bundled data hashes, third-party notices and corresponding source for the MPL component. Both executable digests and both archive digests matched. This establishes reproducibility on this host and toolchain. It does not measure independent-host reproducibility.

| Artifact | Bytes or coverage | SHA-256 |
|---|---:|---|
| ARM64 review archive | 13,063,542 bytes | `a4f59a4fccd5c2a6acd1a629775fca8edd254391306f1008e8b7188802c29102` |
| Installed executable | ARM64 | `03bf42fc3c4b10236171b84fbcd3a82eae9a4ba1c0cabf7df4e6513d17769ad5` |
| release.json | Build and dataset inputs | `33f7ea309c8dd567bfee515a2b166577be8ea05c7868b6ef2f62b21ce8becb60` |
| sbom.cdx.json | Target component inventory | `d9717e255ab88e7a854bac2ee64e70c7310b9742550773adf3074e77b7c60c18` |

All 358 listed archive members passed internal checksum verification in both extractions. The packaged executable was installed in the user Cargo bin directory and launched into the Scientific Discovery Atlas in Ghostty. macOS Accessibility exposed the Atlas heading in Ghostty's AXTextArea. This tests accessibility-tree visibility of the heading only. The application is local and offline. There is no final 1.0.0 tag. The evidence commit can be identified with `git log -1 --format=%H -- docs/RELEASE_1_0_ACCEPTANCE.md`. The external acceptance receipt records the exact evidence commit and observed clean working tree.

For the next review, prioritize recovery journals and provider/configuration fixtures across historical writers, the silicon redistribution decision and broader model-by-model help coverage. Additional walkthroughs with screen-reader users and secondary terminal owners can proceed independently.
