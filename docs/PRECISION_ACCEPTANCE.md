# ARCHIMEDES 0.3.0 · Precision engineering acceptance

Apple Silicon macOS, Ghostty 1.4.0, ARM64 release executable, 4 December 2026. The accepted 0.2.0 tree was clean at `97fb2aa` before changes. Its original 15 Rust tests, terminal workflows, Qiskit comparison, adapter tests, formatting, Clippy, release build and RustSec audit passed. The annotated local tag `phase-2-baseline-0.2.0` preserves that state. The earlier `phase-1-accepted` tag still points to `5633c48`. The repository remained local.

![Calibrated studio in the running Ghostty application](screenshots/precision/workspace.png)

## Ghostty acceptance matrix

These are captures of running application windows. The mouse workflows used macOS pointer events delivered to the terminal. Independent checks read the resulting files and database records. The screenshots span the development and installed release builds of this milestone.

| Workflow | Status | Observation |
|---|---|---|
| A · Mouse drafting | Manually verified | Selected the rectangle tool and placed opposite corners, then placed two dimension references and the offset with the mouse. The saved rectangle was 60 mm wide. [Active construction](screenshots/precision/creation.png) |
| B · Numerical drafting | Manually verified | Rebuilt the rectangle and dimension using typed model coordinates in a separate tab. Both files had identical entity IDs, geometry and dimension offsets |
| C · Multi-entity edit | Manually verified | Selected the rectangle and its dimension by dragging, then moved both by (10, 5) mm. Both first X coordinates changed from −27 to −17. [Selection and document tabs](screenshots/precision/documents.png) |
| D · Intersection snapping | Manually verified | Two independently drawn perpendicular segments crossed at (0, 0). Moving the pointer showed the intersection indicator. The newly placed segment started at exactly (0, 0) in the saved model. [Snap and dimension](screenshots/precision/snapping.png) |
| E · Multiple documents | Manually verified | Switched among drawings, edited and saved named copies, reopened the gear and inspected layers. The tabbed workflow also passed a POSIX terminal regression. [Layer inspector](screenshots/precision/layers.png) · [Detailed gear](screenshots/precision/gear.png) |
| F · Interrupted drawing | Manually verified | Killed the dedicated test drawing process during an unsaved session, then opened its recovery key in a fresh process. Saved segment (2, 3) to (4, 5) and checked that its journal was retired |
| G · Vector export | Manually verified | Exported the edited gear from Ghostty. An independent XML parser found 12 entity groups containing 18 geometric and lettering elements. All ten plates also passed SVG and DXF round trips |
| H · Measured notebook record | Manually verified | Captured a four-entity drawing with a 100 × 70 mm bounding measurement. Inspected the stored JSON attachment and exported note. The terminal regression reopened the note as an editable copy. [Notebook and measurement](screenshots/precision/notebook.png) |
| I · Quantum regression | Manually verified | Opened the local Bell experiment, inspected the two correlated basis states, then sampled the circuit. [Bell experiment](screenshots/precision/bell.png) |
| J · Archive and image regression | Manually verified | Opened the scientific archive and inspected the embedded Einstein photograph. Runtime settings identified Kitty as the active transport. [Scientific archive](screenshots/precision/archive.png) |

### Camera measurement

At one stationary mouse cell, the calibrated inverse transform gave (21.866624999999996, 11.757499999999997) mm before wheel zoom and (21.866625, 11.757499999999999) mm afterwards. Scale changed from 1.32525 to 0.678528 mm per cell width. The test saved the camera on both sides of the event. Resizing the window from 1,088 × 800 to 800 × 620 points preserved the saved center (10.670912999999999, 6.480059999999998) and scale exactly. Actual mouse placement resolves to terminal cells. These figures describe numerical reproducibility at a cell center.

## Automated verification

| Check | Result |
|---|---|
| Rust | Formatting and Clippy with warnings denied passed. All 27 workspace tests passed, including the panic-cleanup PTY test. Release build produced a Mach-O arm64 executable |
| Terminal | Six release PTY tests passed under a macOS network-denial profile. The separate panic fixture ran inside Cargo. The tests cover normal and failed startup, termination flags, resize, drafting, tabs and notes, archive-to-Bell and gallery navigation |
| Geometry | Checked circle/circle intersection (3, ±4), rotated ellipse intersections at x = ±3, finite arc and ray domains, a radius-two right-angle fillet with arc length π, bounds, transformed area, and independent undo transactions. Invalid group edits preserve document and journal. Snap tests cover overlapping candidates and the center of a short arc |
| Interchange | Four independent Python tests passed under network denial. Ten files completed ARC→SVG→ARC and ARC→DXF→ARC with identical entities, stable IDs, layer records and source. ezdxf audited each model and its aligned dimensions. A foreign inch drawing retained units and coordinates. A forged extension record, unsupported spline and unsupported SVG were tested |
| Print and raster | Pillow decoded the 1,200-pixel PNG and verified colour variation. PyMuPDF found a single vector page with more than ten drawing paths and confirmed its physical width against the SVG to three decimal places in points |
| Scientific regression | Qiskit matched all complex amplitudes on 30 seeded 32-gate circuits (1–6 qubits) within 2 × 10⁻¹². Three local cryptography, transpilation and approval checks passed offline. All quantum execution for acceptance used local simulators |
| Installation and integrity | Local offline Cargo install. The installed binary matched the release binary byte for byte. Doctor reported 0.3.0, a healthy database and configuration, and passing digests for nine historical images and ten engineering previews |
| Dependency audit | Cargo audit exited successfully against a database containing 1,617 advisories and a lockfile with 216 dependencies |

One 30-process gear-to-SVG run took a median of 9.10 ms per conversion, including process startup, with a range of 7.63–277.31 ms. The other acceptance suites ran concurrently. One idle native gear view reported 45,616 KiB RSS and 0.0% sampled CPU for the application process, excluding Ghostty. These observations cover this drawing and host. Peak memory on maximum-size imports and sustained interactive frame rate remain unmeasured.

## Delivered files and implementation boundaries

| Files | Delivered work |
|---|---|
| [src/cad](../src/cad) | Geometry, query, editing, viewport, file formats, document journals, example collection, scientific integrations and regression tests |
| [src/main.rs](../src/main.rs), [src/app.rs](../src/app.rs), [src/ui.rs](../src/ui.rs), [src/research.rs](../src/research.rs) | Normal CLI and terminal routes, pointer/keyboard handling, native image composition, notebook capture and reopening |
| [examples/cad](../examples/cad), [assets/engineering](../assets/engineering), [asset manifest](../assets/manifest.json) | Ten editable drawings and their corresponding technical previews, alongside the original version 1 lever fixture |
| [tools](../tools), [tests](../tests) | Optional local converters, reproducible construction generator, terminal and independent interoperability tests |
| [Guide and command reference](PRECISION.md), [architecture](ARCHITECTURE.md), [status](IMPLEMENTATION_STATUS.md), [dependency licenses](DEPENDENCY_LICENSES.md) | Supported entity/operation matrix, calibrated camera, transaction boundaries, adapter setup and license records |

**Limits.** General conic–conic intersection, associative dimensions, general SVG path interpretation, arbitrary DXF blocks and 3D solids are outside this release. Fillets and chamfers require two segments with a common endpoint. The full native geometry remains available in ARC. Complex or unsupported foreign entities abort the import. Secondary terminals and operating systems still need native acceptance. The engineering plates use educational dimensions.

**Next milestone.** Exercise independent drafting fixtures from other CAD programs, profile near the document limits, then expand the intersection and trim solvers against those fixtures. Advanced mechanical dynamics and 3D viewing remain future phases.
