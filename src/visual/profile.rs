use super::{
    math::V,
    mesh::Mesh,
    surface::{convex_profile, prism},
};
use crate::{cad::model::Shape, geometry::Point};
use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;
#[derive(Clone, Serialize, Deserialize)]
pub struct Profile {
    pub drawing: String,
    pub document: Box<crate::cad::model::Drawing>,
    pub digest: String,
    pub units: String,
    pub entity: u64,
    pub shape: Shape,
    pub operation: String,
    pub value: f64,
}
impl Profile {
    pub fn mesh(&self, n: usize) -> Result<Mesh> {
        use sha2::{Digest, Sha256};
        self.document.validate()?;
        ensure!(
            self.document.units == self.units
                && self
                    .document
                    .entities
                    .iter()
                    .any(|e| e.id == self.entity && e.shape == self.shape)
                && format!("{:x}", Sha256::digest(serde_json::to_vec(&self.document)?))
                    == self.digest,
            "Source drawing differs from recorded profile"
        );
        self.shape.validate()?;
        ensure!(
            crate::cad::model::clean_text(&self.drawing)
                && ["mm", "cm", "m", "in", "ft"].contains(&self.units.as_str())
                && self.value.is_finite()
                && self.value.abs() <= 1e9,
            "Invalid profile metadata or generation parameter"
        );
        let points = match &self.shape {
            Shape::Circle(..) | Shape::Ellipse(..) => (0..n)
                .map(|i| self.shape.curve(i as f64 / n as f64))
                .collect(),
            Shape::Rectangle(..) | Shape::Polygon(_) => self.shape.anchors(),
            Shape::Polyline(p) if p.len() > 3 && p.first() == p.last() => p.clone(),
            _ => bail!("Select a circle, ellipse, rectangle or strictly convex closed profile"),
        };
        let p = convex_profile(points)?;
        match self.operation.as_str() {
            "extrude" => {
                ensure!(self.value.abs() > 1e-10, "Depth must be nonzero");
                let c = p
                    .iter()
                    .fold(Point(0., 0.), |a, b| a.plus(*b))
                    .times(1. / p.len() as f64);
                Ok(prism(&p, c, self.value.min(0.), self.value.abs(), 0.))
            }
            "revolve-x" | "revolve-y" => {
                let x = self.operation == "revolve-x";
                let distance = |p: Point| {
                    if x {
                        p.1 - self.value
                    } else {
                        p.0 - self.value
                    }
                };
                let sign = distance(p[0]).signum();
                ensure!(
                    p.iter().all(|v| distance(*v) * sign > 1e-9),
                    "Revolved profile must lie strictly beside the axis"
                );
                let mut mesh = Mesh::default();
                let k = p.len();
                ensure!(
                    k * n * 2 <= super::mesh::MAX_FACES,
                    "Revolution exceeds face limit"
                );
                for j in 0..n {
                    let (s, c) = (TAU * j as f64 / n as f64).sin_cos();
                    for q in &p {
                        let r = distance(*q);
                        mesh.vertices.push(if x {
                            V(q.0, self.value + r * c, r * s)
                        } else {
                            V(self.value + r * c, q.1, -r * s)
                        });
                    }
                }
                for j in 0..n {
                    for i in 0..k {
                        let (a, b, c, d) = (
                            j * k + i,
                            j * k + (i + 1) % k,
                            ((j + 1) % n) * k + (i + 1) % k,
                            ((j + 1) % n) * k + i,
                        );
                        let mut faces = [[a, b, c], [a, c, d]];
                        if (x && sign < 0.) || (!x && sign > 0.) {
                            for f in &mut faces {
                                f.swap(1, 2);
                            }
                        }
                        mesh.faces.extend(faces);
                        if j % 4 == 0 {
                            mesh.lines.push([a, b]);
                        }
                        if i % (k / 12).max(1) == 0 {
                            mesh.lines.push([a, d]);
                        }
                    }
                }
                Ok(mesh)
            }
            _ => bail!("Unknown profile operation"),
        }
    }
}
