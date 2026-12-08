use super::{
    math::{Matrix, Q, V},
    mesh::{BLUE, BRASS, IVORY, Mesh, OLIVE, Scene},
    surface::{patch, prism, ring, sphere, square},
};
use crate::{
    cad::model::Shape,
    geometry::Point,
    workshop::{
        model::{Kind, Run},
        scene::snapshot,
    },
};
use anyhow::{Context, Result, bail};
use std::f64::consts::{PI, TAU};
const O: Point = Point(0., 0.);
fn place(s: &mut Scene, name: &str, m: Mesh, color: [u8; 3], position: V) -> usize {
    let id = s.add(name, m, color);
    s.objects[id].matrix = Matrix::trs(position, Q::default(), V(1., 1., 1.));
    id
}
fn block(x: f64, y: f64, z: f64) -> Mesh {
    prism(&square(x * 0.5, y * 0.5), O, 0., z, 0.)
}
fn wheel(r: f64, h: f64, bore: f64) -> Mesh {
    prism(&ring(48, r), O, 0., h, bore)
}
fn rod(s: &mut Scene, name: &str, a: V, b: V, r: f64, col: [u8; 3]) {
    let diff = b - a;
    if diff.norm() < 1e-10 {
        return;
    }
    let v = diff.unit();
    let axis = V(0., 0., 1.).cross(v);
    let q = if axis.norm() < 1e-10 {
        Q::axis(V(1., 0., 0.), if v.2 < 0. { PI } else { 0. })
    } else {
        Q::axis(axis, v.2.clamp(-1., 1.).acos())
    };
    let id = s.add(name, wheel(r, diff.norm(), 0.), col);
    s.objects[id].matrix = Matrix::trs(a, q, V(1., 1., 1.));
}
fn xy(p: Point, z: f64) -> V {
    V(p.0, p.1, z)
}
fn gears(s: &mut Scene, r: &Run, single: bool) -> Result<()> {
    let doc = snapshot(r, false)?;
    let mut gear = 0;
    for (i, e) in doc.entities.iter().enumerate() {
        let Shape::Polygon(points) = &e.shape else {
            continue;
        };
        let Shape::Circle(c, hub) = doc.entities.get(i + 1).context("Missing gear hub")?.shape
        else {
            bail!("Unexpected gear construction")
        };
        let rad = hub / 0.24;
        let thick = r.p("module") * 3.2;
        let z = if r.p("train") == 3. && gear >= 2 {
            thick * 1.15
        } else {
            0.
        };
        let scheme = if gear % 2 == 0 {
            BRASS
        } else {
            [158, 174, 167]
        };
        let pts = points.iter().map(|p| p.minus(c)).collect::<Vec<_>>();
        let id = place(
            s,
            [
                "Driver rim",
                "Driven rim",
                "Countershaft pinion",
                "Output rim",
            ][gear],
            prism(&pts, O, 0., thick, rad * 0.65),
            scheme,
            xy(c, z),
        );
        let child = |s: &mut Scene, name: &str, m: Mesh, col: [u8; 3], pos: V| {
            let k = place(s, name, m, col, pos);
            s.objects[k].parent = Some(id);
            k
        };
        child(
            s,
            "Keyed hub",
            wheel(rad * 0.30, thick * 1.26, hub * 0.48),
            scheme,
            V(0., 0., -thick * 0.12),
        );
        let phase = pts[0].angle();
        for j in 0..6 {
            let angle = phase + TAU * j as f64 / 6.;
            let k = child(
                s,
                "Radial web",
                block(rad * 0.47, rad * 0.12, thick * 0.68),
                scheme,
                V(0., 0., 0.),
            );
            s.objects[k].matrix = Matrix::trs(
                V(
                    rad * 0.475 * angle.cos(),
                    rad * 0.475 * angle.sin(),
                    thick * 0.16,
                ),
                Q::axis(V(0., 0., 1.), angle),
                V(1., 1., 1.),
            );
        }
        child(
            s,
            "Axle",
            wheel(hub * 0.46, thick * 2., 0.),
            BLUE,
            V(0., 0., -thick * 0.5),
        );
        gear += 1;
        if single {
            break;
        }
    }
    Ok(())
}
pub fn mechanism(s: &mut Scene, r: &Run, name: &str, n: usize, overlay: bool) -> Result<String> {
    r.validate()?;
    let time = r.time();
    let out = r.readings(time);
    let p = |k| r.p(k);
    match r.kind {
        Kind::Gears => gears(s, r, name == "gear")?,
        Kind::Screw => {
            let radius = p("diameter") * 500.;
            let shaft = p("shaft") * 500.;
            let pitch = p("pitch") * 1000.;
            let len = pitch * 3.;
            let angle = r.angle(time);
            let orient = Q::axis(V(0., 1., 0.), PI / 2. - p("incline").to_radians());
            let base = s.add("Spindle", wheel(shaft, len, 0.), BLUE);
            s.objects[base].matrix = Matrix::trs(V::default(), orient, V(1., 1., 1.));
            let m = patch(n * 3, 6, false, false, |u, v| {
                let a = TAU * 3. * u - angle;
                let rr = shaft + (radius - shaft) * v;
                V(rr * a.cos(), rr * a.sin(), len * u)
            });
            let id = s.add("Helical flight", m, BRASS);
            s.objects[id].double_sided = true;
            s.objects[id].parent = Some(base);
        }
        Kind::Linkage | Kind::Fourbar | Kind::Robotics => {
            let points = if r.kind == Kind::Robotics {
                r.joints(time)
            } else {
                let b = Point::polar(p("crank"), r.angle(time));
                if r.kind == Kind::Fourbar {
                    vec![O, b, r.fourbar(time).1, Point(p("ground"), 0.)]
                } else {
                    vec![O, b, Point(out[0].value, 0.)]
                }
            };
            let span = points[0].dist(points[1]);
            for (i, ab) in points.windows(2).enumerate() {
                let z = i as f64 * span * 0.10;
                let width = span * 0.14;
                let d = ab[1].minus(ab[0]);
                let center = ab[0].plus(ab[1]).times(0.5);
                let id = place(
                    s,
                    "Link",
                    block(d.norm(), width, span * 0.1),
                    if i % 2 == 0 { BRASS } else { IVORY },
                    xy(center, z),
                );
                s.objects[id].matrix = Matrix::trs(
                    xy(center, z),
                    Q::axis(V(0., 0., 1.), d.angle()),
                    V(1., 1., 1.),
                );
            }
            for &p in &points {
                place(
                    s,
                    "Pivot",
                    wheel(span * 0.12, span * 0.42, span * 0.043),
                    BLUE,
                    xy(p, -span * 0.03),
                );
            }
            if r.kind == Kind::Linkage {
                place(
                    s,
                    "Crosshead",
                    block(span * 1.1, span * 0.6, span * 0.33),
                    OLIVE,
                    xy(points[2], -span * 0.11),
                );
            }
            if overlay {
                let path = Mesh::curve(
                    (0..=96)
                        .map(|i| {
                            let t = i as f64 / 96.
                                * if r.omega().abs() > 1e-8 {
                                    TAU / r.omega().abs()
                                } else {
                                    1.
                                };
                            let v = match r.kind {
                                Kind::Fourbar => r.fourbar(t).1,
                                Kind::Robotics => *r.joints(t).last().unwrap(),
                                _ => Point(r.readings(t)[0].value, 0.),
                            };
                            xy(v, -span * 0.12)
                        })
                        .collect(),
                );
                s.add("Solved trajectory", path, BLUE);
            }
        }
        Kind::Hydraulics => {
            let small = (100. * p("area1") / PI).sqrt();
            let large = (100. * p("area2") / PI).sqrt();
            let gap = (small + large) * 2.5;
            let base = -p("stroke") - 40.;
            for (x, rr, h) in [(0., small, -out[1].value), (gap, large, out[0].value)] {
                place(
                    s,
                    "Barrel section",
                    wheel(rr * 1.15, -base - 3., rr),
                    OLIVE,
                    V(x, 0., base),
                );
                place(
                    s,
                    "Piston crown",
                    wheel(rr * 0.97, 3., 0.),
                    BRASS,
                    V(x, 0., h),
                );
                place(
                    s,
                    "Piston rod",
                    wheel(rr * 0.27, 22., 0.),
                    IVORY,
                    V(x, 0., h + 3.),
                );
            }
            rod(
                s,
                "Pressure line",
                V(0., 0., base + 2.),
                V(gap, 0., base + 2.),
                small * 0.5,
                BLUE,
            );
        }
        Kind::Lever | Kind::Pulley => {
            for e in snapshot(r, overlay)?.entities {
                let color = if e.layer == "Motion" { BRASS } else { IVORY };
                match e.shape {
                    Shape::Rectangle(a, b) => {
                        let span = b.minus(a);
                        place(
                            s,
                            "Beam or block",
                            block(
                                span.0.abs(),
                                span.1.abs(),
                                if r.kind == Kind::Lever { 40. } else { 10. },
                            ),
                            color,
                            xy(a.plus(b).times(0.5), 0.),
                        );
                    }
                    Shape::Circle(c, rad) if e.layer != "Construction" => {
                        place(
                            s,
                            "Sheave or pin",
                            wheel(rad, 8., rad * 0.23),
                            color,
                            xy(c, 2.),
                        );
                    }
                    Shape::Line(a, b) => rod(
                        s,
                        if e.layer == "Motion" {
                            "Load path"
                        } else {
                            "Support"
                        },
                        xy(a, 4.),
                        xy(b, 4.),
                        if r.kind == Kind::Lever { 3. } else { 1.3 },
                        color,
                    ),
                    Shape::Polygon(points) => {
                        let center = points
                            .iter()
                            .fold(O, |a, b| a.plus(*b))
                            .times(1. / points.len() as f64);
                        let pts = super::surface::convex_profile(points)?;
                        s.add("Fulcrum", prism(&pts, center, 0., 48., 0.), OLIVE);
                    }
                    _ => {}
                }
            }
        }
        _ => bail!("This workshop experiment has no 3D assembly"),
    }
    let value = &out[0];
    Ok(format!(
        "{}   ·   t = {:.2} s   ·   {} {:.3} {}",
        r.kind.theory().0,
        time,
        value.name,
        value.value,
        value.unit
    ))
}
fn column(s: &mut Scene, x: f64, y: f64, h: f64, n: usize) {
    let radius = h * 0.12;
    let id = place(
        s,
        "Plinth",
        block(radius * 2.6, radius * 2.6, h * 0.07),
        IVORY,
        V(x, y, 0.),
    );
    let m = patch(n.max(80), 8, true, false, |u, v| {
        let a = TAU * u;
        let r = radius * (1. - 0.18 * v) * (0.965 + 0.035 * (20. * a).cos());
        V(r * a.cos(), r * a.sin(), h * (0.07 + 0.85 * v))
    });
    let shaft = s.add("Fluted shaft", m, IVORY);
    s.objects[shaft].parent = Some(id);
    let cap = place(
        s,
        "Capital",
        block(radius * 2.6, radius * 2.6, h * 0.08),
        IVORY,
        V(0., 0., h * 0.92),
    );
    s.objects[cap].parent = Some(id);
}
pub fn mos_section(s: &mut Scene, lift: f64) -> String {
    place(s, "P-type body", block(6., 3., 1.1), OLIVE, V(0., 0., -1.1));
    for (x, name) in [(-1.9, "Source diffusion"), (1.9, "Drain diffusion")] {
        place(s, name, block(1.6, 3., 0.3), BLUE, V(x, 0., 0.));
        place(
            s,
            if x < 0. {
                "Source contact"
            } else {
                "Drain contact"
            },
            block(0.7, 1.8, 0.18),
            IVORY,
            V(x, 0., 0.3),
        );
    }
    place(
        s,
        "Channel region",
        block(2.2, 3., 0.3),
        [114, 142, 109],
        V(0., 0., 0.),
    );
    place(
        s,
        "Insulating oxide",
        block(2.5, 2.9, 0.12),
        IVORY,
        V(0., 0., 0.3 + (lift - 1.).max(0.) * 0.4),
    );
    place(
        s,
        "Gate electrode",
        block(2.45, 2.85, 0.32),
        BRASS,
        V(0., 0., 0.42 + (lift - 1.).max(0.) * 1.1),
    );
    "Conceptual nMOS cross-section · colours identify materials · dimensions exaggerated · [ ] layer separation".into()
}
pub fn historic(s: &mut Scene, name: &str, n: usize, a: f64) -> Result<String> {
    match name {
        "column" => column(s, 0., 0., 4. * a, n),
        "temple" => {
            let h = 2.4 * a;
            place(s, "Stylobate", block(8., 4., 0.2), OLIVE, V(0., 0., -0.2));
            for x in [-3., -1., 1., 3.] {
                for y in [-1.4, 1.4] {
                    column(s, x, y, h, n);
                }
            }
            place(s, "Architrave", block(7.5, 3.7, 0.3), BRASS, V(0., 0., h));
            let section = vec![Point(-1.87, 0.), Point(1.87, 0.), Point(0., 0.8)];
            let roof = s.add(
                "Pediment and roof",
                prism(&section, Point(0., 0.25), 0., 7.6, 0.),
                IVORY,
            );
            let q = Q::axis(V(1., 1., 1.), TAU / 3.);
            s.objects[roof].matrix = Matrix::trs(V(-3.8, 0., h + 0.3), q, V(1., 1., 1.));
        }
        "sphere-cylinder" => {
            s.add("Inscribed sphere", sphere(n), BRASS);
            for z in [-1., 1.] {
                s.add(
                    "Cylinder rim",
                    Mesh::curve(
                        (0..=n)
                            .map(|i| {
                                let t = TAU * i as f64 / n as f64;
                                V(t.cos(), t.sin(), z)
                            })
                            .collect(),
                    ),
                    BLUE,
                );
            }
            for i in 0..12 {
                let t = TAU * i as f64 / 12.;
                s.add(
                    "Generator",
                    Mesh::curve(vec![V(t.cos(), t.sin(), -1.), V(t.cos(), t.sin(), 1.)]),
                    BLUE,
                );
            }
            for o in &mut s.objects {
                o.matrix = Matrix::trs(V::default(), Q::default(), V(a, a, a));
            }
            return Ok(format!(
                "V sphere / V circumscribing cylinder = 2/3   ·   radius {a:.2}"
            ));
        }
        _ => bail!("Unknown reconstruction"),
    }
    Ok("Educational reconstruction  ·  idealized proportions in model units  ·  classical architecture".into())
}
