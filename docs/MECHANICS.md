# Mechanical Workshop

Open `archimedes mechanics` for the 20-tooth driver and 40-tooth driven gear. Press **Space** to run. The highlighted control changes with **+** and **−**. Click another control or press **Tab**. Type `:set driver=24 driven=36 rpm=30` to change three inputs together. A successful change starts a new run at zero. An invalid combination preserves the previous run.

## Experiments

All input bounds and units appear under **Equations**. Angular controls use degrees or revolutions per minute as labeled. Translational geometry in Drafting Studio uses millimeters. The inspector and exports carry units beside each quantity. The gravitational acceleration in the models is 9.80665 m/s².

| CLI name | Adjustable model | How to read the result |
|---|---|---|
| `lever` | Fulcrum, effort, load, second applied force and their positions | Upward applied force is positive. The main load is entered as a positive downward magnitude. Moments are signed. The order of effort, load and pivot determines class I, II or III. A nonzero residual moment needs a restraint for static equilibrium. |
| `pulley` | 1–12 supporting strands, mass, applied force, efficiency, prescribed rope travel | Lift is rope travel divided by strand count. Required lifting effort is weight divided by strand count and efficiency. Surplus effort is a static margin. Block travel follows the prescribed input. |
| `gears` | Tooth counts, module, pressure angle, signed input speed, input torque, efficiency per mesh | Train 1 is an external pair. Train 2 inserts an idler. Train 3 couples two gears on the intermediate shaft. Two axial planes are projected onto one elevation. Pitch diameter is module times tooth count. |
| `screw` | Outer and shaft diameters, pitch, rotational rate, inclination, inlet fill fraction | Estimated flow is swept annular volume per turn times speed, fill and an illustrative cosine factor. The moving markers show transport phase. The model has no measured leakage or free-surface calibration. |
| `buoyancy` | Mass, body volume and liquid density | A uniform prism starts floating at equilibrium or fully submerged at rest. A sinking prism falls without drag to a perfectly inelastic floor. Read displacement, buoyancy and support reaction separately. |
| `hydraulics` | Piston diameters, input force, travel, speed, density and depth | Output force follows equal pressure at a common elevation. Stroke follows conservation of liquid volume. A separate depth reading gives hydrostatic gauge pressure. |
| `columns` | Two areas, initial level, applied pressure cycle, density | Two connected columns exchange liquid quasi-statically. Base pressures agree and total volume is constant. Parameter combinations that empty a column are rejected. |
| `linkage` | Crank and rod lengths, input angle and speed | Right-hand slider-crank with a reciprocating piston. Position and its first two time derivatives are analytic. Rod length must exceed crank radius. |
| `fourbar` | Ground, crank, coupler, rocker, branch, angle and speed | Two circle intersections give the open and crossed assemblies. Velocity and acceleration satisfy the differentiated length constraints. Only nonsingular full turns are supported. |
| `cam`, `eccentric` | Radius, lift or eccentricity, angle and speed | A radial knife-edge follower has harmonic lift. A flat follower on an eccentric disk has cosine displacement about its mean. Both assume maintained contact. |
| `beam` | Span, point load or load per meter, modulus, second moment of area, extreme-fiber distance, observation station | Cases 1–4 are simple/central point, simple/uniform, cantilever/tip point and cantilever/uniform. Assumes uniform linear elastic Euler–Bernoulli behavior. Runs beyond the L/20 deflection gate are rejected. The assembly magnifies deflection for visibility. Use the readout and plot for physical values. Educational use only. |
| `robotics` | Two or three links, lengths and joint angles, sinusoidal base sweep | Forward kinematics gives the tool pose. `:ik X_MM Y_MM BRANCH HEADING_DEG` solves a target with specified elbow branch (±1) and, for three links, specified heading. Joint limits are ±170°. Circles show unrestricted radial bounds; joint limits restrict the feasible set further. |
| `control` | Rotor inertia, viscous drag, load torque, speed target, PID gains and torque limit | A 60 Hz controller drives a first-order motor. Constant torque over each interval permits exact plant integration. The controller filters measured speed derivatives and limits integration under saturation. High gains can oscillate. |

The 20-tooth profile uses the bundled editable CAD plate. Other tooth counts sample involute flanks. Root transitions are schematic. The simulator checks the standard full-depth undercut criterion and ideal pitch relations. Manufacturing requires additional checks for clearance, interference, strength, tolerances and service conditions.

## At the console

| Action | Input |
|---|---|
| Choose an experiment | **X**, arrows, **Enter**, or `:mechanics NAME` |
| Run, pause, step, reset | **Space**, `:pause`, **.**, **R**. Use `:step 120` for exactly two simulated seconds. |
| Set playback rate | `:speed 1` through `:speed 8` |
| Edit and inspect | **Tab** or arrows select an input, **+ / −** adjust it. Click an input and the inspector's minus or plus. **F2** collapses the inspector or opens it in compact mode. |
| Navigate the assembly | **V**, wheel zoom around pointer, right-drag pan, `:zoom 1.5`, `:pan 10,0`, `:fit` |
| Construction references | **O** toggles annotations and vectors. `:grid` toggles the coordinate grid. |
| Read the model | **E** opens equations, assumptions and parameter ranges. Arrows scroll. `:dossier` opens its cited research record. |
| Plot and inspect | **P**, **M** for the next quantity, **[ / ]** for samples. `:cursor 50`, `:range 1 3`, wheel or `:zoom 2`, `:fit`, `:scatter`. Beam plots use position along the span. |
| Open a CAD snapshot | **A** or `:assembly`. The document is an independent editable drawing with its source run embedded. |
| Capture, reopen, compare | `:capture Gear trial \| #train`, `:notebook`, `:run-note ID`, `:compare ID`. Compare requires the same experiment. |
| Export a run or figure | `:data csv trial.csv`, `:data json trial.json`, `:data svg graph.svg`. Choose a new filename for each export. |
| Export a drawing | In Drafting Studio, use `:save assembly.arc` and `:export svg assembly.svg`. |
| Explore a mathematical function plot | In Mathematical Laboratory use `:plot-pi` to toggle polygon convergence or `:plot-pi bounds.svg` to export it. |

For noninteractive use the same validated inputs and integer clock.

```sh
archimedes mechanics beam --param case=2 --param span=3 --param uniform=200 --json
archimedes mechanics gears --param train=3 --param driver=24 --steps 180 --json > run.json
```

## Take a drawing back to its experiment

Search for **pitch circles**. Open the dossier, press **I** to inspect Chambers’s engraving, press **I** again and **E** to launch the transmission. Set the tooth counts, step the simulation and inspect its speed ratio. Capture the run. Open **CAD**, select an entity, rotate it, measure the bounds and save. Capture again in the drafting screen. The second notebook entry includes the edited document and measured values alongside the originating model inputs and outputs. Reopening the run reproduces its original assembly. Reopening the attached drawing preserves your CAD changes.

A run stores its model version, simulation origin, parameters and units, integer step, equations, assumptions, dossier identifier, output units and sampled measurements. The notebook records creation time in SQLite. A capture includes an editable diagram. CSV carries every output series against time. JSON carries the structured record. The SVG figure follows the chosen quantity, comparison and range.

The clock advances in fixed 1/60 s intervals to a maximum of 36,000 steps (600 s). Playback requests five steps per display update at normal speed. Slow rendering can slow wall-clock playback without changing the solved trajectory. At most 601 regularly spaced samples plus a final endpoint are retained for export. The rotor controller still integrates every intervening step. All fourteen experiments are deterministic.
