# ARCHIMEDES

[![ARCHIMEDES — From ancient geometry to modern quantum science. Three Ghostty viewport details show a compound gear train, Saturn’s rings and an analytical hydrogen orbital.](docs/showcase/hero/workstation-montage.jpg)](docs/showcase/README.md)

**[Watch the 73-second Ghostty demonstration](docs/showcase/demonstrations/workstation.mp4) · [Explore the full gallery](docs/showcase/README.md) · [Download 1.1.0 for Apple Silicon](https://github.com/Muzzy5150/ARCHIMEDES/releases/tag/v1.1.0)**

An offline-first, terminal-native scientific workstation for engineering, mathematics, quantum computing, astronomy, electronics, particle physics and computational neuroscience. Follow a relationship in the Discovery Atlas, open an experiment, measure the result and keep it in a local research notebook.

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

## Computational neuroscience

With separately installed scientific packs and dependencies, the locally tested adult fly experiment models **127,400 neurons and 14,687,178 directed connections** using FlyWire v630 connectivity and published Shiu dynamics. Select sourced neuronal reconstructions, stimulate cells, silence outgoing synapses, compare matched trials, or replay a recorded intervention. The optional embodied experiment uses NeuroMechFly body physics and a locomotion controller. Sensory and motor mappings are engineered. The controller can produce movement even with zero neural spikes.

The core download contains the simulation code and pack manager. Fly, worm and mammalian scientific packs and their derived imagery are withheld. The setup guide gives official source URLs, pinned editions, disk requirements and local verification commands. [Setup and local imports](docs/NEUROSCIENCE.md#install-optional-packs) · [Behavioral experiments](docs/NEUROSCIENCE_DEV3.md) · [Shiu reference model](https://github.com/philshiu/Drosophila_brain_model) · [FlyWire Codex](https://codex.flywire.ai/)

## Evidence and provenance

The release was checked against independent scientific software and published numerical data. All 30 Qiskit reference circuits agreed to the specified amplitude tolerance. RDKit checked molecular coordinates, Gemmi checked silicon geometry, and CMS event masses were compared with the published rounded values. Two clean ARM64 builds produced identical archives. The filtered source produced the same executable. Model assumptions, observed discrepancies and platform limits are recorded in the [1.1.0 validation summary](docs/VALIDATION_1_1.md).

ARCHIMEDES is an independent Rust implementation inspired by the original Java ArchimedesCAD project. The application source is MIT-licensed. Data, artwork, dependencies and screenshots retain their individual terms. Preserve the supplied credits when sharing them. [Architecture](docs/ARCHITECTURE.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [MIT license](LICENSE) · [Notices](NOTICE) · [Scientific sources](docs/MATTER_SOURCES.md) · [Showcase credits](docs/showcase/credits.md)
