# Ghostty showcase

Captured from the installed 1.1.0 executable on Apple Silicon. Click a still to inspect the original 2360 × 1420 window. The gallery uses a fresh demonstration notebook and the bundled core datasets.

**[Watch the demonstration](demonstrations/workstation.mp4) · [Per-image sources and terms](credits.md) · [Capture manifest and hashes](manifest.json)**

## Motion studies

[Turning gears](animations/transmission.webp) · [Pan a drawing](animations/drafting.webp) · [Execute a circuit](animations/bell.webp) · [Orbit the Bloch sphere](animations/bloch.webp) · [Rotate Saturn](animations/saturn.webp) · [Run the scope](animations/scope.webp) · [Rotate caffeine](animations/caffeine.webp) · [Inspect a collision](animations/cms.webp)

## Frontispiece

[![A historical painting by Domenico Fetti accompanies a geometric construction at startup.](screenshots/portrait.png)](screenshots/portrait.png)

A historical painting by Domenico Fetti accompanies a geometric construction at startup.

Reproduce with `Open ARCHIMEDES with its intro enabled.`.

## Scientific Discovery Atlas

[![Follow the graph from a scientific subject into a related experiment.](screenshots/atlas.png)](screenshots/atlas.png)

Follow the graph from a scientific subject into a related experiment.

Reproduce with `:atlas`.

## Precision drafting

[![Inspect a dimensioned lever drawing with a new construction circle.](screenshots/drafting.png)](screenshots/drafting.png)

Inspect a dimensioned lever drawing with a new construction circle.

Reproduce with `:cad` → `:example 03` → `:circle 0,0 12`.

## Compound gear train

[![Three meshing gears and an intermediate shaft make the transmission ratio visible.](screenshots/transmission.png)](screenshots/transmission.png)

Three meshing gears and an intermediate shaft make the transmission ratio visible.

Reproduce with `:visualize compound` → `Space`.

## Archimedean screw

[![Inspect the helical flight around the inclined shaft.](screenshots/screw.png)](screenshots/screw.png)

Inspect the helical flight around the inclined shaft.

Reproduce with `:visualize screw`.

## Mathematical surface

[![Orbit a sampled hyperbolic paraboloid and inspect its mesh.](screenshots/saddle.png)](screenshots/saddle.png)

Orbit a sampled hyperbolic paraboloid and inspect its mesh.

Reproduce with `:visualize saddle`.

## Bell-state workbench

[![The circuit register places the ideal two-qubit result in 00 and 11.](screenshots/quantum-circuit.png)](screenshots/quantum-circuit.png)

The circuit register places the ideal two-qubit result in 00 and 11.

Reproduce with `:quantum bell` → `:run` → `:shots 1024`.

## Bloch sphere

[![Inspect the single-qubit state vector and its angular coordinates.](screenshots/bloch.png)](screenshots/bloch.png)

Inspect the single-qubit state vector and its angular coordinates.

Reproduce with `:visualize bloch` → `drag to orbit`.

## Solar system

[![Inspect a covered epoch of the bundled geometric JPL ephemeris.](screenshots/solar.png)](screenshots/solar.png)

Inspect a covered epoch of the bundled geometric JPL ephemeris.

Reproduce with `:astronomy solar`.

## Earth surface

[![The July 2004 Blue Marble surface is illuminated by the modeled Sun direction.](screenshots/earth.png)](screenshots/earth.png)

The July 2004 Blue Marble surface is illuminated by the modeled Sun direction.

Reproduce with `:astronomy surface body=Earth` → `drag to orbit`.

## Saturn and its rings

[![Three modeled ring bands surround the globe beside its observation register.](screenshots/saturn.png)](screenshots/saturn.png)

Three modeled ring bands surround the globe beside its observation register.

Reproduce with `:astronomy surface body=Saturn` → `drag to orbit`.

## Electrical circuit

[![Inspect an editable RC low-pass circuit and its calculated response.](screenshots/schematic.png)](screenshots/schematic.png)

Inspect an editable RC low-pass circuit and its calculated response.

Reproduce with `:electrical circuit lowpass`.

## Virtual oscilloscope

[![The square-wave input and capacitor response are measured on the same time axis.](screenshots/scope.png)](screenshots/scope.png)

The square-wave input and capacitor response are measured on the same time axis.

Reproduce with `:electrical instruments` → `:el cursor 40` → `:el cursor-b 120`.

## ARC16 processor

[![Single-step the sum program and inspect the changing registers and retired instructions.](screenshots/arc16.png)](screenshots/arc16.png)

Single-step the sum program and inspect the changing registers and retired instructions.

Reproduce with `:electrical cpu sum` → `press . four times`.

## Molecular Studio

[![Caffeine’s ideal CCD coordinates and source bond connectivity appear beside an atom-pair measurement.](screenshots/caffeine.png)](screenshots/caffeine.png)

Caffeine’s ideal CCD coordinates and source bond connectivity appear beside an atom-pair measurement.

Reproduce with `:matter molecules CFF` → `:matter measure 1 2` → `drag to orbit`.

## Hydrogenic orbital

[![An isosurface of hydrogenic probability density shows the four lobes of a real 3d orbital. Color distinguishes amplitude signs.](screenshots/orbital-3d.png)](screenshots/orbital-3d.png)

An isosurface of hydrogenic probability density shows the four lobes of a real 3d orbital. Color distinguishes amplitude signs.

Reproduce with `:matter orbitals 3dxy` → `drag to orbit`.

## Silicon crystal

[![Inspect the calculated conventional silicon cell derived from Materials Project mp-149.](screenshots/silicon.png)](screenshots/silicon.png)

Inspect the calculated conventional silicon cell derived from Materials Project mp-149.

Reproduce with `:matter crystals silicon`.

## Collision Observatory

[![Reconstructed objects from a recorded CMS diphoton candidate surround the interaction region.](screenshots/cms.png)](screenshots/cms.png)

Reconstructed objects from a recorded CMS diphoton candidate surround the interaction region.

Reproduce with `:matter collisions candidate` → `drag to orbit`.

## Personal research

[![Two demonstration captures preserve a molecular study and a particle event in one local notebook.](screenshots/notebook.png)](screenshots/notebook.png)

Two demonstration captures preserve a molecular study and a particle event in one local notebook.

Reproduce with `:capture Photon pair | CMS educational event` → `:matter molecules CFF` → `:capture Caffeine | Ideal CCD coordinates` → `:notebook`.

## Intelligence Archive

[![The scientific collection connects dossiers to historical instruments and people.](screenshots/archive.png)](screenshots/archive.png)

The scientific collection connects dossiers to historical instruments and people.

Reproduce with `:archive`.
