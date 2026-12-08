# ARCHIMEDES 0.6.0 acceptance

The Scientific Visualization workspace ran entirely inside macOS Ghostty on an Apple M5. The local release tag is `v0.6.0`. The incoming `main` tree was clean at `1106ea8`, also preserved as `v0.5.0` and `phase-5-baseline-0.5.0`. All earlier tags remain local. Physical IBM execution is a separate operator-controlled milestone. This phase made no hardware submission.

## Verification checkpoints

The entire 0.5.0 regression suite passed before implementation. On the first invocation the independent CAD reader's Python environment was also passed to the CAD exporter, where CairoSVG was unavailable. Running the exporter with its installed optional adapter and the reader with its independent test environment passed all five CAD cases.

| Checkpoint | Evidence |
|---|---|
| `82b9912` | Quaternion and matrix reference values, projection inversion, near clipping and depth ordering |
| `cff658a` | Interactive viewport, native and character presentation, orbit controls and a resize/terminal-restoration PTY test |
| `7711035` | Bounded interchange, malformed input rejection, parametric patches and closed profile construction |
| `93908ae` | Mechanical model synchronization, bounded quantum and orbital science, historical models, gallery and research persistence |
| `v0.6.0` | Adaptive native transfer, scientific export, external fixture validation, regression, performance measurements and Mac visual review |

## Actual Ghostty workflows

The screenshots are window captures from an unlocked macOS desktop. Earlier occluded captures showed a stale command register. The retained captures were taken with the test window raised, checked for the expected screen text and visually inspected. The movie contains eighteen different captured frames from the running application.

| Case | Status | Observation |
|---|---|---|
| A · Mouse orbit | Manually verified | A native mouse drag changed the saved camera quaternion and the visible rim, axle and web orientation. [Initial transmission](screenshots/visualization/engineering.png) · [After drag](screenshots/visualization/orbit-camera.png) |
| B · Drawing styles | Manually verified | The same pose showed the wire construction and the depth-tested solid. [Wire](screenshots/visualization/wireframe.png) · [Shaded](screenshots/visualization/shaded.png) |
| C · Mathematical parameter | Manually verified | Increased the saddle parameter above 1, inspected a section at 60% of the Z extent and checked the saved scalar. [Surface](screenshots/visualization/surface.png) |
| D · CAD derivation | Manually verified | Extruded rectangle 1 in the existing lever drawing by 52 drawing units. The exported study retained the entity and value. [Extrusion](screenshots/visualization/extrusion.png) |
| E · External asset | Manually verified | Imported a unit icosphere generated with trimesh 5.2.2. The inspector reported 42 vertices and 80 faces. [Independent mesh](screenshots/visualization/imported.png) |
| F · Mechanical playback | Manually verified | Started and paused the slider-crank. The saved run had advanced to step 555. Playback used the existing displacement solution. [Mechanical assembly](screenshots/visualization/mechanism.png) · [Mac recording](screenshots/visualization/linkage.mp4) |
| G · Quantum camera | Manually verified | Selected the top basis view and perspective projection. The basis cage rotated independently of the simulator's Bloch coordinates. [Bloch sphere](screenshots/visualization/bloch.png) |
| H · Inclined orbit | Manually verified | Adjusted eccentricity, advanced time and set inclination to 48°. The focus, body, radius and tangent velocity were visible. [Orbit](screenshots/visualization/orbit.png) |
| I · Notebook | Manually verified | Captured an inclined orbit, reopened the entry by ID and exported its editable study. The reopened value was 48°. [Notebook](screenshots/visualization/notebook.png) · [Reopened model](screenshots/visualization/notebook-model.png) |
| J · Resize | Manually verified | Resized the Ghostty window to 800 × 565 points and compared the exported camera and fit volume with the preceding values. Both matched. [Compact view](screenshots/visualization/resized.png) |
| K · Cleanup | Manually verified | Switched through commands, notes and Settings. The previous 3D placement disappeared and Settings reported Kitty. [Settings](screenshots/visualization/cleanup.png) |

## Numerical and file evidence

- The camera's quaternion rotates +X to +Y through a quarter turn. Independent affine composition checks translation, nonuniform scale and rotation. Forward and inverse projections agree within 1e−12 for the tested points in both projections. A triangle crossing the near plane produces four clipped vertices. Inserting a farther triangle after a nearer one leaves the nearer pick ID and depth at the center pixel.
- A 4 × 6 base extruded by 5 has signed volume 120. Negative extrusion of a 2 × 3 profile by 5 gives volume 30. Revolution of a rectangular annulus approaches π(R² − r²)h within 0.1% at 96 angular divisions. Unsupported concave or crossing profiles and inconsistent source digests are rejected.
- Torus vertex radii satisfy the analytical surface equation within 1e−12 before export and to six decimal places after STL float32 encoding. An independent trimesh reader identified the 48-sample exported torus as watertight with 2,304 faces and volume 1.525571. The continuous torus of the same radii has volume 1.547554. The difference comes from tessellation.
- All catalog models validate at zero and a second time step. The four-bar coupler pivot agrees with the existing analytical model within 1e−12. Across 32 anomalies for each of three eccentricities, normalized orbital energy and angular momentum match their analytical invariants within 1e−12. The Bell-pair reduced vector has length below 1e−12. The unchanged simulator still agrees with Qiskit across all 30 reference circuits.
- The independent Python suite reads binary STL records, checks generated normals, parses actual SVG paths and PNG dimensions, assembles its own external STL, and checks truncated files and invalid saved cameras. The Rust suite rejects oversize input, invalid parent references, singular matrices, invalid indices and ill-formed OBJ. The notebook test reopens a CAD derivation and returns to its exact original drawing. [Rust checks](../src/visual/tests.rs) · [Independent format tests](../tests/visualization.py)

## Performance on Apple Silicon

Release build on an Apple M5 running macOS 27.2. Each cell below gives the median CPU raster time in milliseconds for sixteen successive camera poses. These measurements exclude terminal transfer and presentation. Model preparation and file loading are included separately in the benchmark's `load_ms` field.

| Model | Triangles | 320 × 200 | 640 × 400 | 1000 × 650 |
|---|---:|---:|---:|---:|
| Trimesh OBJ | 80 | 0.11 | 0.35 | 0.82 |
| Torus, 24 samples | 576 | 0.24 | 0.58 | 1.23 |
| Torus, 64 samples | 4,096 | 0.40 | 0.92 | 1.82 |
| Torus, 96 samples | 9,216 | 0.55 | 1.10 | 2.24 |
| Gear pair | 8,304 | 0.93 | 2.44 | 5.21 |
| Compound train | 16,608 | 1.20 | 2.74 | 5.64 |

The independent OBJ took 0.52 ms from input selection through parsing, validation and framing in one warm run. In a live linkage run, 111 frame intervals between 40 and 135 ms had a median of 84.0 ms, about **11.9 presented frames/s**. Median raster time was 0.38 ms and native protocol preparation took 0.33 ms. Drawing and flushing the frame to Ghostty took 1.15 ms including raster and protocol preparation. This measures the application's write to the terminal. The screen recording itself sampled at 2.46 frames/s.

The first trial enlarged the animation raster to the full native resolution in the app before transfer. It took 11.49 ms median protocol preparation and sampled up to 654,320 KiB app RSS. Sending the bounded raster directly to a Kitty cell placement with two alternating image IDs reduced allocation and transfer work. The two runs used slightly different window sizes. In the final 18-sample capture, the application used 1.0–1.7% of one CPU and 26,992–28,304 KiB RSS during playback. Six paused samples reported 0.0% and 25,280 KiB. Ghostty and the screen recorder were excluded from those process samples.

Seven native key injections changed the projection. Time from helper launch until a changed window capture was obtained ranged from 89 to 167 ms, median **159 ms**. This end-to-end upper bound includes helper startup, window capture and image comparison. It does not isolate compositor or display latency.

## Regression and limits

Formatting, Clippy with warnings denied, workspace tests, ARM64 release build and Cargo audit passed. The Rust suite had 51 passes and one opt-in CAD capacity profile, which also passed when run separately in release mode. Network-disabled release suites passed for terminal interactions (nine PTY workflows, plus the panic case under Cargo), CAD interchange (five), mechanical science (seven groups covering fourteen experiments), cryptography/adapters (three), IBM safeguards (seven), independent visualization interchange (four) and all thirty Qiskit reference circuits. The RustSec audit examined 216 locked dependencies. No new runtime dependency was introduced.

The supported exchange is triangle OBJ and binary STL. Analytical surfaces use bounded sampling. Horizontal sections operate on tessellated faces and the explicit contours can include duplicate endpoints. The CAD generator handles the documented convex subset. The mechanical assemblies illustrate their existing educational models and selected force paths or trajectories. General solid operations, arbitrary equation input, full astronomy, texture/material import, glTF and GPU acceleration remain outside this release. Secondary platforms have automated or fallback paths and still need their own visual acceptance. [Command reference and exact limits](VISUALIZATION.md) · [Physical hardware acceptance gate](HARDWARE_ACCEPTANCE.md)


## Local installation

Cargo installed the locked, offline build to the local Cargo bin directory. The ARM64 Mach-O executable compared byte-for-byte equal to the release build used for the final suite. The installed doctor reported valid configuration, verified assets and SQLite health. The installed Scientific Visualization workspace was launched directly into the gear pair in Ghostty for review.
