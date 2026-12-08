# Capacity and foreign drawing acceptance

The 0.3.0 commit 8bc4bbd passed its full release suite before editing. Both v0.3.0 and phase-3-baseline-0.3.0 identify that state.

The release profiler uses 4,096 eight-vertex polylines (32,768 vertices), the configured limits. Times are medians on Apple Silicon from nine load, raster, edit and export trials and 25 pointer queries. Run `cargo test --release profile_capacity -- --ignored --nocapture`. The raster uses the real CPU drawing path at 1200 × 720 pixels. It excludes protocol encoding and terminal presentation.

| Operation | Before, ms | After, ms |
|---|---:|---:|
| Load and validate native file | 5.075 | 5.235 |
| Raster, entire drawing | 19.248 | 19.001 |
| Raster, zoomed detail | 0.176 | 0.173 |
| Single entity pick | 0.507 | 0.508 |
| Pointer snap | 0.071 | 0.069 |
| Move all entities including journal write | 13.144 | 6.195 |
| SVG export to disk | 7.652 | 7.009 |

Two repeated linear ID searches per selected entity accounted for much of the group editing cost. Collecting selected indices in one scan preserves ordering, locking and transactions. Peak RSS for the complete after-test process measured by macOS time was 37,289,984 bytes. Load, rendering, selection and export timings depend on geometry; this measurement covers a distributed polyline sheet.

## Foreign inputs

Independent XML and ezdxf constructions in tests/cad_exchange.py exercise centimetre viewports, inherited layer colour, nested group translations, Y reversal, positive DXF arc sweep through zero, rotated ellipse axes, polylines and locked layers with no native metadata. A truncated XML tree, a file over 8 MB, unsupported transforms and splines fail before replacing an existing destination. SVG accepts one translate(x[,y]) per group, including nested groups. Rotation, nonuniform scaling, matrix transforms and path syntax in externally authored SVG remain unsupported. See the [format and entity contract](PRECISION.md).

Eight unaltered files from the Java project at 297843661a78f6941f4f296a73f558f47da1c94b were also exercised. circleTest.dxf lacks supported explicit units. The ellipse, infinite line, polyline, semiline and text fixtures fail ezdxf parsing at invalid binary records. emptyDrawing.svg has malformed XML, and the Inkscape leader.svg uses namespaces outside the subset. All eight yielded errors. The adapter never inferred physical units or omitted unsupported objects to open a historical file.

Conic pairs including two general ellipses can have coincident, tangent or up to four intersection points. The existing discrete solver lacks a conditioned multiple-root algorithm. Associative dimensions would need persistent subentity references and rules for vertex replacement, splits, undo and migration. Both remain outstanding. The earlier 4 × 10⁻¹⁵ mm observation measured a floating-point coordinate round trip at a terminal cell center; physical accuracy depends on the input and model.
