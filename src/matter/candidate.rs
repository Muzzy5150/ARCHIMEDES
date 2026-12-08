use super::data;
use crate::visual::{
    math::V,
    mesh::{BLUE, BRASS, IVORY, Mesh, Scene},
};
use anyhow::Result;
use serde::Deserialize;
#[derive(Deserialize)]
struct Track {
    index: usize,
    pt: f64,
    charge: i32,
    endpoints_tangents: [V; 4],
}
#[derive(Deserialize)]
struct Cell {
    index: usize,
    energy: f64,
    corners: [V; 8],
}
#[derive(Deserialize)]
struct Display {
    tracks: Vec<Track>,
    barrel_hits: Vec<Cell>,
}
pub fn draw(s: &mut Scene) -> Result<String> {
    let d: Display = serde_json::from_str(data::raw("CMS-300")?)?;
    for t in d.tracks {
        let [a, u, b, v] = t.endpoints_tangents;
        let length = (b - a).norm();
        let curve = (0..=16)
            .map(|i| {
                let x = i as f64 / 16.;
                let y = 1. - x;
                a * (y * y * (1. + 2. * x))
                    + b * (x * x * (3. - 2. * x))
                    + u.unit() * (length * x * y * y)
                    - v.unit() * (length * x * x * y)
            })
            .collect();
        s.add(
            &format!("Track {} · {:.2} GeV/c", t.index, t.pt),
            Mesh::curve(curve),
            if t.charge < 0 { BLUE } else { BRASS },
        );
    }
    for c in d.barrel_hits {
        let m = Mesh {
            vertices: c.corners.to_vec(),
            lines: vec![
                [0, 1],
                [1, 2],
                [2, 3],
                [3, 0],
                [4, 5],
                [5, 6],
                [6, 7],
                [7, 4],
                [0, 4],
                [1, 5],
                [2, 6],
                [3, 7],
            ],
            ..Default::default()
        };
        s.add(&format!("EB {} · {:.2} GeV", c.index, c.energy), m, IVORY);
    }
    Ok("CMS 2012   ·   199319 / 641436592   ·   reconstructed track interpolation + 32 barrel hit cells".into())
}
