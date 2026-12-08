# Neuroscience & Connectome Laboratory

Open a named persistent arena with `archimedes neuro fly organism workbench 1000`. Space runs or pauses, 3 opens the dorsal editor, 8 checkpoints, 9 saves the arena, and W captures the trial. [Habitat, scheduled interventions and paired experiments](NEUROSCIENCE_DEV3.md)

The [dev.2 experimental guide](NEUROSCIENCE_DEV2.md) covers the regional atlas, virtual habitat, adult worm and same-cell electrophysiology.

ARCHIMEDES 1.1.0-dev.1 opens a reconstructed worm circuit, an optional embodied adult fly, and experimental neuroanatomy and electrophysiology collections. All experiments run locally after the operator installs the desired pack.

## First experiment

Open **Neuroscience & Connectome Laboratory** from the directory, type `:neuro`, or run `archimedes neuro`. The initial neuron is ASHL. Its 13 annotated contacts onto AVAL and 11 onto AIAL are visible in the inspector. Counts apply to this 24-cell induced subgraph.

1. Press **Space** to run. Brass shows the modified voltage trace and blue shows the baseline. Identical traces overlap. The raster shows threshold events from all 24 cells in the modified trial.
2. Press **X** to hold ASHL at rest. The modified raster goes quiet while the baseline keeps firing. Press **X** again to undo the clamp. Each change reruns the pair from time zero.
3. Select a neurite with the mouse, use **↑/↓**, or enter `:neuron AVAL`. **S** toggles an additional drive in the modified trial. **D** selects the common drive for both trials. **←/→** orbit, **[ / ]** tilt, and **+ / −** zoom. **.** steps one millisecond, **R** resets the clock. **F1** opens the instrument guide.
4. Enter `:capture ASHL comparison | #neuroscience`. Use `:neuro-note ID` to recompute an editable copy. Reopening checks the pack digest, model identifier and both sets of numerical results. The notebook retains the original result.

```sh
archimedes neuro info
archimedes neuro inspect ASHL
archimedes neuro run 250 ASHL ASHL
archimedes neuro run 250 ASHL - AVAL
```

### Structural evidence and model assumptions

Witvliet et al. reconstructed the adult hermaphrodite head in Dataset 8. The local importer checks the original skeleton and chemical synapse files against pinned digests. It retains both members of 12 named classes, every eighth point and both endpoints of each source branch. Coordinates are converted from nm to µm and rounded to four decimals. Contacts count distinct postsynaptic partners at each presynaptic site. The 682 contacts form 104 directed pairs. Gap junctions, partners outside the subset and synapse sizes are omitted. Structural geometry and connectivity come from the same specimen. [Study](https://doi.org/10.1038/s41586-021-03778-8) · [Source edition](https://github.com/dwitvliet/nature2021/tree/0646af9d25896ae660f97d462eab2d67282f5625)

The educational leaky integrate-and-fire model advances at 1 ms. With resting potential −65 mV and time constant 20 ms, each step applies the exact passive solution under constant drive, then adds 1.25 mV per arriving contact. A crossing at −50 mV resets the cell and starts two refractory steps. Spikes arrive on the next step. The default drive shifts the equilibrium by 32 mV. All connections are excitatory in this surrogate. Many worm neurons use graded signaling. The model supports counterfactual network experiments, with no fitted physiological parameters or behavioral predictions. Trials are deterministic and bounded to four seconds. The numeric voltage display uses post-reset values.

## Embodied fruit fly

Press **F** in the worm laboratory or open `:neuro fly`. The optional adapter integrates the signed, weighted Shiu v630 graph, with 127,400 neurons and 14,687,178 directed pairs. The whole-brain overview uses the first available Codex review coordinate for each matched root. These landmarks can lie anywhere on a neuron. Bright points identify recent simulated spikes. Press **B** to switch to six traced v630 skeletons in their common anatomical frame. The right viewport renders a physical NeuroMechFly 2 body in the selected odor arena. The later FlyWire release and its neuron count describe a different edition. [FlyWire reconstruction](https://doi.org/10.1038/s41586-024-07558-y) · [Shiu model](https://doi.org/10.1038/s41586-024-07763-9) · [Source tables and model](https://github.com/philshiu/Drosophila_brain_model/tree/91bdd1e7dcf193f3e7ca5a8933497fcef63b7960) · [NeuroMechFly 2](https://doi.org/10.1038/s41592-024-02497-y)

**Space** runs or pauses. **.** steps both systems by 0.1 ms. **N** selects a displayed neuron. **A/D** orbit its anatomical reconstruction. **C** changes the body camera. **X** clamps or releases the selected neuron, **S** toggles additional sensory drive, and **W** saves the trial to the notebook and returns. **Q** exits. Threshold crossings briefly brighten the corresponding reconstructed cell. The displayed voltage history samples the selected neuron's simulated membrane state once per millisecond.

```sh
archimedes neuro fly
archimedes neuro fly inspect 720575940617937543
archimedes neuro fly run 60
archimedes neuro fly run 60 720575940617937543
archimedes neuro fly capture 60
archimedes neuro fly replay 1
```

Replace 1 with the returned notebook ID. A capture stores both clock readings, interventions and their exact ticks, input count, motor amplitude, position, focal voltages and spike counts, pack digests and library versions. Replay checks the recorded outputs against a fresh run. From the workstation the capture uses the selected notebook. Direct CLI captures use Field notes.

**Neural computation.** Voltages and decaying synaptic drive follow Shiu's subthreshold equations with a 20 ms membrane time constant, 5 ms synaptic time constant, −52 mV rest and reset, −45 mV threshold, 2.2 ms refractory interval and 1.8 ms delay. Connections retain the published signed weights, scaled by 0.275 mV. ARCHIMEDES integrates the linear equations exactly between discrete events. It uses its own deterministic stimulus, clamp and event scheduling. The original publication's feeding and grooming results have not been independently replicated here.

**Engineered sensory and motor mapping.** The FlyGym odor source sits at (3, 0, 0.3) mm. Each 0.1 ms step reads the preceding body's mean olfactory intensity. A phase accumulator generates pulses at 1,000 times that intensity in Hz, capped at 450 Hz. Extra stimulation adds 100 Hz before the cap. Each input pulse adds 68.75 mV to root 720575940617937543, a sugar receptor input used by Shiu. Mapping an odor sensor onto this input is a deliberate experimental substitution. The strongest outgoing partner by positive connection weight, root 720575940623210445, supplies a readout. Its voltage above rest divided by 7 mV, clipped to [0,1], plus 0.2 drives both sides of the FlyGym hybrid stepping controller. This is an engineered gait command. The controller and physics generate the leg movements. Trials are limited to 400 ms, with seed 0. Measured behavior and identified descending motor pathways are outside this experiment's validation.

## Anatomy and recorded activity

`archimedes neuro morphology NAME` opens a pinned SWC reconstruction in Scientific Visualization. Use its orbit, zoom, inspector and notebook capture controls. Add `--json` for specimen metadata, source digest and topology counts. These samples preserve node IDs, parents, coordinates, compartment types and radii. The viewer draws centerlines. The optional collection includes mouse visual cortex, human middle temporal gyrus, first-instar fly, adult male fly CNS, and larval zebrafish. Names are `mouse`, `human`, `larva`, `male-cns`, `male-dn` and `zebrafish`. DNge104_R is a descending neuron from the male brain and nerve cord collection. Native coordinate units are reported per source. [Specimen catalog](../content/neuro-morphology.json)

`archimedes neuro recording mouse` and `archimedes neuro recording human` open two Allen Synaptic Physiology multipatch experiments. The upper view projects measured cell positions and confirmed chemical connections. The lower view plots the deposited current-clamp mean response in mV against acquisition sample index. **↑/↓** select another source average, **←/→** rotate the sites, and `:capture` saves the displayed average and its source data. Source pair calls of absent and unknown remain distinct in JSON. The specimens used for the SWC anatomy collection and the multipatch recording collection are independent. [Allen Synaptic Physiology](https://registry.opendata.aws/allen-synphys/) · [Data format](https://aisynphys.readthedocs.io/en/current-release/database_access.html)

## Install optional packs

The core starts offline before any neuroscience packs are installed. From the root of the extracted ARM64 archive, inspect a pinned edition and its file sizes, digests and terms. Keep the archive layout when using the optional adapters.

```sh
prefix="$PWD"
python3 scripts/neuro_packs.py list
python3 scripts/neuro_packs.py inspect --edition flywire630
```

Each acquisition command below requests a specific dataset from its original sources. Choose the experiments and editions you have permission to use. For the lightweight worm workspace, only the following acquisition is needed on macOS.

```sh
python3 scripts/neuro_data.py worm "$HOME/Library/Application Support/org.Archimedes.archimedes/connectomes"
"$prefix/bin/archimedes" neuro
```

For the embodied fly, use CPython 3.11 and the ARM64 dependency list supplied in the archive. These explicit setup steps require connectivity or a local package cache. Subsequent runs use local files.

```sh
python3.11 -m venv "$prefix/python"
"$prefix/python/bin/python" -m pip install -r "$prefix/adapters/neuroscience/requirements-macos-arm64.txt"
python3 scripts/neuro_data.py flywire630 "$prefix/packs/flywire630"
python3 scripts/neuro_data.py shiu-protocols "$prefix/packs/flywire630"
python3 scripts/neuro_data.py fly-atlas "$prefix/packs/flywire630"
python3 scripts/neuro_packs.py verify --edition flywire630 --directory "$prefix/packs/flywire630"
"$prefix/bin/archimedes" neuro fly organism workbench 1000
```

Regional acquisition reconstructs the exact catalog locally from the pinned v630 Codex annotations and verified skeletons. Upstream source data and the derived catalog remain in the operator's custody. From a source checkout, first build with `cargo build --release --locked` and install the binary under `bin/` in your chosen prefix. The acquisition scripts can be run from the checkout.

The acquisition scripts are explicit network operations. FlyWire connectivity requires about 90 MB of downloads. The zebrafish specimen comes from a 98.6 MB ZIP and the multipatch extract uses a 73.1 MB SQLite source. The installer selects a single named ZIP member, checks sizes and digests, and refuses to overwrite different editions. Runtime and replay use local files. A Rust-only install supports the worm, morphology and prepared recordings without a Python runtime. `neuro --pack PATH` overrides the default worm file or the other instruments' pack directory.

The private development repository contains acquisition metadata and code. Raw scientific files, the derived packs, and native media are local. The CC BY 4.0 Witvliet Zenodo deposit covers mesh files distinct from the JSON inputs used here. The Shiu code license is separate from underlying FlyWire data rights. Exact source URLs, byte counts and SHA-256 values are in the pack manifest. [Pack manifest](../content/neuro-sources.json) · [Witvliet mesh deposit](https://zenodo.org/records/5637219) · [Allen Institute terms](https://alleninstitute.org/legal/terms-of-use/)

## Manage a local pack edition

Use Python 3.11 or later. `python3 scripts/neuro_packs.py list` lists the six pinned prepared editions and their disk requirements. `inspect --edition flywire630` prints the per-file hashes, acquisition URLs and redistribution status. This edition includes the detailed anatomy. The original acquisition script also supports the smaller connectivity-only configuration.

To install a previously prepared edition, use `python3 scripts/neuro_packs.py install --edition flywire630 --from-directory /path/to/prepared --directory /path/to/new-edition`. Choose a fresh directory. Use `verify --edition flywire630 --directory /path/to/new-edition` to check all members. Select the directory with the existing neuroscience CLI's `--pack` option. Fly and GLIF simulations also require their documented Python environment. Use `remove` with the same edition and directory arguments to retire the verified pack to a recoverable sibling directory. The manager refuses directories with extra members. Research records retain their recorded edition digests. All four operations run offline.

The six published sensory protocols also use the pinned figures notebook. Acquire it explicitly with `python3 scripts/neuro_data.py shiu-protocols "$prefix/packs/flywire630"`. The reader extracts six specified lists of integer identifiers from verified bytes. All notice, license and acquisition details remain with the source inventory.
