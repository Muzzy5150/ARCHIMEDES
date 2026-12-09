# ARCHIMEDES

[![ARCHIMEDES Life Sciences editorial montage of RC.2 headless views and native 1.1.0 CAD and astronomy views](docs/showcase/hero/life-sciences-preview.jpg)](docs/showcase/life-sciences/README.md)

*From ancient geometry to modern quantum science.*

ARCHIMEDES is an offline-first, terminal-native scientific workstation. Explore a subject in the Discovery Atlas, open a laboratory, and preserve the measurements, inputs and assumptions in a local research notebook.

## Life Sciences preview

The local 1.2.0-rc.2 candidate adds a pharmaceutical workbench for constructing molecules, inspecting deposited protein–ligand coordinates, and comparing published MCF7 measurements with HSA and Bliss expectations. The Biomedical Laboratory brings recorded ECG, anatomical surfaces and registered CT and MRI phantom measurements into the same notebook.

| Deposited caffeine receptor | Registered CT segmentation | Flexible-water trajectory |
| --- | --- | --- |
| [![3RFM receptor](docs/showcase/life-sciences/20-receptor.png)](docs/showcase/life-sciences/20-receptor.png) | [![QIBA CT segmentation](docs/showcase/life-sciences/40-registered-segment.png)](docs/showcase/life-sciences/40-registered-segment.png) | [![OpenMM trajectory](docs/showcase/life-sciences/44-water-trajectory.png)](docs/showcase/life-sciences/44-water-trajectory.png) |

These headless RC.2 views document a local research candidate. Native Ghostty acceptance is deferred. Independent measured biological replication remains unvalidated. The single physical phantom measurement was 6.678% below its reference volume. Vina 1.2.7 executed its benchmark, but its best-scoring pose missed the deposited ligand by 12.323 Å. The workstation supports research and education and has no approval for diagnosis or prescribing.

**[Watch the flexible-water trajectory](docs/showcase/life-sciences/flexible-water.webp) · [Browse 22 Life Sciences captures](docs/showcase/life-sciences/README.md) · [Explore the 1.1.0 native showcase](docs/showcase/README.md) · [Watch the 73-second demonstration](docs/showcase/demonstrations/workstation.mp4) · [Download stable 1.1.0](https://github.com/Muzzy5150/ARCHIMEDES/releases/tag/v1.1.0)**

[![The running Scientific Discovery Atlas with the laboratory directory and navigable knowledge graph](docs/showcase/screenshots/atlas.png)](docs/showcase/screenshots/atlas.png)

## Install on Apple Silicon

Download the [ARM64 archive and checksums](https://github.com/Muzzy5150/ARCHIMEDES/releases/tag/v1.1.0). In a **fresh directory** containing the archive, verify and launch it in Ghostty.

```sh
file=archimedes-1.1.0-aarch64-apple-darwin.tar.gz
printf '%s  %s\n' c6738ecdce80a0d8ab5f04bd0b6138353bddf0cf66dd4df9b62cf3007ad6d0ba "$file" | shasum -a 256 -c - &&
  tar -xzf "$file" &&
  cd archimedes-1.1.0-aarch64-apple-darwin &&
  shasum -a 256 -c SHA256SUMS >/dev/null &&
  bin/archimedes --skip-intro
```

The core works offline after extraction. Keep the extracted directory together for optional adapters. Apple Silicon macOS with Ghostty is the release-tested platform. [Command-line download, PATH setup, upgrades, source builds and uninstall](docs/PUBLIC_INSTALL.md)

## Neuroscience & Connectome Laboratory

Explore biological nervous systems inside your terminal: rotate reconstructed neurons, inspect synaptic connectivity, stimulate or silence cells, compare neural activity, and run a virtual fruit fly with synchronized brain and body physics.

**127,400 modeled neurons · 14,687,178 directed connections · 166 detailed fly neuron reconstructions**

The following independently published reference images introduce the biological anatomy and the upstream simulation technology. **They are not screenshots of ARCHIMEDES.**

| Fruit fly (*Drosophila melanogaster*) | NeuroMechFly body model |
|---|---|
| [![Macro photograph of an adult fruit fly](https://upload.wikimedia.org/wikipedia/commons/7/7a/Drosophila_melanogaster_53362116.jpg)](https://commons.wikimedia.org/wiki/File:Drosophila_melanogaster_53362116.jpg) | [![EPFL's articulated NeuroMechFly model of an adult fruit fly](https://actu.epfl.ch/image/118987/1108x622.jpg)](https://actu.epfl.ch/news/neuromechfly-a-digital-twin-of-drosophila/) |
| Alexis, iNaturalist / Wikimedia Commons, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). | EPFL / Pavan Ramdya (2022), [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Upstream model reference, not an ARCHIMEDES simulation capture. |

| Fruit fly brain microscopy | Adult male fly central nervous system |
|---|---|
| [![Confocal microscopy showing overlapping expression patterns in a Drosophila brain](https://upload.wikimedia.org/wikipedia/commons/d/dd/Drosophila_melanogaster_brain_expression_patterns.jpg)](https://commons.wikimedia.org/wiki/File:Drosophila_melanogaster_brain_expression_patterns.jpg) | [![Three views of neuron positions in the adult male fly brain and ventral nerve cord](https://upload.wikimedia.org/wikipedia/commons/2/2a/MaleCNS_v1.0_Drosophila_male_central_nervous_system%2C_neuron_positions_in_three_views.png)](https://commons.wikimedia.org/wiki/File:MaleCNS_v1.0_Drosophila_male_central_nervous_system,_neuron_positions_in_three_views.png) |
| Jenett, Schindelin & Heisenberg (2006), [original study](https://doi.org/10.1186/1471-2105-7-544), [CC BY 2.0](https://creativecommons.org/licenses/by/2.0/). | Jason Alan Snyder, SuperTruth; data: MaleCNS v1.0 (HHMI Janelia, Cambridge, MRC LMB, Google Research), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Separate reference dataset, not the female FlyWire v630 simulation. |

All four linked images are reproduced as published, without edits; their individual licenses remain separate from the MIT-licensed application. See the linked source pages for full credits.

### Embodied fruit fly

The optional fly experiment couples the published Shiu connectome-constrained neural model (FlyWire v630) to NeuroMechFly body physics and a locomotion controller. Explore a 3D neural atlas, isolate individual neurons, inspect incoming and outgoing connections, observe spike rasters and membrane voltage traces, edit a virtual habitat, and schedule reversible neural interventions. Save checkpoints and compare matched experiments or replay a recorded brain–body trajectory.

| Other biological systems | Available experiment or viewer |
|---|---|
| *C. elegans* | A reconstructed 24-neuron circuit with 682 directed contacts, an adult anatomy explorer, and educational stimulation and silencing experiments. |
| Adult male fruit fly | Selected sourced brain and ventral nerve cord reconstructions. |
| Larval fruit fly and zebrafish | Selected reconstructed neuronal morphologies. |
| Mouse and human | Selected cortical neuron reconstructions, recorded electrophysiology and matched single-cell GLIF computational models. |

The locally verified 10-second fly experiment advances the full modeled network; the laboratory also supports controlled sensory deprivation, motor-command replay and controller-only comparisons. Brian2 reference spike trains and ten AllenSDK GLIF sweeps were reproduced in the tested protocols. [Scientific validation](docs/VALIDATION_1_1.md)

The sensory and motor mappings are engineered, and the locomotion controller can produce movement with zero neural spikes. These experiments do not establish natural fly behavior, consciousness or complete human brain emulation.

### Run the neuroscience laboratory

After installing the required optional scientific packs and dependencies:

```sh
bin/archimedes neuro
bin/archimedes neuro fly
bin/archimedes neuro fly organism workbench 1000
bin/archimedes neuro morphology human
bin/archimedes neuro recording mouse
```

The public core contains the simulation code and pack manager, but not the withheld scientific packs or their private screenshots and recordings. Obtain the pinned datasets from their official sources as permitted; once installed, experiments run locally. [Install optional packs](docs/NEUROSCIENCE.md#install-optional-packs) · [Behavioral experiments](docs/NEUROSCIENCE_DEV3.md) · [Shiu reference model](https://github.com/philshiu/Drosophila_brain_model) · [FlyWire Codex](https://codex.flywire.ai/) · [NeuroMechFly](https://neuromechfly.org/) · [MaleCNS](https://male-cns.janelia.org/)

## Inside the workstation

| Precision engineering | Quantum computing |
|---|---|
| [![A three-dimensional gear train turning in the scientific viewport](docs/showcase/animations/transmission.webp)](docs/showcase/screenshots/transmission.png) | [![Bell circuit with calculated amplitudes and sampled measurement counts](docs/showcase/screenshots/quantum-circuit.png)](docs/showcase/screenshots/quantum-circuit.png) |
| Rotate a compound transmission, inspect the driver and driven gears, then open its mechanical model. | Apply a Hadamard and a controlled-X. The ideal calculation assigns equal probability to 00 and 11. |

| Astronomy | Electronics |
|---|---|
| [![Saturn globe and educational ring geometry with its observation register](docs/showcase/screenshots/saturn.png)](docs/showcase/screenshots/saturn.png) | [![Two channels of a square-wave RC response with voltage and time cursors](docs/showcase/screenshots/scope.png)](docs/showcase/screenshots/scope.png) |
| Inspect a planet at a covered JPL epoch. Saturn’s three ring bands are analytical geometry. | Measure the delay between the input edge and the voltage across the capacitor. |

| Molecular science | Particle physics |
|---|---|
| [![Caffeine’s ideal coordinates rendered as atoms and bonds beside the measurement register](docs/showcase/screenshots/caffeine.png)](docs/showcase/screenshots/caffeine.png) | [![A recorded CMS diphoton candidate projected into a three-dimensional event display](docs/showcase/screenshots/cms.png)](docs/showcase/screenshots/cms.png) |
| Select atoms in wwPDB component CFF and measure their separation in ångströms. | Inspect the reconstructed photons from a CERN educational event and their combined invariant mass. |

[See the drafting board, ARC16 registers, Earth surface, silicon cell, Bloch sphere and research notebook at native capture resolution.](docs/showcase/README.md)

## Try an experiment

Run these from the extracted directory. Inside the workstation, press `:` to enter a command and **Enter** to apply it.

```sh
bin/archimedes visualize compound
bin/archimedes quantum bell
bin/archimedes astronomy surface body=Saturn
bin/archimedes electrical cpu sum
bin/archimedes matter molecules CFF
```

In the molecular studio, enter `:matter measure 1 2`, then `:capture Caffeine | First atom pair`. Open `:notebook` to inspect the saved result. A new measurement has its own record. [Research and navigation](docs/WORKSTATION.md) · [CLI reference](docs/COMMANDS.md)

| Laboratory | Work at the bench |
|---|---|
| Drafting, mathematics and mechanics | Edit layered CAD drawings with dimensions and snapping, compare polygon bounds on π, or explore 14 mechanical experiments with measured outputs. [Drafting](docs/PRECISION.md) · [Mechanics](docs/MECHANICS.md) |
| Scientific visualization | Orbit CPU-rendered meshes, inspect geometry and extrude a supported closed CAD profile. OBJ and STL interchange are available. [3D guide](docs/VISUALIZATION.md) |
| Quantum and cryptography | Edit state-vector circuits, inspect a Bloch vector, interchange supported OpenQASM and run local classical or post-quantum experiments. The optional IBM adapter has approval safeguards. Physical execution remains unverified. [Quantum](docs/QUANTUM.md) · [Provider](docs/PROVIDER.md) |
| Astronomical Observatory | Explore JPL state vectors, a catalog of 1,625 stars, transfer calculations and idealized orbital models. The bundled vectors cover December 2026 through 1 January 2027 at 00:00 TDB. [Data and coverage](docs/ASTRONOMY_DATA.md) |
| Electrical Laboratory and ARC16 | Inspect 18 analog experiments, DC/AC and transient results, oscilloscope traces, FFT bins and digital logic. Assemble an ARC16 program and step through registers, memory and execution traces. [Workbench](docs/ELECTRICAL.md) · [Processor](docs/ARC16.md) |
| Matter and particles | Explore all 118 elements, ideal and experimental structures, orbitals, crystal geometry, thermodynamics and sourced CMS events. [Matter guide](docs/MATTER.md) · [Collision data](docs/COLLISION_DATA.md) |
| History and research | The Library of Syracuse and Intelligence Archive connect historical sources to experiments. Personal projects collect drawings, measurements, scientific references and reproducible records. [Sources](docs/HISTORICAL_SOURCES.md) |

## Evidence and provenance

The release was checked against independent scientific software and published numerical data. All 30 Qiskit reference circuits agreed to the specified amplitude tolerance. RDKit checked molecular coordinates, Gemmi checked silicon geometry, and CMS event masses were compared with the published rounded values. Two clean ARM64 builds produced identical archives. The filtered source produced the same executable. Model assumptions, observed discrepancies and platform limits are recorded in the [1.1.0 validation summary](docs/VALIDATION_1_1.md).

ARCHIMEDES is an independent Rust implementation inspired by the original Java ArchimedesCAD project. The application source is MIT-licensed. Data, artwork, dependencies and screenshots retain their individual terms. Preserve the supplied credits when sharing them. [Architecture](docs/ARCHITECTURE.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [MIT license](LICENSE) · [Notices](NOTICE) · [Scientific sources](docs/MATTER_SOURCES.md) · [Showcase credits](docs/showcase/credits.md)
