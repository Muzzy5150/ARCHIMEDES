use crate::geometry::{Point, atomic_write, read_limited};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    f64::consts::{PI, TAU},
    path::Path,
};

pub const MAX_ENTITIES: usize = 4096;
pub const MAX_VERTICES: usize = 32768;
pub const MAX_BYTES: usize = 8_000_000;
pub const EPS: f64 = 1e-11;
impl Point {
    pub fn plus(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1)
    }
    pub fn minus(self, b: Self) -> Self {
        Self(self.0 - b.0, self.1 - b.1)
    }
    pub fn times(self, k: f64) -> Self {
        Self(self.0 * k, self.1 * k)
    }
    pub fn dot(self, b: Self) -> f64 {
        self.0 * b.0 + self.1 * b.1
    }
    pub fn cross(self, b: Self) -> f64 {
        self.0 * b.1 - self.1 * b.0
    }
    pub fn norm(self) -> f64 {
        self.0.hypot(self.1)
    }
    pub fn dist(self, b: Self) -> f64 {
        self.minus(b).norm()
    }
    pub fn unit(self) -> Self {
        self.times(1. / self.norm())
    }
    pub fn normal(self) -> Self {
        Self(-self.1, self.0)
    }
    pub fn rotate(self, r: f64) -> Self {
        let (s, c) = r.sin_cos();
        Self(c * self.0 - s * self.1, s * self.0 + c * self.1)
    }
    pub fn angle(self) -> f64 {
        self.1.atan2(self.0)
    }
    pub fn polar(r: f64, t: f64) -> Self {
        Self(r * t.cos(), r * t.sin())
    }
}
pub fn clean_text(s: &str) -> bool {
    !s.is_empty() && s.len() <= 512 && !s.chars().any(char::is_control)
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Shape {
    Point(Point),
    Line(Point, Point),
    Xline(Point, Point),
    Ray(Point, Point),
    Circle(Point, f64),
    Arc(Point, f64, f64, f64),
    Ellipse(Point, f64, f64, f64),
    Rectangle(Point, Point),
    Polygon(Vec<Point>),
    Polyline(Vec<Point>),
    Text(Point, f64, f64, String),
    Dimension(Point, Point, f64),
}
pub fn in_arc(t: f64, start: f64, sweep: f64) -> bool {
    ((t - start) * sweep.signum()).rem_euclid(360.) <= sweep.abs() + 1e-9
        || ((t - start).rem_euclid(360.) - 360.).abs() < 1e-9
}
pub fn rectangle(a: Point, b: Point) -> Vec<Point> {
    vec![a, Point(b.0, a.1), b, Point(a.0, b.1)]
}
pub fn extremes(p: &[Point]) -> (Point, Point) {
    let (mut lo, mut hi) = (p[0], p[0]);
    for &v in p {
        lo = Point(lo.0.min(v.0), lo.1.min(v.1));
        hi = Point(hi.0.max(v.0), hi.1.max(v.1));
    }
    (lo, hi)
}
pub fn dim_points(a: Point, b: Point, offset: f64) -> (Point, Point) {
    let d = b.minus(a).unit().normal().times(offset);
    (a.plus(d), b.plus(d))
}
impl Shape {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Point(_) => "point",
            Self::Line(..) => "line",
            Self::Xline(..) => "xline",
            Self::Ray(..) => "ray",
            Self::Circle(..) => "circle",
            Self::Arc(..) => "arc",
            Self::Ellipse(..) => "ellipse",
            Self::Rectangle(..) => "rectangle",
            Self::Polygon(_) => "polygon",
            Self::Polyline(_) => "polyline",
            Self::Text(..) => "text",
            Self::Dimension(..) => "dimension",
        }
    }
    pub fn anchors(&self) -> Vec<Point> {
        match self {
            Self::Point(p)
            | Self::Circle(p, _)
            | Self::Arc(p, ..)
            | Self::Ellipse(p, ..)
            | Self::Text(p, ..) => vec![*p],
            Self::Line(a, b) | Self::Ray(a, b) | Self::Xline(a, b) | Self::Dimension(a, b, _) => {
                vec![*a, *b]
            }
            Self::Rectangle(a, b) => rectangle(*a, *b),
            Self::Polyline(v) | Self::Polygon(v) => v.clone(),
        }
    }
    pub fn validate(&self) -> Result<()> {
        let p = self.anchors();
        ensure!(
            p.iter().all(|p| p.valid()),
            "Coordinates exceed finite model range ±1e9"
        );
        let length = |r: f64| (1e-12..=1e9).contains(&r);
        let distinct = p.windows(2).all(|w| w[0].dist(w[1]) >= 1e-12);
        let ok = match self {
            Self::Point(_) => true,
            Self::Line(..) | Self::Ray(..) | Self::Xline(..) => distinct,
            Self::Rectangle(a, b) => (a.0 - b.0).abs() >= 1e-12 && (a.1 - b.1).abs() >= 1e-12,
            Self::Circle(_, r) => length(*r),
            Self::Arc(_, r, start, sweep) => {
                length(*r)
                    && start.is_finite()
                    && start.abs() <= 360000.
                    && sweep.abs() > 0.
                    && sweep.abs() < 360.
            }
            Self::Ellipse(_, rx, ry, a) => {
                length(*rx) && length(*ry) && a.is_finite() && a.abs() <= 360000.
            }
            Self::Text(_, h, t, s) => {
                length(*h) && t.is_finite() && t.abs() <= 360000. && clean_text(s)
            }
            Self::Dimension(_, _, d) => distinct && d.abs() <= 1e9,
            Self::Polygon(v) => {
                v.len() >= 3
                    && v.len() <= 4096
                    && distinct
                    && v.first() != v.last()
                    && signed_area(v) != 0.
            }
            Self::Polyline(v) => v.len() >= 2 && v.len() <= 4096 && distinct,
        };
        ensure!(ok, "Degenerate or invalid {}", self.name());
        let (a, b) = self.bounds();
        ensure!(
            a.0.is_finite() && a.1.is_finite() && b.0.is_finite() && b.1.is_finite(),
            "Geometry overflow"
        );
        Ok(())
    }
    pub fn bounds(&self) -> (Point, Point) {
        match self {
            Self::Circle(c, r) => (c.minus(Point(*r, *r)), c.plus(Point(*r, *r))),
            Self::Ellipse(c, a, b, t) => {
                let (s, k) = t.to_radians().sin_cos();
                let d = Point((a * k).hypot(b * s), (a * s).hypot(b * k));
                (c.minus(d), c.plus(d))
            }
            Self::Arc(c, r, start, sweep) => {
                let mut p = vec![*start, start + sweep];
                p.extend(
                    [0., 90., 180., 270.]
                        .into_iter()
                        .filter(|v| in_arc(*v, *start, *sweep)),
                );
                extremes(
                    &p.iter()
                        .map(|t| c.plus(Point::polar(*r, t.to_radians())))
                        .collect::<Vec<_>>(),
                )
            }
            Self::Dimension(a, b, d) => {
                let (c, e) = dim_points(*a, *b, *d);
                extremes(&[*a, *b, c, e])
            }
            Self::Text(a, h, t, s) => {
                let w = h * 0.7 * s.chars().count() as f64;
                extremes(
                    &rectangle(Point(0., 0.), Point(w, *h))
                        .into_iter()
                        .map(|v| a.plus(v.rotate(t.to_radians())))
                        .collect::<Vec<_>>(),
                )
            }
            _ => extremes(&self.anchors()),
        }
    }
    pub fn curve(&self, t: f64) -> Point {
        match self {
            Self::Circle(c, r) => c.plus(Point::polar(*r, t * TAU)),
            Self::Arc(c, r, s, w) => c.plus(Point::polar(*r, (s + w * t).to_radians())),
            Self::Ellipse(c, a, b, r) => {
                c.plus(Point(a * (TAU * t).cos(), b * (TAU * t).sin()).rotate(r.to_radians()))
            }
            _ => unreachable!("curve parameter on a straight primitive"),
        }
    }
    pub fn paths(&self, segments: usize) -> Vec<Vec<Point>> {
        match self {
            Self::Circle(..) | Self::Arc(..) | Self::Ellipse(..) => vec![
                (0..=segments)
                    .map(|i| self.curve(i as f64 / segments as f64))
                    .collect(),
            ],
            Self::Dimension(a, b, d) => {
                let (c, e) = dim_points(*a, *b, *d);
                let u = b.minus(*a).unit();
                let k = u.plus(u.normal()).times(a.dist(*b) * 0.018);
                vec![
                    vec![*a, c],
                    vec![*b, e],
                    vec![c, e],
                    vec![c.minus(k), c.plus(k)],
                    vec![e.minus(k), e.plus(k)],
                ]
            }
            Self::Rectangle(..) | Self::Polygon(_) => {
                let mut v = self.anchors();
                v.push(v[0]);
                vec![v]
            }
            Self::Text(..) => vec![],
            _ => vec![self.anchors()],
        }
    }
    pub fn length(&self) -> Option<f64> {
        Some(match self {
            Self::Circle(_, r) => TAU * r,
            Self::Arc(_, r, _, s) => r * s.to_radians().abs(),
            Self::Ellipse(_, a, b, _) => {
                // Periodic trapezoidal quadrature for the elliptic integral.
                (0..2048)
                    .map(|i| {
                        let t = i as f64 * TAU / 2048.;
                        (a * t.sin()).hypot(b * t.cos())
                    })
                    .sum::<f64>()
                    * TAU
                    / 2048.
            }
            Self::Dimension(a, b, _) => a.dist(*b),
            Self::Line(..) | Self::Polyline(_) | Self::Polygon(_) | Self::Rectangle(..) => {
                self.paths(1)[0].windows(2).map(|w| w[0].dist(w[1])).sum()
            }
            _ => return None,
        })
    }
    pub fn area(&self) -> Option<f64> {
        match self {
            Self::Circle(_, r) => Some(PI * r * r),
            Self::Ellipse(_, a, b, _) => Some(PI * a * b),
            Self::Rectangle(a, b) => Some(((b.0 - a.0) * (b.1 - a.1)).abs()),
            Self::Polygon(p) => Some(signed_area(p).abs()),
            _ => None,
        }
    }
}
fn signed_area(v: &[Point]) -> f64 {
    if v.is_empty() {
        return 0.;
    }
    v.windows(2)
        .map(|w| w[0].minus(v[0]).cross(w[1].minus(v[0])))
        .sum::<f64>()
        / 2.
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub id: u64,
    pub layer: String,
    pub shape: Shape,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub color: [u8; 3],
    pub weight: f64,
    pub dashed: bool,
}
impl Layer {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.into(),
            visible: true,
            locked: false,
            color: [231, 223, 201],
            weight: 1.,
            dashed: false,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Camera {
    pub center: Point,
    pub scale: f64,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            center: Point(0., 0.),
            scale: 2.,
        }
    }
}
impl Camera {
    pub fn valid(self) -> bool {
        self.center.valid() && self.scale >= 1e-11 && self.scale <= 1e9
    }
    pub fn world(self, x: f64, y: f64, w: f64, h: f64, aspect: f64) -> Point {
        self.center.plus(Point(
            (x - w / 2.) * self.scale,
            (h / 2. - y) * self.scale * aspect,
        ))
    }
    pub fn screen(self, p: Point, w: f64, h: f64, aspect: f64) -> Point {
        let d = p.minus(self.center);
        Point(
            w / 2. + d.0 / self.scale,
            h / 2. - d.1 / (self.scale * aspect),
        )
    }
    pub fn zoom(&mut self, anchor: Point, factor: f64) {
        let s = (self.scale * factor).clamp(1e-11, 1e9);
        let c = anchor.plus(self.center.minus(anchor).times(s / self.scale));
        if c.valid() {
            self.center = c;
            self.scale = s
        }
    }
    pub fn fit(&mut self, lo: Point, hi: Point, w: f64, h: f64, aspect: f64) {
        self.center = lo.plus(hi).times(0.5);
        self.scale = (((hi.0 - lo.0) / w.max(1.)).max((hi.1 - lo.1) / (h.max(1.) * aspect)) * 1.2)
            .clamp(1e-11, 1e9);
        if lo == hi {
            self.scale = 1.
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drawing {
    pub version: u8,
    pub entities: Vec<Item>,
    pub layers: Vec<Layer>,
    pub active: String,
    pub next_id: u64,
    pub units: String,
    pub origin: Point,
    pub precision: usize,
    pub camera: Option<Camera>,
    pub description: String,
    pub source: String,
    pub dossier: Option<usize>,
}
impl Default for Drawing {
    fn default() -> Self {
        Self {
            version: 2,
            entities: vec![],
            layers: vec![Layer::new("Model")],
            active: "Model".into(),
            next_id: 1,
            units: "mm".into(),
            origin: Point(0., 0.),
            precision: 3,
            camera: None,
            description: String::new(),
            source: String::new(),
            dossier: None,
        }
    }
}
pub const MAX_LAYERS: usize = 64;

pub fn valid_layer_name(name: &str) -> bool {
    name.len() <= 64 && clean_text(name)
}

impl Drawing {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.version == 2
                && self.entities.len() <= MAX_ENTITIES
                && self.layers.len() <= MAX_LAYERS
                && !self.layers.is_empty(),
            "Unsupported drawing version or size"
        );
        let mut layers = BTreeSet::new();
        for l in &self.layers {
            ensure!(
                valid_layer_name(&l.name)
                    && l.weight >= 0.25
                    && l.weight <= 8.
                    && layers.insert(&l.name),
                "Invalid or duplicate layer"
            )
        }
        ensure!(
            layers.contains(&self.active)
                && self.origin.valid()
                && self.precision <= 12
                && ["mm", "cm", "m", "in", "ft"].contains(&self.units.as_str())
                && self.camera.is_none_or(Camera::valid),
            "Invalid document settings"
        );
        ensure!(
            [&self.description, &self.source]
                .iter()
                .all(|s| s.is_empty() || clean_text(s)),
            "Invalid drawing metadata"
        );
        let mut ids = BTreeSet::new();
        let mut vertices = 0;
        ensure!(
            self.next_id > 0 && self.next_id < u64::MAX,
            "Invalid entity counter"
        );
        for i in &self.entities {
            ensure!(
                i.id > 0 && i.id < self.next_id && ids.insert(i.id) && layers.contains(&i.layer),
                "Invalid ID or layer"
            );
            i.shape.validate()?;
            vertices += match &i.shape {
                Shape::Polyline(v) | Shape::Polygon(v) => v.len(),
                _ => 1,
            };
        }
        ensure!(vertices <= MAX_VERTICES, "Drawing vertex budget exceeded");
        Ok(())
    }
    pub fn add_shape(&mut self, shape: Shape) -> Result<u64> {
        shape.validate()?;
        ensure!(self.entities.len() < MAX_ENTITIES, "Entity limit");
        let layer = self.layer(&self.active);
        ensure!(
            !layer.locked && layer.visible,
            "Active layer is locked or hidden"
        );
        let id = self.next_id;
        self.next_id = self.next_id.checked_add(1).context("ID limit")?;
        self.entities.push(Item {
            id,
            layer: self.active.clone(),
            shape,
        });
        Ok(id)
    }
    pub fn layer(&self, name: &str) -> &Layer {
        self.layers
            .iter()
            .find(|l| l.name == name)
            .expect("validated layer reference")
    }
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        ensure!(bytes.len() <= MAX_BYTES, "Drawing too large");
        let v: serde_json::Value = serde_json::from_slice(bytes)?;
        let d = match v["version"].as_u64() {
            Some(2) => serde_json::from_value(v)?,
            Some(1) => {
                #[derive(Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Legacy {
                    version: u8,
                    entities: Vec<Shape>,
                }
                let old: Legacy = serde_json::from_value(v)?;
                ensure!(
                    old.version == 1 && old.entities.len() <= MAX_ENTITIES,
                    "Invalid legacy file"
                );
                let mut d = Self { source: "Migrated from unitless v1 coordinates; displayed as mm. Use :units to change the label.".into(), ..Self::default() };
                for s in old.entities {
                    ensure!(
                        matches!(
                            s,
                            Shape::Line(..) | Shape::Rectangle(..) | Shape::Circle(..)
                        ),
                        "Unknown legacy entity"
                    );
                    d.add_shape(s)?;
                }
                d
            }
            _ => bail!("Unsupported drawing version"),
        };
        d.validate()?;
        Ok(d)
    }
    pub fn load(p: &Path) -> Result<Self> {
        Self::parse(&read_limited(p, MAX_BYTES)?)
    }
    pub fn save(&self, p: &Path, replace: bool) -> Result<()> {
        self.validate()?;
        atomic_write(p, &serde_json::to_vec_pretty(self)?, replace)
    }
    pub fn bounds<'a>(items: impl Iterator<Item = &'a Shape>) -> Option<(Point, Point)> {
        let mut bounds = None;
        for s in items {
            let (a, b) = s.bounds();
            bounds = Some(match bounds {
                None => (a, b),
                Some((l, h)) => extremes(&[a, b, l, h]),
            })
        }
        bounds
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invertible_and_anchored() {
        for aspect in [1., 1.777, 2.2] {
            let mut c = Camera {
                center: Point(12., -71.),
                scale: 0.037,
            };
            let p = c.world(17.5, 8.5, 81., 30., aspect);
            let q = c.screen(p, 81., 30., aspect);
            assert!(q.dist(Point(17.5, 8.5)) < 1e-11);
            c.zoom(p, 0.63);
            assert!(c.screen(p, 81., 30., aspect).dist(q) < 1e-10);
        }
    }
    #[test]
    fn migrate_legacy_and_measure() {
        let d = Drawing::parse(include_bytes!("../../examples/cad/lever.arc")).unwrap();
        assert_eq!(d.entities.len(), 10);
        assert_eq!(d.next_id, 11);
        assert_eq!(Drawing::parse(&serde_json::to_vec(&d).unwrap()).unwrap(), d);
        let e = Shape::Ellipse(Point(0., 0.), 2., 1., 90.);
        assert!((e.bounds().1.1 - 2.).abs() < 1e-12);
        assert!((e.area().unwrap() - 2. * PI).abs() < 1e-12);
        assert!(
            Shape::Line(Point(1e-10, 0.), Point(2e-10, 0.))
                .validate()
                .is_ok()
        );
    }
}
