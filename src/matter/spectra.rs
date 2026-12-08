use super::data;
use crate::visual::{
    math::V,
    mesh::{Mesh, Scene},
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
#[derive(Clone, Serialize, Deserialize)]
pub struct Spectrum {
    pub species: String,
    pub csv: Option<String>,
    pub beta: f64,
}
#[derive(Serialize)]
pub struct Line {
    pub label: String,
    pub nm: f64,
    pub medium: &'static str,
    pub uncertainty_nm: Option<f64>,
    pub frequency_hz: Option<f64>,
    pub photon_ev: Option<f64>,
    pub reference: String,
    pub transition_probability_s: Option<f64>,
}
fn numeric(v: &str) -> Option<f64> {
    v.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && (0.0..1e18).contains(v))
}
impl Spectrum {
    pub fn lines(&self) -> Result<Vec<Line>> {
        ensure!(
            ["H", "He", "Na", "Ne", "Hg"].contains(&self.species.as_str())
                && self.beta.is_finite()
                && self.beta.abs() < 0.99,
            "Unsupported spectrum or radial velocity"
        );
        let mut lines = vec![];
        if let Some(raw) = &self.csv {
            ensure!(
                raw.len() <= 65536
                    && raw.lines().count() <= 128
                    && raw
                        .lines()
                        .all(|s| s.len() <= 2048 && s.bytes().all(|b| (32..127).contains(&b))),
                "Expected bounded ASCII ASD CSV"
            );
            let mut rows = raw.lines();
            let header = rows
                .next()
                .context("Missing header")?
                .split(',')
                .collect::<Vec<_>>();
            let column = |s: &str| {
                header
                    .iter()
                    .position(|c| *c == s)
                    .context("Required ASD column missing")
            };
            let cols = [
                "obs_wl_air(nm)",
                "unc_obs_wl",
                "Ei(cm-1)",
                "Ek(cm-1)",
                "conf_i",
                "conf_k",
                "J_i",
                "J_k",
                "Aki(s^-1)",
                "line_ref",
            ]
            .map(column);
            let ix = cols.into_iter().collect::<Result<Vec<_>>>()?;
            for row in rows {
                let fields = row.split(',').collect::<Vec<_>>();
                ensure!(
                    fields.len() == header.len(),
                    "Unsupported quoted comma or malformed row"
                );
                let cell = |i: usize| {
                    let val = fields[ix[i]];
                    val.strip_prefix("\"=\"\"")
                        .and_then(|v| v.strip_suffix("\"\"\""))
                        .unwrap_or(val)
                        .trim()
                };
                let Some(w) = numeric(cell(0)) else { continue };
                ensure!(
                    (100.0..=100000.).contains(&w),
                    "Wavelength outside display range"
                );
                let freq = numeric(cell(3))
                    .zip(numeric(cell(2)))
                    .and_then(|(u, l)| (u > l).then_some((u - l) * 29979245800.));
                lines.push(Line {
                    label: format!("{} {} → {} {}", cell(5), cell(7), cell(4), cell(6)),
                    nm: w,
                    medium: "air",
                    uncertainty_nm: numeric(cell(1)),
                    frequency_hz: freq,
                    photon_ev: freq.map(|f| f * 4.135667696923859e-15),
                    reference: cell(9).into(),
                    transition_probability_s: numeric(cell(8)),
                });
            }
        } else {
            ensure!(self.species == "H", "Analytical series requires hydrogen");
            for n in 3..=12 {
                let w = 1e9 / (10967758.34 * (0.25 - 1. / f64::from(n * n)));
                let f = 299792458e9 / w;
                lines.push(Line {
                    label: format!("n={n} → n=2"),
                    nm: w,
                    medium: "vacuum",
                    uncertainty_nm: None,
                    frequency_hz: Some(f),
                    photon_ev: Some(f * 4.135667696923859e-15),
                    reference: "Hydrogen Rydberg approximation".into(),
                    transition_probability_s: None,
                });
            }
        }
        ensure!(
            !lines.is_empty() && lines.len() <= 120,
            "Expected 1–120 numeric lines"
        );
        Ok(lines)
    }
    pub fn report(&self) -> Result<Value> {
        let lines = self.lines()?;
        let doppler = (1. + self.beta) * crate::astronomy::physics::gamma(self.beta.abs())?;
        let shifted = lines
            .iter()
            .map(|l| l.frequency_hz.map(|f| 299792458e9 / f * doppler))
            .collect::<Vec<_>>();
        Ok(
            json!({"classification":if self.csv.is_some(){"OBSERVED · operator-supplied ASD export"}else{"ANALYTICAL MODEL"},"species":self.species,"lines":lines,"shifted_vacuum_nm":shifted,"radial_velocity_over_c":self.beta,"sha256":self.csv.as_deref().map(data::digest),"model":"Positive beta recedes. For observed air lines, vacuum frequency is derived from level separation. Equal-height marks are illustrative. Rows without numeric observations omitted. Original CSV retained in study."}),
        )
    }
    pub fn draw(&self, s: &mut Scene) -> Result<String> {
        let lines = self.lines()?;
        let lo = lines.iter().map(|l| l.nm).fold(f64::INFINITY, f64::min);
        let span = (lines.iter().map(|l| l.nm).fold(lo, f64::max) - lo).max(0.000001);
        for l in &lines {
            let x = (l.nm - lo) / span * 4. - 2.;
            let color = match l.nm as u32 {
                0..=455 => [139, 120, 208],
                456..=499 => [96, 158, 224],
                500..=570 => [126, 194, 139],
                571..=600 => [224, 198, 109],
                _ => [214, 112, 91],
            };
            s.add(
                &l.label,
                Mesh::curve(vec![V(x, -0.6, 0.), V(x, 0.6, 0.)]),
                color,
            );
        }
        Ok(format!(
            "{} I   ·   {:.6} – {:.6} nm ({})   ·   {} equal-height lines",
            self.species,
            lo,
            lo + span,
            lines[0].medium,
            lines.len()
        ))
    }
}
