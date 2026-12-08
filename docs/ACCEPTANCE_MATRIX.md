# Phase 0 and Phase 1 acceptance

## Electrical release

The 0.8.0 A–R report records the macOS Ghostty workflows, independent analogue and digital checks, network-denied regressions, measurement units and remaining limitations. [Electrical acceptance](ELECTRICAL_ACCEPTANCE.md) · [Window captures and recording](screenshots/electrical/)

## Observatory release

The 0.7.0 report records workflows A–P in a native macOS Ghostty session, network-denied regressions, measurements on Apple M5 and independently referenced astronomical coordinates. [Astronomy and celestial mechanics](ASTRONOMY_ACCEPTANCE.md) · [Actual window captures](screenshots/astronomy/)

This report records the original local checkpoint. The linked workstation screenshots have been refreshed in 0.2.0. The direct protocol probe is the original capture. [0.2.0 scientific acceptance](QUANTUM_ACCEPTANCE.md) · [0.3.0 precision acceptance and A–J matrix](PRECISION_ACCEPTANCE.md)

**Host.** Apple Silicon, 24 GiB unified memory, macOS 27.2 (26B123), Ghostty 1.4.0, stable Rust 1.98.0. Builds, PTYs and window captures were produced locally. The release executable was identified as Mach-O arm64. The reference checkout was separate from the new project.

| Feature or check | Status | Evidence |
|---|---|---|
| Direct Kitty image transport | Manually verified | PNG sent in chunks, terminal replied `i=77;OK`, portrait visible in [protocol probe](screenshots/protocol-probe.png) |
| Native gallery and screen cleanup | Manually verified | Runtime Settings reported Kitty. Both plates rendered. Index → mathematics and gallery → settings cleared the previous picture. [Frontispiece](screenshots/index.png) · [Second plate](screenshots/gallery.png) |
| Monochrome rendering | Manually verified | A second launch with NO_COLOR displayed a tonal rendering of the same embedded portrait and a visible selection marker. [Colour-free capture](screenshots/monochrome.png) |
| Navigation and layout | Manually verified | Keyboard commands and a pointer click opened sections. A live window resize produced the [compact index](screenshots/compact.png). TestBackend exercised 116×36, 72×24, 50×18 and 1×1. |
| Geometry workflow | Manually verified | Opened the ten-entity lever, added a circle, undid and redid it, saved and reopened 11 entities, then exported SVG. The PTY suite separately parses the exported vector line with an XML parser. [Drafting](screenshots/drafting.png) |
| Bounds and animation | Manually verified | Six-side lower bound equals 3 to numerical tolerance. Nested bounds tested through 384 sides. Space advanced the live diagram and paused it at 48 sides. [Six-side construction](screenshots/mathematics.png) |
| Historical reading and search | Manually verified | Searching “floating bodies” opened the manuscript chapter. The same query through the offline CLI returned its source record. [Library](screenshots/library.png) |
| Scientific archive | Tested | Migration preserves unrelated research bookmarks and rebuilds full-text search. |
| Config, asset integrity and storage | Tested | Both hashes verified; fresh database migration, repeated open, search, bookmark persistence, recent history and invalid preferences tested |
| Recovery and input validation | Tested | Undo/redo and recovery restored entities. Malformed native data and nonfinite radius rejected. Read caps, version checks and entity limits are enforced. |
| Terminal cleanup | Tested | POSIX PTY tests for Q, SIGTERM, missing document after terminal entry and a deliberate test-build panic. Checked alternate-screen leave and termios restoration, excluding the kernel-managed Darwin PENDIN bit. |
| Offline runtime | Tested | Three release PTY scenarios and CLI full-text search ran under a macOS sandbox profile denying network operations |
| Other native protocols and platforms | Not started | Physical Kitty, iTerm2, WezTerm, Windows Terminal and Linux acceptance remains |
| Broader project scope | In development | [Phase-by-phase status](IMPLEMENTATION_STATUS.md) |

See the [0.4.0 mechanical release matrix](MECHANICAL_ACCEPTANCE.md) for the current regression run, new scientific checks and terminal evidence.

## Reproduce

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --release
python3 tests/terminal.py -v
cargo audit
```

All four required Cargo commands passed. Five Rust tests passed, including a test that launches a separate panic fixture under a Python PTY. The standalone PTY invocation passed three release tests and skipped the panic fixture already exercised by Cargo. Python 3 is a test dependency on Unix. The final audit scanned 207 locked packages against 1,617 loaded advisories and returned success.

## Measurements

The ARM64 release binary was approximately 5.8 MiB and linked only libiconv and libSystem dynamically. In one idle frontispiece sample, the app process used 25,248 KiB RSS and reported 0.0% CPU. After navigating and resizing, another sample showed 19,408 KiB and 0.1% CPU. These short samples exclude Ghostty and establish neither a memory ceiling nor sustained animation performance.

## Deliverable inventory

- Cargo.toml, Cargo.lock and rust-toolchain define the standalone build.
- src/main.rs, app.rs, ui.rs, geometry.rs, math.rs and storage.rs implement the workstation.
- assets/portraits contains the two original JPEG files. assets/manifest.json identifies and hashes them.
- content/catalog.json contains the offline collection. examples/cad/lever.arc contains the editable model.
- tests/terminal.py exercises the release binary. Rust regression tests live beside their implementations.
- docs/screenshots contains real macOS window captures. Remaining documentation records architecture, historical sources, licensing, scope and verification.
- README.md, LICENSE, NOTICE, CHANGELOG.md, CONTRIBUTING.md and SECURITY.md describe operation and stewardship.

**Next phase.** Extend drafting with calibrated world/device transforms, pan and zoom, hit testing, selection and snap. Validate each operation against saved documents and the existing command workflow before adding additional interchange formats.

The [0.5.0 quantum hardware matrix](HARDWARE_ACCEPTANCE.md) records model, SDK, mocked transport, release PTY and Mac window evidence individually.

The [0.6.0 visualization matrix](VISUALIZATION_ACCEPTANCE.md) covers the CPU renderer, independently generated mesh, analytical and simulator checks, macOS Ghostty workflows A–K, frame timings, offline regressions and the open physical hardware gate.

## Matter & Particle Laboratory

See the itemized A–V matrix, native screenshots, regression results, independent numerical comparisons and outstanding coverage. [0.9.0 acceptance](MATTER_ACCEPTANCE.md)

## Scientific workstation

The [1.0 decision matrix](RELEASE_1_0_ACCEPTANCE.md) distinguishes the clean 0.9 baseline, RC2 results, observed Ghostty sessions and outstanding gates. The [workstation measurements](measurements/workstation.json) and [native gallery](screenshots/workstation) accompany it.

The [certification evidence](FINAL_CERTIFICATION.md) supersedes the two open rc.2 gates for the builds named in that report. Earlier measurements and receipts retain their original release designations.
