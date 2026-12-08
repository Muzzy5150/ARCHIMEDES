use super::data;
use crate::visual::{
    math::V,
    mesh::{BLUE, BRASS, Mesh, OLIVE, Scene},
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::collections::BTreeMap;
#[derive(Clone)]
pub struct Cell {
    pub axes: [V; 3],
    pub sites: Vec<(String, V)>,
    pub group: String,
}
impl Cell {
    pub fn parse(raw: &str) -> Result<Self> {
        if data::silicon_source(raw).is_some() {
            // Both pinned files use the diamond 8a site at the origin in setting 1.
            // Read the edge from the actual operator-supplied or distributed edition.
            let a: f64 = raw
                .lines()
                .find_map(|line| {
                    let mut fields = line.split_whitespace();
                    (fields.next()? == "_cell_length_a")
                        .then(|| fields.next()?.parse().ok())
                        .flatten()
                })
                .context("Missing silicon lattice parameter")?;
            let mut sites = vec![];
            for x in [0, 1] {
                for y in [0, 1] {
                    let center = V(x as f64, y as f64, (x ^ y) as f64) * 0.5;
                    for offset in [0.0, 0.25] {
                        sites.push(("Si".into(), center + V(offset, offset, offset)));
                    }
                }
            }
            // Legacy part indices refer to Gemmi's traversal of the deposited operators.
            if raw != data::SILICON {
                sites = [0, 1, 2, 5, 3, 7, 4, 6].map(|i| sites[i].clone()).to_vec();
            }
            return Ok(Self {
                axes: [V(a, 0., 0.), V(0., a, 0.), V(0., 0., a)],
                group: "F d -3 m :1".into(),
                sites,
            });
        }
        ensure!(
            raw.len() <= 65536
                && raw
                    .lines()
                    .all(|s| s.len() <= 512 && s.bytes().all(|b| b == 9 || (32..127).contains(&b))),
            "CIF input limit exceeded"
        );
        let mut lines = raw
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with('#'));
        ensure!(
            lines.next().is_some_and(|s| s.starts_with("data_")),
            "Expected a data block"
        );
        let mut tags = BTreeMap::new();
        loop {
            let s = lines.next().context("Missing atom loop")?;
            if s == "loop_" {
                break;
            }
            let (tag, value) = s
                .split_once(char::is_whitespace)
                .context("Expected cell tag and value")?;
            ensure!(
                [
                    "_cell_length_a",
                    "_cell_length_b",
                    "_cell_length_c",
                    "_cell_angle_alpha",
                    "_cell_angle_beta",
                    "_cell_angle_gamma",
                    "_space_group_IT_number"
                ]
                .contains(&tag),
                "Unsupported CIF tag or symmetry; supply explicit P1 sites"
            );
            ensure!(tags.insert(tag, value.trim()).is_none(), "Repeated CIF tag");
        }
        ensure!(
            tags.get("_space_group_IT_number") == Some(&"1"),
            "Only explicit P1 is supported for external CIFs"
        );
        let get = |tag: &str| -> Result<f64> {
            Ok(tags.get(tag).context("Missing cell parameter")?.parse()?)
        };
        let (a, b, c) = (
            get("_cell_length_a")?,
            get("_cell_length_b")?,
            get("_cell_length_c")?,
        );
        ensure!(
            [a, b, c].iter().all(|v| (0.1..=1000.).contains(v)),
            "Invalid cell lengths"
        );
        let angles = [
            get("_cell_angle_alpha")?,
            get("_cell_angle_beta")?,
            get("_cell_angle_gamma")?,
        ];
        ensure!(
            angles.iter().all(|a| (0.1..179.9).contains(a)),
            "Invalid cell angles"
        );
        let [ca, cb, cg] = angles.map(|x| x.to_radians().cos());
        let sg = angles[2].to_radians().sin();
        let cy = (ca - cb * cg) / sg;
        let cz2 = 1. - cb * cb - cy * cy;
        ensure!(cz2 > 1e-10, "Degenerate unit cell");
        let axes = [
            V(a, 0., 0.),
            V(b * cg, b * sg, 0.),
            V(c * cb, c * cy, c * cz2.sqrt()),
        ];
        let mut cols = vec![];
        let mut lines = lines.peekable();
        while lines.peek().is_some_and(|s| s.starts_with('_')) {
            let col = lines.next().unwrap();
            ensure!(
                [
                    "_atom_site_label",
                    "_atom_site_type_symbol",
                    "_atom_site_fract_x",
                    "_atom_site_fract_y",
                    "_atom_site_fract_z",
                    "_atom_site_occupancy"
                ]
                .contains(&col)
                    && !cols.contains(&col),
                "Unsupported site column"
            );
            cols.push(col);
        }
        let mut sites = vec![];
        for row in lines {
            let values = row.split_whitespace().collect::<Vec<_>>();
            ensure!(
                values.len() == cols.len() && sites.len() < 64,
                "Expected up to 64 complete sites in one loop"
            );
            let field = |name: &str| {
                cols.iter()
                    .position(|c| *c == name)
                    .map(|i| values[i])
                    .context("Missing site field")
            };
            if let Ok(o) = field("_atom_site_occupancy") {
                ensure!(o.parse::<f64>()? == 1., "Partial occupancy unsupported")
            }
            let symbol = field("_atom_site_type_symbol")?;
            ensure!(
                data::ELEMENTS.iter().any(|e| e["symbol"] == symbol),
                "Invalid site element"
            );
            let v = V(
                field("_atom_site_fract_x")?.parse()?,
                field("_atom_site_fract_y")?.parse()?,
                field("_atom_site_fract_z")?.parse()?,
            );
            ensure!(
                [v.0, v.1, v.2].iter().all(|x| (0.0..1.).contains(x)),
                "Use fractional coordinates in [0,1)"
            );
            if sites
                .iter()
                .any(|(_, p): &(String, V)| (*p - v).norm() < 1e-8)
            {
                bail!("Overlapping or disordered sites unsupported")
            }
            sites.push((symbol.into(), v));
        }
        ensure!(!sites.is_empty(), "Empty cell");
        Ok(Self {
            axes,
            sites,
            group: "P 1".into(),
        })
    }
    fn world(&self, p: V) -> V {
        self.axes[0] * p.0 + self.axes[1] * p.1 + self.axes[2] * p.2
    }
    pub fn report(&self) -> Value {
        json!({"space_group":self.group,"axes_angstrom":self.axes,"volume_angstrom3":self.axes[0].dot(self.axes[1].cross(self.axes[2])),"fractional_sites":self.sites,"cartesian_angstrom":self.sites.iter().map(|(_,v)|self.world(*v)).collect::<Vec<_>>()})
    }
    pub fn draw(&self, s: &mut Scene, n: usize) -> Result<()> {
        ensure!(
            (1..=3).contains(&n) && self.sites.len() * n.pow(3) <= 200,
            "Maximum 200 displayed sites and 3 cells per axis"
        );
        for x in 0..n {
            for y in 0..n {
                for z in 0..n {
                    let base = V(x as f64, y as f64, z as f64);
                    for (label, p) in &self.sites {
                        super::plate::ball(
                            s,
                            label,
                            self.world(*p + base),
                            self.axes
                                .iter()
                                .map(|v| v.norm())
                                .fold(f64::INFINITY, f64::min)
                                * 0.065,
                            BLUE,
                        )
                    }
                }
            }
        }
        for i in 0..8 {
            let corner = |j: usize| {
                self.world(V(
                    (j & 1) as f64,
                    ((j >> 1) & 1) as f64,
                    ((j >> 2) & 1) as f64,
                )) * n as f64
            };
            for axis in [1, 2, 4] {
                if i & axis == 0 {
                    s.add(
                        "Cell extent",
                        Mesh::curve(vec![corner(i), corner(i | axis)]),
                        BRASS,
                    );
                }
            }
        }
        Ok(())
    }
}
pub fn plane(s: &mut Scene, hkl: [i32; 3], a: f64) {
    let v = V(hkl[0] as f64, hkl[1] as f64, hkl[2] as f64);
    // Select an integer member of the family that cuts through the displayed cell.
    let offset = (0.5 * (v.0 + v.1 + v.2)).round();
    let mut points: Vec<V> = vec![];
    for i in 0..8 {
        let corner = |j: usize| V((j & 1) as f64, ((j >> 1) & 1) as f64, ((j >> 2) & 1) as f64);
        for axis in [1, 2, 4] {
            if i & axis != 0 {
                continue;
            }
            let p = corner(i);
            let d = corner(i | axis) - p;
            if v.dot(d) == 0. {
                continue;
            }
            let t = (offset - v.dot(p)) / v.dot(d);
            if (0.0..=1.).contains(&t) {
                let q = p + d * t;
                if points.iter().all(|u| (*u - q).norm() > 1e-8) {
                    points.push(q)
                }
            }
        }
    }
    if points.len() < 3 {
        return;
    }
    let center =
        points.iter().copied().fold(V::default(), |a, b| a + b) * (1. / points.len() as f64);
    let u = (points[0] - center).unit();
    let w = v.unit().cross(u);
    points.sort_by(|p, q| {
        let angle = |p: V| (p - center).dot(w).atan2((p - center).dot(u));
        angle(*p).total_cmp(&angle(*q))
    });
    points.push(points[0]);
    s.add(
        "Miller plane outline",
        Mesh::curve(points.iter().map(|v| *v * a).collect()),
        OLIVE,
    );
}
