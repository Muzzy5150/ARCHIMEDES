//! Vacuum electrostatics. Positions in metres and charges in nanocoulombs.
use crate::visual::math::V;
use anyhow::{Result, ensure};
pub fn dipole(p: V, q_nc: f64) -> Result<(V, f64)> {
    ensure!(
        q_nc.is_finite() && q_nc.abs() <= 1e6 && [p.0, p.1, p.2].iter().all(|x| x.abs() <= 1e6),
        "Field coordinate or charge outside model"
    );
    let mut e = V::default();
    let mut phi = 0.;
    for (x, sign) in [(-0.5, 1.), (0.5, -1.)] {
        let r = p - V(x, 0., 0.);
        let length = r.norm();
        ensure!(
            length >= 1e-6,
            "Point charge singularity: choose a point at least 1 micrometre away"
        );
        let kq = 8.9875517923 * q_nc * sign;
        e = e + r * (kq / length.powi(3));
        phi += kq / length;
    }
    Ok((e, phi))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_gradient() {
        let (e, v) = dipole(V::default(), 1.).unwrap();
        assert!((e.0 - 71.9004143384).abs() < 1e-10);
        assert_eq!(v, 0.);
        let p = V(1.2, 0.4, 0.3);
        let dx = V(1e-5, 0., 0.);
        let slope = (dipole(p + dx, 2.).unwrap().1 - dipole(p - dx, 2.).unwrap().1) / 2e-5;
        assert!((dipole(p, 2.).unwrap().0.0 + slope).abs() < 1e-8);
        assert!(dipole(V(0.5, 0., 0.), 1.).is_err());
    }
}
