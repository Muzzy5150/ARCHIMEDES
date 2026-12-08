use super::{math::V, mesh::Mesh};
use crate::geometry::Point;
use anyhow::{Result, ensure};
use std::f64::consts::{PI, TAU};

/// A sampled parametric patch with optional periodic boundaries and sparse isoparametric rulings.
pub fn patch(n: usize, m: usize, wrap_u: bool, wrap_v: bool, f: impl Fn(f64, f64) -> V) -> Mesh {
    let nu = n + usize::from(!wrap_u);
    let nv = m + usize::from(!wrap_v);
    let mut mesh = Mesh::default();
    for j in 0..nv {
        for i in 0..nu {
            mesh.vertices
                .push(f(i as f64 / n as f64, j as f64 / m as f64));
        }
    }
    let at = |i: usize, j: usize| (j % nv) * nu + i % nu;
    for j in 0..m {
        for i in 0..n {
            let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
            for face in [[a, b, c], [a, c, d]] {
                let [x, y, z] = face.map(|k| mesh.vertices[k]);
                if (y - x).cross(z - x).norm() > 1e-13 * (z - x).norm().max((y - x).norm()).powi(2)
                {
                    mesh.faces.push(face);
                }
            }
            if j % (m / 10).max(1) == 0 {
                mesh.lines.push([a, b]);
            }
            if i % (n / 16).max(1) == 0 {
                mesh.lines.push([a, d]);
            }
            if !wrap_u && i + 1 == n {
                mesh.lines.push([b, c]);
            }
            if !wrap_v && j + 1 == m {
                mesh.lines.push([d, c]);
            }
        }
    }
    mesh
}
pub fn torus(n: usize, r: f64) -> Mesh {
    patch(n, n / 2, true, true, |u, v| {
        let (s, c) = (TAU * u).sin_cos();
        let (y, x) = (TAU * v).sin_cos();
        V((1. + r * x) * c, (1. + r * x) * s, r * y)
    })
}
pub fn sphere(n: usize) -> Mesh {
    patch(n, n / 2, true, false, |u, v| {
        let (s, c) = (TAU * u).sin_cos();
        let (z, r) = (PI * (v - 0.5)).sin_cos();
        let r = if v == 0. || v == 1. { 0. } else { r };
        V(r * c, r * s, z)
    })
}
pub fn ring(n: usize, r: f64) -> Vec<Point> {
    (0..n)
        .map(|i| Point::polar(r, TAU * i as f64 / n as f64))
        .collect()
}
pub fn square(x: f64, y: f64) -> Vec<Point> {
    vec![Point(-x, -y), Point(x, -y), Point(x, y), Point(-x, y)]
}
/// Extrude a counterclockwise boundary, using a validated interior fan or a coaxial bore.
pub fn prism(points: &[Point], center: Point, base: f64, depth: f64, bore: f64) -> Mesh {
    let n = points.len();
    let mut mesh = Mesh::default();
    for z in [base, base + depth] {
        for p in points {
            mesh.vertices.push(V(p.0, p.1, z));
        }
    }
    if bore > 0. {
        for z in [base, base + depth] {
            for p in points {
                let t = center.plus(p.minus(center).unit().times(bore));
                mesh.vertices.push(V(t.0, t.1, z));
            }
        }
    } else {
        for z in [base, base + depth] {
            mesh.vertices.push(V(center.0, center.1, z));
        }
    }
    for i in 0..n {
        let j = (i + 1) % n;
        mesh.faces.extend([[i, j, n + j], [i, n + j, n + i]]);
        mesh.lines.extend([[i, j], [n + i, n + j]]);
        if n <= 8 || i % (n / 12).max(1) == 0 {
            mesh.lines.push([i, i + n]);
        }
        if bore > 0. {
            let a = 2 * n + i;
            let b = 2 * n + j;
            mesh.faces.extend([
                [i, a, b],
                [i, b, j],
                [n + i, n + j, n + b],
                [n + i, n + b, n + a],
                [a, n + b, b],
                [a, n + a, n + b],
            ]);
            mesh.lines.push([n + a, n + b]);
        } else {
            mesh.faces
                .extend([[2 * n, j, i], [2 * n + 1, n + i, n + j]]);
        }
    }
    if bore > 0. {
        // Adjacent involute flank and root vertices can share one polar angle.
        // Their projections coincide on the bore, giving this sector zero cap area.
        mesh.faces.retain(|face| {
            let [a, b, c] = face.map(|i| mesh.vertices[i]);
            let u = b - a;
            let v = c - a;
            u.cross(v).norm() > 1e-12 * u.norm().max(v.norm()).powi(2)
        });
    }
    mesh
}
pub fn convex_profile(mut points: Vec<Point>) -> Result<Vec<Point>> {
    if points.len() > 1 && points.first() == points.last() {
        points.pop();
    }
    ensure!(
        (3..=512).contains(&points.len()),
        "Profile requires 3–512 boundary points"
    );
    let n = points.len();
    let mut sense = 0.;
    for i in 0..n {
        let a = points[i];
        let b = points[(i + 1) % n];
        let d = b.minus(a);
        ensure!(d.norm() > 0., "Duplicate profile point");
        for (k, p) in points.iter().enumerate() {
            if k == i || k == (i + 1) % n {
                continue;
            }
            let v = p.minus(a);
            let c = d.cross(v);
            ensure!(
                c.abs() > 1e-12 * d.norm() * v.norm(),
                "Collinear or repeated profile vertex"
            );
            if sense == 0. {
                sense = c.signum();
            }
            ensure!(
                c.signum() == sense,
                "Expected a strictly convex simple profile"
            );
        }
    }
    if sense < 0. {
        points.reverse();
    }
    Ok(points)
}
pub fn surface(name: &str, n: usize, a: f64) -> Option<(&'static str, Mesh)> {
    let result = match name {
        "torus" => ("x=(1+r cos v) cos u; z=r sin v", torus(n, 0.28 * a)),
        "sphere" => (
            "x² + y² + z² = R²",
            patch(n, n / 2, true, false, |u, v| {
                let (s, c) = (TAU * u).sin_cos();
                let (z, r) = (PI * (v - 0.5)).sin_cos();
                let r = if v == 0. || v == 1. { 0. } else { r };
                V(r * c, r * s, z) * a
            }),
        ),
        "mobius" => (
            "r(u,v)=((1+v cos(u/2)) cos u, (1+v cos(u/2)) sin u, v sin(u/2))",
            patch(n, n / 2, false, false, |u, v| {
                let t = TAU * u;
                let v = (v - 0.5) * 0.75 * a;
                V(
                    (1. + v * (t / 2.).cos()) * t.cos(),
                    (1. + v * (t / 2.).cos()) * t.sin(),
                    v * (t / 2.).sin(),
                )
            }),
        ),
        "helix" | "spiral" => (
            "θ=6πu; z=2au−a",
            Mesh::curve(
                (0..=n * 4)
                    .map(|i| {
                        let u = i as f64 / (n * 4) as f64;
                        let t = 3. * TAU * u;
                        let r = if name == "helix" { 1. } else { u };
                        V(r * t.cos(), r * t.sin(), a * (2. * u - 1.))
                    })
                    .collect(),
            ),
        ),
        "revolution" => (
            "r=0.45+0.35z²; θ ∈ [0,2π)",
            patch(n, n / 2, true, false, |u, v| {
                let z = (2. * v - 1.) * a;
                let r = 0.45 + 0.35 * z * z;
                V(r * (u * TAU).cos(), r * (u * TAU).sin(), z)
            }),
        ),
        "paraboloid" | "saddle" | "gaussian" | "sinusoid" | "plane" | "oscillator"
        | "interference" | "orbital" => {
            let eq = match name {
                "paraboloid" => "z=a(x²+y²)",
                "saddle" => "z=a(x²−y²)",
                "gaussian" => "z=a exp(−3r²)",
                "sinusoid" => "z=a sin(πx) cos(πy)",
                "oscillator" => "|ψ₀(x,y)|² = a exp(−a r²)/π",
                "interference" => "I ∝ cos²(πax) exp(−r²)",
                "orbital" => "2pₓ slice · ρ=x² exp(−r)/(32π) · a₀=1 · display height 500ρ",
                _ => "z=0",
            };
            (
                eq,
                patch(n, n, false, false, |u, v| {
                    let x = 2. * u - 1.;
                    let y = 2. * v - 1.;
                    let r = x * x + y * y;
                    let z = match name {
                        "paraboloid" => a * r,
                        "saddle" => a * (x * x - y * y),
                        "gaussian" => a * (-3. * r).exp(),
                        "sinusoid" => a * (PI * x).sin() * (PI * y).cos(),
                        "oscillator" => a * (-a * r).exp() / PI,
                        "interference" => (PI * a * x).cos().powi(2) * (-r).exp(),
                        "orbital" => {
                            let xx = x * 5. * a;
                            xx * xx * (-5. * a * r.sqrt()).exp() / (32. * PI)
                        }
                        _ => 0.,
                    };
                    if name == "orbital" {
                        V(5. * a * x, 5. * a * y, 500. * z)
                    } else if name == "plane" {
                        V(a * x, a * y, z)
                    } else {
                        V(x, y, z)
                    }
                }),
            )
        }
        "cube" | "prism" => (
            "Rectangular prism · half-width 1",
            prism(
                &square(1., if name == "cube" { 1. } else { 0.65 }),
                Point(0., 0.),
                -a,
                2. * a,
                0.,
            ),
        ),
        "cylinder" => (
            "r=1; height=2a",
            prism(&ring(n, 1.), Point(0., 0.), -a, 2. * a, 0.),
        ),
        "pyramid" | "cone" => ("Linear taper to one apex", {
            let pts = if name == "cone" {
                ring(n, 1.)
            } else {
                square(1., 1.)
            };
            let mut m = Mesh::default();
            let l = pts.len();
            for p in pts {
                m.vertices.push(V(p.0, p.1, -a));
            }
            m.vertices.extend([V(0., 0., a), V(0., 0., -a)]);
            for i in 0..l {
                let j = (i + 1) % l;
                m.faces.extend([[i, j, l], [j, i, l + 1]]);
                m.lines.push([i, j]);
                if l <= 8 || i % 4 == 0 {
                    m.lines.push([i, l]);
                }
            }
            m
        }),
        _ => return None,
    };
    Some(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn analytical_surfaces() {
        for key in [
            "cube",
            "pyramid",
            "cone",
            "sphere",
            "torus",
            "mobius",
            "spiral",
            "orbital",
            "saddle",
            "gaussian",
            "revolution",
        ] {
            let (_, m) = surface(key, 32, 1.).unwrap();
            m.validate().unwrap();
            if key == "torus" {
                for v in m.vertices {
                    assert!(
                        ((v.0.hypot(v.1) - 1.).powi(2) + v.2 * v.2 - 0.28_f64.powi(2)).abs()
                            < 1e-12
                    );
                }
            }
        }
    }
    #[test]
    fn prism_volume() {
        let m = prism(&square(2., 3.), Point(0., 0.), 0., 5., 0.);
        let vol: f64 = m
            .faces
            .iter()
            .map(|f| {
                let [a, b, c] = f.map(|i| m.vertices[i]);
                a.dot(b.cross(c)) / 6.
            })
            .sum();
        assert!((vol - 120.).abs() < 1e-12);
        assert!(
            convex_profile(vec![
                Point(0., 0.),
                Point(1., 1.),
                Point(0., 1.),
                Point(1., 0.)
            ])
            .is_err()
        );
    }
}
