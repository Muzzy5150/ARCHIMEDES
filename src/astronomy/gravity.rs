//! Newtonian point masses in km, seconds and gravitational parameters (km³/s²).
use super::{
    data::{AU, NAMES, mean_radius, query},
    physics::{EARTH, MOON, SUN},
};
use crate::visual::math::V;
use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Particle {
    pub name: String,
    pub mu: f64,
    pub radius_km: f64,
    pub position_km: V,
    pub velocity_km_s: V,
}
pub const PRESETS: [&str; 5] = ["earth-moon", "binary", "restricted", "inner", "three-body"];
pub fn initial(preset: &str, jd: f64) -> Result<Vec<Particle>> {
    let from = |i, mu| -> Result<_> {
        let v = query(i, jd)?;
        Ok(Particle {
            name: NAMES[i].into(),
            mu,
            radius_km: mean_radius(i),
            position_km: v.position_km,
            velocity_km_s: v.velocity_km_s,
        })
    };
    let mut bodies = match preset {
        "earth-moon" | "restricted" => vec![from(3, EARTH)?, from(4, MOON)?],
        "inner" => vec![
            from(0, SUN)?,
            from(1, 22031.86855)?,
            from(2, 324858.592)?,
            from(3, EARTH)?,
            from(5, 42828.3758)?,
        ],
        "binary" | "three-body" => {
            let a = AU * 0.5;
            let v = (SUN / (4. * a)).sqrt();
            [-1., 1.]
                .map(|sign| Particle {
                    name: if sign < 0. { "Primary" } else { "Companion" }.into(),
                    mu: SUN,
                    radius_km: 695700.,
                    position_km: V(a * sign, 0., 0.),
                    velocity_km_s: V(0., v * sign, 0.),
                })
                .to_vec()
        }
        _ => bail!("Unknown gravitational scenario"),
    };
    if preset == "restricted" {
        let r = bodies[1].position_km - bodies[0].position_km;
        let v = bodies[1].velocity_km_s - bodies[0].velocity_km_s;
        bodies.push(Particle {
            name: "Test particle".into(),
            mu: 0.,
            radius_km: 0.,
            position_km: bodies[0].position_km + r * 0.65,
            velocity_km_s: bodies[0].velocity_km_s + v * 1.3,
        });
    }
    if preset == "three-body" {
        bodies.push(Particle {
            name: "Third star".into(),
            mu: SUN * 0.3,
            radius_km: 350000.,
            position_km: V(AU * 0.1, AU * 0.78, 0.),
            velocity_km_s: V(-18., -3., 1.),
        })
    }
    Ok(bodies)
}
pub struct Outcome {
    pub bodies: Vec<Particle>,
    pub trails: Vec<Vec<V>>,
    pub energy: f64,
    pub angular: f64,
    pub momentum: f64,
}
fn totals(b: &[Particle]) -> (f64, V, V) {
    let (mut e, mut h, mut p) = (0., V::default(), V::default());
    for (i, a) in b.iter().enumerate() {
        e += a.mu * a.velocity_km_s.dot(a.velocity_km_s) / 2.;
        h = h + a.position_km.cross(a.velocity_km_s) * a.mu;
        p = p + a.velocity_km_s * a.mu;
        for other in &b[i + 1..] {
            e -= a.mu * other.mu / (other.position_km - a.position_km).norm()
        }
    }
    (e, h, p)
}
fn acceleration(b: &[Particle], dt: f64) -> Result<[V; 8]> {
    let mut acc = [V::default(); 8];
    for (i, a) in b.iter().enumerate() {
        for (j, c) in b.iter().enumerate().skip(i + 1) {
            let d = c.position_km - a.position_km;
            let r = d.norm();
            ensure!(
                r > (a.radius_km + c.radius_km).max(0.001),
                "Surface encounter; shorten the integration"
            );
            ensure!(
                dt * (a.mu + c.mu).sqrt() < 0.1 * r.powf(1.5)
                    && dt * (c.velocity_km_s - a.velocity_km_s).norm() < 0.2 * r,
                "Close encounter under-resolved; reduce dt"
            );
            let k = d * (1. / r.powi(3));
            acc[i] = acc[i] + k * c.mu;
            acc[j] = acc[j] - k * a.mu;
        }
    }
    Ok(acc)
}
pub fn solve(mut b: Vec<Particle>, steps: u32, dt: f64) -> Result<Outcome> {
    ensure!(
        (2..=8).contains(&b.len()) && steps <= 4096 && (1.0..=3600.).contains(&dt),
        "Use 2–8 bodies and up to 4096 steps of 1–3600 s"
    );
    for p in &b {
        ensure!(
            !p.name.is_empty()
                && p.name.len() <= 40
                && p.name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || " -".contains(c))
                && (0.0..=1e13).contains(&p.mu)
                && (0.0..=1e7).contains(&p.radius_km)
                && p.position_km.valid()
                && p.velocity_km_s.norm() < 1e4,
            "Invalid body name, mass, radius or state"
        );
    }
    let total = b.iter().map(|a| a.mu).sum::<f64>();
    ensure!(total > 0., "System needs positive mass");
    let cm = |get: fn(&Particle) -> V| {
        b.iter()
            .fold(V::default(), |p, a| p + get(a) * (a.mu / total))
    };
    let origin = cm(|a| a.position_km);
    let speed = cm(|a| a.velocity_km_s);
    for a in &mut b {
        a.position_km = a.position_km - origin;
        a.velocity_km_s = a.velocity_km_s - speed;
    }
    let mut force = acceleration(&b, dt)?;
    let start = totals(&b);
    let mut trails: Vec<_> = b.iter().map(|a| vec![a.position_km]).collect();
    let stride = steps.div_ceil(180).max(1);
    for i in 1..=steps {
        for (j, a) in b.iter_mut().enumerate() {
            a.velocity_km_s = a.velocity_km_s + force[j] * (0.5 * dt);
            a.position_km = a.position_km + a.velocity_km_s * dt;
        }
        force = acceleration(&b, dt)?;
        for (j, a) in b.iter_mut().enumerate() {
            a.velocity_km_s = a.velocity_km_s + force[j] * (0.5 * dt);
            if i % stride == 0 || i == steps {
                trails[j].push(a.position_km);
            }
        }
    }
    let end = totals(&b);
    // Normalize by total kinetic and unsigned angular contributions if either invariant vanishes.
    let ek = b
        .iter()
        .map(|p| p.mu * p.velocity_km_s.norm().powi(2) / 2.)
        .sum::<f64>();
    let hk = b
        .iter()
        .map(|p| p.mu * p.position_km.cross(p.velocity_km_s).norm())
        .sum::<f64>();
    Ok(Outcome {
        energy: (end.0 - start.0) / start.0.abs().max(ek * 1e-14).max(1e-30),
        angular: (end.1 - start.1).norm() / start.1.norm().max(hk * 1e-14).max(1e-30),
        momentum: (end.2 - start.2).norm() / total,
        bodies: b,
        trails,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets() {
        for k in PRESETS {
            let g = solve(initial(k, 2461380.).unwrap(), 100, 300.).unwrap();
            assert!(g.energy.abs() < 1e-5 && g.angular < 1e-10 && g.momentum < 1e-11)
        }
    }
    #[test]
    fn singular() {
        let mut b = initial("binary", 2461380.).unwrap();
        b[0].position_km = b[1].position_km;
        assert!(solve(b, 0, 1.).is_err());
    }
}
