# Matter & Particle Laboratory

Open the collection with `archimedes matter`. Enter a workspace with the arrow keys and Enter or select its name with the mouse. Press M inside a matter viewport to return to the collection. The application embeds its reference data. Python is only needed to repeat the optional independent-reader tests.

| Physical scale | Experiment | First operation |
|---|---|---|
| Macroscopic | `matter materials`, `matter thermo` | Inspect the directional modulus of single-crystal silicon or follow a reflecting ideal gas in a 10 nm cube. |
| Microscopic | `matter molecules`, `matter crystals`, `matter dynamics` | Rotate caffeine, inspect a unit cell or advance a harmonic dimer. |
| Atomic | `matter elements`, `matter atom`, `matter orbitals`, `matter spectra` | Compare elements, select a hydrogen eigenstate or inspect Balmer lines. |
| Nuclear | `matter nuclear` | Compare survivors in a finite seeded population with exponential decay. |
| Subatomic | `matter particles`, `matter collisions` | Inspect PDG data, reconstruct a dimuon mass or rotate a recorded CMS diphoton candidate. |

The commands in the table follow the executable name. Within ARCHIMEDES, prefix them with a colon. The Scientific Archive opens four dossiers in the existing research collection. Personal Experiments opens the model notebook list.

## Work at the viewport

Drag with the left button to orbit, drag with the right button to pan, or use the arrows to rotate. Scroll or press +/− to zoom. O cycles through objects. A click selects the visible surface under the cursor. W changes the rendering style, P changes projection, and I toggles the inspector. Tab and Shift-Tab cycle examples. With a molecule open, B toggles the sphere radii and bond display. The native terminal path and character rendering use the same scene.

- **Elements.** Left/right step in atomic-number order. Up/down follow the displayed column. Home/End jump to hydrogen/oganesson. C pins an element for comparison, T highlights Pauling electronegativity bands, and / opens an exact name, symbol or number lookup. Try `:matter elements Si C`. Standard weights use the pinned 2021 evaluation. Brackets give an interval, parentheses give uncertainty in the trailing digits, and undefined indicates the absence of a standard atomic weight. Melting and boiling temperatures are compilation values. Predicted configurations carry the source marker. The property register has incomplete experimental conditions.
- **Structures.** Try `:matter molecules HOH` and `:matter measure 2 1 3`. Atom numbers in commands start at one. Two indices measure distance, three give angle and four give signed dihedral. Try `:matter edit move 2 0.6 0 -0.8`, then `:matter undo` and `:matter redo`. Add with `:matter edit add H 1 0 0`, remove with `:matter edit remove 4`, and set a bond with `:matter edit bond 1 4 1`. Bond order zero removes a bond. Editing clears obsolete measurements. Overbonded H/C/N/O sites trigger a simple valence warning. The model has no relaxation or stability calculation.
- **Dynamics.** `:matter dynamics 200 0.5` uses 200 velocity-Verlet steps of 0.5 fs. The model has two 12 u masses, a 1.5 Å rest length, a 1 eV/Å² spring and zero initial velocity. The calculation uses the relative coordinate and reduced mass. The inspector shows the energy drift.
- **Thermodynamics.** `:matter thermo 47 300 32 17` uses step 47, 300 K, 32 particles and seed 17. Gaussian velocity components initialize independent particles of mass 39.948 u. Positions follow free motion and specular reflections. The instantaneous kinetic temperature fluctuates between seeds. The pressure readout is the equilibrium prediction NkT/V. Structured output lists the individual speeds and total kinetic energy.
- **Decay.** `:matter nuclear 100 10 64 7` sets 10 s of elapsed time, a 10 s half-life, 64 initial nuclei and seed 7. Each nucleus draws an exponential lifetime. The inspector compares the realized population with its expectation and reports the expected activity. The displayed positions are schematic. Dynamics, gas and decay support Space to run/pause, period to step, 0 to reset and `:v speed 2`.
- **Integration.** From silicon, `:matter beam` opens the existing elastic beam at 130 GPa along [100]. X opens the semiconductor archive, from which E launches the device experiment. Existing electrical logic and CPU workspaces remain available. From an orbital, X opens the quantum slit experiment. From spectroscopy, X opens the Observatory's blackbody experiment.
- **Notebook.** `:capture Dimuon | pair mass #cms` saves an immutable result, source record, camera and PNG preview. Use `:model-note ID` to reopen a working study. `:export-note ID study.md` and `:export-note ID study.csv` export the saved analysis. `:v export study.json` writes a versioned working project. `:visualize open study.json` reopens it. PNG and SVG viewport exports use the existing visualization exporter.

## Interchange and references

Run `archimedes matter datasets` for the per-file inventory and digests. Batch calculations accept `--json`. Examples include `archimedes matter elements H He --json`, `archimedes matter measure EOH 1 2 3 4` and `archimedes matter collisions 2 --json`.

[Structure formats](MOLECULAR_FORMATS.md) · [Atomic physics](ATOMIC_PHYSICS.md) · [Crystal data](CRYSTAL_DATA.md) · [Collision records](COLLISION_DATA.md) · [Acceptance](MATTER_ACCEPTANCE.md)
