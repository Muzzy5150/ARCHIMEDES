# Precision drafting

## Baseline and milestones

The starting point is 97fb2aa, tagged phase-2-baseline-0.2.0 after the clean 0.2.0 suite passed. The foundation remains at phase-1-accepted. Baseline drawings contain unnumbered lines, circles and axis-aligned rectangles. The display fits extents on each draw using an assumed 2:1 cell. Undo affects appended entities. Recovery uses one workstation-wide file. SVG export emits Cartesian paths with a Y-axis flip. The scientific and terminal baseline evidence remains in QUANTUM_ACCEPTANCE.md.

Milestones proceed from checked geometry and a calibrated camera, through transactional tools and document recovery, to rendering, interchange, editable plates and Ghostty acceptance.

## First drawing

Run `archimedes cad`. Click **Rect** and place opposite corners. Click **Dim**, pick the two reference points, then click on the side where the dimension line should appear. The status line shows the next required input. Esc cancels construction. To make a drawing with specified dimensions, enter these commands individually.

```text
:new Baseplate
:units mm
:layer new Outline
:rectangle 0,0 @80,40
:circle 10,20 5
:circle 70,20 5
:layer new Dimensions
:dimension 0,0 80,0 -8
:zoom extents
:save baseplate.arc
:export svg baseplate.svg
```

**Select** picks the nearest visible entity. Shift-click toggles membership. Drag to the right to enclose whole entities or to the left to include anything crossing the window. Scroll to zoom at the pointer. Drag with the middle or right button to pan. Arrows pan from the keyboard. F2 toggles the layer and measurement inspector. F3 expands the studio. F1 opens contextual help. Up/down in the console recall commands. Enter repeats the last construction command or finishes a polygon/polyline.

## Construction and navigation commands

| Input | Meaning |
|---|---|
| `:point P`, `:line A B`, `:ray A B`, `:xline A B` | Place a point, segment, ray through B, or infinite line |
| `:circle C R`, `:arc C R START SWEEP` | Radius in drawing units. Start and signed sweep in degrees |
| `:ellipse C RX RY DEGREES` | Oriented ellipse with two positive semiaxes |
| `:rectangle A B`, `:polyline A B …`, `:polygon A B C …` | Cartesian vertices. Omit a repeated closing point |
| `:text P HEIGHT DEGREES LABEL`, `:dim A B OFFSET` | Place a label or aligned linear dimension. A positive offset is left of A→B |
| `:tools`, `:at P`, `:finish`, `:cancel` | Choose a tool, place a point, finish a path or abandon a preview. For text, pick an insertion point and enter `:label TEXT` |
| `:origin X,Y`, `:precision N` | Position the drawing coordinate origin and set displayed decimal places from 0–12 |
| `:pan DX,DY`, `:zoom FACTOR`, `:zoom extents`, `:zoom selection` | Change the persistent camera. Opening a drawing without a saved view fits it once |
| `:grid STEP`, `:grid off`, `:calibrate WIDTHxHEIGHT` | Control grid spacing in model units and override the terminal’s cell metrics in pixels |
| `:snap endpoint,intersection,center`, `:snap off`, `:tolerance 1.5` | Choose the active snap modes. Aperture is measured in cell widths |
| `:ortho on`, `:polar 15` | Constrain directions about the last point. Set polar increment to zero to disable |
| `:units mm` | Choose mm, cm, m, in or ft. On an existing drawing, confirm unit relabeling. Numerical coordinates retain their values |

`P` can be an absolute `x,y` in the drawing coordinate system, a Cartesian displacement such as `@20,-5`, or a polar displacement such as `@40<30` from the previous point. Numerical construction bypasses pointer snapping. Snap priority is intersection, endpoint, center, midpoint, quadrant, nearest point, then grid. Within one mode, distance and stable entity ID break ties. Intersections consider up to 48 nearby carriers. Straight carriers intersect other straight carriers, circular curves and ellipses analytically. Circle/arc pairs support discrete intersections. General ellipse/ellipse and ellipse/circle pairs, coincident overlaps and self-intersections of a single polyline are outside the snap solver.

## Editing and inspection

Select by mouse or enter `:select 1,4,6`, `:select all` or `:select none`. The inspector lists stable IDs. A multi-entity edit validates and commits together. U/R or `:undo` / `:redo` act on the current tab.

| Command | Supported geometry and behavior |
|---|---|
| `:move DX,DY`, `:copy DX,DY`, `:delete` | The selected unlocked entities. Copies receive new IDs |
| `:rotate DEGREES [PIVOT]`, `:scale FACTOR [PIVOT]`, `:mirror A B` | All entity types. Scale uniformly by a positive factor. An oblique rectangle becomes a polygon. Mirrored text retains readable glyphs |
| `:offset DIST` | Segments, rays and construction lines offset to their left. Circles/arcs change radius. Axis-aligned rectangles expand outward with positive distance |
| `:trim LINE_ID BOUNDARY_ID P`, `:extend LINE_ID BOUNDARY_ID P` | Pick the target end by proximity to P. Use a boundary with a discrete intersection. The command edits one segment |
| `:fillet LINE_ID LINE_ID R`, `:chamfer LINE_ID LINE_ID D` | Two segments sharing a corner. Shortens both legs and inserts a tangent arc or a straight bevel. Oversized and degenerate corners fail |
| `:explode` | Convert selected rectangles, polygons or polylines to individual segments |
| `:layer new NAME`, `:layer active NAME`, `:layer rename OLD NEW`, `:layer delete NAME` | Manage named layers. Delete requires an empty unlocked layer and at least one remaining layer |
| `:layer show/hide NAME`, `:layer lock/unlock NAME` | Choose one verb. Locked geometry can be inspected |
| `:layer color NAME #7295A3`, `:layer style NAME dashed`, `:layer weight NAME 2` | RGB, solid/dashed lines, and a 0.25–8 width multiplier relative to a 0.22 mm plotted stroke |
| `:measure distance A B`, `:measure angle A V B`, `:measure coordinates P` | Point measurements. V is the vertex of the unsigned angle |
| `:measure bounds/length/perimeter/area/radius/diameter` | Choose one measurement for the selection. Bounds need finite geometry. Area sums closed shapes, including overlaps. Radius/diameter need one circular curve |

Persistent dimensions store explicit reference points. Editing another entity does not constrain or update those points. Polygon area uses the magnitude of its signed shoelace sum; use simple outlines for physical area. Ellipse perimeter uses 2,048 numerical quadrature samples. The numerical result saved in a notebook retains more precision than the formatted readout.

## Documents, research and engineering plates

Use `:new TITLE`, `:open FILE.arc`, `:save`, `:saveas FILE.arc` and `:close`. Click a tab, press Tab, or use `:tab NUMBER`. A star indicates unsaved edits. Overwriting an existing file and closing a dirty tab require `:confirm`. A second Q exits with recovery journals available. `:recent-files` lists recent paths. `:recoveries` lists journal keys. `:recover KEY` restores one interrupted tab. `:recover` selects the most recent journal and supports the older single-file recovery when no new journal exists. A live process holds its tab’s journal lease. Undo stacks are session-local.

`archimedes cad examples` lists the ten embedded reconstructions. Open one with `archimedes cad example 04` or choose **Plates** in the studio. Editable source files live in [examples/cad](../examples/cad). Each includes its units, layers, annotation, dimension, description and provenance. The matching [preview PNGs](../assets/engineering) are exports from these drawings.

From mathematics, `:draft polygon` captures the current side count. `:draft spiral 2 2 3` samples three turns of r = 2 + 2θ using 72 chords per revolution. From the lever bench, `:draft lever` retains the statics record and converts the measured arm lengths from metres to drawing millimetres. In a dossier, `:drawing` opens a related teaching plate. In a linked drawing, `:source` opens its record and `:illustration` opens the associated illustration when available.

After measuring, enter `:book Engineering` then `:capture Baseplate survey | #metrology`. The note stores the native document, raw result and units, source parameters, simulator identifier and UTC timestamp. Use `:notes metrology`, `:read-note ID`, `:drawing-note ID` or `:export-note ID survey.json` to find, inspect, reopen an editable copy or export the record.

## Exchange and optional dependencies

`archimedes cad convert INPUT OUTPUT` chooses formats by extension. Add `--force` to replace an existing file. Inside the studio, use `:import FILE.svg` or `:export dxf FILE.dxf`. A failed conversion leaves an existing destination intact.

| Format | Supported scope |
|---|---|
| ARC / JSON | Versioned native model, IDs, layers, view, units and provenance. Version 1 opens in memory and is upgraded on explicit save. Its unitless numbers retain their values and receive an explicit millimetre display label in migration provenance |
| SVG | Standard viewBox and physically sized vector output. Layer groups preserve visibility, stroke and weight. Construction rays and lines are clipped to the sheet. Native metadata restores full geometry after verification against regenerated vectors. Plain external SVG imports lines, rectangles, circles, axis-aligned ellipses, polylines and polygons, with uniform layer strokes. Cartesian Y is up. Unitless user coordinates use 96 CSS pixels per inch, or the uniform scale of an explicit physical viewBox. Unsupported content such as general paths, transforms other than group translations, linked images and mixed layer styles produces an error |
| DXF | Text DXF with explicit INSUNITS, model-space planar points, lines, XLINE, RAY, circles, arcs, full ellipses, straight LWPOLYLINEs, simple TEXT and aligned DIMENSIONs. Writes R2010. Native extension records preserve additional semantics. External edits to geometry take precedence. Unsupported entities or overrides, including splines, inserts, bulges and paper-space drawings, stop import |
| PNG / PDF | Long edge of 1,200 pixels for PNG. Single physical-size vector page for PDF, below five metres on each side. Both use generated drawing vectors |

ARC and SVG are native Rust paths. DXF uses ezdxf. PDF and PNG use CairoSVG with the Cairo system library. Install the optional dependencies once while connected. Any existing ARCHIMEDES Python environment can include both requirements files.

```sh
python3.12 -m venv .venv-cad
.venv-cad/bin/python -m pip install -r tools/cad-requirements.txt
export ARCHIMEDES_PYTHON="$PWD/.venv-cad/bin/python"
```

On macOS with Homebrew, install Cairo using `brew install cairo` if missing. The installed adapters then run offline. [Precision acceptance](PRECISION_ACCEPTANCE.md)
