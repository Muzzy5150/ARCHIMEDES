# Astronomical Observatory

Run `archimedes astronomy`. The opening plate shows the solar system on **5 December 2026 at JD 2461380.0 TDB**. This fixed starting epoch makes it possible to compare the same configuration on different workstations. The register gives the corresponding civil time. Use `:astro date now` to request the system clock within the installed edition’s coverage.

## Moving from sky to notebook

1. Open `archimedes astronomy planetarium observer=34,-118 date=2026-12-05T06:30:00Z star=Sirius`. The coordinates here are an example chosen by the operator. Without an observer the instrument opens an equatorial chart.
2. Read Sirius’s Hipparcos number, catalog magnitude, J2000 coordinates and calculated azimuth and altitude. Look for the east cardinal mark on the **left** of the horizon circle, as on a chart held overhead.
3. Press **.** to advance, **T** to reverse the time direction, and **Space** to play. `:astro hours 0.25` sets a 15-minute step. `:astro track` centers the selected object. **+**, **−** and the mouse wheel change the field of view. **I** toggles the inspector on wide terminals. `:astro red` changes the star-field palette.
4. Type `:capture Sirius horizon | #sky` to store parameters, source digest, coordinates, numerical results, camera and a rendered plate. To record something you saw yourself, type `:observe Sirius log | Seeing and eyepiece notes #sky`. The notebook stores the user’s account alongside a separately identified computed sky chart.
5. Use `:observations sky` to find tagged entries, `:read-note ID` to read one and `:model-note ID` to reopen an editable copy. `:compare-observations FIRST-ID SECOND-ID` places both saved registers in the reader. `:export-note ID observation.json` exports the full entry. Markdown preserves the note and report. CSV represents scientific fields and units in two columns.

Add one photograph to a personal log with `:attach-observation-photo ID PATH` and inspect it with `:observation-photo ID`. Accepted inputs are PNG or JPEG up to 4 MiB and 4,096 pixels per dimension. The notebook retains the source dimensions and digest and embeds a re-encoded preview of up to 1,280 pixels per side. Keep the original photograph separately.

## Instruments

Press **M** to open the instrument index. **Tab** and **Shift-Tab** change plate. **F1** opens the field guide. Left drag or arrows rotate the view, right drag pans and **F** fits the current projection. Resizing preserves the camera. The following names can follow either `archimedes astronomy` or the `:astronomy` command.

| Plate | What to inspect |
|---|---|
| `solar` | Geometric positions of the planets and Pluto. Select a body with **[ ]**, click or `:astro body Jupiter`. Toggle `:astro system` for the Earth–Moon, Jovian, Saturnian or Neptunian systems. Orbital curves are instantaneous two-body guides. |
| `surface` | Press **Enter** in the solar chart to open the selected globe. Earth carries a bilinearly filtered July 2004 NASA Blue Marble composite. Other bodies have illustrative colours. The Saturn plate shows three educational annular bands. **W** alternates shading and technical render modes. |
| `planetarium` | Equatorial chart or an azimuthal equidistant sky above an explicitly supplied horizon. Includes 1,625 Hipparcos stars of visual magnitude 5 or brighter, constellation membership, selected asterism guides, ecliptic, poles and geometric geocentric Sun, Moon and planet directions. Search with `:astro star NAME` or a numeric HIP identifier. `:astro equatorial` clears the observing site. |
| `orbits` | Earth-centered conics. Set `periapsis` in km, `e`, `inclination`, `node`, `argument` or `anomaly` in degrees. Supply `:astro state X,Y,Z,VX,VY,VZ` in km and km/s for the inverse transformation. Circular cases use a zero argument of periapsis. Equatorial cases use a zero node. Open conics support manual anomaly inspection. Elliptical playback solves Kepler’s equation. |
| `gravity` | Eight-body maximum, pairwise Newtonian gravity in a barycentric frame. Presets are `earth-moon`, `inner`, `binary`, `restricted` and `three-body`. `:astro preset binary` opens an idealized equal-mass pair. The restricted scenario includes a massless particle. Velocities, trails and conservation diagnostics use the same integration. |
| `missions` | Coplanar Hohmann or bi-elliptic transfers and impulsive circular plane changes. Set `central` first to initialize radii for that body, then `initial`, `destination`, `intermediate` in km, `maneuver`, `turn` in degrees, wet `mass` in kg and `isp` in seconds. The report includes signed tangential burns or plane-change magnitude, time, total impulse-equivalent speed change and ideal propellant mass. |
| `deep-space`, `transit` | A wavelength-domain blackbody spectrum with adjustable temperature in kelvin, or the normalized light curve of a dark disk traversing a uniformly bright stellar disk. Transit controls are radius ratio, impact parameter and projected phase in stellar radii. |
| `relativity`, `redshift` | Inertial-frame spacetime axes at a chosen `beta`, or static clock rates and redshift in the Schwarzschild exterior. Set `radius-rs` above 1 and `solar-masses` for the static emitter. The receiving observer is at infinity. |
| `archive`, `observations` | Read the Voyager, Apollo 11, Cassini, New Horizons and ephemeris records, or browse local observational notebook entries. **I** opens an attached historical plate. **E** opens a linked experiment where provided. |
| `datasets` | From the shell, print the bundled manifest and individual queries. In the workstation, `:astronomy datasets` plots the selected body’s barycentric speed throughout the coverage interval. |

Use `:astro KEY VALUE` in the workstation. Use `KEY=VALUE` for shell arguments. For a custom gravitational system, `:astro system-file PATH` reads a local JSON array of 2–8 particles. Each particle has a short `name`, `mu` in km³/s², `radius_km`, and three-component arrays `position_km` and `velocity_km_s`. The integrator removes common position and velocity offsets. Input files are limited to 16 KiB. Set `dt` from 1 to 3600 seconds and `steps` from 0 to 4096. Each run starts from its recorded initial conditions.

## Shell calculations and export

```sh
archimedes astronomy state Moon 2026-12-12T21:00:00Z
archimedes astronomy calculate orbits periapsis=8000 e=0.5 inclination=28
archimedes astronomy calculate gravity preset=earth-moon steps=1000 dt=600
archimedes astronomy calculate missions central=Sun maneuver=hohmann
archimedes astronomy calculate missions maneuver=bielliptic intermediate=120000
archimedes astronomy calculate transit radius-ratio=0.1 impact=0.4 phase=0
archimedes astronomy calculate redshift radius-rs=2 solar-masses=10
archimedes astronomy render planetarium sky.png observer=34,-118
archimedes astronomy benchmark surface body=Earth
```

State and calculation commands produce JSON. In the viewport, `:v export FILE.png` saves the shared CPU image, `.json` a portable editable study, `.csv` a scientific report, and `.md` a study summary. Open a saved study with `archimedes visualize open FILE.json`. Use PNG for star charts and textured representations. Mesh and wire-projection formats describe geometry.

## Scientific interpretation

- **Scale.** True scale uses a single length factor for body radii and relative distances. At planetary distances small bodies can be subpixel. Labels identify their locations. Exploration scale changes radial distances by a power of 0.44 and applies a separate size rule to the bodies. Quantitative readouts always use the uncompressed vectors.
- **Clocks.** Numeric dates are JD TDB. Civil input accepts UTC, a numeric zone offset or the machine clock. The bounded civil conversion uses TAI−UTC of 37 s from January 2017 through December 2026, adds 32.184 s for TT and applies a two-term periodic TT-to-TDB approximation. Earlier historical states can be queried by numeric JD in an appropriate imported dataset. The geometric chart approximates UT1 by UTC.
- **Frames.** State queries return geometric barycentric ICRF km and km/s. The solar chart subtracts the parent position in double precision before display scaling and rotates into the mean J2000 ecliptic. Horizon projection precesses J2000 catalog directions to the mean equator of date and applies mean sidereal rotation. Solar-system symbols use geocentric directions, including the Moon. Topocentric parallax, proper motion, aberration, light-time, nutation, refraction, polar motion and horizon obstructions are omitted. Catalog magnitude is a selection criterion; daylight and visibility conditions are outside the model.
- **Surface atlas.** The shaded Earth uses a spherical map, approximate sidereal rotation, and an intensity curve that keeps the dark hemisphere legible. Other bodies use the reference ellipsoid and secular NAIF pole and meridian coefficients. The map’s season, sea colours and baked terrain shading belong to its source composite. The simulated terminator uses the selected epoch. Ring opacity, shadows, periodic pole terms and resolved topography remain outside this edition.
- **Dynamics.** Conics and transfers use point masses. The transfer workbench omits finite burns, departure windows from real ephemerides, perturbations and navigation. The gravity integrator uses fixed-step velocity Verlet with a close-approach resolution check and contact stop. There is no softening or collision response. Smaller steps should be compared at equal physical elapsed time. The spectral, transit and relativistic plates are analytical teaching models.

[Data acquisition and licensing](ASTRONOMY_DATA.md) · [Measurements and acceptance](ASTRONOMY_ACCEPTANCE.md)
