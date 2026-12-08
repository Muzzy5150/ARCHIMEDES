use serde::{Deserialize, Serialize};
use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct V(pub f64, pub f64, pub f64);
impl Add for V {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
}
impl Sub for V {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        self + -b
    }
}
impl Neg for V {
    type Output = Self;
    fn neg(self) -> Self {
        self * -1.
    }
}
impl Mul<f64> for V {
    type Output = Self;
    fn mul(self, s: f64) -> Self {
        Self(self.0 * s, self.1 * s, self.2 * s)
    }
}
impl V {
    pub fn dot(self, b: Self) -> f64 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    pub fn cross(self, b: Self) -> Self {
        Self(
            self.1 * b.2 - self.2 * b.1,
            self.2 * b.0 - self.0 * b.2,
            self.0 * b.1 - self.1 * b.0,
        )
    }
    pub fn norm(self) -> f64 {
        self.dot(self).sqrt()
    }
    pub fn unit(self) -> Self {
        let len = self.norm();
        if len == 0. { self } else { self * (1. / len) }
    }
    pub fn valid(self) -> bool {
        [self.0, self.1, self.2]
            .iter()
            .all(|v| v.is_finite() && v.abs() <= 1e10)
    }
    pub fn min(self, b: Self) -> Self {
        Self(self.0.min(b.0), self.1.min(b.1), self.2.min(b.2))
    }
    pub fn max(self, b: Self) -> Self {
        Self(self.0.max(b.0), self.1.max(b.1), self.2.max(b.2))
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Q(pub f64, pub V);
impl Default for Q {
    fn default() -> Self {
        Self(1., V::default())
    }
}
impl Q {
    pub fn axis(axis: V, angle: f64) -> Self {
        let (s, c) = (angle / 2.).sin_cos();
        Self(c, axis.unit() * s)
    }
    pub fn then(self, next: Self) -> Self {
        let q = Self(
            next.0 * self.0 - next.1.dot(self.1),
            self.1 * next.0 + next.1 * self.0 + next.1.cross(self.1),
        );
        let n = q.norm();
        Self(q.0 / n, q.1 * (1. / n))
    }
    pub fn norm(self) -> f64 {
        (self.0 * self.0 + self.1.dot(self.1)).sqrt()
    }
    pub fn rotate(self, p: V) -> V {
        let t = self.1.cross(p) * 2.;
        p + t * self.0 + self.1.cross(t)
    }
}
/// Affine row-major matrix. Parent matrices multiply local transforms on the left.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Matrix(pub [[f64; 4]; 3]);
impl Default for Matrix {
    fn default() -> Self {
        Self::trs(V::default(), Q::default(), V(1., 1., 1.))
    }
}
impl Matrix {
    pub fn trs(t: V, q: Q, s: V) -> Self {
        let x = q.rotate(V(s.0, 0., 0.));
        let y = q.rotate(V(0., s.1, 0.));
        let z = q.rotate(V(0., 0., s.2));
        Self([
            [x.0, y.0, z.0, t.0],
            [x.1, y.1, z.1, t.1],
            [x.2, y.2, z.2, t.2],
        ])
    }
    pub fn point(self, v: V) -> V {
        let [x, y, z] = self.0.map(|r| r[0] * v.0 + r[1] * v.1 + r[2] * v.2 + r[3]);
        V(x, y, z)
    }
    pub fn compose(self, child: Self) -> Self {
        Self(std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                (0..3).map(|k| self.0[i][k] * child.0[k][j]).sum::<f64>()
                    + if j == 3 { self.0[i][3] } else { 0. }
            })
        }))
    }
    pub fn valid(self) -> bool {
        let col = |i: usize| V(self.0[0][i], self.0[1][i], self.0[2][i]);
        let det = col(0).unit().cross(col(1).unit()).dot(col(2).unit());
        self.0
            .iter()
            .flatten()
            .all(|x| x.is_finite() && x.abs() <= 1e10)
            && det.abs() > 1e-10
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Camera {
    pub rotation: Q,
    pub zoom: f64,
    pub pan: [f64; 2],
    pub perspective: bool,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            rotation: Q::axis(V(0., 0., 1.), -0.45).then(Q::axis(V(1., 0., 0.), -0.85)),
            zoom: 1.,
            pan: [0.; 2],
            perspective: false,
        }
    }
}
impl Camera {
    pub fn valid(self) -> bool {
        (self.rotation.norm() - 1.).abs() < 1e-8
            && (0.08..=12.).contains(&self.zoom)
            && self.pan.iter().all(|x| x.is_finite() && x.abs() <= 10.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matrix_and_rotation() {
        let q = Q::axis(V(0., 0., 1.), std::f64::consts::FRAC_PI_2);
        let v = V(2., 0., 0.);
        assert!((q.rotate(v) - V(0., 2., 0.)).norm() < 1e-12);
        let a = Matrix::trs(V(1., 2., 3.), q, V(2., 1., 1.));
        let b = Matrix::trs(v, Q::default(), V(1., 1., 1.));
        assert!((a.compose(b).point(v) - V(1., 10., 3.)).norm() < 1e-12);
        assert!(!Matrix([[0.; 4]; 3]).valid());
    }
}
