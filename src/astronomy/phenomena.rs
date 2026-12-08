use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::f64::consts::PI;
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Parameters {
    pub radius_ratio: f64,
    pub impact: f64,
    pub phase: f64,
    pub solar_masses: f64,
    pub radial_ratio: f64,
    pub second_beta: f64,
}
impl Default for Parameters {
    fn default() -> Self {
        Self {
            radius_ratio: 0.12,
            impact: 0.4,
            phase: 0.,
            solar_masses: 1.,
            radial_ratio: 3.,
            second_beta: 0.25,
        }
    }
}
impl Parameters {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            (0.01..=1.).contains(&self.radius_ratio)
                && (0.0..=2.).contains(&self.impact)
                && (-2.0..=2.).contains(&self.phase)
                && (0.1..=1e6).contains(&self.solar_masses)
                && (1.000001..=10000.).contains(&self.radial_ratio)
                && (-1.0..1.).contains(&self.second_beta)
                && self.second_beta > -1.,
            "Invalid transit or relativistic parameters"
        );
        Ok(())
    }
    pub fn output(&self, topic: &str) -> Value {
        match topic {
            "transit" => {
                json!({"flux_fraction":flux(self.radius_ratio,self.impact.hypot(self.phase)),"midtransit_depth":1.-flux(self.radius_ratio,self.impact),"impact_stellar_radii":self.impact,"projected_offset_stellar_radii":self.phase})
            }
            _ => {
                let rs = 2. * super::physics::SUN * self.solar_masses / 299792.458_f64.powi(2);
                let u = 1. / self.radial_ratio;
                let rate = (1. - u).sqrt();
                json!({"schwarzschild_radius_km":rs,"areal_radius_km":rs*self.radial_ratio,"static_clock_rate_at_infinity":rate,"redshift_to_infinity":u/(rate*(1.+rate))})
            }
        }
    }
}
/// Surface-brightness integral for two overlapping, uniformly bright circular disks.
pub fn flux(k: f64, z: f64) -> f64 {
    if z >= 1. + k {
        return 1.;
    }
    if z <= 1. - k {
        return 1. - k * k;
    }
    let a = ((z * z + 1. - k * k) / (2. * z)).clamp(-1., 1.).acos();
    let b = ((z * z + k * k - 1.) / (2. * z * k)).clamp(-1., 1.).acos();
    let lens = ((-z + 1. + k) * (z + 1. - k) * (z - 1. + k) * (z + 1. + k))
        .max(0.)
        .sqrt()
        * 0.5;
    (1. - (a + k * k * b - lens) / PI).clamp(0., 1.)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contact_and_symmetry() {
        assert_eq!(flux(0.2, 1.2), 1.);
        assert!((flux(0.2, 0.) - 0.96).abs() < 1e-14);
        assert_eq!(flux(1., 0.), 0.);
        assert!((flux(1., 1.) - (1. / 3. + (3.0_f64).sqrt() / (2. * PI))).abs() < 1e-12);
    }
    #[test]
    fn static_redshift() {
        let p = Parameters {
            radial_ratio: 4. / 3.,
            ..Default::default()
        };
        assert!(
            (p.output("redshift")["redshift_to_infinity"]
                .as_f64()
                .unwrap()
                - 1.)
                .abs()
                < 1e-12
        );
    }
}
