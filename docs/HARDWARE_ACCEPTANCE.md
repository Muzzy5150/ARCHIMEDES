# ARCHIMEDES 0.5.0 acceptance

The locally installed Apple Silicon release passed offline regression and macOS Ghostty visual acceptance. Physical execution remains blocked pending selection of an IBM instance, live device preparation, review of actual billing terms and operator approval.

## Release checkpoints

| Revision | Evidence |
|---|---|
| `v0.4.0`, `82edf7b` | Clean incoming tree. Preserved as `phase-4-baseline-0.4.0`. Ran the existing regression suite before implementation. |
| `6043945` | Closed the earlier locked-display item on the installed 0.4.0 binary. Captured the native gears, playback, mouse-selected plot, window resize and image cleanup on macOS. [Five original screens and findings](MECHANICAL_ACCEPTANCE.md#macos-follow-up-before-050) |
| `v0.5.0` | Local ARM64 release. Installed with locked, offline Cargo installation. The installed binary compared byte-for-byte equal to the tested release build. |

## Regression evidence

| Check | Result |
|---|---|
| Formatting, workspace Clippy with warnings denied, optimized release build | Passed |
| Workspace Rust tests | 37 passed. One opt-in CAD capacity benchmark was ignored. |
| Cargo audit | Passed against 1,617 loaded advisories for 216 locked dependencies. |
| Independent Qiskit Statevector comparison | All complex amplitudes matched within 2e-12 across 30 circuits of 32 gates on one through six qubits. The local simulation limit remains ten qubits. |
| Hardware bridge and control flow | Seven test groups passed. Covered secret handling with an isolated store, backend discovery, calibration, compilation, asymmetrical measurement ordering, approval revalidation, separate cost approval, ambiguous dispatch and duplicate prevention. Used mocks for network and Keychain actions. Used the actual local Qiskit compiler for the SDK reference target. |
| Terminal and notebooks | Eight release PTY workflows passed, including offline preparation, notebook capture, CAD, mechanics, scientific archive and signal cleanup. The additional panic case ran through Cargo. |
| Existing domain suites | Five CAD adapter cases, seven mechanical test groups covering all 14 experiments, and three crypto and adapter cases passed. |
| Offline operation | Re-ran the release integration suites under a macOS profile denying network access. The application doctor checked assets and storage. The hardware doctor inspected optional dependencies. |

## Ghostty evidence

Captured directly from running macOS Ghostty windows on the unlocked desktop. The provider view used an unconfigured account. To inspect connectivity and mappings offline, the operator explicitly selected Qiskit's frozen five-qubit Manila reference. The UI records its origin on screen and in the saved notebook.

| Screen | Observed |
|---|---|
| [Control center](screenshots/hardware/provider.png) | Local provider state and setup controls |
| [Topology](screenshots/hardware/topology.png) | SDK coupling graph, selected qubit, reference calibration and mapping |
| [Preparation](screenshots/hardware/preparation.png) | Logical Bell circuit and compiled reference instructions |
| [Job manager](screenshots/hardware/jobs.png) | Local queue with no physical submissions |
| [Results comparison](screenshots/hardware/comparison.png) | Ideal and noisy local counts. The physical series is unavailable. |
| [Research notebook](screenshots/hardware/notebook.png) | Saved preparation with offline SDK provenance |
| [Coherence experiment](screenshots/hardware/coherence.png) | Interactive local science view |

## Physical acceptance gate

The proposed first job prepares a Bell pair with H on wire 0 and CX from 0 to 1. It measures both wires in Z, with 64 requested shots and optimization level 1. Ideal predictions are P(00) = P(11) = 1/2. Each of those bins has expectation 32 and standard deviation 4 for independent ideal shots. A Z-basis histogram alone cannot establish entanglement.

For the offline SDK example the logical depth was 2 and the compiled depth was 5. The seeded local trial yielded 38 counts of 00 and 26 of 11. The local bit-flip model at 0.02 yielded 30, 1, 2 and 31 in ascending binary order. Live routing, depth, calibration and measurement outcomes depend on the chosen hardware.

At handoff there was no configured instance for acceptance, no live inventory or pricing, no dispatched job and no receipt. Physical resource consumption, queue time, measured counts and comparison against a physical distribution are unavailable. Authentication, live status and recovery, cancellation, physical statistical analysis and post-restart retrieval still require a real account and an approved run. The SDK reference and mocked receipts exercise the software paths only.

Configure the selected instance using the hidden terminal prompt. Connect explicitly, inspect the available devices and review the instance's price and quota. Prepare the circuit on the chosen backend and inspect the exact digest before considering submission. The interface requires separate consent where charges are possible or unknown. An uncertain submission must be reconciled before further action. [Operator commands and pricing sources](PROVIDER.md)
