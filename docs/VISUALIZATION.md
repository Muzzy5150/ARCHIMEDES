# Scientific Visualization

Start with `archimedes visualize engineering`. Drag the driver rim to orbit the transmission. Press **W** to change the drawing style or **P** to compare parallel and perspective projection. Click a visible surface to read its world coordinates. **M** opens the collection and **F1** opens the guide. [Mac acceptance and measurements](VISUALIZATION_ACCEPTANCE.md)

## Collections

| Entry after `archimedes visualize` | Models |
|---|---|
| `geometry` | Torus, saddle, Gaussian, paraboloid, sphere, helix, sinusoidal surface, Möbius strip, rising spiral, surface of revolution, cube, prism, cylinder, cone, pyramid, plane and gradient field |
| `engineering` | Single gear, meshing pair, compound transmission, lever and reeved pulley |
| `mechanics` | Inclined screw, slider-crank, four-bar linkage, communicating pistons and articulated arm |
| `quantum` | Bloch trajectory, two-qubit Born distribution, planar oscillator ground-state density, hydrogen 2pₓ density slice and idealized interference intensity |
| `astronomy` | Inclined, eccentric two-body orbit |
| `history` | Fluted column, columnated temple and sphere in a circumscribing cylinder |
| `open FILE` | Import a supported OBJ, binary STL or versioned JSON study |
| **Personal model collection** | Browse captured studies by notebook ID. Reopen a copy with `:model-note ID`. |

Each model name from `archimedes visualize list` also opens directly. Within a collection, **Tab** and **Shift-Tab** change model. The initial study is a torus. The assembly geometry uses millimetres and the workshop parameters retain their documented SI or engineering units. The architectural reconstructions use educational proportions. Imported OBJ and STL coordinates have unspecified units. [Workshop equations](MECHANICS.md) · [Scientific sources](HISTORICAL_SOURCES.md)

## At the viewport

| Control | Action |
|---|---|
| Left drag or arrows | Rotate around the fitted center. Mouse rotation follows a virtual trackball. |
| Right drag, wheel, + / − | Pan, zoom in or zoom out |
| Left click, O | Inspect a visible world coordinate, cycle the selected part |
| 1 through 7 | Front, rear, top, bottom, left, right, isometric |
| F, R | Fit the current projection, reset camera and fit |
| W, P, G | Cycle render styles, switch projection, toggle the construction grid |
| [ and ] | Change the analytical parameter, first mechanical parameter, extrusion depth or captured circuit prefix |
| Space, period | Play or pause, advance one model step |
| `:v speed 2`, `:v reset-time` | Set playback multiplier from 1–8, return to the initial time |
| `:v style technical` | Choose `technical`, `shaded`, `wire`, `hidden`, `blueprint` or `normals` |
| `:v samples 64`, `:v parameter 1.2` | Set 12–96 samples or the analytical shape parameter in the range 0.15–2.5 |
| `:v set driver=24 rpm=30` | Validate and apply parameters through the workshop model. Changing parameters resets model time. |
| `:v inclination 48` | Set orbital plane inclination in degrees |
| `:v box`, `:v cull`, `:v overlay` | Toggle world bounds, backface removal or model-specific mechanical construction |
| `:v section 0.5` | Intersect mesh triangles with a horizontal plane halfway through the world Z extent and project the contour below the model. Use `off` to clear. |
| `:v select 2`, `:v move 1,0,0`, `:v scale 1.2`, `:v rotate 0,0,1,30` | Select a numbered part, then translate, scale or rotate about the parent frame origin. Children follow. |
| `:v 2d`, `:v cad` | Open the linked workshop run or editable CAD assembly. A derived profile retains its source drawing. |
| `:v dossier`, `:v plate` | Read the linked dossier or its illustration when available |
| `:v metrics timings.json` | Save up to 120 recent raster, protocol preparation, terminal draw/flush and frame interval measurements in milliseconds |

**V** in a supported workshop experiment opens its current parameters and elapsed time in 3D. **V** in the quantum editor shows the selected wire, seed, noise model and gate prefix. From the historical gallery use **V** on the water-screw woodcut or the Chambers engraving. Existing gallery enlargement remains on **Enter**.

### Scientific interpretation

The gear rims use the existing model's tooth outlines, pitch spacing and rotation phases. Axle, hub, web and axial dimensions are illustrative. The screw uses the workshop's diameter, shaft radius, pitch, angle and inclination. The linkage and robotics views consume the solved positions. Playback advances fixed model steps. The renderer samples the current state. Mechanical load paths and trajectories are available on selected models. [Mechanical assumptions](MECHANICS.md)

The standalone Bloch study applies RY and RZ using the Rust simulator. The amber tip gives the three Pauli expectations. For a wire in a larger circuit, its length and displayed purity describe the reduced state. A Bell pair can therefore place the tip at the origin. The reported state for a noisy trajectory is conditional on its seed. The density and interference surfaces use analytical formulas. The hydrogen slice explicitly scales vertical probability density for visibility. All quantum views in this workspace run locally.

The orbit solves Kepler's equation by bisection and rotates both position and velocity into the inclined plane. Its semi-major axis and gravitational parameter equal one in normalized units. Time is mean anomaly in radians for this choice. The body is shown at educational scale. The example uses idealized elements.

## From drafting to a model

In Drafting Studio, select the rectangle or supply its ID explicitly.

```text
:example 03
:extrude 1 52
:v depth 40
:v section 0.4
:capture Lever section | #profile
```

Extrusion accepts either sign of nonzero depth in the drawing's units. Supported boundaries are rectangles, circles, ellipses and strictly convex simple polygons or closed polylines with at most 512 boundary vertices. Curves are sampled. Repeated, collinear, concave or self-crossing polygon vertices produce an error. `:revolve-x ID OFFSET` rotates the boundary around the line y = OFFSET. `:revolve-y ID OFFSET` uses x = OFFSET. The profile must lie strictly on one side of the axis. The recorded drawing digest, source entity, units and parameters travel with the study. The original drawing remains editable.

## Save, reopen and exchange

Use `:capture TITLE | Markdown #tag` to save the study, camera and fitted volume, mesh counts, equation, source dossier and PNG preview. Captured imports embed their geometry. Captured CAD profiles include their source drawing. `:model-notes` lists captured models. `:model-note ID` opens an editable copy. The existing `:export-note ID FILE.json` exports the research record. Use `:v export FILE` for the current study. Each new output path must be unused.

```sh
archimedes visualize list
archimedes visualize open examples/meshes/icosphere.obj
archimedes visualize inspect examples/meshes/icosphere.obj
archimedes visualize render compound transmission.png ticks=120
archimedes visualize render torus ring.stl samples=64
archimedes visualize render orbit inclined.json inclination=48
archimedes visualize benchmark saddle samples=64
```

| Format | Supported semantics |
|---|---|
| OBJ | Comments, position vertices, triangular `f`, line chains `l`, object and group labels, positive and relative position indices. Export writes transformed world coordinates and groups. Materials, texture coordinates, slash indices, smoothing and polygonal faces produce explicit import errors. |
| Binary STL | Little-endian 50-byte facets, finite floats, zero attribute bytes. Recomputes normals from geometry. Export checks for float32 triangle collapse and rejects line-only objects. STL carries no units, groups, construction edges or transforms. ASCII STL is unsupported. |
| JSON | Version 1 parameterized study with geometry provenance, composed object transforms and camera. Keeps information that interchange formats cannot encode. |
| PNG, SVG, Markdown | RGB raster snapshot, vector wire projection through the current camera, or a research summary with model parameters. The SVG shows projected edges including obscured edges. |

Mesh inputs are bounded to 4 MiB, 256 objects, 48,000 vertices, 32,000 triangles and 48,000 explicit edges per scene. Binary STL has a 16,000-facet limit because it stores three independent vertices per triangle. World coordinates must be finite and within ±10¹⁰. Standalone JSON shares the file size limit. Notebook attachments are limited to 8 MiB. Model names and imported labels are checked before display. The CPU renderer caps its pixel count and triangle work per frame. Sampling resolution, viewport resolution and playback quality have independent limits. The geometry represents tessellated surfaces. Boolean solids, manufacturing tolerances and general conic or surface intersection solvers remain future work.
