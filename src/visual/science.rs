use super::{
    math::{Matrix, Q, V},
    mesh::{BLUE, BRASS, IVORY, Mesh, OLIVE, Scene},
    surface::{patch, sphere},
};
use crate::quantum::engine::{Circuit, Gate, Noise, State};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, TAU};
#[derive(Clone, Serialize, Deserialize)]
pub struct Quantum {
    pub circuit: Circuit,
    pub step: usize,
    pub wire: usize,
    pub noise: Noise,
    pub seed: u64,
}
fn point(s: &mut Scene, name: &str, pos: V, r: f64, col: [u8; 3]) {
    let id = s.add(name, sphere(20), col);
    s.objects[id].matrix = Matrix::trs(pos, Q::default(), V(r, r, r));
}
pub fn orbit(e: f64, mean: f64, inc: f64) -> (V, V) {
    let m = mean.rem_euclid(TAU);
    let mut lo = 0.;
    let mut hi = TAU;
    for _ in 0..54 {
        let x = (lo + hi) / 2.;
        if x - e * x.sin() < m {
            lo = x;
        } else {
            hi = x;
        }
    }
    let ea = (lo + hi) / 2.;
    let (y, x) = ea.sin_cos();
    let b = (1. - e * e).sqrt();
    let q = Q::axis(V(1., 0., 0.), inc);
    (
        q.rotate(V(x - e, b * y, 0.)),
        q.rotate(V(-y, b * x, 0.) * (1. / (1. - e * x))),
    )
}
pub fn dipole(s: &mut Scene, magnitude: f64) -> Result<String> {
    point(s, "Positive charge", V(-0.5, 0., 0.), 0.09, BRASS);
    point(s, "Negative charge", V(0.5, 0., 0.), 0.09, BLUE);
    for i in -3..=3 {
        for j in -2..=2 {
            let pos = V(i as f64 * 0.42, j as f64 * 0.42, 0.);
            if (pos - V(0.5, 0., 0.)).norm() < 0.15 || (pos - V(-0.5, 0., 0.)).norm() < 0.15 {
                continue;
            }
            let (e, _) = crate::electrical::field::dipole(pos, magnitude)?;
            arrow(s, &format!("Field {i} {j}"), pos, e.unit() * 0.2, OLIVE);
        }
    }
    Ok(format!(
        "Coulomb dipole ±{magnitude:.2} nC · separation 1 m · midpoint {:.3} N/C · arrows normalized",
        crate::electrical::field::dipole(V::default(), magnitude)?
            .0
            .norm()
    ))
}
pub fn astronomy(s: &mut Scene, e: f64, t: f64, incline: f64) -> String {
    let (pos, vel) = orbit(e, t, incline);
    point(s, "Central focus", V::default(), 0.09, BRASS);
    point(s, "Orbiting body", pos, 0.047, IVORY);
    let path = (0..=240)
        .map(|i| orbit(e, TAU * i as f64 / 240., incline).0)
        .collect();
    s.add("Kepler ellipse", Mesh::curve(path), BLUE);
    arrow(s, "Orbital velocity", pos, vel * 0.18, OLIVE);
    s.add("Radius vector", Mesh::curve(vec![V::default(), pos]), BRASS);
    format!(
        "E − e sin E = M   ·   e={e:.2}   i={:.0}°   r={:.3}   |v|={:.3}   ·   idealized a=μ=1",
        incline.to_degrees(),
        pos.norm(),
        vel.norm()
    )
}
fn arrow(s: &mut Scene, name: &str, p: V, v: V, col: [u8; 3]) {
    if v.norm() < 1e-10 {
        return;
    }
    let tip = p + v;
    let perp = v
        .unit()
        .cross(if v.2.abs() > 0.9 * v.norm() {
            V(1., 0., 0.)
        } else {
            V(0., 0., 1.)
        })
        .unit()
        * v.norm()
        * 0.07;
    s.add(
        name,
        Mesh::curve(vec![
            p,
            tip,
            tip - v * 0.18 + perp,
            tip,
            tip - v * 0.18 - perp,
        ]),
        col,
    );
}
fn vector(q: &Quantum, step: usize) -> Result<V> {
    let [x, y, z] = State::run(&q.circuit, step, q.seed, q.noise)?.bloch(q.wire);
    Ok(V(x, y, z))
}
pub fn bloch(s: &mut Scene, n: usize, a: f64, t: f64, source: Option<&Quantum>) -> Result<String> {
    let demo;
    let q = if let Some(q) = source {
        q
    } else {
        let mut c = Circuit::empty(1);
        c.append(Gate::Ry, &[0], a * PI / 2.);
        c.append(Gate::Rz, &[0], t + 0.7);
        demo = Quantum {
            circuit: c,
            step: 2,
            wire: 0,
            noise: Noise::Ideal,
            seed: 7,
        };
        &demo
    };
    q.circuit.validate()?;
    q.noise.validate()?;
    ensure!(
        q.wire < q.circuit.qubits && q.step <= q.circuit.ops.len(),
        "Invalid quantum prefix or wire"
    );
    let v = vector(q, q.step)?;
    for k in -2..=2 {
        let z = k as f64 / 3.;
        let r = (1. - z * z).sqrt();
        s.add(
            "Latitude",
            Mesh::curve(
                (0..=n)
                    .map(|i| {
                        let a = TAU * i as f64 / n as f64;
                        V(r * a.cos(), r * a.sin(), z)
                    })
                    .collect(),
            ),
            if k == 0 { BLUE } else { [80, 99, 100] },
        );
    }
    for k in 0..6 {
        let angle = PI * k as f64 / 6.;
        s.add(
            "Meridian",
            Mesh::curve(
                (0..=n)
                    .map(|i| {
                        let a = TAU * i as f64 / n as f64;
                        V(a.cos() * angle.cos(), a.cos() * angle.sin(), a.sin())
                    })
                    .collect(),
            ),
            [93, 108, 103],
        );
    }
    for axis in [V(1., 0., 0.), V(0., 1., 0.), V(0., 0., 1.)] {
        s.add(
            "Pauli basis",
            Mesh::curve(vec![-axis * 1.1, axis * 1.1]),
            OLIVE,
        );
    }
    arrow(s, "Bloch vector", V::default(), v, BRASS);
    point(s, "State", v, 0.054, BRASS);
    if source.is_none() {
        let mut traj = Vec::new();
        for i in 0..=32 {
            let mut c = q.clone();
            c.circuit.ops[1].angle *= i as f64 / 32.;
            traj.push(vector(&c, 2)?);
        }
        s.add("Rz trajectory", Mesh::curve(traj), IVORY);
    }
    Ok(format!(
        "q{}   ⟨X,Y,Z⟩ = ({:.3}, {:.3}, {:.3})   purity {:.3}   ·   {} local state",
        q.wire,
        v.0,
        v.1,
        v.2,
        (1. + v.dot(v)) / 2.,
        if q.circuit.qubits > 1 {
            "reduced"
        } else {
            "single-qubit"
        }
    ))
}
pub fn distribution(s: &mut Scene, parameter: f64) -> Result<String> {
    let mut circuit = Circuit::empty(2);
    circuit.append(Gate::Ry, &[0], parameter);
    circuit.append(Gate::Cx, &[0, 1], 0.);
    let state = State::run(&circuit, 3, 7, Noise::Ideal)?;
    for (i, amp) in state.amplitudes.iter().enumerate() {
        let p = amp.norm_sqr();
        let x = i as f64 - 1.5;
        let corners = super::surface::square(0.36, 0.3);
        let mesh = if p > 1e-14 {
            super::surface::prism(&corners, crate::geometry::Point(0., 0.), 0., 2. * p, 0.)
        } else {
            Mesh::curve(
                corners
                    .iter()
                    .chain(&corners[..1])
                    .map(|v| V(v.0, v.1, 0.))
                    .collect(),
            )
        };
        let id = s.add(
            &format!("|{i:02b}⟩   P={p:.4}"),
            mesh,
            if i == 0 { BRASS } else { BLUE },
        );
        s.objects[id].matrix = Matrix::trs(V(x, 0., 0.), Q::default(), V(1., 1., 1.));
    }
    Ok(format!(
        "Born probabilities   ·   RY({parameter:.2}) then CX   ·   00, 01, 10, 11   ·   bar height 2P"
    ))
}
pub fn field(s: &mut Scene, n: usize, a: f64) {
    let m = patch(n, n, false, false, |u, v| {
        let (x, y) = (2. * u - 1., 2. * v - 1.);
        V(x, y, 0.35 * a * (x * x - y * y))
    });
    let id = s.add("Potential surface", m, BLUE);
    s.objects[id].double_sided = true;
    for i in -2..=2 {
        for j in -2..=2 {
            let x = i as f64 / 2.5;
            let y = j as f64 / 2.5;
            arrow(
                s,
                "Gradient",
                V(x, y, 0.35 * a * (x * x - y * y) + 0.03),
                V(x, -y, 0.) * (0.15 * a),
                BRASS,
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orbital_invariants() {
        for e in [0., 0.4, 0.85] {
            for i in 0..32 {
                let (p, v) = orbit(e, i as f64, 0.7);
                assert!((v.dot(v) / 2. - 1. / p.norm() + 0.5).abs() < 1e-12);
                assert!((p.cross(v).norm() - (1. - e * e).sqrt()).abs() < 1e-12);
            }
            assert!((orbit(e, PI, 0.).0.norm() - 1. - e).abs() < 1e-12);
        }
    }
    #[test]
    fn reduced_bell() {
        let (c, _) = crate::quantum::engine::preset("bell").unwrap();
        let q = Quantum {
            step: c.ops.len(),
            circuit: c,
            seed: 7,
            wire: 0,
            noise: Noise::Ideal,
        };
        assert!(vector(&q, q.step).unwrap().norm() < 1e-12);
    }
}
