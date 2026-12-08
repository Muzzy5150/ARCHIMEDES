//! Analytic line and circular carriers with explicit parameter domains.
use super::model::*;
use crate::geometry::Point;
use std::{collections::BTreeSet, f64::consts::TAU};
#[derive(Clone, Copy)]
pub struct Linear {
    pub a: Point,
    pub b: Point,
    pub min: f64,
    pub max: f64,
}
impl Linear {
    pub fn segment(a: Point, b: Point) -> Self {
        Self {
            a,
            b,
            min: 0.,
            max: 1.,
        }
    }
    pub fn at(self, t: f64) -> Point {
        self.a.plus(self.b.minus(self.a).times(t))
    }
    fn accepts(self, t: f64) -> bool {
        t >= self.min - EPS && t <= self.max + EPS
    }
    pub fn nearest(self, p: Point) -> Point {
        let v = self.b.minus(self.a);
        let len = v.norm();
        if len == 0. {
            return self.a;
        }
        self.at((p.minus(self.a).dot(v.unit()) / len).clamp(self.min, self.max))
    }
    pub fn clip(self, lo: Point, hi: Point) -> Option<(Point, Point)> {
        let (mut low, mut high) = (self.min, self.max);
        for (p, q, l, h) in [
            (self.a.0, self.b.0 - self.a.0, lo.0, hi.0),
            (self.a.1, self.b.1 - self.a.1, lo.1, hi.1),
        ] {
            if q == 0. {
                if p < l || p > h {
                    return None;
                }
            } else {
                let (a, b) = ((l - p) / q, (h - p) / q);
                low = low.max(a.min(b));
                high = high.min(a.max(b));
                if low > high {
                    return None;
                }
            }
        }
        Some((self.at(low), self.at(high)))
    }
}
pub fn lines(s: &Shape) -> Vec<Linear> {
    match s {
        Shape::Line(a, b) => vec![Linear::segment(*a, *b)],
        Shape::Ray(a, b) | Shape::Xline(a, b) => vec![Linear {
            a: *a,
            b: *b,
            min: if matches!(s, Shape::Ray(..)) {
                0.
            } else {
                f64::NEG_INFINITY
            },
            max: f64::INFINITY,
        }],
        Shape::Rectangle(..) | Shape::Polygon(_) | Shape::Polyline(_) | Shape::Dimension(..) => s
            .paths(1)
            .iter()
            .flat_map(|v| v.windows(2).map(|w| Linear::segment(w[0], w[1])))
            .collect(),
        _ => vec![],
    }
}
pub fn line_cross(a: Linear, b: Linear) -> Option<Point> {
    let (v, w) = (a.b.minus(a.a), b.b.minus(b.a));
    let (vl, wl) = (v.norm(), w.norm());
    if vl == 0. || wl == 0. {
        return None;
    }
    let (v, w) = (v.unit(), w.unit());
    let det = v.cross(w);
    if det.abs() < 1e-13 {
        return None;
    }
    let d = b.a.minus(a.a);
    let (t, u) = (d.cross(w) / (det * vl), d.cross(v) / (det * wl));
    (a.accepts(t) && b.accepts(u)).then(|| a.at(t))
}
fn conic(s: &Shape) -> Option<(Point, f64, f64, f64)> {
    match s {
        Shape::Circle(c, r) | Shape::Arc(c, r, ..) => Some((*c, *r, *r, 0.)),
        Shape::Ellipse(c, a, b, t) => Some((*c, *a, *b, t.to_radians())),
        _ => None,
    }
}
fn arc_ok(s: &Shape, p: Point) -> bool {
    match s {
        Shape::Arc(c, _, start, sweep) => in_arc(p.minus(*c).angle().to_degrees(), *start, *sweep),
        _ => true,
    }
}
fn line_conic(l: Linear, s: &Shape) -> Vec<Point> {
    let Some((c, a, b, t)) = conic(s) else {
        return vec![];
    };
    let transform = |p: Point| {
        let v = p.rotate(-t);
        Point(v.0 / a, v.1 / b)
    };
    let u = transform(l.b.minus(l.a));
    let p = transform(l.a.minus(c));
    let len = u.norm();
    if len == 0. {
        return vec![];
    }
    let dir = u.unit();
    let d = p.cross(dir);
    if d.abs() > 1. + 1e-13 {
        return vec![];
    }
    let half = (1. - d * d).max(0.).sqrt();
    let mid = -p.dot(dir);
    [mid - half, mid + half]
        .into_iter()
        .map(|v| v / len)
        .filter(|&v| l.accepts(v))
        .map(|v| l.at(v))
        .filter(|p| arc_ok(s, *p))
        .collect()
}
pub fn intersections(a: &Shape, b: &Shape) -> Vec<Point> {
    let (la, lb) = (lines(a), lines(b));
    let mut out = vec![];
    for &l in &la {
        for &r in &lb {
            out.extend(line_cross(l, r));
        }
        out.extend(line_conic(l, b));
    }
    for &r in &lb {
        out.extend(line_conic(r, a))
    }
    if let (
        Shape::Circle(c, r) | Shape::Arc(c, r, ..),
        Shape::Circle(e, s) | Shape::Arc(e, s, ..),
    ) = (a, b)
    {
        let v = e.minus(*c);
        let d = v.norm();
        if d > 0. && d <= r + s && d >= (r - s).abs() {
            let x = (d + (r - s) * (r + s) / d) / 2.;
            let h = ((r - x) * (r + x)).max(0.).sqrt();
            let u = v.unit();
            let mid = c.plus(u.times(x));
            for p in [
                mid.plus(u.normal().times(h)),
                mid.minus(u.normal().times(h)),
            ] {
                if arc_ok(a, p) && arc_ok(b, p) {
                    out.push(p)
                }
            }
        }
    }
    out.retain(|p| p.valid());
    out.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    out.dedup_by(|a, b| a == b);
    out
}
pub fn nearest(s: &Shape, p: Point) -> Point {
    match s {
        Shape::Point(a) | Shape::Text(a, ..) => *a,
        Shape::Circle(c, r) | Shape::Arc(c, r, ..) => {
            let q = c.plus(Point::polar(*r, p.minus(*c).angle()));
            if arc_ok(s, q) {
                q
            } else {
                choose(p, [s.curve(0.), s.curve(1.)])
            }
        }
        Shape::Ellipse(..) => {
            let f = |t: f64| s.curve(t).dist(p);
            let i = (0..64)
                .min_by(|a, b| f(*a as f64 / 64.).total_cmp(&f(*b as f64 / 64.)))
                .unwrap();
            let (mut l, mut h) = ((i as f64 - 1.) / 64., (i as f64 + 1.) / 64.);
            for _ in 0..52 {
                let d = (h - l) / 3.;
                if f(l + d) < f(h - d) { h -= d } else { l += d }
            }
            s.curve((l + h) / 2.)
        }
        _ => choose(p, lines(s).into_iter().map(|l| l.nearest(p))),
    }
}
fn choose(p: Point, points: impl IntoIterator<Item = Point>) -> Point {
    points
        .into_iter()
        .min_by(|a, b| a.dist(p).total_cmp(&b.dist(p)))
        .unwrap_or(p)
}
pub fn pick(d: &Drawing, p: Point, tol: f64) -> Option<u64> {
    d.entities
        .iter()
        .filter(|e| d.layer(&e.layer).visible)
        .map(|e| {
            let dist = if let Shape::Text(a, h, t, label) = &e.shape {
                let local = p.minus(*a).rotate(-t.to_radians());
                let within = Point(
                    local.0.clamp(0., h * 0.7 * label.chars().count() as f64),
                    local.1.clamp(0., *h),
                );
                local.dist(within)
            } else {
                nearest(&e.shape, p).dist(p)
            };
            (dist, e.id)
        })
        .filter(|(v, _)| *v <= tol)
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
        .map(|x| x.1)
}
pub fn window(d: &Drawing, a: Point, b: Point) -> BTreeSet<u64> {
    let (lo, hi) = extremes(&[a, b]);
    let inside = |p: Point| p.0 >= lo.0 && p.0 <= hi.0 && p.1 >= lo.1 && p.1 <= hi.1;
    let rect = Shape::Rectangle(lo, hi);
    d.entities
        .iter()
        .filter(|e| d.layer(&e.layer).visible)
        .filter(|e| {
            let s = &e.shape;
            let (l, h) = s.bounds();
            let unbounded = matches!(s, Shape::Xline(..) | Shape::Ray(..));
            if !unbounded && inside(l) && inside(h) {
                return true;
            }
            if b.0 >= a.0 {
                return false;
            }
            if !unbounded && (h.0 < lo.0 || h.1 < lo.1 || l.0 > hi.0 || l.1 > hi.1) {
                return false;
            }
            lines(s).iter().any(|l| l.clip(lo, hi).is_some())
                || !intersections(&rect, s).is_empty()
                || matches!(s, Shape::Text(..))
        })
        .map(|e| e.id)
        .collect()
}
pub const SNAPS: [&str; 7] = [
    "intersection",
    "endpoint",
    "center",
    "midpoint",
    "quadrant",
    "nearest",
    "grid",
];
pub fn snap(
    d: &Drawing,
    p: Point,
    tol: f64,
    grid: f64,
    modes: &BTreeSet<String>,
) -> (Point, String) {
    let mut best: Option<(usize, f64, u64, Point)> = None;
    let mut offer = |rank: usize, id: u64, q: Point| {
        let dist = p.dist(q);
        if modes.contains(SNAPS[rank])
            && dist <= tol
            && q.valid()
            && best.is_none_or(|(r, v, i, _)| (rank, dist, id) < (r, v, i))
        {
            best = Some((rank, dist, id, q));
        }
    };
    let mut near = vec![];
    for e in d.entities.iter().filter(|e| d.layer(&e.layer).visible) {
        let s = &e.shape;
        let (lo, hi) = s.bounds();
        if let Shape::Arc(c, ..) = s {
            offer(2, e.id, *c);
        }
        if !matches!(s, Shape::Ray(..) | Shape::Xline(..))
            && (p.0 < lo.0 - tol || p.0 > hi.0 + tol || p.1 < lo.1 - tol || p.1 > hi.1 + tol)
        {
            continue;
        }
        match s {
            Shape::Circle(c, _) | Shape::Arc(c, ..) | Shape::Ellipse(c, ..) => {
                offer(2, e.id, *c);
                if matches!(s, Shape::Arc(..)) {
                    offer(1, e.id, s.curve(0.));
                    offer(1, e.id, s.curve(1.));
                    offer(3, e.id, s.curve(0.5));
                }
                for k in 0..4 {
                    let q = if let Shape::Arc(c, r, ..) = s {
                        c.plus(Point::polar(*r, TAU * k as f64 / 4.))
                    } else {
                        s.curve(k as f64 / 4.)
                    };
                    if arc_ok(s, q) {
                        offer(4, e.id, q)
                    }
                }
            }
            Shape::Xline(..) => (),
            Shape::Ray(a, _) => offer(1, e.id, *a),
            _ => {
                for a in s.anchors() {
                    offer(1, e.id, a)
                }
                for l in lines(s) {
                    offer(3, e.id, l.at(0.5))
                }
            }
        }
        let q = nearest(s, p);
        offer(5, e.id, q);
        if q.dist(p) <= tol && modes.contains("intersection") {
            near.push((q.dist(p), e))
        }
    }
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.id.cmp(&b.1.id)));
    // Only carriers inside the pointer aperture can contribute a local intersection.
    let mut carriers = vec![];
    for (_, e) in near {
        if conic(&e.shape).is_some() {
            carriers.push((e.id, e.shape.clone()))
        } else {
            for l in lines(&e.shape) {
                if l.nearest(p).dist(p) <= tol {
                    let s = if l.min.is_infinite() {
                        Shape::Xline(l.a, l.b)
                    } else if l.max.is_infinite() {
                        Shape::Ray(l.a, l.b)
                    } else {
                        Shape::Line(l.a, l.b)
                    };
                    carriers.push((e.id, s));
                    if carriers.len() >= 48 {
                        break;
                    }
                }
            }
        }
        if carriers.len() >= 48 {
            break;
        }
    }
    for (i, (id, a)) in carriers.iter().enumerate() {
        for (other, b) in &carriers[..i] {
            if id != other {
                for q in intersections(a, b) {
                    offer(0, *id, q)
                }
            }
        }
    }
    let v = p.minus(d.origin);
    offer(
        6,
        0,
        d.origin.plus(Point(
            (v.0 / grid).round() * grid,
            (v.1 / grid).round() * grid,
        )),
    );
    best.map_or((p, String::new()), |(r, _, _, q)| (q, SNAPS[r].into()))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crossings_and_priority() {
        let mut d = Drawing::default();
        d.add_shape(Shape::Line(Point(-3., 0.), Point(3., 0.)))
            .unwrap();
        d.add_shape(Shape::Line(Point(0., -3.), Point(0., 3.)))
            .unwrap();
        assert_eq!(
            intersections(&d.entities[0].shape, &d.entities[1].shape),
            [Point(0., 0.)]
        );
        assert_eq!(
            snap(
                &d,
                Point(0.02, 0.04),
                0.1,
                1.,
                &SNAPS.map(String::from).into()
            )
            .1,
            "intersection"
        );
        assert_eq!(window(&d, Point(0.5, -0.5), Point(-0.5, 0.5)).len(), 2);
        assert!(window(&d, Point(-0.5, -0.5), Point(0.5, 0.5)).is_empty());
        let c = Shape::Circle(Point(0., 0.), 2.);
        assert_eq!(intersections(&c, &d.entities[0].shape).len(), 2);
        assert_eq!(
            intersections(&c, &Shape::Line(Point(-3., 2.), Point(3., 2.))).len(),
            1
        );
    }
}
