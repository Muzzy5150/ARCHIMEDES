use super::{model::*, query::intersections};
use crate::geometry::Point;
use anyhow::{Context, Result, bail, ensure};
use std::collections::BTreeSet;
pub fn number(s: &str) -> Result<f64> {
    let v = s.parse::<f64>()?;
    ensure!(
        v.is_finite() && v.abs() <= 1e9,
        "Number must be finite and within ±1e9"
    );
    Ok(v)
}
pub fn coordinate(s: &str, origin: Point, last: Option<Point>) -> Result<Point> {
    let (rel, s) = s.strip_prefix('@').map_or((false, s), |s| (true, s));
    let base = if rel {
        last.context("Relative coordinate requires a preceding point")?
    } else {
        origin
    };
    let v = if let Some((r, a)) = s.split_once('<') {
        Point::polar(number(r)?, number(a)?.to_radians())
    } else {
        Point::parse(s)?
    };
    let p = base.plus(v);
    ensure!(p.valid(), "Coordinate outside model range");
    Ok(p)
}
pub const TOOLS: [&str; 12] = [
    "point",
    "line",
    "xline",
    "ray",
    "circle",
    "arc",
    "ellipse",
    "rectangle",
    "polygon",
    "polyline",
    "text",
    "dimension",
];
pub fn construction(cmd: &str, arg: &str, origin: Point) -> Result<Shape> {
    let mut args = arg.split_whitespace();
    let mut last = None;
    let mut pt = |it: &mut std::str::SplitWhitespace<'_>| -> Result<Point> {
        let p = coordinate(it.next().context("Expected coordinate")?, origin, last)?;
        last = Some(p);
        Ok(p)
    };
    let n = |it: &mut std::str::SplitWhitespace<'_>| {
        number(it.next().context("Expected numerical parameter")?)
    };
    let a = pt(&mut args)?;
    let s = match cmd {
        "point" => Shape::Point(a),
        "line" => Shape::Line(a, pt(&mut args)?),
        "ray" => Shape::Ray(a, pt(&mut args)?),
        "xline" => Shape::Xline(a, pt(&mut args)?),
        "rectangle" => Shape::Rectangle(a, pt(&mut args)?),
        "circle" => Shape::Circle(a, n(&mut args)?),
        "arc" => Shape::Arc(a, n(&mut args)?, n(&mut args)?, n(&mut args)?),
        "ellipse" => Shape::Ellipse(a, n(&mut args)?, n(&mut args)?, n(&mut args)?),
        "dimension" | "dim" => Shape::Dimension(a, pt(&mut args)?, n(&mut args)?),
        "polygon" | "polyline" => {
            let mut v = vec![a];
            while args.clone().next().is_some() {
                v.push(pt(&mut args)?)
            }
            if cmd == "polygon" {
                Shape::Polygon(v)
            } else {
                Shape::Polyline(v)
            }
        }
        "text" => Shape::Text(
            a,
            n(&mut args)?,
            n(&mut args)?,
            args.by_ref().collect::<Vec<_>>().join(" "),
        ),
        _ => bail!("Unknown construction"),
    };
    ensure!(args.next().is_none(), "Unexpected construction parameter");
    s.validate()?;
    Ok(s)
}
struct Similarity {
    pivot: Point,
    translation: Point,
    angle: f64,
    k: f64,
    reflect: bool,
}
impl Similarity {
    fn direction(&self, t: f64) -> f64 {
        (self.angle + if self.reflect { -t } else { t }).rem_euclid(360.)
    }
    fn map(&self, p: Point) -> Point {
        let mut d = p.minus(self.pivot);
        if self.reflect {
            d.1 = -d.1
        }
        self.pivot
            .plus(d.rotate(self.angle.to_radians()).times(self.k))
            .plus(self.translation)
    }
    fn shape(&self, s: &Shape) -> Shape {
        let f = |p: Point| self.map(p);
        let k = self.k;
        match s {
            Shape::Point(a) => Shape::Point(f(*a)),
            Shape::Line(a, b) => Shape::Line(f(*a), f(*b)),
            Shape::Xline(a, b) => Shape::Xline(f(*a), f(*b)),
            Shape::Ray(a, b) => Shape::Ray(f(*a), f(*b)),
            Shape::Circle(c, r) => Shape::Circle(f(*c), k * r),
            Shape::Arc(c, r, a, sweep) => Shape::Arc(
                f(*c),
                r * k,
                self.direction(*a),
                if self.reflect { -sweep } else { *sweep },
            ),
            Shape::Ellipse(c, a, b, t) => Shape::Ellipse(f(*c), a * k, b * k, self.direction(*t)),
            Shape::Rectangle(a, b) if self.angle.rem_euclid(90.) == 0. => {
                Shape::Rectangle(f(*a), f(*b))
            }
            Shape::Rectangle(a, b) => {
                Shape::Polygon(rectangle(*a, *b).into_iter().map(f).collect())
            }
            Shape::Polygon(v) => Shape::Polygon(v.iter().copied().map(f).collect()),
            Shape::Polyline(v) => Shape::Polyline(v.iter().copied().map(f).collect()),
            Shape::Dimension(a, b, d) => {
                Shape::Dimension(f(*a), f(*b), k * d * if self.reflect { -1. } else { 1. })
            }
            Shape::Text(a, h, t, s) => Shape::Text(f(*a), h * k, self.direction(*t), s.clone()),
        }
    }
}
fn idx(d: &Drawing, id: u64) -> Result<usize> {
    d.entities
        .iter()
        .position(|e| e.id == id)
        .context("Unknown entity ID")
}
fn editable(d: &Drawing, id: u64) -> Result<usize> {
    let i = idx(d, id)?;
    let l = d.layer(&d.entities[i].layer);
    ensure!(l.visible && !l.locked, "Locked or hidden entity #{id}");
    Ok(i)
}
fn insert_on(d: &mut Drawing, layer: &str, s: Shape) -> Result<u64> {
    let prev = std::mem::replace(&mut d.active, layer.into());
    let result = d.add_shape(s);
    d.active = prev;
    result
}
pub fn apply(d: &mut Drawing, sel: &BTreeSet<u64>, cmd: &str, arg: &str) -> Result<BTreeSet<u64>> {
    let v = arg.split_whitespace().collect::<Vec<_>>();
    let p = |s: &str| coordinate(s, d.origin, None);
    if matches!(cmd, "trim" | "extend") {
        let [id, edge, near] = v[..] else {
            bail!("Use trim/extend LINE_ID BOUNDARY_ID ENDPOINT_X,Y")
        };
        let id = id.parse()?;
        let i = editable(d, id)?;
        let j = idx(d, edge.parse()?)?;
        ensure!(
            i != j && d.layer(&d.entities[j].layer).visible,
            "Choose a different visible boundary"
        );
        let Shape::Line(mut a, mut b) = d.entities[i].shape else {
            bail!("Target must be a line segment")
        };
        let near = p(near)?;
        if near.dist(a) < near.dist(b) {
            std::mem::swap(&mut a, &mut b)
        }
        let dir = b.minus(a).unit();
        let len = a.dist(b);
        let candidates = intersections(&Shape::Xline(a, b), &d.entities[j].shape);
        let q = candidates
            .into_iter()
            .filter(|q| {
                let t = q.minus(a).dot(dir);
                if cmd == "extend" {
                    t > len
                } else {
                    t > 0. && t < len
                }
            })
            .min_by(|l, r| l.dist(b).total_cmp(&r.dist(b)))
            .context("No eligible intersection on the requested end")?;
        d.entities[i].shape = Shape::Line(a, q);
        return Ok([id].into());
    }
    if matches!(cmd, "fillet" | "chamfer") {
        let [first, second, amount] = v[..] else {
            bail!("Use fillet/chamfer LINE_ID LINE_ID SIZE")
        };
        let i = editable(d, first.parse()?)?;
        let j = editable(d, second.parse()?)?;
        ensure!(i != j, "Choose two lines");
        let size = number(amount)?;
        ensure!(size > 0., "Size must be positive");
        let (Shape::Line(a, b), Shape::Line(c, e)) = (&d.entities[i].shape, &d.entities[j].shape)
        else {
            bail!("Corner requires two line segments")
        };
        let (o, p, q) = if a == c {
            (*a, *b, *e)
        } else if a == e {
            (*a, *b, *c)
        } else if b == c {
            (*b, *a, *e)
        } else if b == e {
            (*b, *a, *c)
        } else {
            bail!("Lines must share an endpoint")
        };
        let (u, w) = (p.minus(o).unit(), q.minus(o).unit());
        let half = u.cross(w).abs().atan2(u.dot(w)) / 2.;
        ensure!(u.cross(w).abs() > 1e-10, "Parallel corner");
        let t = if cmd == "fillet" {
            size / half.tan()
        } else {
            size
        };
        ensure!(
            t < o.dist(p) && t < o.dist(q),
            "Corner size exceeds the available segment"
        );
        let (x, y) = (o.plus(u.times(t)), o.plus(w.times(t)));
        let corner = if cmd == "fillet" {
            let center = o.plus(u.plus(w).unit().times(size / half.sin()));
            let start = x.minus(center).angle().to_degrees();
            let end = y.minus(center).angle().to_degrees();
            Shape::Arc(
                center,
                size,
                start,
                (end - start + 180.).rem_euclid(360.) - 180.,
            )
        } else {
            Shape::Line(x, y)
        };
        d.entities[i].shape = Shape::Line(p, x);
        d.entities[j].shape = Shape::Line(y, q);
        let layer = d.entities[i].layer.clone();
        let id = insert_on(d, &layer, corner)?;
        return Ok([d.entities[i].id, d.entities[j].id, id].into());
    }
    ensure!(!sel.is_empty(), "Select entities first");
    let positions: std::collections::BTreeMap<_, _> = d
        .entities
        .iter()
        .enumerate()
        .filter(|(_, e)| sel.contains(&e.id))
        .map(|(i, e)| (e.id, i))
        .collect();
    ensure!(positions.len() == sel.len(), "Unknown entity ID");
    for (&id, &i) in &positions {
        let layer = d.layer(&d.entities[i].layer);
        ensure!(
            layer.visible && !layer.locked,
            "Locked or hidden entity #{id}"
        );
    }
    let mut tr = Similarity {
        pivot: Point(0., 0.),
        translation: Point(0., 0.),
        angle: 0.,
        k: 1.,
        reflect: false,
    };
    match (cmd, v.as_slice()) {
        ("move" | "copy", [delta]) => tr.translation = Point::parse(delta)?,
        ("rotate" | "scale", [amount]) | ("rotate" | "scale", [amount, _]) => {
            if let Some(o) = v.get(1) {
                tr.pivot = p(o)?
            }
            if cmd == "scale" {
                tr.k = number(amount)?;
                ensure!(tr.k > 0., "Scale must be positive")
            } else {
                tr.angle = number(amount)?
            }
        }
        ("mirror", [a, b]) => {
            tr.pivot = p(a)?;
            let axis = p(b)?.minus(tr.pivot);
            ensure!(axis.norm() > 0., "Mirror axis requires two points");
            tr.angle = 2. * axis.angle().to_degrees();
            tr.reflect = true
        }
        ("delete", []) => {
            d.entities.retain(|e| !sel.contains(&e.id));
            return Ok(BTreeSet::new());
        }
        ("explode", []) | ("offset", [_]) => (),
        _ => bail!("Invalid edit arguments; see :tools"),
    }
    let mut selected = BTreeSet::new();
    for (id, original_position) in positions {
        let i = if cmd == "explode" {
            idx(d, id)?
        } else {
            original_position
        };
        let item = d.entities[i].clone();
        if cmd == "explode" {
            let s = &item.shape;
            ensure!(
                matches!(
                    s,
                    Shape::Polyline(_) | Shape::Polygon(_) | Shape::Rectangle(..)
                ),
                "Explode requires polyline, polygon or rectangle"
            );
            d.entities.remove(i);
            for w in s.paths(1)[0].windows(2) {
                selected.insert(insert_on(d, &item.layer, Shape::Line(w[0], w[1]))?);
            }
            continue;
        }
        let s = if cmd == "offset" {
            let n = number(v[0])?;
            ensure!(n != 0., "Zero offset");
            match item.shape {
                Shape::Line(a, b) | Shape::Ray(a, b) | Shape::Xline(a, b) => {
                    tr.translation = b.minus(a).unit().normal().times(n);
                    tr.shape(&item.shape)
                }
                Shape::Circle(c, r) => Shape::Circle(c, r + n),
                Shape::Arc(c, r, a, t) => Shape::Arc(c, r + n, a, t),
                Shape::Rectangle(..) => {
                    let (a, b) = item.shape.bounds();
                    ensure!(
                        b.0 - a.0 + 2. * n > 0. && b.1 - a.1 + 2. * n > 0.,
                        "Offset collapses rectangle"
                    );
                    Shape::Rectangle(a.minus(Point(n, n)), b.plus(Point(n, n)))
                }
                _ => bail!("Offset supports straight carriers, circles, arcs and rectangles"),
            }
        } else {
            tr.shape(&item.shape)
        };
        s.validate()?;
        if matches!(cmd, "copy" | "offset") {
            selected.insert(insert_on(d, &item.layer, s)?);
        } else {
            d.entities[i].shape = s;
            selected.insert(id);
        }
    }
    Ok(selected)
}
pub fn measurement(
    d: &Drawing,
    sel: &BTreeSet<u64>,
    arg: &str,
) -> Result<(String, serde_json::Value)> {
    let mut words = arg.split_whitespace();
    let kind = words.next().unwrap_or("bounds");
    let rest = words.collect::<Vec<_>>();
    let p = |s: &str| coordinate(s, d.origin, None);
    let mut unit = d.units.clone();
    let values = match (kind, rest.as_slice()) {
        ("distance", [a, b]) => vec![p(a)?.dist(p(b)?)],
        ("angle", [a, o, b]) => {
            let (v, w) = (p(a)?.minus(p(o)?), p(b)?.minus(p(o)?));
            ensure!(v.norm() > 0. && w.norm() > 0., "Coincident angle points");
            unit = "deg".into();
            vec![v.cross(w).abs().atan2(v.dot(w)).to_degrees()]
        }
        ("coordinates", [a]) => {
            let a = p(a)?.minus(d.origin);
            vec![a.0, a.1]
        }
        _ => {
            ensure!(
                rest.is_empty() && !sel.is_empty(),
                "Select geometry or specify measurement points"
            );
            let shapes = d
                .entities
                .iter()
                .filter(|e| sel.contains(&e.id))
                .map(|e| &e.shape)
                .collect::<Vec<_>>();
            match kind {
                "bounds" => {
                    ensure!(
                        shapes
                            .iter()
                            .all(|s| !matches!(s, Shape::Xline(..) | Shape::Ray(..))),
                        "Unbounded selection has no finite bounding dimensions"
                    );
                    let (l, h) = Drawing::bounds(shapes.into_iter()).context("Empty selection")?;
                    vec![h.0 - l.0, h.1 - l.1]
                }
                "area" => {
                    unit.push('²');
                    vec![
                        shapes
                            .iter()
                            .map(|s| s.area().context("Area requires closed shapes"))
                            .collect::<Result<Vec<_>>>()?
                            .iter()
                            .sum(),
                    ]
                }
                "length" | "perimeter" => vec![
                    shapes
                        .iter()
                        .map(|s| s.length().context("Entity has no finite length"))
                        .collect::<Result<Vec<_>>>()?
                        .iter()
                        .sum(),
                ],
                "radius" | "diameter" => {
                    ensure!(shapes.len() == 1, "Select one circle or arc");
                    let (Shape::Circle(_, r) | Shape::Arc(_, r, ..)) = shapes[0] else {
                        bail!("Select a circle or arc")
                    };
                    vec![r * if kind == "diameter" { 2. } else { 1. }]
                }
                _ => bail!("Unknown measurement"),
            }
        }
    };
    let text = values
        .iter()
        .map(|n| format!("{:.*}", d.precision, n))
        .collect::<Vec<_>>()
        .join(" × ");
    Ok((
        format!("{kind}  {text} {unit}"),
        serde_json::json!({"kind":kind,"input":arg,"values":values,"units":unit,"entity_ids":sel}),
    ))
}
pub fn projected_dim(a: Point, b: Point, p: Point) -> Shape {
    Shape::Dimension(a, b, p.minus(a).dot(b.minus(a).unit().normal()))
}
pub fn three_point_arc(a: Point, b: Point, c: Point) -> Result<Shape> {
    let u = b.minus(a);
    let v = c.minus(a);
    let det = 2. * u.cross(v);
    ensure!(
        det.abs() > EPS * u.norm() * v.norm(),
        "Arc points must be noncollinear"
    );
    let center = a.plus(
        v.normal()
            .times(-u.dot(u))
            .plus(u.normal().times(v.dot(v)))
            .times(1. / det),
    );
    let start = a.minus(center).angle().to_degrees();
    let mid = b.minus(center).angle().to_degrees();
    let end = c.minus(center).angle().to_degrees();
    let mut sweep = (end - start).rem_euclid(360.);
    if !in_arc(mid, start, sweep) {
        sweep -= 360.
    }
    Ok(Shape::Arc(center, a.dist(center), start, sweep))
}
