# ARCHIMEDES 0.4.0 · Mechanical science

The local release is identified by tag `v0.4.0`. The accepted 0.3.0 commit is `8bc4bbd`. Its tree was clean before development. Both the original release tag and the new annotated baseline tag `phase-3-baseline-0.3.0` resolve to that commit. Use `git rev-parse 'v0.4.0^{commit}'` to identify this release independently of the checked-out branch.

## Development record

| Checkpoint | Evidence |
|---|---|
| Accepted 0.3.0, before edits | Formatting, warnings-as-errors Clippy, all 27 active Rust tests, optimized ARM64 build, audit, six release PTY tests, four independent format tests, Qiskit reference and three adapter tests passed |
| `99ef50c` | Independent SVG/DXF inputs, rejection of eight unaltered legacy files, measured capacity profile and faster transactional selection edits. [CAD hardening report](CAD_HARDENING.md) |
| `4618668` | Mechanical model, solving, scene, plot, CAD transfer, notebook and archive integration |
| `8b4a6ab` | Communicating columns, damped rotor under sampled PID, ideal sinking, historical reading chapter, independent numerical oracle and release PTY workflow |
| Release | Improved compact and keyboard controls, verified sampled involutes, independently inspected native terminal output and delivered the installed ARM64 binary |

## Verification matrix

| Check | Status | Result |
|---|---|---|
| Format, Clippy and optimized build | Tested | `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo build --workspace --release` passed on Apple Silicon |
| Rust regression suite | Tested | 36 passed. The capacity profiler is an explicitly invoked ignored benchmark. Negative tests cover range errors, rejected branches, captured run validation and existing CAD/quantum behavior. The deliberate panic fixture runs under a PTY here. |
| Independent scientific checks | Tested | Seven Python groups exercised the shipped CLI. Includes force balance, work and power, hydrostatic and volume conservation, finite-difference derivatives, beam virtual work, arm endpoint and rotor response. [Independent test source](../tests/mechanics_reference.py) |
| Foreign interchange and output readers | Tested | Five Python groups, including externally constructed SVG/DXF inputs, ten editable examples, PDF and PNG inspection and untrusted metadata. Documented unsupported objects and malformed or oversized inputs fail explicitly. [Subset and timings](CAD_HARDENING.md) |
| Release terminal workflows | Tested | Seven release PTY scenarios passed. The eighth case, the deliberate panic fixture, runs in the Cargo suite. Tests cover resize, signal/failed-open cleanup, gallery navigation, CAD/quantum workflows and the complete mechanical record transfer. |
| Scientific archive and art | Tested | `doctor --json` reported healthy SQLite, valid configuration and successful integrity checks against 21 bundled files. The gear dossier found by text search opened its attributed 1728 plate. |
| Existing quantum and cryptography | Tested | Qiskit reference matched all amplitudes for 30 circuits of 32 gates on one through six qubits within 2 × 10⁻¹². Three adapter tests passed, including actual local cryptographic operations and offline transpilation. Hardware jobs submitted: zero. |
| Offline execution | Tested | PTY, CAD exchange, scientific CLI, Qiskit and adapter checks passed under the macOS sandbox with network operations denied. |
| Dependencies | Tested | Cargo audit returned success over 216 locked dependencies using 1,617 loaded advisories. The application version is the only lockfile change. |
| Linux Ghostty visuals | Manually verified from captured frames | The live ARM64 release ran in Alpine Linux with Ghostty 1.4.1-dev, GTK, X11 and Mesa software rendering. Settings reported Kitty. Captures show native CAD linework, historical artwork, plot, notebook and compact layouts. Actual pointer input opened Plot. Resizing preserved the simulation step. Switching to Settings cleared the image. |
| macOS Ghostty launch | Tested | Installed the Mach-O arm64 release in the user's Cargo bin directory, compared it byte-for-byte with the tested release build, and launched `archimedes mechanics gears` in Ghostty. |
| macOS 0.4.0 visual inspection | Blocked | The logged-in display was locked. Screen-capture permission was present, but macOS refused capture of the Ghostty window. Earlier Mac captures remain in the 0.3.0 acceptance report. The 0.4.0 plates below were taken on Linux. |

## Quantitative checks

- On the default lever, effort and load moments are +8 and −8 N m. Total moment is zero and the vertical pin reaction is 30 N.
- With a 20:40 first pair and 24:36 second pair at 12 rpm, the output is +4 rpm. At 2 N m input and 95% efficiency per mesh, modeled output torque is 5.415 N m. A separate test reconstructs sampled involute flanks from a taut string unwound from the base circle for three tooth counts, including the accepted CAD profile.
- The hydraulic piston default gives 250,000 Pa gauge pressure and 500 N output. A 1 m water column at 1,000 kg/m³ gives 9,806.65 Pa. The two-column test separately verifies equal base pressure and conserved volume across the excitation cycle.
- A 2 m simply supported beam under 100 N/m gives reactions of 100 N at each support, 50 N m at midspan and 0.651042 mm peak deflection with the default section. Independent numerical virtual-work integration checks four support/loading cases within 2 × 10⁻⁷ mm.
- The independent mechanism tests reconstruct loop closure on both assembly branches and compare analytic motion derivatives with sampled positions. The rotor test compares zero gains against a closed-form damped transient. Under default feedback the long-run speed is 6 rad/s and steady driving torque is 2.9 N m.

## One experiment, two records

The actual Ghostty session opened the pitch-circle dossier, inspected its engraving, launched the gear train, changed it to 24:36, advanced 120 steps and captured the run. In Drafting Studio it rotated a selected entity, measured the new bounds, saved the drawing and captured the edited result. It then reopened the originating experiment from the second note, compared with the first note and exported JSON. An independent reader found a 21-entity native drawing, two SVG polygons, 121 CSV samples plus header, and −8 rpm output from a 12 rpm driver. The separate release PTY asserts that the edited document matches the saved attachment and differs from the regenerated original.

[Research dossier](screenshots/mechanics/dossier.png) · [Historical engraving](screenshots/mechanics/engraving.png) · [Compound transmission](screenshots/mechanics/gears.png) · [Edited drawing](screenshots/mechanics/drafting.png) · [Notebook](screenshots/mechanics/journal.png) · [Recorded measurements and drawing](screenshots/mechanics/entry.png)

[Water screw](screenshots/mechanics/screw.png) · [Slider-crank](screenshots/mechanics/linkage.png) · [Running mechanism, 18 frames](screenshots/mechanics/slider-crank.mp4) · [Beam moment](screenshots/mechanics/beam.png) · [Motor response](screenshots/mechanics/control.png) · [Compact view](screenshots/mechanics/compact.png)

## Performance observations

At the 4,096-entity and 32,768-vertex limits, the full-sheet 1200 × 720 raster took 19.001 ms median, the zoomed view 0.173 ms, pick 0.508 ms and snap 0.069 ms. Group move including recovery journaling fell from 13.144 to 6.195 ms. The whole CAD test process peaked at 37,289,984 bytes. See the [complete measurements and method](CAD_HARDENING.md).

At the 600 s recording limit the command emitted 601 samples. Median times on the ARM64 Mac over twelve warm launches, including local store initialization, process startup and Python JSON parsing, were 6.337 ms for gears and 7.412 ms for control. These timings describe the tested runs.

In Linux Ghostty the application process used 0.0% of one CPU paused, 10.0% during compound-gear playback and 0.33% on the inactive dossier, measured over three seconds in each state. Active app RSS was 59,768 KiB. These samples exclude Ghostty, Mesa and the VM. The fixed-step simulation pauses on inputs and has a bounded 600 s timeline.

## Limits and next measurements

Screw transport and pulley friction use teaching estimates. Gear tolerances, load capacity and contact under deformation remain outside the model. Partial-rotation four-bars and singular branch continuation, freely positioned point loads, composite sections, arm obstacle avoidance and joint-limited workspace contours remain future work. The supported planar arm includes joint constraints and checks inverse-kinematics reachability. General conic intersections and associative CAD dimensions remain outstanding. A Mac Ghostty visual pass remains open for this release.

[Commands, units and operating assumptions](MECHANICS.md) · [Research sources](HISTORICAL_SOURCES.md) · [Image credits](ASSET_LICENSES.md)

## macOS follow-up before 0.5.0

Manually verified on the unlocked Apple Silicon desktop using the installed 0.4.0 binary. The compound terminal session showed the native gear raster, a changing shaft angle during playback, mouse selection of the Plot tab, relayout from 1088 × 800 to 824 × 620 window points, and removal of the assembly image on Settings. Settings reported Kitty. The earlier locked-display entry records the original release-day condition.

[Mac workshop](screenshots/mechanics-macos/workshop.png) · [Playback](screenshots/mechanics-macos/running.png) · [Mouse-opened plot](screenshots/mechanics-macos/plot.png) · [Resized](screenshots/mechanics-macos/resized.png) · [Image cleanup](screenshots/mechanics-macos/cleanup.png)
