use super::data;
use crate::visual::math::V;
use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
#[derive(Serialize)]
pub struct Atom {
    pub label: String,
    pub symbol: String,
    pub position: V,
    pub charge: Option<i32>,
}
#[derive(Default, Serialize)]
pub struct Molecule {
    pub atoms: Vec<Atom>,
    pub bonds: Vec<(usize, usize, u8)>,
    pub backbone: bool,
}
fn atom(label: String, symbol: &str, xyz: [&str; 3], charge: Option<i32>) -> Result<Atom> {
    ensure!(
        data::ELEMENTS.iter().any(|e| e["symbol"] == symbol),
        "Invalid element"
    );
    let p = V(xyz[0].parse()?, xyz[1].parse()?, xyz[2].parse()?);
    ensure!(
        [p.0, p.1, p.2]
            .iter()
            .all(|x| x.is_finite() && x.abs() <= 10000.),
        "Invalid Cartesian coordinate"
    );
    Ok(Atom {
        label,
        symbol: symbol.into(),
        position: p,
        charge,
    })
}
pub fn parse(raw: &str, format: &str) -> Result<Molecule> {
    ensure!(
        raw.len() <= if format == "dna" { 100000 } else { 65536 }
            && raw
                .lines()
                .all(|s| s.len() <= 512 && s.bytes().all(|b| b == b'\t' || (32..127).contains(&b))),
        "Input requires bounded printable ASCII records"
    );
    let mut m = Molecule::default();
    let mut lines = raw.lines();
    match format {
        "xyz" => {
            let n = lines
                .next()
                .context("Missing count")?
                .trim()
                .parse::<usize>()?;
            ensure!((1..=96).contains(&n), "XYZ supports 1–96 atoms");
            lines.next().context("Missing comment")?;
            for i in 1..=n {
                let fields = lines
                    .next()
                    .context("Missing atom")?
                    .split_whitespace()
                    .collect::<Vec<_>>();
                let [s, x, y, z] = fields.as_slice() else {
                    bail!("Expected symbol and three coordinates")
                };
                m.atoms.push(atom(format!("{s}{i}"), s, [x, y, z], None)?);
            }
            ensure!(
                lines.all(|s| s.trim().is_empty()),
                "Multiple conformers or extra records unsupported"
            );
        }
        "sdf" | "mol" => {
            let counts = lines.nth(3).context("Missing V2000 counts")?;
            let field = |s: &str, i, j| {
                s.get(i..j)
                    .context("Short V2000 record")
                    .and_then(|v| Ok(v.trim().parse::<usize>()?))
            };
            ensure!(counts.ends_with("V2000"), "Expected V2000");
            let (n, b) = (field(counts, 0, 3)?, field(counts, 3, 6)?);
            ensure!(
                (1..=96).contains(&n) && b <= 144,
                "Structure exceeds 96 atoms or 144 bonds"
            );
            for i in 1..=n {
                let line = lines.next().context("Missing atom")?;
                let s = line.get(31..34).context("Short atom record")?.trim();
                let code = field(line, 36, 39)?;
                let charge = match code {
                    0 => 0,
                    1..=3 | 5..=7 => 4 - code as i32,
                    _ => bail!("Unsupported atom charge or radical"),
                };
                m.atoms.push(atom(
                    format!("{s}{i}"),
                    s,
                    [line[..10].trim(), line[10..20].trim(), line[20..30].trim()],
                    Some(charge),
                )?);
            }
            for _ in 0..b {
                let line = lines.next().context("Missing bond")?;
                let (i, j, order) = (field(line, 0, 3)?, field(line, 3, 6)?, field(line, 6, 9)?);
                ensure!(
                    (1..=n).contains(&i)
                        && (1..=n).contains(&j)
                        && i != j
                        && (1..=3).contains(&order),
                    "Unsupported bond"
                );
                ensure!(
                    !m.bonds
                        .iter()
                        .any(|&(x, y, _)| (x + 1, y + 1) == (i, j) || (x + 1, y + 1) == (j, i)),
                    "Duplicate bond"
                );
                m.bonds.push((i - 1, j - 1, order as u8));
            }
            ensure!(
                lines.next() == Some("M  END"),
                "Unsupported property record or missing M  END"
            );
            let rest = lines.collect::<Vec<_>>();
            ensure!(
                rest.is_empty() || rest == ["$$$$"],
                "SDF metadata or multiple conformers unsupported"
            );
        }
        "crambin" | "dna" => {
            let (id, marker) = if format == "dna" {
                ("1BNA", "C4'")
            } else {
                ("1CRN", "CA")
            };
            ensure!(
                raw == data::raw(id)?,
                "Only the pinned PDB model is supported"
            );
            m.backbone = true;
            let mut previous_chain = "";
            for line in lines.filter(|s| {
                s.starts_with("ATOM  ") && s[12..16].trim() == marker && s[16..17].trim().is_empty()
            }) {
                let i = m.atoms.len();
                m.atoms.push(atom(
                    format!(
                        "{} {} {} · {marker}",
                        &line[21..22],
                        line[17..20].trim(),
                        line[22..26].trim()
                    ),
                    "C",
                    [
                        line[30..38].trim(),
                        line[38..46].trim(),
                        line[46..54].trim(),
                    ],
                    None,
                )?);
                if previous_chain == &line[21..22] {
                    m.bonds.push((i - 1, i, 1));
                }
                previous_chain = &line[21..22];
            }
        }
        _ => bail!("Supported imports are single-frame XYZ and single-record V2000 MOL/SDF"),
    }
    Ok(m)
}
impl Molecule {
    pub fn measure(&self, ids: &[usize]) -> Result<(f64, &'static str)> {
        let a = ids
            .iter()
            .map(|i| {
                i.checked_sub(1)
                    .and_then(|n| self.atoms.get(n))
                    .map(|a| a.position)
                    .context("Atom index out of range")
            })
            .collect::<Result<Vec<_>>>()?;
        let unit = |v: V| {
            ensure!(v.norm() > 1e-10, "Degenerate measurement");
            Ok(v.unit())
        };
        Ok(match a.as_slice() {
            [p, q] => ((*p - *q).norm(), "Å"),
            [p, q, r] => (
                unit(*p - *q)?
                    .dot(unit(*r - *q)?)
                    .clamp(-1., 1.)
                    .acos()
                    .to_degrees(),
                "deg",
            ),
            [p, q, r, s] => {
                let b = unit(*r - *q)?;
                let n = unit((*q - *p).cross(b))?;
                let k = unit(b.cross(*s - *r))?;
                (n.cross(k).dot(b).atan2(n.dot(k)).to_degrees(), "deg")
            }
            _ => bail!("Choose two, three or four 1-based atom indices"),
        })
    }
}

#[derive(Clone, Default, serde::Deserialize, Serialize)]
pub struct Edits {
    pub commands: Vec<String>,
    pub applied: usize,
}
impl Edits {
    pub fn model(&self, raw: &str, format: &str) -> Result<Molecule> {
        ensure!(
            self.commands.len() <= 64
                && self.applied <= self.commands.len()
                && self
                    .commands
                    .iter()
                    .all(|s| s.len() <= 100 && s.bytes().all(|b| (32..127).contains(&b))),
            "Invalid edit history"
        );
        let mut m = parse(raw, format)?;
        ensure!(
            !m.backbone || self.commands.is_empty(),
            "Backbone projection is read-only"
        );
        for (step, cmd) in self.commands[..self.applied].iter().enumerate() {
            let args = cmd.split_whitespace().collect::<Vec<_>>();
            let index = |s: &str| -> Result<usize> {
                let i = s.parse::<usize>()?;
                ensure!((1..=m.atoms.len()).contains(&i), "Atom index out of range");
                Ok(i - 1)
            };
            match args.as_slice() {
                ["move", i, x, y, z] => {
                    let i = index(i)?;
                    let a = &mut m.atoms[i];
                    a.position = atom(a.label.clone(), &a.symbol, [x, y, z], a.charge)?.position;
                }
                ["add", s, x, y, z] => {
                    ensure!(m.atoms.len() < 96, "Atom limit");
                    m.atoms
                        .push(atom(format!("{s}+{}", step + 1), s, [x, y, z], Some(0))?);
                }
                ["remove", i] => {
                    let i = index(i)?;
                    ensure!(m.atoms.len() > 1, "Last atom");
                    m.atoms.remove(i);
                    m.bonds.retain(|&(a, b, _)| a != i && b != i);
                    for (a, b, _) in &mut m.bonds {
                        *a -= usize::from(*a > i);
                        *b -= usize::from(*b > i);
                    }
                }
                ["bond", i, j, b] => {
                    let (i, j, b) = (index(i)?, index(j)?, b.parse::<u8>()?);
                    ensure!(i != j && b <= 3, "Bond order 0–3, distinct atoms required");
                    m.bonds
                        .retain(|&(x, y, _)| (x, y) != (i, j) && (x, y) != (j, i));
                    if b != 0 {
                        ensure!(m.bonds.len() < 144, "Bond limit");
                        m.bonds.push((i, j, b));
                    }
                }
                _ => {
                    bail!("Use move INDEX x y z, add ELEMENT x y z, remove INDEX or bond I J ORDER")
                }
            }
        }
        Ok(m)
    }
}
impl Molecule {
    pub fn overbonded(&self) -> bool {
        if self.backbone {
            return false;
        }
        self.atoms.iter().enumerate().any(|(i, a)| {
            let max = match a.symbol.as_str() {
                "H" => 1,
                "C" => 4,
                "N" => {
                    if a.charge == Some(1) {
                        4
                    } else {
                        3
                    }
                }
                "O" => {
                    if a.charge == Some(1) {
                        3
                    } else {
                        2
                    }
                }
                _ => return false,
            };
            self.bonds
                .iter()
                .filter(|(x, y, _)| *x == i || *y == i)
                .map(|(_, _, b)| u32::from(*b))
                .sum::<u32>()
                > max
        })
    }
}
