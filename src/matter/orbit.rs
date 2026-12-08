// Real Cartesian hydrogen eigenfunctions in atomic units. (x,y,z) are in a0.
use crate::visual::{
    math::V,
    mesh::{BLUE, BRASS, Mesh, Scene},
};
use anyhow::{Result, ensure};
use std::f64::consts::PI;
pub const STATES: [&str; 7] = ["1s", "2s", "2pz", "3s", "3pz", "3dz2", "3dxy"];
pub fn amplitude(state: &str, p: V) -> f64 {
    let V(x, y, z) = p;
    let r = p.norm();
    let root = PI.sqrt();
    match state {
        "1s" => (-r).exp() / root,
        "2s" => (2. - r) * (-r / 2.).exp() / (4. * (2. * PI).sqrt()),
        "2pz" => z * (-r / 2.).exp() / (4. * (2. * PI).sqrt()),
        "3s" => (27. - 18. * r + 2. * r * r) * (-r / 3.).exp() / (81. * (3. * PI).sqrt()),
        "3pz" => 2f64.sqrt() * z * (6. - r) * (-r / 3.).exp() / (81. * root),
        "3dz2" => (3. * z * z - r * r) * (-r / 3.).exp() / (81. * (6. * PI).sqrt()),
        "3dxy" => 2f64.sqrt() * x * y * (-r / 3.).exp() / (81. * root),
        _ => unreachable!(),
    }
}
pub fn draw(state: &str, s: &mut Scene) -> Result<String> {
    ensure!(STATES.contains(&state), "Unknown hydrogen orbital");
    let n: f64 = state[..1].parse()?;
    let bound = 2.5 * n * n;
    let divisions = 28usize;
    let side = divisions + 1;
    let mut grid = Vec::with_capacity(side.pow(3));
    let mut peak: f64 = 0.;
    for z in 0..side {
        for y in 0..side {
            for x in 0..side {
                let p = V(x as f64, y as f64, z as f64) * (2. * bound / divisions as f64)
                    - V(bound, bound, bound);
                let value = amplitude(state, p);
                peak = peak.max(value.abs());
                grid.push((p, value));
            }
        }
    }
    // Six tetrahedra share the body diagonal. Each crossing edge is interpolated.
    let threshold = peak * if state == "3s" { 0.035 } else { 0.12 };
    for (sign, color) in [(1., BRASS), (-1., BLUE)] {
        let mut m = Mesh::default();
        for z in 0..divisions {
            for y in 0..divisions {
                for x in 0..divisions {
                    let base = (z * side + y) * side + x;
                    let corners = [
                        0,
                        1,
                        side,
                        side + 1,
                        side * side,
                        side * side + 1,
                        side * side + side,
                        side * side + side + 1,
                    ]
                    .map(|i| grid[base + i]);
                    for ids in [
                        [0, 1, 3, 7],
                        [0, 3, 2, 7],
                        [0, 2, 6, 7],
                        [0, 6, 4, 7],
                        [0, 4, 5, 7],
                        [0, 5, 1, 7],
                    ] {
                        let mut inside = [0; 4];
                        let mut outside = [0; 4];
                        let (mut ni, mut no) = (0, 0);
                        for id in ids {
                            if corners[id].1 * sign > threshold {
                                inside[ni] = id;
                                ni += 1
                            } else {
                                outside[no] = id;
                                no += 1
                            }
                        }
                        if ni == 0 || no == 0 {
                            continue;
                        }
                        let intersect = |i: usize, j: usize| {
                            let (a, u) = corners[i];
                            let (b, v) = corners[j];
                            a + (b - a) * ((sign * threshold - u) / (v - u))
                        };
                        let start = m.vertices.len();
                        match ni {
                            2 => {
                                for (i, j) in [(0, 0), (0, 1), (1, 1), (1, 0)] {
                                    m.vertices.push(intersect(inside[i], outside[j]))
                                }
                                m.faces.push([start, start + 2, start + 3]);
                            }
                            _ => {
                                let (one, three) = if ni == 1 {
                                    (inside[0], outside)
                                } else {
                                    (outside[0], inside)
                                };
                                for other in &three[..3] {
                                    m.vertices.push(intersect(one, *other));
                                }
                            }
                        }
                        m.faces.push([start, start + 1, start + 2]);
                    }
                }
            }
        }
        if !m.faces.is_empty() {
            let id = s.add(
                if sign > 0. {
                    "Positive amplitude"
                } else {
                    "Negative amplitude"
                },
                m,
                color,
            );
            s.objects[id].double_sided = true;
        }
    }
    Ok(format!(
        "HYDROGEN  ·  |ψ|² = {:.3e} a₀⁻³  ·  brass +ψ / blue −ψ  ·  28³ cells",
        threshold * threshold
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalized_hydrogen_states_and_surfaces() -> Result<()> {
        // Independent spherical midpoint quadrature with the volume Jacobian.
        for state in STATES {
            let mut integral = 0.;
            let (dr, du, da) = (0.06, 2. / 80., std::f64::consts::TAU / 12.);
            for i in 0..1000 {
                let r = (i as f64 + 0.5) * dr;
                for j in 0..80 {
                    let u = (j as f64 + 0.5) * du - 1.;
                    let xy = r * (1. - u * u).sqrt();
                    for a in 0..12 {
                        let (s, c) = ((a as f64 + 0.5) * da).sin_cos();
                        let psi = amplitude(state, V(xy * c, xy * s, r * u));
                        integral += psi * psi * r * r * dr * du * da;
                    }
                }
            }
            println!("{state} integral {integral:.9}");
            assert!((integral - 1.).abs() < 0.001);
            let mut scene = Scene::default();
            draw(state, &mut scene)?;
            scene.validate()?;
        }
        assert_eq!(amplitude("2s", V(2., 0., 0.)), 0.);
        assert_eq!(amplitude("2pz", V(2., 1., 0.)), 0.);
        Ok(())
    }
}
