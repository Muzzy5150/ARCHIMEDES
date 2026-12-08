use super::data::{NAMES, PHYSICAL};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Plan {
    pub central: usize,
    pub kind: String,
    pub intermediate_km: f64,
    pub turn_deg: f64,
}
impl Default for Plan {
    fn default() -> Self {
        Self {
            central: 3,
            kind: "hohmann".into(),
            intermediate_km: 85000.,
            turn_deg: 28.5,
        }
    }
}
#[derive(Serialize)]
pub struct Transfer {
    pub burn1_km_s: f64,
    pub burn2_km_s: f64,
    pub burn3_km_s: f64,
    pub total_delta_v_km_s: f64,
    pub duration_s: f64,
    pub propellant_kg: f64,
    pub circular_speed_km_s: f64,
    pub escape_speed_km_s: f64,
    pub initial_target_phase_deg: Option<f64>,
}
impl Plan {
    pub fn run(&self, r1: f64, r2: f64, mass: f64, isp: f64) -> Result<Transfer> {
        ensure!(self.central < NAMES.len(), "Unknown central body");
        let p = &PHYSICAL[self.central];
        let surface = p.radii_km.iter().copied().fold(0., f64::max);
        let valid = |r| r > surface && r <= 1e10;
        ensure!(
            valid(r1)
                && valid(r2)
                && (1.0..=1e8).contains(&mass)
                && (1.0..=5000.).contains(&isp)
                && (0.0..=180.).contains(&self.turn_deg),
            "Radii must lie outside the central body; check mass, inclination change and specific impulse"
        );
        let mu = p.gm_km3_s2;
        let circ = |r: f64| (mu / r).sqrt();
        // Stable vis-viva speed at an apsis, using the opposite apsis radius.
        let speed = |r: f64, other: f64| circ(r) * (2. * other / (r + other)).sqrt();
        let half = |a: f64, b: f64| PI * (((a + b) / 2.).powi(3) / mu).sqrt();
        let (first, second, third, time, arrival) = match self.kind.as_str() {
            "hohmann" => (
                speed(r1, r2) - circ(r1),
                circ(r2) - speed(r2, r1),
                0.,
                half(r1, r2),
                Some(PI),
            ),
            "bielliptic" => {
                let rb = self.intermediate_km;
                ensure!(
                    valid(rb) && rb >= r1.max(r2),
                    "Intermediate apoapsis must exceed both circular radii"
                );
                (
                    speed(r1, rb) - circ(r1),
                    speed(rb, r2) - speed(rb, r1),
                    circ(r2) - speed(r2, rb),
                    half(r1, rb) + half(r2, rb),
                    Some(2. * PI),
                )
            }
            "plane-change" => (
                2. * circ(r1) * (self.turn_deg.to_radians() / 2.).sin(),
                0.,
                0.,
                0.,
                None,
            ),
            _ => anyhow::bail!("Choose hohmann, bielliptic or plane-change"),
        };
        let dv = first.abs() + second.abs() + third.abs();
        Ok(Transfer {
            burn1_km_s: first,
            burn2_km_s: second,
            burn3_km_s: third,
            total_delta_v_km_s: dv,
            duration_s: time,
            propellant_kg: -mass * (-1000. * dv / (9.80665 * isp)).exp_m1(),
            circular_speed_km_s: circ(r1),
            escape_speed_km_s: circ(r1) * 2_f64.sqrt(),
            initial_target_phase_deg: arrival.map(|angle| {
                (angle - (mu / r2.powi(3)).sqrt() * time)
                    .to_degrees()
                    .rem_euclid(360.)
            }),
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coplanar_limits() {
        let p = Plan::default();
        let h = p.run(7000., 42164., 1000., 320.).unwrap();
        assert!((h.burn1_km_s - 2.3368).abs() < 0.001);
        assert!((h.burn2_km_s - 1.4339).abs() < 0.001);
        assert_eq!(p.run(7000., 7000., 1000., 320.).unwrap().propellant_kg, 0.);
        let b = Plan {
            kind: "bielliptic".into(),
            intermediate_km: 42164.,
            ..p
        }
        .run(7000., 42164., 1000., 320.)
        .unwrap();
        assert!((h.total_delta_v_km_s - b.total_delta_v_km_s).abs() < 1e-12);
    }
    #[test]
    fn counter_rotation() {
        let r = Plan {
            kind: "plane-change".into(),
            turn_deg: 180.,
            ..Default::default()
        }
        .run(7000., 42164., 1000., 320.)
        .unwrap();
        assert_eq!(r.total_delta_v_km_s, 2. * r.circular_speed_km_s);
    }
}
