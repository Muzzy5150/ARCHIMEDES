# Electrical engineering and computer architecture • 0.8.0

The installed ARM64 binary opens an editable low-pass filter with two simulated voltage channels in macOS Ghostty. Release evidence includes the actual window, an acquisition recording, machine-readable timing measurements and an execution trace exported by the CPU workbench. [Installed workspace](screenshots/electrical/installed.png) · [Acquisition recording](screenshots/electrical/acquisition.mp4) · [Performance data](measurements/electrical.json) · [Processor trace](measurements/arc16-trace.json)

## Checkpoint and installation

Verified clean 0.7.0 at `00e3b42`, its original tag `v0.7.0`, earlier release tags and its acceptance suite before implementation. The local checkpoint `phase-7-baseline-0.7.0` identifies that same commit. The electrical models, input handling, acquisition and workbench are in `src/electrical/`. The workbench uses the existing terminal lifecycle, scientific plotting, archive, SQLite notebook storage and native Kitty image presentation. The model and solver can run independently of the terminal.

The release was installed with Cargo in locked, offline mode. The installed Mach-O arm64 binary and tested release executable compared byte-for-byte equal. SHA-256 was `d745d1589f507d68b18be624b1573995870ae929e07e7a6ed06d999b5914b469`. The installed doctor ran with a network-denying macOS sandbox. All 32 asset manifest digests matched. The new semiconductor cross-section is an original educational illustration. Existing Rust dependencies supply the numerical and graphics primitives. Homebrew ngspice 47 served as an independent test instrument.

## Real Ghostty workflows

The acceptance driver sent keyboard and pointer events to a real macOS Ghostty window with networking denied to the application. macOS captured the window. Exported files supplied additional machine-checkable observations. The acquisition recording contains 30 screen captures over 4.54 seconds. Presentation rate was measured separately inside the application. The final installation was also launched under the operator’s normal profile.

| Workflow | Observation | Window evidence |
|---|---|---|
| A–C • construct and measure | From a blank sheet, placed a 5 V supply and two 1 kΩ resistors using mouse clicks, then selected their common junction. Independently entered the topology by keyboard. Both read 2.50000 V. | [Mouse-built divider](screenshots/electrical/mouse-divider.png) |
| D–E • RC and acquisition | Capacitor charging exceeded 4.99 V at the final sample. Displayed separate drive and probe traces, changed time scale, selected a falling trigger and moved the measurement cursor. Exported the samples. | [Charging](screenshots/electrical/rc.png) · [Scope](screenshots/electrical/scope.png) |
| F–G • sweep and switching | Swept 121 frequencies and inspected gain and phase. Opened the transistor dossier and illustration, launched its threshold-switch circuit, changed the drain resistor to 2 kΩ, and measured output below 0.03 V and above 4.9 V. | [Sweep](screenshots/electrical/bode.png) · [Cross-section](screenshots/electrical/section.png) |
| H–I • digital networks | Constructed a five-gate full adder with the pointer. The exported sum and carry agreed with all eight binary input triples. The synchronous two-bit counter showed clocked transitions and wraparound. | [Full adder](screenshots/electrical/adder.png) · [Counter](screenshots/electrical/timing.png) |
| J–K • processor | Assembled five instructions in the workbench. The first step placed 12 in R0. Executing through HALT left 20 in R0 and word address 32, with five retired instructions. The reopened notebook yielded the identical execution trace. | [Processor](screenshots/electrical/processor.png) · [Exported trace and RAM](measurements/arc16-trace.json) |
| L–N • signals, geometry and history | Captured 129 nonnegative frequency bins from 256 samples. Mouse rotation changed the saved camera of the conceptual MOS cross-section. Opened the sourced MOS dossier and its associated switching experiment. | [FFT](screenshots/electrical/fft.png) · [3D device](screenshots/electrical/device-3d.png) · [Dossier](screenshots/electrical/transistor.png) |
| O–P • research and interchange | Captured and reopened the adjusted switching experiment. Its 2 kΩ resistor survived. Exported a native circuit, SVG and PNG drawings, CSV waveforms, a processor study and a Markdown notebook report. | [Notebook](screenshots/electrical/journal.png) |
| Q–R • display and cleanup | Resized the live window to 760 × 540 points and switched to Blueprint. Returned to Syracuse, switched to Settings and inspected the window for leftover images. | [Compact](screenshots/electrical/compact.png) · [Settings after exit](screenshots/electrical/cleanup.png) |

## Independent numerical evidence

| Experiment | Reference and observed error |
|---|---|
| Divider | The measured voltage agreed with the resistor ratio and independent ngspice operating point. Difference was zero at the reported precision. |
| Frequency sweep | Maximum gain difference against ngspice was 1.55 × 10⁻¹⁵ V/V. Compared with analytical transfer functions, low/high-pass gain differed by at most 2.23 × 10⁻¹⁶ V/V and phase by 1.43 × 10⁻¹⁴ degrees. Series RLC gain differed by at most 5.56 × 10⁻¹⁶ V/V and phase by 4.15 × 10⁻¹¹ degrees. |
| Transients | Maximum RC voltage error against ngspice was 7.163 mV over 1,024 samples with a 5 V drive. Analytical RC and RL step-response errors at 256, 512 and 1,024 samples were 28.37, 14.28 and 7.16 mV. This refinement measures backward Euler’s first-order error. |
| Device models | Tests exercised signed power balance, the piecewise-linear diode characteristic, threshold-switch on/off response, and ideal amplifier gains of +1, −2 and +3. |
| Spectra and fields | A separate direct DFT differed from the windowed FFT by at most 4.43 × 10⁻¹⁵ V peak. The dipole midpoint test obtained 71.90041434 N/C and zero potential. The field also agreed with the negative finite-difference gradient of potential. [Field view](screenshots/electrical/field.png) |
| Logic and machine | Tests covered truth tables, clocked state, propagation bounds, invalid programs, arithmetic flags, memory and branches. Eight bundled CPU programs ran to independently specified outputs. The summation loop retired 34 instructions and stored 55. |

These errors describe agreement for the specified educational models. Component tolerances, noise, parasitics, temperature dependence and instrument uncertainty can dominate a physical experiment.

## Apple M5 measurements

The low-pass circuit had three components and three nodes. Medians across eleven benchmark batches gave 2.28 µs to decode and validate, 0.99 µs for DC, 54.85 µs for the 121-point AC sweep, and 59.34 µs for a 256-sample transient (4.31 million solved samples/s). The Hann FFT took 5.34 µs. The 1,000 × 500 scope raster took 3.35 ms. The digital benchmark produced 664,393 changed timestamps/s. The bounded virtual-CPU loop retired 178 million instructions/s. Workbench capture, rendering and disk I/O have separate costs.

With screen capture active, the first native presentation path delivered 8.28 frames/s with 120.21 ms median terminal draw and flush. Reusing the existing bounded Kitty image path brought that to 11.69 frames/s and 9.69 ms. The final sample contained 57 presentation intervals. Median application CPU was 4.3%, peak sampled active RSS was 49.4 MiB and all six paused CPU samples read 0.0%. These are process samples for this circuit and window.

Three interleaved runs of the installed 0.7.0 and candidate binaries compared existing 1,000 × 650 benchmarks. The median of the three compound-assembly medians was 10.38 ms at baseline and 9.89 ms at release (16,608 triangles). The solar scene was 0.183 ms and 0.182 ms respectively. All individual values are retained. [Measurement series](measurements/electrical.json)

## Regression and limits

Formatting, warning-denying Clippy, all 73 ordinary Rust tests, both separately invoked profiling tests, ARM64 release compilation and cargo audit passed. Network-denied regressions covered the terminal lifecycle, CAD SVG/DXF interchange, all fourteen mechanics experiments, mesh interchange, CAD-derived meshes, quantum and cryptographic adapters, IBM submission safeguards, astronomical data, sky coordinates, gravitational integration, the archive and notebooks. Thirty independent Qiskit circuits of 32 gates each agreed within 2 × 10⁻¹² in complex amplitude. The standard release PTY run passed eleven cases and skipped its debug-only panic injection. The Rust suite separately exercised panic restoration. Additional suites passed four visual, six astronomical and eight electrical reference groups.

Eighteen editable analogue examples share the same solver. Switching devices have educational piecewise models. Acquisition starts with zero stored energy. A dense solve is synchronous and bounded; the operator can stop between acquisitions. Native projects preserve the full supported topology. SPICE interchange covers a restricted linear deck; unsupported cards produce errors. The linked references specify input sizes, iteration caps, ideal components, CPU flags, file formats and digital timing. [Electrical Laboratory](ELECTRICAL.md) · [Schematics and solver](ELECTRICAL_FORMAT.md) · [ARC16 and assembler](ARC16.md)

Further work includes multi-selection and free wire bends, additional physical semiconductor and transformer models, passive-resistance instrumentation, custom digital hierarchy, advanced DSP, additional field models, a broader illustrated computing archive and a larger 3D component collection. Physical IBM execution remains outstanding under the separate operator approval process. This release used local simulation throughout.
