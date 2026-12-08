# Scientific workstation acceptance

Tested locally on 4 December 2026, on Apple Silicon macOS with the installed Ghostty terminal. The accepted foundation remains at tag `phase-1-accepted` (5633c48). Archive migration checkpoint 18cef82 precedes the quantum expansion. Existing Cartesian geometry, CAD file format and polygon calculation code carry no changes from the accepted tag.

## Actual Ghostty captures

Each linked PNG is a macOS capture of the running terminal window. Open a capture at its original resolution to inspect the terminal cells.

| View | Observed behavior |
|---|---|
| [Intelligence Archive](screenshots/scientific-archive.png) | Ten selectable divisions. Settings reported the Kitty renderer. Einstein’s portrait rendered from the embedded photograph. |
| [Entanglement dossier](screenshots/scientific-dossier.png) | Technical figure, confidence label, mathematical explanation and historical sequence. E launches the linked circuit. |
| [Bell circuit](screenshots/quantum.png) | Two gates, equal 00/11 probabilities and a zero-length single-qubit Bloch vector. A pointer click on H inserted a third gate, confirmed by saving and inspecting the circuit JSON. |
| [Measurement histogram](screenshots/bell-sampling.png) | Pressing S switched from analytical amplitudes to observed shot counts. |
| [Cryptography bench](screenshots/cryptography.png) | Locally generated ML-DSA-65 signature verified. Verification rejected the edited input. |
| [Knowledge graph](screenshots/graph.png) | Searching Fourier selected the transform and exposed its relationship with phase. |
| [Drafting](screenshots/drafting.png) | Opened the lever example, added a circle, saved and reopened 11 entities, then parsed the exported SVG. |
| [Historical gallery](screenshots/gallery.png) · [manuscript reading](screenshots/library.png) | The second gallery portrait rendered. Searching “floating bodies” opened the historical chapter. |
| [Frontispiece](screenshots/index.png) · [compact](screenshots/compact.png) · [monochrome](screenshots/monochrome.png) | Embedded artwork, small-window navigation and luminance fallback were exercised. |

## Checks and results

| Check | Result |
|---|---|
| Formatting and lint | `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` passed. |
| Rust model, storage and terminal tests | 15 passed. Includes eight concurrent workstation launches against one new database, gate unitarity, Bell amplitudes, QFT phases, teleportation over 100 seeds, compiled order finding, trajectory limits, deterministic counts, noise, normalization, wave curves, interchange, provenance, archive migration, notebook round trips and TestBackend resizing. |
| Independent numerical comparison | Qiskit 2.6.3 Statevector agreed on every complex amplitude for 30 deterministic circuits of 32 gates across 1–6 qubits. Absolute tolerance 2 × 10⁻¹², relative tolerance zero. |
| Release PTY integration | Five passed under a macOS profile denying network operations. Covered CAD, gallery navigation, linked archival research and notebook export, SIGTERM and failure during document loading. The separate panic PTY passed in the Rust suite. Exit tests compared termios and alternate-screen restoration. |
| Optional adapters | Three network-denied tests passed. All five real cryptography modes ran, a Bell circuit transpiled against a local fake Qiskit target, and piped input failed the hardware submission approval gate before Python started. ML-DSA-65 verified the original message and rejected a changed message in Ghostty. |
| Data and licensing | All nine distributed JPEGs matched the manifest SHA-256 values. Doctor reported valid configuration and SQLite health. Startup acquires the SQLite writer reservation before migration and index refresh. Sixteen overlapping invocations of the installed doctor command passed while Ghostty launched. The retired route returned CLI usage error 2 and former catalogue queries returned empty results after migration. |
| Build and install | `cargo build --workspace --release` produced a Mach-O arm64 executable. Installed the local 0.2.0 build with Cargo and exercised it in Ghostty. |
| Rust dependencies | Cargo audit returned success against 1,617 loaded advisories and 208 locked packages. This check covered the Rust lockfile. |

To reproduce the independent checks, install the optional Python requirements described in the [laboratory guide](QUANTUM.md), then run the following after building the release binary.

```sh
python3 tests/terminal.py -v
.venv-quantum/bin/python tests/quantum_reference.py
.venv-quantum/bin/python tests/quantum_adapters.py -v
```

On macOS the standalone PTY test was also run with `sandbox-exec -p '(version 1)(allow default)(deny network*)' python3 tests/terminal.py -v`. One idle sample from the installed app showed 21,536 KiB RSS and 0.0% CPU in the Bell view. A separate sample after inspecting the archive and images showed 44,752 KiB RSS and 0.0% CPU. These short samples exclude the terminal emulator. The release binary occupies about 8.9 MiB. The numerical resource caps and the GUI's total process memory are separate measurements.

## Deliverables and curatorial decisions

- The quantum engine, editor, views, interchange and optional provider integration live in src/quantum. Examples in examples/quantum are plain OpenQASM files.
- src/research.rs implements the archive, graph and notebooks. src/mechanics.rs adds one analytical lever so all four modeling areas can produce notebook attachments.
- The catalogue contains 15 records, including eleven scientific dossiers shared across the divisions. Seven new historical files supplement the two existing portraits. Individual rights, artist and institutional credits, source dates and digests travel with the collection. [Source register](HISTORICAL_SOURCES.md) · [Asset rights](ASSET_LICENSES.md)
- The Rust source and original exhibits retain the project’s MIT license. num-complex represents amplitudes. rand and rand_chacha provide OS access and reproducible streams. The pinned Python integrations use separately installed libraries for real cryptographic primitives and IBM access. [Architecture](ARCHITECTURE.md) · [Dependency inventory](DEPENDENCY_LICENSES.md)

## Remaining acceptance

A complete physical-device acceptance run requires user-supplied credentials, a selected backend and explicit approval at submission. No paid or quota-consuming job was submitted during this work. Account discovery, live queue values, remote status transitions, measurement retrieval and physical/local comparison remain unverified on the IBM service. The offline fake target exercises transpilation only.

The engine models at most ten qubits. The factoring exhibit fixes N = 15 and a = 4. Two wave benches use analytical curves. Additional in-depth exhibits, accessibility testing in secondary terminals, long-session profiling and larger mechanical simulations remain open. The next drafting phase should introduce invertible viewport transforms and measured cell metrics, then add selection and snapping against existing CAD regression fixtures.
