use super::data::{DAY, State};
use crate::visual::math::{Q, V};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, TAU};
pub const EARTH: f64 = 398600.435507;
pub const MOON: f64 = 4902.800118;
pub const SUN: f64 = 132712440041.27942;

#[derive(Clone, Serialize, Deserialize)]
pub struct Elements {
    pub periapsis_km: f64,
    pub e: f64,
    pub inclination: f64,
    pub node: f64,
    pub argument: f64,
    pub anomaly: f64,
}
impl Default for Elements {
    fn default() -> Self {
        Self {
            periapsis_km: 7500.,
            e: 0.38,
            inclination: 23.,
            node: 15.,
            argument: 30.,
            anomaly: 35.,
        }
    }
}
impl Elements {
    pub fn valid(&self) -> Result<()> {
        ensure!(
            (6400.0..=1e7).contains(&self.periapsis_km)
                && (0.0..=3.).contains(&self.e)
                && [self.inclination, self.node, self.argument, self.anomaly]
                    .iter()
                    .all(|n| (-360.0..=360.).contains(n)),
            "Invalid Earth conic parameters"
        );
        ensure!(
            1. + self.e * self.anomaly.to_radians().cos() > 0.01,
            "Anomaly lies beyond this conic branch"
        );
        Ok(())
    }
    pub fn state(&self, nu: f64) -> State {
        let (s, c) = nu.sin_cos();
        let p = self.periapsis_km * (1. + self.e);
        let r = p / (1. + self.e * c);
        let z = V(0., 0., 1.);
        let q = Q::axis(z, self.argument.to_radians())
            .then(Q::axis(V(1., 0., 0.), self.inclination.to_radians()))
            .then(Q::axis(z, self.node.to_radians()));
        State {
            position_km: q.rotate(V(r * c, r * s, 0.)),
            velocity_km_s: q.rotate(V(-s, self.e + c, 0.) * (EARTH / p).sqrt()),
        }
    }
    /// Canonicalize circular or equatorial singularities by choosing zero argument or node.
    pub fn from_state(s: State) -> Result<Self> {
        let r = s.position_km;
        let v = s.velocity_km_s;
        ensure!(
            r.valid() && v.valid() && r.norm() > 0.,
            "Invalid Cartesian state"
        );
        let (h, ev, _) = invariants(s, EARTH);
        let hn = h.norm();
        ensure!(hn > 1e-10, "Radial trajectory has no orbital plane");
        let e = ev.norm();
        let normal = h.unit();
        let node = V(-normal.1, normal.0, 0.);
        let base = if node.norm() > 1e-12 {
            node.unit()
        } else {
            V(1., 0., 0.)
        };
        let apsis = if e > 1e-12 { ev.unit() } else { base };
        let angle = |a: V, b: V| a.cross(b).dot(normal).atan2(a.dot(b)).to_degrees();
        let el = Self {
            periapsis_km: hn * hn / (EARTH * (1. + e)),
            e: if e < 1e-12 { 0. } else { e },
            inclination: normal.0.hypot(normal.1).atan2(normal.2).to_degrees(),
            node: base.1.atan2(base.0).to_degrees(),
            argument: angle(base, apsis),
            anomaly: angle(apsis, r.unit()),
        };
        el.valid()?;
        Ok(el)
    }
    pub fn advance(&mut self, seconds: f64) -> Result<()> {
        ensure!(self.e < 1., "Open conics use manual true anomaly");
        let e = self.e;
        let nu = self.anomaly.to_radians();
        let eccentric = ((1. - e * e).sqrt() * nu.sin()).atan2(e + nu.cos());
        let a = self.periapsis_km / (1. - e);
        let m = (eccentric - e * eccentric.sin() + seconds * (EARTH / a.powi(3)).sqrt() + PI)
            .rem_euclid(TAU)
            - PI;
        let (mut lo, mut hi) = (-PI, PI);
        for _ in 0..54 {
            let x = (lo + hi) * 0.5;
            if x - e * x.sin() < m { lo = x } else { hi = x }
        }
        let x = (lo + hi) * 0.5;
        self.anomaly = ((1. - e * e).sqrt() * x.sin())
            .atan2(x.cos() - e)
            .to_degrees();
        Ok(())
    }
}
pub fn invariants(s: State, mu: f64) -> (V, V, f64) {
    let r = s.position_km;
    let v = s.velocity_km_s;
    let h = r.cross(v);
    (
        h,
        v.cross(h) * (1. / mu) - r.unit(),
        0.5 * v.dot(v) - mu / r.norm(),
    )
}
pub fn gamma(beta: f64) -> Result<f64> {
    ensure!((0.0..1.).contains(&beta), "Speed must satisfy 0 ≤ v/c < 1");
    Ok(1. / ((1. - beta) * (1. + beta)).sqrt())
}
pub fn blackbody(wavelength_nm: f64, t: f64) -> f64 {
    let l = wavelength_nm * 1e-9;
    let h = 6.62607015e-34;
    let c = 299792458.;
    let k = 1.380649e-23;
    2. * h * c * c / (l.powi(5) * (h * c / (l * k * t)).exp_m1())
}
pub fn period_days(e: &Elements) -> Option<f64> {
    (e.e < 1.).then(|| TAU * ((e.periapsis_km / (1. - e.e)).powi(3) / EARTH).sqrt() / DAY)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conics() {
        for e in [0., 0.3, 0.999, 1., 1.5] {
            let mut el = Elements {
                e,
                ..Default::default()
            };
            let s = el.state(0.8);
            let (h, ev, en) = invariants(s, EARTH);
            assert!((ev.norm() - e).abs() < 1e-12);
            assert!((h.norm().powi(2) / EARTH - el.periapsis_km * (1. + e)).abs() < 1e-8);
            assert!((en - EARTH * (e - 1.) / (2. * el.periapsis_km)).abs() < 1e-12);
            if let Some(days) = period_days(&el) {
                let init = el.anomaly;
                el.advance(days * DAY).unwrap();
                assert!((el.anomaly - init).abs() < 1e-5)
            }
        }
    }
    #[test]
    fn inverse_elements() {
        for e in [0., 0.4, 1., 1.6] {
            for inclination in [0., 43., 180.] {
                let el = Elements {
                    e,
                    inclination,
                    ..Default::default()
                };
                let a = el.state(0.68);
                let inv = Elements::from_state(a).unwrap();
                let b = inv.state(inv.anomaly.to_radians());
                assert!((a.position_km - b.position_km).norm() < 1e-8);
                assert!((a.velocity_km_s - b.velocity_km_s).norm() < 1e-11);
            }
        }
    }
    #[test]
    fn conservation() {
        let g = crate::astronomy::gravity::solve(
            crate::astronomy::gravity::initial("earth-moon", 2461380.).unwrap(),
            1000,
            600.,
        )
        .unwrap();
        assert!(g.energy.abs() < 1e-6 && g.angular < 1e-12 && g.momentum < 1e-12);
    }
    #[test]
    fn spectrum() {
        let t = 5800.;
        let l = 2.897771955e6 / t;
        assert!(blackbody(l, t) > blackbody(l + 1., t));
        assert!(blackbody(l, t) > blackbody(l - 1., t));
        assert!((gamma(0.6).unwrap() - 1.25).abs() < 1e-14);
    }
}
