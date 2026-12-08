//! Equirectangular colour map on a unit sphere. Horizontal samples wrap at the antimeridian.
use super::math::V;
use image::RgbImage;
use std::f64::consts::{PI, TAU};
#[derive(Clone)]
pub struct Globe {
    pub id: usize,
    pub map: &'static RgbImage,
    pub meridian: f64,
    pub sun: V,
}
impl Globe {
    pub fn color(&self, world: V) -> [u8; 3] {
        let n = world.unit();
        let w = self.map.width() as i32;
        let h = self.map.height() as i32;
        let x = ((n.1.atan2(n.0) - self.meridian) / TAU + 0.5).rem_euclid(1.) * f64::from(w) - 0.5;
        let y = ((0.5 - n.2.clamp(-1., 1.).asin() / PI) * f64::from(h) - 0.5)
            .clamp(0., f64::from(h - 1));
        let (i, j) = (x.floor() as i32, y.floor() as i32);
        let u = x - x.floor();
        let v = y - y.floor();
        let sample = |a: i32, b: i32| {
            self.map
                .get_pixel(a.rem_euclid(w) as u32, b.min(h - 1) as u32)
                .0
        };
        let (a, b, c, d) = (
            sample(i, j),
            sample(i + 1, j),
            sample(i, j + 1),
            sample(i + 1, j + 1),
        );
        let light = 0.10 + 0.90 * n.dot(self.sun).max(0.).sqrt();
        std::array::from_fn(|k| {
            let top = (1. - u) * f64::from(a[k]) + u * f64::from(b[k]);
            let bot = (1. - u) * f64::from(c[k]) + u * f64::from(d[k]);
            (light * ((1. - v) * top + v * bot)).round() as u8
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seam_and_poles() {
        let map = Box::leak(Box::new(RgbImage::from_fn(4, 2, |x, y| {
            image::Rgb([40 * x as u8, 80 * y as u8, 200])
        })));
        let g = Globe {
            id: 0,
            map,
            meridian: 0.,
            sun: V(-1., 0., 0.),
        };
        assert_eq!(g.color(V(-1., 1e-10, 0.)), g.color(V(-1., -1e-10, 0.)));
        assert_eq!(g.color(V(-1., 0., 0.)), [60, 40, 200]);
        assert_eq!(g.color(V(0., 0., 1.))[1], 0);
    }
}
