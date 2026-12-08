# ARCHIMEDES 0.7.0 · Observatory acceptance

Release tag `v0.7.0`. The starting tree on `main` was clean at `990dcca`. The earlier release tag and the local checkpoint `phase-6-baseline-0.6.0` both preserve that revision. The 0.6.0 regression suite passed before changes. The install and visual review used the ARM64 release on an Apple M5 with 24 GiB of unified memory, macOS 27.2 and Ghostty. The installed executable matched the verified release binary byte for byte.

## Scope and evidence

| Area | Delivered | Evidence |
|---|---|---|
| Local data | Eighteen geometric barycentric state tables with explicit frame, units, epoch and coverage. A separately retrieved July 2025 table installed and returned an Earth vector with networking denied. | [Format, sizes and acquisition procedure](ASTRONOMY_DATA.md) |
| Solar and surface atlas | Parent-relative planet and moon systems, true and exploratory scales, tracking, epoch playback, rotated bodies, illuminated Earth composite and Saturnian rings | [Solar system](screenshots/astronomy/solar-system.png) · [Jovian system](screenshots/astronomy/jovian-system.png) |
| Planetarium | All-sky and equatorial charts, 1,625 catalogued stars, constellation membership, cardinal marks, ecliptic, selected asterisms, observer input and search | [Sirius from an operator-selected site](screenshots/astronomy/planetarium.png) |
| Mechanics | Conic elements and states, fixed-step Newtonian systems, ideal transfers, rocket equation and conservation diagnostics | [Earth–Moon](screenshots/astronomy/earth-moon.png) · [Bi-elliptic transfer](screenshots/astronomy/bielliptic.png) |
| Physics | Planck spectra, uniform-disc transit, inertial spacetime axes and static Schwarzschild clock rates | [Transit](screenshots/astronomy/transit.png) · [Redshift](screenshots/astronomy/redshift.png) |
| Research | Mission dossiers and graph links, classified observation records, photo preview, notebook comparison and reopening, JSON, CSV, Markdown and rendered chart export | [Voyager dossier and illustration](screenshots/astronomy/voyager-plate.png) · [Observation journal](screenshots/astronomy/journal.png) |

The independent numerical code lives under `src/astronomy`. The existing visual model, camera, terminal presentation, asset register and notebook are extended in place. The acquisition utility is `scripts/astronomy_data.py`. Release fixtures and tests live under `tests/fixtures/astronomy-*`, `tests/astronomy_reference.py` and `tests/terminal.py`. [Architecture](ARCHITECTURE.md) · [Observatory commands](ASTRONOMY.md)

## Independent scientific checks

| Comparison | Measured result |
|---|---|
| Two held-out Horizons epochs per target, 36 six-component states | Largest position difference 0.847572 km and velocity difference 0.0002334505 km/s, both for Enceladus. Compared geometric SSB ICRF vectors in km and km/s at JD 2461379.14321 and 2461405.51975 TDB. |
| Independent DE440s evaluation of Earth at one epoch | Earth–Moon barycenter plus geocenter kernel segments gave an Earth position 0.0000368174 km (3.68 cm) from the interpolated state. The sources can use different planetary solutions. |
| Independent ERFA civil clock and sky rotation | TDB difference 40.23 µs. For Sirius from latitude 34° and longitude −118° at 06:30 UTC on 5 December 2026, azimuth and altitude differed by 0.000709 and 0.000584 arcseconds under the matched mean-place assumptions. |
| Equal elapsed Earth–Moon integrations of 600,000 s | Relative energy drift fell from 8.54713 × 10⁻⁹ at 600 s steps to 2.13669 × 10⁻⁹ at 300 s steps. Time refinement reduced drift by a factor of four in this run. |
| Analytical and boundary cases | Checked orbital element recovery, circular speed and period, transfer energy and propellant, transit depth, Wien peak, relativistic invariants, texture seams, coverage endpoints and rejection of corrupt packages. |

The positional differences describe the test epochs. They are neither bounds over the whole interval nor estimates of sky-pointing accuracy. Reference fixture metadata includes the independent algorithms, epochs and versions. [Tests](../tests/astronomy_reference.py) · [Independent fixture](../tests/fixtures/astronomy-independent.json) · [Held-out JPL vectors](../tests/fixtures/astronomy-horizons.json)

## Performance on the release host

CPU raster medians in milliseconds across 16 camera poses. The load, maximum and frame samples are in the measurement file. The star chart uses point and line primitives.

| Scene | Triangles | 320 × 200 | 640 × 400 | 1000 × 650 |
|---|---:|---:|---:|---:|
| Solar system | 5,280 | 0.094 | 0.126 | 0.400 |
| Textured Earth | 6,240 | 2.672 | 4.284 | 17.071 |
| Bright-star chart | 0 | 0.078 | 0.141 | 0.260 |
| Earth–Moon gravity | 1,056 | 0.029 | 0.067 | 0.135 |
| Existing compound transmission | 16,608 | 1.962 | 4.765 | 7.532 |

For the transmission at 1000 × 650, the earlier accepted figure was 5.64 ms and the new pre-change run measured 9.20 ms. Load and host conditions affect comparisons. The live solar playback recorded a median interval of 84.08 ms across 29 consecutive animation frames, or 11.89 presented frames/s. Median raster, protocol preparation and draw/flush times were 0.298, 0.430 and 2.239 ms. Flush includes writing to the terminal. Physical display latency was outside the measurement. During screen recording the application process showed median CPU of 1.9% and peak sampled RSS of 39,280 KiB. All six paused samples read 0.0% CPU. [Recorded data](measurements/astronomy.json) · [Actual macOS recording](screenshots/astronomy/solar-playback.mp4)

A separate release profile measured 16.21 ns per cached state query over 200,000 queries. For 1,000 velocity Verlet steps, Earth–Moon took 0.0651 ms, binary 0.0572 ms, restricted three-body 0.1170 ms, inner solar system 0.3232 ms and the unstable triple 0.1166 ms. These are in-process measurements that exclude CLI startup, queries against installed package files, image transfer and rendering.

## macOS Ghostty acceptance

An isolated local profile ran with networking denied. The workflow drove the actual application window, saved its rendered pixels, and read back exported states and notebook files. A first pass exposed a cropped Saturn atlas after changing targets. The camera now fits the selected body and rings. The complete visual sequence was repeated. Eighteen real window captures and a short playback recording accompany this report.

| Workflow | Evidence |
|---|---|
| A · Explore | Dragged the solar camera and verified its saved rotation changed. [System](screenshots/astronomy/solar-system.png) |
| B–C · Inspect Earth and Saturn | Selected Earth’s source-labelled texture, then Saturn with its fitted annular geometry. [Earth](screenshots/astronomy/earth.png) · [Saturn](screenshots/astronomy/saturn.png) |
| D · Change epoch | Selected 19 December 2026 UTC and checked the saved TDB epoch. Playback advanced the dynamical clock. [Recording](screenshots/astronomy/solar-playback.mp4) |
| E–F · Observe a star | Entered 34°, −118°, UTC time and Sirius, inspected the horizon and saved the site. [Planetarium](screenshots/astronomy/planetarium.png) |
| G · Elliptical orbit | Set eccentricity 0.55, inclination 40°, single-stepped and inspected the state. [Conic](screenshots/astronomy/conic.png) |
| H–I · Integrate and compare | Ran the Earth–Moon pair at two time steps over the same elapsed interval and exported the drift columns. [Conservation register](screenshots/astronomy/earth-moon.png) |
| J · Design a transfer | Selected Earth-centered circular radii of 7,000 and 42,164 km and inspected the Hohmann burns. [Transfer](screenshots/astronomy/transfer.png) |
| K · Read mission material | Opened the Voyager dossier and its illustration. [Dossier](screenshots/astronomy/voyager.png) |
| L · Inspect relativity | Changed the inertial frame to β = 0.92 and inspected the saved parameter. [Spacetime plate](screenshots/astronomy/relativity.png) |
| M–N · Capture and reopen | Saved Sirius, reopened it, checked its observing site and star identity, and exported a notebook JSON, CSV containing altitude and a sky-chart PNG. [Journal](screenshots/astronomy/journal.png) |
| O–P · Resize and leave | Resized to 800 × 565 window pixels, changed theme and compared camera state. Restored Syracuse, opened settings and inspected native image removal. [Compact](screenshots/astronomy/compact.png) · [Cleanup](screenshots/astronomy/cleanup.png) |

## Regression and installation

- Formatting, Clippy with warnings denied, workspace tests and the optimized ARM64 build passed. Rust ran 65 tests successfully. Both separately scheduled profiling tests also passed.
- With networking denied, the terminal script ran 10 cases and skipped the panic case in standalone mode. The Rust suite exercised panic restoration through its test binary. The release also passed five CAD interchange tests, four scientific visualization tests, seven mechanics reference groups, seven provider tests, three adapter tests and six astronomy reference groups. All 14 workshop experiments returned structured results from stepped runs.
- The Qiskit comparison covered 30 circuits of 32 gates each using one to six qubits. Every complex amplitude agreed within 2 × 10⁻¹². IBM physical hardware acceptance remains a separate operator-controlled milestone.
- Cargo audit checked 216 locked packages against a database of 1,617 advisories and returned success. The workstation continues to run with networking denied. Only explicit dataset acquisition requires access to JPL.
- Local installation with Cargo in offline locked mode produced `archimedes 0.7.0`. The tested and installed binaries shared SHA-256 `3a6c762847c9859cbfee4f5b9382f71067a342b9a22b797e8c47998016aa3667`. The installed Observatory launched in a separate Ghostty window under the ordinary local profile.

## Boundaries of this edition

The bundled atlas covers one month. Imported vector tables have named offline shell queries. Interactive switching to an arbitrary imported SPK or a different visual atlas is future work. The star map uses a fixed bright-star catalogue, mean-place precession and approximate sidereal rotation. High-precision apparent places, refraction, topocentric lunar parallax, named time-zone rules and local terrain remain open.

Earth has a sourced surface texture. Other bodies use secular rotation and reference geometry with illustrative colours. Elevation maps and photographic maps for additional bodies remain open. The mission lab covers impulsive transfers and plane changes. Gravity-assist propagation and realistic rendezvous remain open. The deep-space plates cover blackbody radiation and transits. A comprehensive mission archive, stellar-evolution gallery, lensing and GR precession remain future work. Personal logs support one bounded photographic preview each. [Scientific assumptions and controls](ASTRONOMY.md)
