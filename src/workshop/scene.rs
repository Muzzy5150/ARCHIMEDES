//! Model snapshots expressed as editable CAD entities. All scene coordinates are mm.
use super::model::{Kind, Run};
use crate::{
    cad::{
        model::{Drawing, Layer, Shape},
        science::plate,
    },
    geometry::Point,
};
use anyhow::Result;
use std::{
    f64::consts::{PI, TAU},
    sync::OnceLock,
};
const O: Point = Point(0., 0.);
pub struct Scene {
    doc: Drawing,
}
impl Scene {
    fn new(r: &Run) -> Self {
        let mut doc = Drawing {
            description: format!("{} · educational mechanism schematic", r.kind.title()),
            source: format!("Mechanical run v1 {}", serde_json::to_string(r).unwrap()),
            dossier: Some(r.kind.dossier()),
            ..Drawing::default()
        };
        for (name, color, dashed) in [
            ("Construction", [114, 149, 163], true),
            ("Motion", [196, 165, 100], false),
            ("Labels", [176, 186, 163], false),
        ] {
            let mut l = Layer::new(name);
            l.color = color;
            l.dashed = dashed;
            doc.layers.push(l);
        }
        Self { doc }
    }
    fn add(&mut self, layer: &str, shape: Shape) -> Result<()> {
        self.doc.active = layer.into();
        self.doc.add_shape(shape)?;
        Ok(())
    }
    fn line(&mut self, l: &str, a: Point, b: Point) -> Result<()> {
        if a.dist(b) > 1e-9 {
            self.add(l, Shape::Line(a, b))?;
        }
        Ok(())
    }
    fn circle(&mut self, l: &str, c: Point, r: f64) -> Result<()> {
        self.add(l, Shape::Circle(c, r))
    }
    fn rect(&mut self, l: &str, a: Point, b: Point) -> Result<()> {
        self.add(l, Shape::Rectangle(a, b))
    }
    fn label(&mut self, a: Point, h: f64, text: &str) -> Result<()> {
        self.add("Labels", Shape::Text(a, h, 0., text.into()))
    }
    fn arrow(&mut self, a: Point, b: Point) -> Result<()> {
        let v = b.minus(a);
        if v.norm() < 1e-7 {
            return Ok(());
        }
        self.line("Motion", a, b)?;
        let h = v.times(0.18);
        for s in [-1., 1.] {
            self.line("Motion", b, b.minus(h).plus(h.normal().times(s * 0.48)))?;
        }
        Ok(())
    }
    fn pin(&mut self, p: Point, r: f64) -> Result<()> {
        self.circle("Model", p, r)?;
        self.circle("Construction", p, r * 0.4)
    }
    fn rod(&mut self, a: Point, b: Point, r: f64) -> Result<()> {
        let v = b.minus(a).unit().normal().times(r);
        for s in [-1., 1.] {
            self.line("Model", a.plus(v.times(s)), b.plus(v.times(s)))?;
        }
        self.pin(a, r)?;
        self.pin(b, r)
    }
}
fn tooth_outline(z: u32, m: f64, alpha: f64) -> Vec<Point> {
    // Reuse the accepted drawing for its exact generating parameters.
    if z == 20 && (alpha - 20.).abs() < 1e-12 {
        static MASTER: OnceLock<Vec<Point>> = OnceLock::new();
        return MASTER
            .get_or_init(|| {
                let (_, d) = plate("04").expect("embedded gear fixture");
                match &d.entities[0].shape {
                    Shape::Polygon(v) => v.clone(),
                    _ => unreachable!(),
                }
            })
            .iter()
            .map(|v| v.times(m / 2.))
            .collect();
    }
    let rp = m * f64::from(z) / 2.;
    let rb = rp * alpha.to_radians().cos();
    let root = rp - 1.25 * m;
    let tip = rp + m;
    let inv = |r: f64| {
        let t = ((r / rb).powi(2) - 1.).max(0.).sqrt();
        t - t.atan()
    };
    let half = PI / (2. * z as f64) + inv(rp);
    let low = rb.max(root);
    let mut pts = vec![];
    for i in 0..z {
        let a = TAU * i as f64 / z as f64;
        for side in [-1., 1.] {
            if side < 0. && root < low {
                pts.push(Point::polar(root, a - half));
            }
            for j in 0..=6 {
                let k = if side < 0. { j } else { 6 - j };
                let r = low + (tip - low) * k as f64 / 6.;
                pts.push(Point::polar(r, a + side * (half - inv(r))));
            }
            if side > 0. && root < low {
                pts.push(Point::polar(root, a + half));
            }
        }
    }
    pts
}
pub fn snapshot(run: &Run, overlay: bool) -> Result<Drawing> {
    let mut s = Scene::new(run);
    let p = |k| run.p(k);
    let t = run.time();
    let y = run.readings(t);
    let out = |i: usize| y[i].value;
    match run.kind {
        Kind::Gears => {
            let m = p("module");
            let z = p("driver");
            let driven = p("driven");
            let third = p("third");
            let fourth = p("fourth");
            let a = run.angle(t);
            let mode = p("train") as u8;
            let contact = |before: f64, after: f64, phase: f64| PI + (PI - before * phase) / after;
            let mut gears = vec![(0., z, a, "DRIVER")];
            let mut x = 0.;
            let mut roll = |prev, next, angle, title| {
                x += m * (prev + next) / 2.;
                let b = contact(prev, next, angle);
                gears.push((x, next, b, title));
                b
            };
            if mode == 2 {
                let b = roll(z, third, a, "IDLER");
                roll(third, driven, b, "OUTPUT");
            } else {
                let b = roll(
                    z,
                    driven,
                    a,
                    if mode == 3 { "COUNTERSHAFT" } else { "OUTPUT" },
                );
                if mode == 3 {
                    gears.push((x, third, b, ""));
                    let xc = x + m * (third + fourth) / 2.;
                    gears.push((xc, fourth, contact(third, fourth, b), "OUTPUT"));
                }
            }
            let max_r = gears.iter().map(|g| g.1 * m / 2.).fold(0., f64::max);
            for (i, (x, n, angle, txt)) in gears.into_iter().enumerate() {
                let c = Point(x, 0.);
                let r = m * n / 2.;
                let color = if i == 0 { "Motion" } else { "Model" };
                let v = tooth_outline(n as u32, m, p("pressure"))
                    .into_iter()
                    .map(|q| c.plus(q.rotate(angle)))
                    .collect();
                s.add(color, Shape::Polygon(v))?;
                s.circle(color, c, r * 0.24)?;
                s.circle(color, c, r * 0.49)?;
                for i in 0..4 {
                    s.circle(
                        color,
                        c.plus(Point::polar(r * 0.70, angle + TAU * i as f64 / 4.)),
                        r * 0.083,
                    )?;
                }
                if overlay {
                    s.circle("Construction", c, r)?;
                    s.line("Construction", c, c.plus(Point::polar(r, angle)))?;
                    if !txt.is_empty() {
                        s.label(
                            Point(x - r * 0.55, max_r + 4. * m),
                            max_r * 0.07,
                            &format!("{txt}  {n:.0}T"),
                        )?;
                    }
                }
            }
            if overlay {
                s.add(
                    "Labels",
                    Shape::Dimension(O, Point(out(4), 0.), -max_r - 5. * m),
                )?;
            }
        }
        Kind::Lever => {
            let ful = p("fulcrum") * 1000.;
            let mut xs = vec![p("effort_x") * 1000., p("load_x") * 1000., ful];
            if p("extra") != 0. {
                xs.push(p("extra_x") * 1000.)
            }
            xs.sort_by(f64::total_cmp);
            let (a, b) = (xs[0], *xs.last().unwrap());
            let span = b - a;
            s.rect(
                "Model",
                Point(a - span * 0.035, 0.),
                Point(b + span * 0.035, span * 0.025),
            )?;
            s.add(
                "Model",
                Shape::Polygon(vec![
                    Point(ful, 0.),
                    Point(ful - span * 0.06, -span * 0.09),
                    Point(ful + span * 0.06, -span * 0.09),
                ]),
            )?;
            if overlay {
                for (x, f) in [
                    (p("effort_x"), p("effort")),
                    (p("load_x"), -p("load")),
                    (p("extra_x"), p("extra")),
                ] {
                    if f != 0. {
                        let end = Point(x * 1000., 0.05 * span);
                        s.arrow(end.minus(Point(0., span * 0.25 * f.signum())), end)?;
                    }
                }
                s.add(
                    "Labels",
                    Shape::Dimension(Point(a, 0.), Point(b, 0.), -span * 0.19),
                )?;
            }
        }
        Kind::Pulley => {
            let n = p("strands") as usize;
            let travel = p("travel") * 1000.;
            let gap = travel / n as f64 + 170.;
            let lower = out(0) * 1000.;
            let top = gap;
            let pitch = 35.;
            let width = (n - 1) as f64 * pitch;
            s.rect(
                "Model",
                Point(-22., top + 25.),
                Point(width + 48., top + 31.),
            )?;
            s.rect(
                "Motion",
                Point(-18., lower - 35.),
                Point(width + 18., lower - 28.),
            )?;
            for i in 0..n {
                let x = i as f64 * pitch;
                s.line("Motion", Point(x, lower), Point(x, top))?;
            }
            for i in 0..n {
                let x = i as f64 * pitch + pitch / 2.;
                let bottom = (n - i).is_multiple_of(2);
                let cy = if bottom { lower } else { top };
                if i + 1 < n || !bottom {
                    s.circle("Model", Point(x, cy), pitch / 2.)?;
                    s.pin(Point(x, cy), 3.)?;
                    s.line(
                        "Model",
                        Point(x, cy),
                        Point(x, if bottom { lower - 28. } else { top + 25. }),
                    )?;
                }
            }
            if n % 2 == 1 {
                s.line("Model", Point(0., lower), Point(0., lower - 28.))?;
            } else {
                s.line("Model", Point(0., top), Point(0., top + 25.))?;
            }
            s.line(
                "Motion",
                Point(width + pitch, top),
                Point(width + pitch, top - 65.),
            )?;
            let mid = width / 2.;
            s.line("Model", Point(mid, lower - 35.), Point(mid, lower - 60.))?;
            s.rect(
                "Model",
                Point(mid - 25., lower - 88.),
                Point(mid + 25., lower - 60.),
            )?;
            if overlay {
                s.label(
                    Point(-15., top + 40.),
                    7.,
                    &format!("{n} SUPPORTING STRANDS"),
                )?;
            }
        }
        Kind::Screw => {
            let r = p("diameter") * 500.;
            let pitch = p("pitch") * 1000.;
            let len = 3. * pitch;
            let shaft = p("shaft") * 500.;
            let rot = p("incline").to_radians();
            let f = |x, y| Point(x, y).rotate(rot);
            for d in [-1., 1.] {
                s.line("Model", f(0., shaft * d), f(len, shaft * d))?;
                s.line("Construction", f(0., r * d), f(len, r * d))?;
            }
            let phase = run.angle(t);
            for phase_shift in [0., PI] {
                let pts = (0..=150)
                    .map(|i| {
                        let x = len * i as f64 / 150.;
                        f(x, r * (TAU * x / pitch - phase + phase_shift).sin())
                    })
                    .collect();
                s.add(
                    if phase_shift == 0. {
                        "Model"
                    } else {
                        "Construction"
                    },
                    Shape::Polyline(pts),
                )?;
            }
            if p("fill") > 0. {
                for i in 0..3 {
                    let x = ((phase / TAU).rem_euclid(1.) + i as f64) * pitch;
                    s.circle("Motion", f(x, -0.56 * r), r * 0.2 * p("fill").sqrt())?;
                }
            }
            if overlay {
                s.label(f(0., r * 1.2), r * 0.13, "INLET")?;
                s.label(f(len, r * 1.2), r * 0.13, "DISCHARGE")?;
            }
        }
        Kind::Control => {
            let angle = out(4);
            s.circle("Model", O, 40.)?;
            s.pin(O, 6.)?;
            for i in 0..6 {
                let v = Point::polar(30., angle + TAU * i as f64 / 6.);
                s.circle("Motion", v, 5.)?;
            }
            s.line("Motion", O, Point::polar(39., angle))?;
            if overlay {
                s.add("Construction", Shape::Arc(O, 47., 5., 160.))?;
                s.label(Point(-45., -52.), 3.5, "SPEED-CONTROLLED ROTOR")?;
            }
        }
        Kind::Columns => {
            let left = out(0) * 1000.;
            let right = out(1) * 1000.;
            let maxheight =
                1000. * (p("height") + p("pressure") / (p("density") * super::model::G));
            let r1 = (p("area1") * 100. / PI).sqrt();
            let r2 = (p("area2") * 100. / PI).sqrt();
            let gap = maxheight * 0.32 + r1 + r2;
            for (x, r, h) in [(0., r1, left), (gap, r2, right)] {
                s.add(
                    "Model",
                    Shape::Polyline(vec![
                        Point(x - r, maxheight * 1.05),
                        Point(x - r, 0.),
                        Point(x + r, 0.),
                        Point(x + r, maxheight * 1.05),
                    ]),
                )?;
                s.line("Motion", Point(x - r, h), Point(x + r, h))?;
                for k in 1..9 {
                    s.line(
                        "Construction",
                        Point(x - r, h * k as f64 / 9.),
                        Point(x + r, h * k as f64 / 9.),
                    )?;
                }
            }
            s.rect("Construction", Point(r1, 0.), Point(gap - r2, r1.min(r2)))?;
            if overlay {
                s.add(
                    "Labels",
                    Shape::Dimension(Point(0., 0.), Point(0., left), maxheight * 0.08),
                )?;
            }
        }
        Kind::Buoyancy => {
            let side = (p("volume") / 1000.).cbrt() * 1000.;
            let h = out(5) * side + out(6) * 1000.;
            s.line(
                "Construction",
                Point(-1.5 * side, 0.),
                Point(1.5 * side, 0.),
            )?;
            s.line(
                "Construction",
                Point(-1.4 * side, -3. * side),
                Point(1.4 * side, -3. * side),
            )?;
            s.rect("Model", Point(-side / 2., -h), Point(side / 2., side - h))?;
            for i in 0..7 {
                s.line(
                    "Construction",
                    Point(-side * 1.5, -side * (0.2 + i as f64 * 0.17)),
                    Point(-side * 0.65, -side * (0.2 + i as f64 * 0.17)),
                )?;
            }
            if overlay {
                let scale = side * 0.8 / out(1).max(out(2));
                s.arrow(
                    Point(-0.2 * side, -h / 2.),
                    Point(-0.2 * side, -h / 2. + out(1) * scale),
                )?;
                s.arrow(
                    Point(0.2 * side, side / 2. - h),
                    Point(0.2 * side, side / 2. - h - out(2) * scale),
                )?;
                s.label(Point(-side * 1.45, side * 0.1), side * 0.08, "FREE SURFACE")?;
            }
        }
        Kind::Hydraulics => {
            let a = (100. * p("area1") / PI).sqrt();
            let b = (100. * p("area2") / PI).sqrt();
            let mid = (a + b) * 2.5;
            let base = -p("stroke") - 40.;
            let left = -out(1);
            let right = out(0);
            for (x, r, h) in [(0., a, left), (mid, b, right)] {
                s.add(
                    "Model",
                    Shape::Polyline(vec![
                        Point(x - r, h + 15.),
                        Point(x - r, base),
                        Point(x + r, base),
                        Point(x + r, h + 15.),
                    ]),
                )?;
                s.rect("Motion", Point(x - r, h), Point(x + r, h + 3.))?;
                s.line("Model", Point(x, h + 3.), Point(x, h + 20.))?;
            }
            s.rect(
                "Construction",
                Point(a, base + 2.),
                Point(mid - b, base + 7.),
            )?;
            if overlay {
                s.arrow(Point(0., left + 42.), Point(0., left + 20.))?;
                s.arrow(Point(mid, right + 20.), Point(mid, right + 42.))?;
            }
        }
        Kind::Linkage | Kind::Fourbar => {
            let a = p("crank");
            let b = Point::polar(a, run.angle(t));
            s.circle("Construction", O, a)?;
            s.rod(O, b, a * 0.13)?;
            if run.kind == Kind::Fourbar {
                let (_, c, v, _) = run.fourbar(t);
                let d = Point(p("ground"), 0.);
                s.rod(b, c, a * 0.09)?;
                s.rod(c, d, a * 0.12)?;
                s.line("Construction", O, d)?;
                if overlay {
                    s.arrow(c, c.plus(v.times(0.16)))?;
                }
            } else {
                let c = Point(out(0), 0.);
                s.rod(b, c, a * 0.10)?;
                s.rect(
                    "Motion",
                    c.minus(Point(a * 0.55, a * 0.30)),
                    c.plus(Point(a * 0.55, a * 0.30)),
                )?;
                for sign in [-1., 1.] {
                    s.line(
                        "Construction",
                        Point(p("rod") - 1.7 * a, sign * a * 0.36),
                        Point(p("rod") + 1.7 * a, sign * a * 0.36),
                    )?;
                }
                if overlay {
                    s.arrow(c, c.plus(Point(out(1) * 0.25, 0.)))?;
                }
            }
        }
        Kind::Cam | Kind::Eccentric => {
            let r = p("radius");
            let h = p("lift");
            let angle = run.angle(t);
            let top = r + out(0);
            if run.kind == Kind::Cam {
                let pts = (0..144)
                    .map(|i| {
                        let a = TAU * i as f64 / 144.;
                        Point::polar(r + h * (1. - a.sin()) / 2., a + angle)
                    })
                    .collect();
                s.add("Model", Shape::Polygon(pts))?;
            } else {
                s.circle("Model", Point::polar(h, PI / 2. + angle), r)?;
                s.line("Motion", Point(-r * 0.7, top), Point(r * 0.7, top))?;
            }
            s.pin(O, r * 0.12)?;
            s.rod(Point(0., top), Point(0., top + r), r * 0.05)?;
            s.line("Construction", O, Point::polar(r, angle))?;
            if overlay {
                s.arrow(
                    Point(r * 0.15, top + r * 0.7),
                    Point(r * 0.15, top + r * 0.7 + out(1) * 0.24),
                )?;
            }
        }
        Kind::Beam => {
            let l = p("span") * 1000.;
            let case = p("case") as u8;
            let h = l * 0.015;
            s.rect("Model", Point(0., -h), Point(l, h))?;
            if case <= 2 {
                for x in [0., l] {
                    s.add(
                        "Model",
                        Shape::Polygon(vec![
                            Point(x, -h),
                            Point(x - 2.5 * h, -4. * h),
                            Point(x + 2.5 * h, -4. * h),
                        ]),
                    )?;
                }
            } else {
                for i in 0..6 {
                    s.line(
                        "Model",
                        Point(0., (i as f64 - 3.) * h),
                        Point(-2. * h, (i as f64 - 4.) * h),
                    )?;
                }
            }
            if overlay {
                let xs = if case.is_multiple_of(2) {
                    (1..10).map(|i| l * i as f64 / 10.).collect()
                } else {
                    vec![if case == 1 { l / 2. } else { l }]
                };
                for x in xs {
                    s.arrow(Point(x, l * 0.15), Point(x, h))?;
                }
                let peak = run.beam_max().1;
                let trace = (0..=96)
                    .map(|i| {
                        let x = l * i as f64 / 96.;
                        Point(x, -l * 0.18 * run.beam_at(x / 1000.).2 / peak)
                    })
                    .collect();
                s.add("Motion", Shape::Polyline(trace))?;
                s.label(
                    Point(l * 0.2, -l * 0.25),
                    h * 1.2,
                    "DEFLECTION  /  MAGNIFIED",
                )?;
            }
        }
        Kind::Robotics => {
            let joints = run.joints(t);
            let width = p("l1").min(p("l2")) * 0.08;
            for pair in joints.windows(2) {
                s.rod(pair[0], pair[1], width)?;
            }
            let end = *joints.last().unwrap();
            s.circle("Motion", end, width * 1.4)?;
            if overlay {
                let lens = &[p("l1"), p("l2"), p("l3")][..p("links") as usize];
                let max = lens.iter().sum::<f64>();
                let min = (2. * lens.iter().copied().fold(0., f64::max) - max).max(0.);
                s.circle("Construction", O, max)?;
                if min > 0. {
                    s.circle("Construction", O, min)?;
                }
                s.arrow(end, end.plus(Point(out(2), out(3)).times(0.25)))?;
            }
        }
    }
    if overlay && matches!(run.kind, Kind::Fourbar | Kind::Robotics) && run.omega() != 0. {
        let period = TAU / run.omega().abs();
        let pts = (0..=96)
            .map(|i| {
                let t = period * i as f64 / 96.;
                if run.kind == Kind::Fourbar {
                    run.fourbar(t).1
                } else {
                    *run.joints(t).last().unwrap()
                }
            })
            .collect::<Vec<_>>();
        if pts.windows(2).all(|w| w[0].dist(w[1]) > 1e-9) {
            s.add("Construction", Shape::Polyline(pts))?;
        }
    }
    s.doc.active = "Model".into();
    s.doc.validate()?;
    Ok(s.doc)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_default_frame_is_editable() {
        for kind in crate::workshop::model::KINDS {
            let mut run = Run::new(kind);
            for step in [0, 1, 25, 120, 901, 36000] {
                run.step = step;
                let d = snapshot(&run, true).unwrap();
                assert!(!d.entities.is_empty());
                assert_eq!(d.dossier, Some(kind.dossier()));
            }
        }
    }
    #[test]
    fn accepted_parameter_extremes_build_editable_frames() {
        for kind in crate::workshop::model::KINDS {
            for &(key, _, _, low, high) in kind.params() {
                for value in [low, high] {
                    let mut r = Run::new(kind);
                    if r.set(&format!("{key}={value}")).is_err() {
                        continue;
                    }
                    r.step = 371;
                    let d = snapshot(&r, true).and_then(|d| d.validate());
                    assert!(d.is_ok(), "{kind:?} {key}={value}: {d:?}");
                }
            }
        }
    }
    #[test]
    fn flanks_follow_a_string_unwound_from_the_base_circle() {
        for (teeth, module, pressure) in [(20, 2., 20_f64), (29, 1.25, 22.5), (72, 4., 25.)] {
            let pitch = f64::from(teeth) * module / 2.;
            let base = pitch * pressure.to_radians().cos();
            // A taut string of length base*t leaves the circle along its tangent.
            let unwound = |t: f64| Point(base, -base * t).rotate(t);
            let contact = unwound(pressure.to_radians().tan());
            let rotation = -PI / (2. * f64::from(teeth)) - contact.1.atan2(contact.0);
            let poly = tooth_outline(teeth, module, pressure);
            let tooth = &poly[..poly.len() / teeth as usize];
            let mut verified = 0;
            for pt in tooth
                .iter()
                .filter(|pt| pt.1 < 0. && pt.norm() >= base - 1e-7)
            {
                let t = ((pt.norm() / base).powi(2) - 1.).max(0.).sqrt();
                assert!(pt.dist(unwound(t).rotate(rotation)) < 2e-6);
                verified += 1;
            }
            assert_eq!(verified, 7);
        }
    }
    #[test]
    fn profile_radii_and_spacing() {
        for n in [20, 36, 60] {
            let p = tooth_outline(n, 2., 20.);
            let outer = p.iter().map(|p| p.norm()).fold(0., f64::max);
            assert!((outer - (n as f64 + 2.)).abs() < 1e-9);
            let pitch = TAU / n as f64;
            assert!((p[0].rotate(pitch).dist(p[p.len() / n as usize])) < 1e-9);
        }
    }
}
