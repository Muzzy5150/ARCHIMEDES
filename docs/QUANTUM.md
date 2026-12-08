# The Quantum Laboratory

Start with `archimedes archive`. Open Quantum Science, then *Entanglement and Bell correlations*. Press I for the ion-trap photograph, B to bookmark the record, or E to prepare its experiment. The two registers begin in the Bell state. Both outcomes have probability ½. Each qubit alone has a zero Bloch vector. Press ← once to rewind the controlled-X and see the individual qubit become pure again.

Press S to take 256 shots at the selected circuit step. Type `:book Quantum studies`, then `:capture First Bell sample | Compare with the X basis #bell`. Change the circuit and take a second sample. Search both observations with `:notes bell`. Each capture stores the source dossier, register ordering, circuit, seed, noise channel, executed prefix, amplitudes, measurement bits, counts and a UTC timestamp.

## Working at the bench

| Route after `archimedes quantum` | Experiment |
|---|---|
| `circuit`, `bloch`, `bell` | Blank register, prepared spinor and entangled pair |
| `deutsch`, `grover`, `qft` | Balanced parity oracle, four-element search, two-qubit discrete Fourier transform |
| `teleport`, `shor` | Teleport one qubit, or find the order of 4 modulo 15 |
| `slits`, `tunnel` | Two-path interference and rectangular-barrier transmission with adjustable dimensionless parameters |
| `random`, `crypto` | Randomness sources and the cryptography and information theory bench |
| `history`, `hardware` | The historical reader and provider guide |
| `run path.qasm --json` | Emit a local state vector, measurement register and sampled counts |
| `bell --json` | Emit the same record for a built-in circuit |

Up and down select a wire. Left and right change the executed prefix. Click a wire or a single-qubit tool, or type a command. Space animates the execution and S samples. Brackets rotate the projection. U and R undo or redo an edit. O opens the associated reading. Use `:quantum TOPIC` to change benches.

```text
:new 3
:gate h 0
:gate cx 0 1
:gate ry 2 1.5707963267948966
:gate ccx 0 1 2
:gate measure 0
:seed 42
:noise phase 0.02
:shots 512
:save experiment.json
:export experiment.qasm
```

JSON format version 1 preserves the circuit. Notebook captures preserve the execution settings and results. The OpenQASM 2 reader accepts a qelib1 include, a single q register, an equally sized classical c register, fixed gates, rotations and same-index individual measurement. Supported gates are X, Y, Z, H, S, T, RX, RY, RZ, phase (u1), CX, CZ, SWAP and CCX. Angles can be numeric radians, pi, -pi or pi divided by a number. Unsupported instructions produce errors. Use `:load` for native circuit files and `:import` for QASM. Both file types have a 256 KiB read limit.

## Interpreting results

The state uses double-precision complex amplitudes, with q0 as the least significant bit. Each single- or controlled-gate update takes O(2ⁿ) time. A 10-qubit vector occupies 16 KiB. The editor accepts 1–10 qubits, 256 operations and 32 undo revisions. Sampling accepts 1–4,096 shots. When measurement or noise requires independent trajectories, the product of shots, vector length and one plus the executed gate count must fit within 16,777,216.

Projective measurement samples the Born probabilities and collapses the register. A displayed noisy state is one seeded trajectory. The shot histogram repeats trajectories and samples the entire basis at the selected step. Bit-flip and phase-flip channels independently apply X or Z to participating wires with the specified probability after each unitary. These educational channels omit calibration, relaxation and correlated device errors.

| Preparation | Prediction and scope |
|---|---|
| Bell | H followed by CX creates equal 00 and 11 amplitudes. The computational-basis histogram alone cannot distinguish the coherent state from a correlated classical mixture. |
| Deutsch–Jozsa | A reversible two-input parity oracle yields a nonzero input register with one coherent query. With the constant-or-balanced promise, a deterministic classical algorithm may require 2ⁿ⁻¹ + 1 queries. |
| Grover | A phase oracle marks 11. One diffusion iteration finds it among four possibilities. The general single-solution query bound is O(√N). |
| QFT | Transforming the basis state 01 gives equal magnitudes with phases spaced by π/2. The exact n-qubit gate construction costs O(n²). Measurement alone does not reveal the full transformed vector. |
| Teleportation | One shared Bell pair, two measurement outcomes and conditional corrections recover the prepared state on the receiver. The model uses the collapsed wires as the correction controls. |
| Order finding | In a five-wire compiled example, controlled multiplication by 4 modulo 15 has order two. The useful phase ½ yields factors 3 and 5 by classical gcd. The example fixes the modulus, multiplier and phase precision. |

The double-slit bench evaluates ideal equal-amplitude point sources against the incoherent intensity. The tunneling bench gives the stationary transmission coefficient at E/V₀ = ½ over a finite rectangular barrier. These analytical plots omit slit envelopes and time-dependent wave-packet evolution.

## Research workspace

The archive has ten divisions. G opens the concept graph. Tab focuses successive nodes, ] cycles through their relationships, the arrows pan, +/- zoom, Enter opens a dossier and E launches a linked bench. Drag or scroll with the mouse. Search with `:graph Fourier`. Relationship captions distinguish physical results from mathematical analogies.

| Command | Stored material |
|---|---|
| `:book NAME` | Choose a notebook for subsequent entries |
| `:note Title \| Markdown #tag` | User-authored research note |
| `:equation Title \| expression and source` | Equation reference |
| `:dossier Title \| Markdown #tag` | Personal research dossier |
| `:capture Title \| observation` | Snapshot of an active calculation, circuit, measurement or drawing |
| `:import-note Title \| path.md` | Imported Markdown |
| `:attach-cad Title \| path.arc`, `:attach-circuit Title \| path.qasm` | A validated copy of the document or circuit |
| `:notebook terms`, `:mark-note ID`, `:marked-notes terms` | Search the selected notebook, toggle a research bookmark or search marked entries |
| `:notes terms`, `:read-note ID`, `:edit-note ID \| revised Markdown` | Search across notebooks, read and edit |
| `:export-note ID path.json` | Portable entry with UTC time, tags, provenance and attachment |

Open `archimedes simulate lever` for a statics calculation. Enter `:lever 0.4 0.8 20 10` for lever arms in metres and downward forces in newtons. The net moment is zero. Capture the result just as you would a polygon bound or CAD document.

## Cryptography and hardware adapters

The Rust simulator, archive, randomness bench, educational information models and notebooks run offline. The optional Python environment adds maintained cryptographic primitives, the reference simulator for development, and IBM Quantum access. Install the pinned packages once. On this workstation the application can also find an interpreter under its platform data directory in python/bin/python.

```sh
python3.12 -m venv .venv-quantum
.venv-quantum/bin/python -m pip install -r tools/quantum-requirements.txt
export ARCHIMEDES_PYTHON="$PWD/.venv-quantum/bin/python"
```

Use `archimedes quantum crypto` and keys 1–5 for X25519, ML-KEM-768, ML-DSA-65, a hybrid key-derivation exercise and SHA-256 with empirical binary entropy. Use `:message TEXT` to change the signed or hashed input. Keys 6–9 explore Caesar substitution, repetition coding, ideal BB84 sifting and a small noisy modular equation. The real operations use the cryptography library. The hybrid example demonstrates combining shared secrets with HKDF and lacks transport authentication. [NIST standards](https://www.nist.gov/news-events/news/2024/08/nist-releases-first-3-finalized-post-quantum-encryption-standards)

The randomness bench labels deterministic ChaCha8, OS cryptographic randomness and local simulated Hadamard measurements separately. Raw measurements can also be read from a completed single-H hardware receipt. A returned bit string carries no certified min-entropy estimate.

The control center, secure credential setup, versioned IBM bridge, physical approval, result decoding and notebook workflow are documented in the [provider and measurement guide](PROVIDER.md).
