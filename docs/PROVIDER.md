# IBM Quantum Compute

Open `archimedes quantum hardware` for the control center. The first screen reads local state. **1–6** or **Tab** switch between Provider, Topology, Preparation, Jobs, Comparison and Science. **E** opens the circuit editor. Network operations require an explicit command. The installed Rust application, circuits, comparisons, notebooks and historical material work offline. [Release evidence](HARDWARE_ACCEPTANCE.md)

## Operator setup

Use an existing IBM Cloud account, an existing IBM Quantum Compute instance, its full Cloud Resource Name (CRN) and an API key with the appropriate service permissions. Choose the intended account and instance in the IBM console before selecting a backend. ARCHIMEDES opens individual jobs on that instance. It does not provision resources. [IBM account initialization](https://quantum.cloud.ibm.com/docs/en/ibm-quantum-compute/initialize-account) · [Instance management](https://quantum.cloud.ibm.com/docs/en/ibm-quantum-platform/instances)

The optional bridge is pinned in `tools/quantum-requirements.txt`. Install those packages in the existing optional Python environment or set `ARCHIMEDES_PYTHON` to the absolute path of a separate interpreter. The macOS default is shown below. Use the existing environment if it already contains the CAD or crypto adapters.

```sh
adapter="$HOME/Library/Application Support/org.Archimedes.archimedes/python"
test -x "$adapter/bin/python" || python3 -m venv "$adapter"
"$adapter/bin/python" -m pip install -r tools/quantum-requirements.txt
archimedes quantum hardware doctor
```

For an existing uv-managed environment without pip, use `uv pip install --python "$adapter/bin/python" -r tools/quantum-requirements.txt`.

In the following commands, `INSTANCE_CRN` stands for the existing instance identifier. Run configuration in your own terminal. The hidden prompt delivers the key to macOS Keychain, Windows Credential Manager or Linux Secret Service. A store that cannot be opened causes configuration to fail. The local database retains the instance selection. The bridge also accepts an explicitly supplied `IBM_QUANTUM_TOKEN` in its environment; `IBM_QUANTUM_INSTANCE` selects the instance when no active selection exists. Never paste an API key into a command, research note or chat.

```sh
archimedes quantum hardware configure INSTANCE_CRN
archimedes quantum hardware connect INSTANCE_CRN
archimedes quantum hardware backends
archimedes quantum hardware topology BACKEND
```

Connection testing reads instance information, backend inventory and usage. The response may contain unavailable fields. `disconnect` disables the selection and preserves receipts. `remove INSTANCE_CRN` deletes that instance's saved credential and disconnects. An environment-supplied secret remains under the operator's control. The doctor command inspects optional packages and configuration locally. It never authenticates or probes Keychain for a secret.

IBM distinguishes Open, Pay-As-You-Go, Flex, Premium and On-Prem plans. Its documentation expresses workload consumption in resource units (RU). Open Plan describes a rolling allowance equivalent to ten QPU minutes per 28 days. The operator's actual allocation, balance, contractual price and billing limits depend on the instance. Check the Instances, Workloads and billing views before submission. [IBM plans](https://quantum.cloud.ibm.com/docs/en/ibm-quantum-platform/plans-overview) · [Cost reporting](https://quantum.cloud.ibm.com/docs/en/ibm-quantum-platform/view-cost) · [Workload usage](https://quantum.cloud.ibm.com/docs/en/ibm-quantum-compute/estimate-job-run-time)

## Inspect and prepare

| Operation after `archimedes quantum hardware` | Effect |
|---|---|
| `studies` | List executable studies with their analytical expectations |
| `fixture bell 64 1` | Use the optional SDK's frozen five-qubit Manila reference, offline. Results say **OFFLINE SDK FIXTURE**. |
| `prepare BACKEND bell 64 1` | Query that physical target, transpile locally and return the preparation and local comparison. Accepts a study name, native circuit JSON or supported OpenQASM 2. |
| `validate BACKEND FILE` | Compatibility spelling for preparation. Defaults to 64 shots and optimization level 1. |
| `list`, `backends` | Read available physical backends for the selected instance |
| `topology BACKEND` | Read target operations, directed connectivity, qubit lifetimes, readout and gate errors, and available calibration dates |
| `compare bell phase=0.02` | Compare the ideal circuit with a seeded local phase-flip trajectory ensemble |
| `compare JOB bit=0.01` | Recalculate comparisons against saved counts with the chosen local noise probability |
| `jobs`, `status` | List recent local submissions, including unresolved intents |
| `status JOB`, `watch JOB` | Refresh once or poll up to five times with increasing intervals |
| `results JOB`, `result JOB` | Retrieve a completed job or reopen an existing saved receipt offline |
| `reconcile DIGEST` | Find the uniquely tagged job for a local intent after interruption |
| `cancel JOB` | Show a separate cancellation prompt |
| `export JOB FORMAT PATH`, `export note-ID FORMAT PATH` | Write JSON, CSV, logical OpenQASM 2, SVG or Markdown to a new path |

Inside the application, `:hw fixture` compiles the editor circuit for the offline reference. `:hw prepare BACKEND` uses the selected physical target with the editor's shot count capped at 256. `:hw connect INSTANCE_CRN`, `:hw backends`, `:hw topology BACKEND`, `:hw status JOB` and `:hw results JOB` use a background worker. Topology shows a connectivity graph with logical-wire overlays when the compilation matches. Click a node, use **J/K** to change it and **[ / ]** to inspect incident gate errors. Arrows and right-drag pan; wheel and **+/−** zoom. Calibration values describe the dated target snapshot. The graph coordinates have no chip-scale interpretation.

The original logical circuit remains editable. An unmeasured input gets an explicitly documented terminal Z measurement on every wire. Existing complete same-index terminal measurements are retained. Partial, repeated or mid-circuit readout is refused for new hardware preparations. The teleportation study uses deferred measurement and coherent corrections. The original simulator still accepts its existing intermediate measurement operations.

The bridge uses Qiskit 2.6.3, IBM Runtime 0.52.1 and the client-side **Sampler** implementation of the V2 interface. The corresponding **Estimator** evaluates observables, but this release's physical path submits sampler jobs only. Parity and simple observable expectations are derived from labeled measurement distributions. The platform also supports batch and session execution. This adapter uses single-job mode. [IBM client release notes](https://quantum.cloud.ibm.com/docs/en/api/qiskit-ibm-runtime/release-notes) · [Execution modes](https://quantum.cloud.ibm.com/docs/en/ibm-quantum-compute/execution-modes)

## Approval and recovery

Prepare or validate first. The **proposed first acceptance** uses Bell preparation, 2 logical qubits, 64 shots and optimization level 1. Its original operations are H on q0 followed by CX from q0 to q1. With terminal Z readout, the ideal probabilities are ½ for 00, ½ for 11, and zero for 01 and 10. The standard deviation in either allowed count is four shots. A physical run can produce all four bit strings.

Only `archimedes quantum hardware submit BACKEND bell 64 1` opens the physical submission approval. The prompt identifies provider, instance, backend, circuit hash, compiled request hash, logical and physical depth, measurement policy, shots, plan and available account usage. An exact per-job quote is unavailable. A paid or unknown plan needs a separate typed paid-use approval. Changing the file, target, shot count, compiler settings, calibration or compilation invalidates approval. In batch scripts and redirected stdin, submission is rejected.

A transaction stores a unique job tag and unresolved intent before dispatch. The isolated HTTP transport disables automatic retries and rejects a second job POST. A lost reply leaves an **UNRECONCILED** intent. Use the local register and `reconcile DIGEST`; an ambiguous or empty search leaves the intent in place. An identical outstanding request is blocked. A new trial after completion still needs a fresh approval. Closing the workstation leaves the provider job alone.

The application stores provider-reported job IDs, status, reported usage and available execution timestamps. A completed receipt includes original and compiled circuits, mappings, versions, the preparation digest, calibration snapshot, local samples and physical counts. Retrieval checks the instance, backend, physical-device identity, bit width and shot total. Hardware samples describe a particular execution; stored measurements can be inspected without a connection.

## Measurement science and notebooks

In **Science**, select a study with **J/K** and press **Enter**. The twelve entries cover single-wire Hadamard, Bell, GHZ, coherent teleportation, Grover, QFT, X/Y-basis Bell preparation, interference, zero-state readout, syndrome detection and repetition correction. Each includes its circuit and analytical prediction. Press **E** to inspect gates. Source records 118–122 link to the studies through the archive. The ten-qubit state-vector bound and compiled order-finding demonstration for 15 are preserved.

Use `:hw compare` for local ideal and noisy samples, or `:hw compare JOB` for a saved physical comparison. Bit strings are written with q0 at the right. For terminal-only circuits the ideal reference is the analytic Born distribution. Intermediate measurements use explicitly labeled ideal trajectory sampling. The default noisy reference applies a bit flip with probability 0.02 to each operated wire after each gate. It is an illustrative local model. Counts use seed 7 for comparison. Each marginal gets a Wilson 95% interval. Total variation is half the sum of absolute probability differences. Hellinger distance is the Euclidean distance between square-root probabilities divided by √2.

| Scientific command | Interpretation |
|---|---|
| `:hw relaxation TIME_US T1_US T2_US` | Propagate an initial plus state under zero-temperature relaxation and dephasing. Requires 0 < T2 ≤ 2T1. |
| `:hw tomography X Y Z` | Construct a one-qubit density matrix and purity from physical Pauli expectations |
| `:hw reconstruct X0 X1 Y0 Y1 Z0 Z1` | Fit X, Y and Z ensembles; report raw expectations, marginal intervals and projection onto the Bloch ball |
| `:hw variational DEGREES HOP_EV BIAS_EV` | Evaluate a Ry trial state in an illustrative one-electron, two-orbital Hamiltonian and compare with the exact lowest eigenvalue |
| CLI `witness Z_JOB X_JOB` | Use two distinct matching physical Bell preparations in Z and X. Simultaneous one-sided Hoeffding bounds give a conservative lower bound on Φ+ overlap, conditional on stationary preparation and trusted readout |
| `:hardware-read JOB` | Open retrieved ordered shots from a single-H experiment in the randomness bench |

Ordered physical bits support frequency, bias, run count, lag-one autocorrelation and an IID plug-in Shannon entropy estimate. Bias and finite-sample tests cannot certify cryptographic entropy. Raw bit samples are never connected to production keys. The simulator and the cryptographic operating-system RNG retain separate provenance.

Use `:capture Title | notes #tag` while inspecting a study or preparation, `:hardware-note Title | JOB` for a retrieved receipt, and `:hw reopen ID` to inspect a saved notebook attachment. JSON retains complete measurement records. CSV includes basis indices and all available count columns. SVG plots use the count series. OpenQASM export retains the logical circuit; the physical ISA string is included in the JSON binding. Markdown includes available provenance and notes.
