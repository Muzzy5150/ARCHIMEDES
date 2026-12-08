use super::data;
use crate::visual::math::V;
use anyhow::{Context, Result, ensure};
use serde::Serialize;
#[derive(Serialize)]
pub struct Muon {
    pub energy: f64,
    pub momentum: V,
    pub pt: f64,
    pub phi: f64,
    pub eta: f64,
    pub charge: i8,
}
#[derive(Serialize)]
pub struct Event {
    pub run: u64,
    pub event: u64,
    pub muons: [Muon; 2],
    pub mass: f64,
    pub reference_mass: f64,
    pub delta_r: f64,
    pub source_row: String,
}
impl Event {
    pub fn load(i: usize) -> Result<Self> {
        let row = data::raw("CMS-301")?
            .lines()
            .skip(1)
            .nth(i)
            .context("Event index outside 0–31")?;
        let fields = row.split(',').collect::<Vec<_>>();
        ensure!(fields.len() == 20, "Malformed event");
        let obj = |i: usize| -> Result<Muon> {
            let p = V(
                fields[i + 1].parse()?,
                fields[i + 2].parse()?,
                fields[i + 3].parse()?,
            );
            let pt = p.0.hypot(p.1);
            Ok(Muon {
                energy: fields[i].parse()?,
                momentum: p,
                pt,
                phi: p.1.atan2(p.0),
                eta: (p.2 / pt).asinh(),
                charge: fields[i + 7].parse()?,
            })
        };
        let (a, b) = (obj(3)?, obj(11)?);
        let sum = a.momentum + b.momentum;
        let m2 = (a.energy + b.energy).powi(2) - sum.dot(sum);
        ensure!(m2 >= 0., "Spacelike pair");
        let d = a.phi - b.phi;
        let dr = (a.eta - b.eta).hypot(d.sin().atan2(d.cos()));
        Ok(Event {
            run: fields[1].parse()?,
            event: fields[2].parse()?,
            muons: [a, b],
            mass: m2.sqrt(),
            reference_mass: fields[19].parse()?,
            delta_r: dr,
            source_row: row.into(),
        })
    }
}
