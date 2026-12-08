# ARCHIMEDES 0.9.0 acceptance

**Local release, 6 December 2026.** The starting tree was clean at `be0b90e6603e99488c869ccf4cc7c5599382baa9`, tagged `v0.8.0`. The final source checkpoint is the local tag `v0.9.0`. Resolve its full commit with `git rev-parse 'v0.9.0^{commit}'`. The installed arm64 executable and the tested release binary matched byte for byte. The installed application opened the computed caffeine conformer in Ghostty 1.4.0 on Apple M5, macOS 27.2. Its SHA-256 and benchmark samples are recorded in the measurements file. [Installed window](screenshots/matter/installed.png) · [Measurements](measurements/matter.json)

This release delivers a bounded collection of measured data, computed structures and teaching models. It uses the existing terminal lifecycle, renderer, CAD and circuit models, astronomy and quantum experiments, library and notebook database. The 1.0 review lists open work across the workstation. [Operator guide](MATTER.md) · [Architecture](ARCHITECTURE.md) · [1.0 readiness](RELEASE_1_0_READINESS.md)

## Native Ghostty workflows

The following evidence comes from actual application windows. The scientific workflows and notebook tests used a disposable local profile and denied network access. The installed launch used the workstation profile. The collision recording consists of 25 window captures taken during one mouse drag, encoded with their measured frame intervals.

| Item | Result | Evidence and scope |
|---|---|---|
| A | Passed | Advanced from hydrogen through all 118 entries by keyboard in the installed application. [Oganesson](screenshots/matter/oganesson.png) |
| B | Passed | Pinned hydrogen and selected helium. The register showed the hydrogen interval and helium value with uncertainty. [Comparison](screenshots/matter/comparison.png) |
| C | Passed | Rotated the 24-atom computed caffeine conformer using the mouse. [Molecular viewport](screenshots/matter/rotation.png) |
| D | Passed | Measured the O–H distance and the H–O–H angle using the CCD ideal water geometry. Its displayed angle was 106.82936°. [Distance](screenshots/matter/water-distance.png) · [Angle](screenshots/matter/water-angle.png) |
| E | Passed | Loaded a separately generated RDKit methanol file. The unedited SDF export matched every original byte. Moved an atom, undid and reapplied the move and exported the edited native study. [Import](screenshots/matter/import.png) |
| F | Passed for bundled models | Inspected the fitted backbone of crambin and both strands of the B-DNA dodecamer. [1CRN](screenshots/matter/protein.png) · [1BNA](screenshots/matter/dna.png) |
| G, H | Passed for seven real states | Opened 2pz and changed the state to 3s. The quantum numbers, nodes, energy and density surface changed together. [2pz](screenshots/matter/orbital.png) · [3s](screenshots/matter/orbital-next.png) |
| I | Passed with a local source file | Imported an actual NIST ASD hydrogen CSV, selected a fine-structure transition and inspected its air wavelength, uncertainty, reference and level-derived energy. The measured CSV and its two source-bearing screenshots remain in the operator's local acceptance directory. Bundling a curated NIST collection is blocked on redistribution rights. |
| J | Passed for hydrogen | Switched from the local ASD lines to the analytical vacuum Balmer series. The comparison below uses level-derived vacuum frequency for the selected fine-structure line. [Analytical spectrum](screenshots/matter/balmer.png) |
| K, L | Passed for supported cells and geometric diffraction | Inspected and replicated sourced silicon. Changed to ideal fcc, selected (111), and inspected the first-order Bragg angle. [Silicon](screenshots/matter/silicon.png) · [Replication](screenshots/matter/replication.png) · [Plane](screenshots/matter/diffraction.png) |
| M, N | Passed for the harmonic dimer | Started and paused velocity Verlet and inspected kinetic, potential and total-energy drift. [Dimer](screenshots/matter/dimer.png) · [Diagnostics](screenshots/matter/conservation.png) |
| O | Passed for the ideal gas | Ran a seeded reflecting gas chamber and inspected its instantaneous kinetic temperature and analytical equilibrium pressure. [Chamber](screenshots/matter/thermo.png) |
| P | Passed | Opened the PDG particle register and changed the selected particle. [Particle register](screenshots/matter/particles.png) |
| Q | Passed | Opened reconstructed dimuon momenta and the 2012 diphoton candidate. Dragged the candidate camera in the native viewport. [Candidate](screenshots/matter/candidate.png) · [Recording](screenshots/matter/candidate-orbit.mp4) |
| R | Passed for the recorded muon pair | Calculated the pair mass from the published momenta and inspected it alongside the CSV mass. Arbitrary object pairing is deferred. [Dimuon calculation](screenshots/matter/dimuon.png) |
| S, T | Passed | Captured the analysis, changed workspace, reopened the saved study and captured a reproduced result. The two numerical payloads matched exactly. The capture retained run, event, original row, dataset digest, camera and preview. [Reopened event](screenshots/matter/reopened.png) |
| U | Passed | Resized a native collision viewport and opened preferences. The old detector image cleared. [Compact viewport](screenshots/matter/compact.png) · [Preferences after transition](screenshots/matter/cleanup.png) |
| V | Passed for the documented routes | Transferred silicon [100] to the existing beam and confirmed its source reference in the saved note. Applied a recessional Doppler shift and opened the Observatory blackbody model. Followed silicon to the archive and switching circuit, then opened the logic bench and ARC16. Opened the two-path quantum experiment from an orbital. Reproduced the collision notebook. [Beam](screenshots/matter/beam.png) · [Blackbody](screenshots/matter/blackbody.png) · [Semiconductor dossier](screenshots/matter/semiconductor.png) · [Switch](screenshots/matter/switch.png) · [Logic](screenshots/matter/logic.png) · [ARC16](screenshots/matter/arc16.png) · [Quantum](screenshots/matter/quantum-link.png) |

The archive includes four new dossiers and one historical photograph with individual attribution. The seeded decay experiment also ran in the native viewport. [Archive](screenshots/matter/archive.png) · [Curie photograph](screenshots/matter/curie-photo.png) · [Decay](screenshots/matter/decay.png)

## Scientific provenance and interchange

The manifest covers **21 scientific files, 276,630 bytes**. It includes retrieval dates, original URLs, edition, processing, uncertainties, units and file digests. The photographic manifest is separate. [Scientific manifest](../assets/matter/manifest.json) · [Source and rights register](MATTER_SOURCES.md)

| Content | Bytes | Source edition and terms |
|---|---:|---|
| 12 ideal molecular structures | 10,924 | wwPDB Chemical Component Dictionary, per-entry revisions, CC0 |
| Crambin and B-DNA atomic models | 125,955 | wwPDB 1CRN revision 9 and 1BNA revision 4, CC0 |
| Element compilation and weights | 41,034 + 1,965 | Bowserinator commit a485953, CC BY-SA 3.0. Public-domain periodictable 2.1.0 tabulation of the 2021 standard weights |
| Silicon crystal and elasticity | 5,086 + 333 | COD 9008565 revision 291735, scientific community use with attribution under the original header. Zhang et al. 2014, CC BY |
| Particle mass/width selection | 4,844 | Particle Data Group, 31 May 2024 MC table, CC BY 4.0 |
| CMS dimuon and diphoton subsets | 6,065 + 80,424 | McCauley, CERN Open Data records 301 and 300, 2014, CC0 |

Record 301 supplies 32 rows of reconstructed muon four-momenta. Run 140124, event 1008000431 gives 3.07334 GeV/c² from the printed components and 3.07324 GeV/c² in the published mass column. Record 300 supplies the 2012 diphoton candidate in run 199319, event 641436592. Its display interpolates endpoints and tangents for 130 associated tracks and shows the 32 highest-energy barrel hit cells. The candidate classification describes the source sample. [CMS dimuons](https://opendata.cern.ch/record/301) · [CMS candidates](https://opendata.cern.ch/record/300) · [Processing and conventions](COLLISION_DATA.md)

Supported external interchange includes one-frame XYZ, single-record V2000 MOL/SDF, explicit P1 CIF and the pinned silicon CIF with its validated symmetry expansion. The curated PDB models retain their original PDB records. Molecular edits travel in a versioned native JSON study. Supported geometry, CSV/Markdown measurements and PNG/SVG exports use the documented project or notebook commands. [Molecular formats](MOLECULAR_FORMATS.md) · [Crystal subset](CRYSTAL_DATA.md)

## Independent numerical checks

| Quantity | Observed discrepancy or result |
|---|---|
| Molecular coordinates, geometry and mass | RDKit reproduced all 12 structures' coordinates with maximum discrepancy 0 Å. Ethanol distance, angle and signed dihedral agreed to nine decimal places. Maximum difference between CCD formula mass and RDKit molecular weight was 0.004 Da. |
| Analytical hydrogen states | Independent spherical midpoint quadrature integrated all seven densities. Maximum absolute normalization error was 0.000781122 on 3dz2. The suite also checks the 2s radial zero and 2pz nodal plane. |
| Spectral comparison | The finite-mass Rydberg prediction for n=3→2 was 656.469606 nm in vacuum. The selected 3d 3/2→2p 1/2 transition's level-derived vacuum wavelength was 656.452256 nm. The difference was 0.017351 nm. The analytical model omits fine structure. The source labels its observed wavelengths as air wavelengths. |
| Crystal geometry | Gemmi independently expanded the published asymmetric unit to the identical eight silicon positions. The cell volumes agreed to ten decimal places. The cubic (111) calculation matched the analytical Bragg angle. |
| Molecular dynamics | At 40 fs, step sizes 1, 0.5 and 0.25 fs gave displacement errors of 2.149×10⁻⁵, 5.371×10⁻⁶ and 1.343×10⁻⁶ Å. Halving the step reduced error by approximately four. |
| Thermodynamics and decay | Reflections preserved individual speeds. Pressure matched NkT/V. Across 32 seeds the mean surviving population at one half-life was 31.71875 from an initial 64, against an expectation of 32. |
| Collider calculations | A separate Python calculation agreed with all 32 pair masses to eleven decimal places. The maximum difference from the published rounded mass column was 0.000815489337 GeV/c². |

Repeat the independent checks with the release binary, RDKit and Gemmi. Both readers ran for this acceptance. [Reference test source](../tests/matter_reference.py)

## Regression and performance

The baseline and release passed format, Clippy with warnings denied, the workspace tests, release build and dependency audit. The release passed **75 Rust tests** plus the two separately invoked release-profile tests. Cargo audit scanned 216 dependencies against 1,617 advisories. The macOS network-denied reference run covered astronomy (6), CAD exchange (5), electrical (8), hardware safeguards (7), matter (6), mechanics (7), quantum adapters (3), visualization (4) and PTY behavior (11 passed). The PTY runner reserves its panic-injection case for Cargo, where it passed. Qiskit matched the complex amplitudes of 30 circuits of 32 gates within 2×10⁻¹². All 18 analog examples also produced transient solutions offline. The Rust model suite exercised all 14 mechanical experiments.

The external comparisons included ngspice, independent CAD files, OBJ/STL, DE440s and held-out Horizons samples. The ngspice divider discrepancy was 0 V, the AC sweep gain discrepancy was 1.56×10⁻¹⁵, and the RC transient discrepancy reached 0.00717 V at the tested resolution. The DE440s Earth comparison differed by 3.69×10⁻⁵ km. The installed binary's offline doctor reported valid assets, configuration and database. Physical IBM hardware acceptance remains outstanding. All provider tests used local safeguards or mock transport.

| Apple M5 measurement | Result |
|---|---:|
| Median CPU raster at 1000×650, caffeine / crambin / DNA | 1.181 / 1.776 / 0.545 ms |
| Median CPU raster at 1000×650, silicon / 2pz / diphoton event | 0.172 / 4.922 / 0.191 ms |
| 2pz scene load including density-grid evaluation and isosurface construction | 3.317 ms |
| Median 96-site XYZ import / dimuon parse and calculation, including process startup and output | 2.915 / 2.798 ms |
| 4,096 dimer steps including process startup and output | 2.651 ms |
| Paused 96-site structure process, six samples | 37,600 KiB RSS, 0.0% reported CPU at every sample |
| Native 999×620 mixed-workspace history, median raster / protocol setup / draw and flush | 0.492 / 0.768 / 2.524 ms |
| Existing compound gear, solar system and Bloch raster, 0.8.0 → 0.9.0 at 1000×650 | 5.726 → 5.763, 0.184 → 0.182, 0.151 → 0.153 ms |

RSS is the observed process footprint after import. Peak allocation during construction and display-server presentation latency remain unmeasured. Frame intervals in the raw history include pauses during operator interaction. [Detailed samples](measurements/matter.json)

## Deferred scope and release gates

- **Spectroscopy and astronomy.** Local hydrogen ASD import and analytical Balmer lines passed. The requested bundled multi-element ASD collection awaits redistribution clearance. A licensed observed stellar spectrum, absorption rendering and multi-element overlays remain open.
- **Elements and structures.** Property coverage varies across elements. Isotope inspection, a full discovery timeline, additional property filters, the rest of the requested molecule list, arbitrary PDB/mmCIF import, alternate conformers and expanded editing/interchange remain open.
- **Atomic models and crystals.** Seven real hydrogen states and the documented cubic/P1 work are available. Complex states, operator-adjustable resolution, historical atomic model experiments, general symmetry expansion, reciprocal-space patterns and powder intensities remain open.
- **Materials, simulations and particles.** The validated material transfer covers directional silicon elasticity. The simulation collection covers the harmonic dimer, ideal reflecting gas and seeded decay. Broader material categories, Lennard-Jones ensembles, thermodynamic cycles, evaluated isotope charts, detailed antiparticle comparisons, free event-pair selection and mass histograms remain open.
- **Archive and optional chemistry.** The expanded history collection covers four dossiers. Additional requested subjects, historical plates, molecular Hamiltonians and reference quantum-chemistry adapters remain future work.
- **Release engineering.** Complete cross-platform and accessibility acceptance, per-item redistribution review for wider distribution, reproducible packaging and notebook migration testing before a public 1.0 release. The repository and release tag remain local. [Readiness review](RELEASE_1_0_READINESS.md)
