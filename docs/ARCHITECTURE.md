# Workstation architecture

## Electrical laboratory

`electrical::circuit` represents component IDs, explicit terminal-to-node connections, properties, schematic coordinates and acquisition settings. `solver` assembles complex MNA systems and solves DC, AC or backward-Euler operating points. `instruments` consumes the resulting traces. `logic` independently evaluates delayed digital gates. `cpu` assembles a private instruction set and records architectural state at retirement. Analogue timestep, digital tick and retired instruction are distinct units.

`studio` owns per-document edit history, atomic local recovery, instrument settings and notebook capture. `input` resolves mouse coordinates to schematic locations. `plate` describes instrument strokes used for raster and vector output. `screen` renders the plots, circuit, logic and CPU inspectors with the established palette. The Kitty presentation code is shared with Scientific Visualization. Each instrument retains its most recent protocol image and redraws on demand. The rotating device section and Coulomb field reuse existing 3D camera and clipping infrastructure. [Model contracts](ELECTRICAL_FORMAT.md) · [CPU contract](ARC16.md)

## Astronomical Observatory

The astronomy modules separate the time and vector tables (`data`, `datasets`), analytical models (`physics`, `mission`, `phenomena`), numerical propagation (`gravity`), scientific outputs (`report`) and scene assembly and interaction (`station`, `control`). Vector interpolation and coordinate conversion take place in double precision. Each solar scene subtracts its display origin before scaling. The existing visualization camera, mesh pipeline, image transfer cache, redraw gate and cell fallback present the result. The rasterizer samples a bounded spherical atlas and accepts point annotations for stars. Data mode, epoch, units and visual scale travel with the scene.

The serialized astronomy study shares the existing visualization document and notebook attachment formats. Observing-site coordinates are opt-in. User observations remain distinguishable from computed sky charts and imported catalog measurements. An attached photograph is bounded, decoded and re-encoded as a metadata-free preview with separate original and preview hashes. Optional operator-installed ephemerides have a versioned envelope and a separate atomic local cache. [Guide](ASTRONOMY.md) · [Data format](ASTRONOMY_DATA.md)

## Decisions at the first checkpoint

**One package with separate model and terminal modules.** The core geometry and numerical modules have no terminal dependency. Splitting packages now would add manifests without adding an isolation boundary the initial build needs. Phase 2 can extract the document model when a second consumer needs a public API.

| Module | Responsibility |
|---|---|
| main.rs | Parse CLI routes, dispatch input, coordinate terminal lifetime, process interruption, gate animation and redraw |
| app.rs | Collection navigation, command interpretation, tutorial progress, edit history and view state |
| geometry.rs | Validate Cartesian primitives, calculate extents, serialize version 1 drawings and emit vector SVG |
| math.rs | Evaluate the inner and outer polygon bounds in double precision |
| storage.rs | Check asset digests, validate preferences, migrate SQLite, index bundled articles and store research history |
| ui.rs | Lay out responsive screens, apply palette roles, convert geometry to a Braille canvas and display image protocols |

**Renderer selection followed a real protocol test.** Ghostty acknowledged a chunked Kitty PNG transmission and displayed the source painting on this host. The Rust application uses ratatui-image 12.0.0 with its Crossterm backend. On startup it queries the attached terminal and uses its picker. Native selection was observed as Kitty in the running app. A failed query falls back to half-blocks. The `NO_COLOR` path samples decoded image luminance into monochrome cells because Kitty placeholder IDs require colour attributes. Asset data, geometry and content remain independent of that decision.

**Viewport.** World points and radii are f64 values. At paint time, extent padding and the available cell rectangle determine the zoom and center. The canvas clips against those bounds. The initial canvas assumes cells twice as tall as wide, so model distances and SVG coordinates are more precise than on-screen proportions. SVG uses a Y-axis inversion and an extent-derived viewBox. No raster screenshot is involved in export.

**Local records.** The nine JPEGs, their SHA-256 manifest and editorial catalogue are compiled into the binary. SQLite FTS5 indexes article text with bound parameters and quoted query terms. The v2 migration moves catalogue references to permanent identifiers and removes the retired record’s saved links. Search is rebuilt transactionally from the bundled collection. Version 3 adds personal research entries, their separate FTS5 index and a provider job receipt table. Version 4 adds personal note bookmarks. Notes and their search rows are written in the same transaction. The reader maps persistent identifiers to display positions. Preferences and native documents have independent version fields. Mutations are validated before recovery is written. Temporary files are synchronized and renamed on the destination filesystem. There is one automatic recovery slot per workstation.

**Timing and cleanup.** Idle views wait for events and check the termination flag every 300 ms. Animation advances discrete side-count steps at 650 ms intervals. Intro construction advances at 100 ms intervals and can be skipped. Heavy startup work includes local hashing, database initialization and JPEG decoding. A guard and an idempotent panic hook restore the cursor, mouse mode, alternate screen and raw mode. Unix signal handlers set an atomic flag so cleanup can run in normal execution.

**Visual hierarchy.** The index and object record flank a central plate. A thin brass rule, one selected line and simple section typography carry navigation. Reading views replace the plate with a bounded text column. Compact terminals devote their width to either the index or the open exhibit. The expanded collection index starts at 98 columns. Themes change semantic ink, paper, material and construction-line colours.

## Dependencies

Stable Rust 1.98.0 was exercised on aarch64-apple-darwin. Cargo.lock pins the build. Ratatui 0.30.2, Crossterm 0.29.0, ratatui-image 12.0.0 and image 0.25.10 compiled together. JPEG is the only explicitly enabled image decoder. rusqlite 0.41.1 builds SQLite locally and supports FTS5. The first dependency audit prompted upgrading libsqlite3-sys to 0.39.1. The Rust application opens no network sockets. Explicit hardware CLI operations can launch the optional networked IBM Python adapter. Small point and extent calculations use the standard library. [Declared license inventory](DEPENDENCY_LICENSES.md)

## Original drafting milestone

Introduce an explicit camera with invertible device transforms and measured cell metrics before adding mouse drawing, snapping and hit testing. Keep the current coordinate-entry commands, serialization and tutorial as regression fixtures while adding selection, layers and transforms.

## Scientific workstation expansion

| Module | Responsibility |
|---|---|
| quantum/engine.rs | Checked circuit model, complex state, local measurement, noise trajectories, seeded sampling and algorithm preparations |
| quantum/qasm.rs | Bounded and validated OpenQASM interchange |
| quantum/mod.rs | One active circuit, execution cursor, undo history, experiment controls and immutable samples |
| quantum/view.rs | Wire editor and hit testing, probability and phase displays, projected Bloch sphere and wave plots |
| quantum/information.rs | Self-contained pedagogical models for codes, basis choice and modular noise |
| quantum/provider.rs | Optional process adapter, explicit hardware approval, local receipts and result comparison |
| research.rs | Division browsing, linked experiments, graph navigation, research notebooks and attachments |
| mechanics.rs | Ideal static lever and unit-aware observation record |

One state vector can be computed without an event loop or terminal. The command-line JSON route, circuit editor and independent reference test share the validated model. Stateful native graphics still use the original protocol picker and image cache. The architecture keeps optional IBM and cryptography bindings outside the Rust dependency graph. The project embeds two fixed Python programs and passes data through stdin. Credentials remain in the process environment. [Resource bounds and adapter contract](QUANTUM.md)

## Precision engineering, version 0.3.0

The terminal guard, archive index, notebook store, quantum engine and graphics protocol picker remain shared. The CAD subsystem serves the terminal and the headless converter.

| Module | Responsibility |
|---|---|
| cad/model.rs | Checked world geometry, stable entity IDs, migration, layers, measures, provenance and reversible camera transforms |
| cad/query.rs | Clipping, intersections, snapping, entity picking and directional window selection |
| cad/edit.rs | Coordinate grammar, group transformations, corner construction and measurement records |
| cad/studio.rs and cad/input.rs | In-progress tools, command history, per-tab state and leases. Validate a candidate, journal it atomically, then publish it and update undo |
| cad/view.rs | Rasterize the current view using tiny-skia. Transport the result through the existing picker or sample into Braille cells. Controls and command overlays stay outside the raster |
| cad/io.rs and tools/cad_formats.py | Data-only vector exchange, checked metadata and optional conversion helpers |
| cad/science.rs and cad/examples.rs | Convert live scientific parameters to editable geometry, retain dossier IDs and expose embedded teaching plates |
| research.rs | Store the drawing, measurement and source in the notebook. Reopen an independent editable copy |
| geometry.rs and adapter.rs | Shared point, bounded reads, atomic writes and local process adapter |

The camera stores a center and model units per cell width. Horizontal offsets multiply by the scale. Vertical offsets also multiply by the ratio of cell height to width. A mouse event addresses the center of its terminal cell. The inverse projects the same point to the raster. A resize changes the visible rectangle; curves retain their model parameters.

Import enforces 8 MB inputs, 4,096 entities, 32,768 vertices and 64 layers. Each edited tab holds an OS lock for its recovery journal. Writes synchronize a temporary file on the destination filesystem before publishing it. Unconfirmed new paths use no-clobber persistence. The version 2 document format works with the existing notebook database schema. [Command and format contract](PRECISION.md)

## Mechanical science

The workshop owns a validated parameter set, an experiment identifier and an integer step. The analytic models operate in physical units. The sampled rotor controller advances its linear plant under a zero-order hold. Its controller state can be reconstructed from inputs and step. Input edits validate a candidate before replacing the current run. The time-series sampler bounds export size independently of the integration interval.

| Module | Responsibility |
|---|---|
| workshop/model.rs and control.rs | Parameters, coupled operating limits, analytical solutions, sampled control and named physical measurements |
| workshop/scene.rs | Project the solved state and trajectories into an editable version 2 CAD document with dossier and run provenance |
| workshop/mod.rs | Run capture, replay, validated commands, comparison, CSV/JSON export and CAD transfer |
| workshop/view.rs | Toolbar, inspector, model assumptions, selectable experiment index and scientific viewport |
| plot.rs | Shared linear axes, cursor, series, function samples, scatter, comparison and vector export |
| research.rs and storage.rs | Persist timestamped records, attachments and dossier indexes in the existing notebook schema |

Workshop and drafting use separate camera, renderer cache and document state. Both use the established native raster and Braille rendering paths. The event loop advances only an active workshop assembly or plot. Paused work and background screens await input. A transfer writes a new drafting tab and recovery journal. The original recorded run remains reproducible after edits.

## Quantum hardware

The verified state-vector engine supplies local references and retains its 1–10-qubit limit. The Rust provider module validates bounded inputs, builds a preparation request, manages explicit approvals and persists intents and receipts. The optional isolated Python bridge speaks version 1 JSON on standard input and output. The IBM SDK handles target discovery, compilation and single-job Sampler execution. Credentials enter through the process environment or a system credential store. Offline pages and notebook replay require only Rust and SQLite.

The terminal control center runs explicit metadata and result requests on a worker, with a separate SQLite connection. Each render reads local state. The same circuit can be compiled against a named SDK fixture for education. Its provenance persists into captures. Hardware submission requires a separate interactive CLI prompt. An unresolved intent precedes every submission. Atomic receipt creation and a unique outstanding binding prevent duplicate dispatch after a lost response. The hardware guide describes recovery and limits. [Architecture and operator contract](PROVIDER.md)

The science module computes basis probabilities and interval estimates, classical distribution distances, ordered-bit statistics, single-qubit density matrices, a two-setting Bell witness and an educational variational energy. Electronic model parameters are supplied explicitly. SQLite schema 5 adds an instance-scoped metadata cache and job-intent ledger. Existing receipts, research notes, circuits and CAD documents retain their original formats.

## Scientific scene and terminal presentation

A versioned study describes an analytical generator, an existing mechanical run, a quantum circuit prefix, a CAD profile with its original document, or embedded imported geometry. Construction produces local vertices, indexed triangles and optional explicit curves. An object's array index is its scene-local identifier. Parents precede children. Affine matrices compose through the hierarchy. Validation checks local geometry, accumulated transformations and world coordinates before rasterization. The workshop and quantum modules retain ownership of their calculations.

The existing tiny-skia paths remain appropriate for two-dimensional drafting and workshop diagrams. They supply image buffers and rasterize paths. Occluding or intersecting triangles require per-pixel depth, clipping and picking. The visualization module adds those operations in Rust and uses the existing image crate, terminal picker and Ratatui frame. It adds no runtime dependency. The orbit camera rotates with unit quaternions. A near-plane crossing is clipped before projection. Filled faces use screen barycentrics with reciprocal view distance for perspective depth. A parallel ID buffer and inverse projection recover the selected world coordinate.

The view retains geometry, a reusable color/depth/selection framebuffer and the last protocol placement. A camera change invalidates the image without rebuilding the geometry. The event loop handles pending drag samples in order and skips superseded presentations. Paused views produce no animation ticks. Two Kitty image identifiers alternate for changing frames. The terminal scales the bounded source image into a cell placement. Compression and shared memory depend on the picker’s reported capabilities. Other native protocols use the existing picker. Half-blocks and monochrome luminance both derive from the same CPU image.

Notebook entries reuse the existing SQLite research schema. Captures contain a complete study, camera volume, scientific equation, counts, source dossier where available and a PNG preview. Reopening validates the input and creates an editable in-memory copy. Local file exports use atomic no-clobber writes. [Study schema, controls and limits](VISUALIZATION.md)

## Matter studies

The data registry, molecular parser, crystal transformations, orbital fields, event calculations and bounded particle models live in `src/matter/`. The shared visualization Study stores the model, edit sequence and camera. Scene construction validates the source and renderer limits. A dedicated text screen handles elements, reference particles and laboratory navigation. Notebook capture adds the scientific report to the established visual attachment. Materials transfer to the existing beam solver via a compact optional provenance field. [Operator guide](MATTER.md)

## Integrated workstation

The entry screen uses the existing graph, article identifiers and experiment routes. The conventional directory remains a second way to reach every laboratory. discovery.rs combines indexed SQLite articles and research entries with the executable's small scientific registries and resolves a result into a typed action. tours.rs stores a tour and stop in the local workstation_state table. Commands call registered application operations.

Schema 6 retains the existing note and attachment records. The book field identifies the active research project and an index supports bounded exports by book. Model captures retain serialized results when the executable changes. The catalogue revision digest controls reindexing. A reserved transaction and a separately verified backup protect upgrades. The shared guide command reads the documentation embedded at compile time. Include changes to these files in the release inputs. [Upgrade contract](UPGRADE.md) · [Operator guide](WORKSTATION.md)

The asset and matter registries supply the Scientific Data Manager with original attribution, editions, processing history and byte digests. Optional operator-installed vector tables use the same interpolation checks from the command register and shell. Software packages, scientific datasets and captured observations have separate versions. [Asset decisions](../content/rights.json) · [Matter source inventory](MATTER_SOURCES.md)
