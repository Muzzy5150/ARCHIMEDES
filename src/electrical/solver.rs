//! Dense complex modified nodal analysis. Branch current is positive A to B.
use super::circuit::*;
use anyhow::{Result, bail, ensure};
use num_complex::Complex64 as Z;
use serde::Serialize;
use std::collections::BTreeMap;
#[derive(Clone, Copy)]
enum Analysis {
    Dc,
    Ac(f64),
    Step { time: f64, dt: f64 },
}
#[derive(Default, Clone, Serialize)]
pub struct Point {
    pub voltage: BTreeMap<String, f64>,
    pub current: BTreeMap<String, f64>,
    pub power: BTreeMap<String, f64>,
}
#[derive(Default, Clone, Serialize)]
pub struct Trace {
    pub time_s: Vec<f64>,
    pub input_v: Vec<f64>,
    pub output_v: Vec<f64>,
}
#[derive(Clone, Serialize)]
pub struct Frequency {
    pub hz: f64,
    pub gain: f64,
    pub phase_deg: f64,
}
struct System<'a> {
    c: &'a Circuit,
    pins: Vec<(usize, usize)>,
    gate: Vec<Option<usize>>,
    branch: Vec<Option<usize>>,
    size: usize,
    ground: usize,
}
impl<'a> System<'a> {
    fn new(c: &'a Circuit) -> Result<Self> {
        c.validate()?;
        ensure!(!c.parts.is_empty(), "Empty circuit");
        let ground = c.node("0")?;
        let mut size = c.nodes.len();
        let mut pins = vec![];
        let mut gate = vec![];
        let mut branch = vec![];
        for p in &c.parts {
            pins.push((c.node(&p.a)?, c.node(&p.b)?));
            gate.push(p.control.as_ref().map(|s| c.node(s)).transpose()?);
            branch.push(if "VWLO".contains(p.kind()) {
                let idx = size;
                size += 1;
                Some(idx)
            } else {
                None
            });
        }
        ensure!(size <= 32, "MNA limit is 32 unknowns");
        Ok(Self {
            c,
            pins,
            gate,
            branch,
            size,
            ground,
        })
    }
    fn solve(&self, mode: Analysis, prev: &[Z]) -> Result<(Vec<Z>, Vec<Z>)> {
        let n = self.size;
        let mut guess = prev.to_vec();
        let c = self.c;
        let nonlinear = c.parts.iter().any(|p| "DM".contains(p.kind()));
        ensure!(
            !(nonlinear && matches!(mode, Analysis::Ac(_))),
            "AC analysis requires linear components"
        );
        for _ in 0..16 {
            let mut m = vec![vec![Z::default(); n + 1]; n];
            let mut adm = vec![(Z::default(), Z::default()); c.parts.len()];
            let mut states = vec![];
            for (j, p) in c.parts.iter().enumerate() {
                let (a, b) = self.pins[j];
                let v = p.value;
                let mut g = Z::default();
                let mut injection = Z::default();
                if let Some(k) = self.branch[j] {
                    m[a][k] += 1.;
                    m[b][k] -= 1.;
                    if p.kind() == 'O' {
                        m[k][self.gate[j].unwrap()] += 1.;
                        m[k][c.node(p.minus.as_ref().unwrap())?] -= 1.;
                    } else {
                        m[k][a] += 1.;
                        m[k][b] -= 1.;
                    }
                    match p.kind() {
                        'V' => {
                            m[k][n] = match mode {
                                Analysis::Ac(_) => Z::from(if p.id == "V1" { 1. } else { 0. }),
                                Analysis::Step { time, .. } if p.id == "V1" => {
                                    Z::from(c.offset + v * c.signal(time))
                                }
                                _ => Z::from(v),
                            }
                        }
                        'L' => match mode {
                            Analysis::Ac(w) => m[k][k] -= Z::new(0., w * v),
                            Analysis::Step { dt, .. } => {
                                m[k][k] -= v / dt;
                                m[k][n] -= prev[k] * (v / dt)
                            }
                            _ => (),
                        },
                        _ => (),
                    }
                } else {
                    match p.kind() {
                        'R' => g = Z::from(1. / v),
                        'C' => match mode {
                            Analysis::Ac(w) => g = Z::new(0., w * v),
                            Analysis::Step { dt, .. } => {
                                g = Z::from(v / dt);
                                injection = -g * (prev[a] - prev[b]);
                            }
                            _ => (),
                        },
                        'I' => {
                            injection = Z::from(if matches!(mode, Analysis::Ac(_)) {
                                0.
                            } else {
                                v
                            })
                        }
                        'D' => {
                            let on = (guess[a] - guess[b]).re > v;
                            states.push((j, on));
                            g = Z::from(if on { 1. } else { 1e-9 });
                            if on {
                                injection = Z::from(-(1. - 1e-9) * v)
                            }
                        }
                        'M' => {
                            let on = (guess[self.gate[j].unwrap()] - guess[b]).re >= v;
                            states.push((j, on));
                            g = Z::from(if on { 0.1 } else { 1e-9 })
                        }
                        _ => unreachable!(),
                    }
                    m[a][a] += g;
                    m[b][b] += g;
                    m[a][b] -= g;
                    m[b][a] -= g;
                    m[a][n] -= injection;
                    m[b][n] += injection;
                }
                adm[j] = (g, injection);
            }
            m[self.ground].fill(Z::default());
            m[self.ground][self.ground] = Z::from(1.);
            let x = eliminate(m)?;
            if states.iter().all(|&(j, on)| {
                let (a, b) = self.pins[j];
                let p = &c.parts[j];
                on == if let Some(g) = self.gate[j] {
                    (x[g] - x[b]).re >= p.value
                } else {
                    (x[a] - x[b]).re > p.value
                }
            }) {
                let currents = self
                    .pins
                    .iter()
                    .enumerate()
                    .map(|(j, &(a, b))| {
                        self.branch[j].map_or_else(|| adm[j].0 * (x[a] - x[b]) + adm[j].1, |k| x[k])
                    })
                    .collect();
                return Ok((x, currents));
            }
            guess = x;
        }
        bail!("Piecewise-linear operating point failed to settle in 16 iterations")
    }
}
fn eliminate(mut m: Vec<Vec<Z>>) -> Result<Vec<Z>> {
    let n = m.len();
    for i in 0..n {
        let row = (i..n)
            .max_by(|&a, &b| m[a][i].norm_sqr().total_cmp(&m[b][i].norm_sqr()))
            .unwrap();
        ensure!(
            m[row][i].norm() > 1e-15,
            "Singular or ill-conditioned circuit. Check floating nodes and ideal-source loops"
        );
        m.swap(i, row);
        let (head, tail) = m.split_at_mut(i + 1);
        let pivot = &head[i];
        for row in tail {
            let factor = row[i] / pivot[i];
            if factor.norm_sqr() > 0. {
                for j in i + 1..=n {
                    row[j] -= factor * pivot[j]
                }
            }
        }
    }
    let mut x = vec![Z::default(); n];
    for i in (0..n).rev() {
        let sum: Z = (i + 1..n).map(|j| m[i][j] * x[j]).sum();
        x[i] = (m[i][n] - sum) / m[i][i];
        ensure!(
            x[i].is_finite() && x[i].norm() < 1e16,
            "Out-of-range solution"
        );
    }
    Ok(x)
}
pub fn dc(c: &Circuit) -> Result<Point> {
    let s = System::new(c)?;
    let (x, i) = s.solve(Analysis::Dc, &vec![Z::default(); s.size])?;
    let mut out = Point::default();
    for (j, n) in c.nodes.iter().enumerate() {
        out.voltage.insert(n.id.clone(), x[j].re);
    }
    for (j, p) in c.parts.iter().enumerate() {
        out.current.insert(p.id.clone(), i[j].re);
        let (a, b) = s.pins[j];
        out.power.insert(p.id.clone(), i[j].re * (x[a] - x[b]).re);
    }
    Ok(out)
}
pub fn transient(c: &Circuit) -> Result<Trace> {
    let s = System::new(c)?;
    // Bound cubic factorization work before allocating the trace.
    ensure!(
        s.size.pow(3) * c.samples <= 8_000_000,
        "Reduce sample count for this matrix size"
    );
    let probe = c.node(&c.probe)?;
    let drive = c.parts.iter().position(|p| p.id == "V1");
    let dt = c.span / c.samples as f64;
    let mut last = vec![Z::default(); s.size];
    let mut out = Trace::default();
    for i in 1..=c.samples {
        let t = i as f64 * dt;
        let (x, _) = s.solve(Analysis::Step { time: t, dt }, &last)?;
        out.time_s.push(t);
        out.input_v.push(drive.map_or(0., |j| {
            let (a, b) = s.pins[j];
            (x[a] - x[b]).re
        }));
        out.output_v.push(x[probe].re);
        last = x;
    }
    Ok(out)
}
pub fn ac(c: &Circuit) -> Result<Vec<Frequency>> {
    let s = System::new(c)?;
    ensure!(
        c.parts.iter().any(|p| p.id == "V1"),
        "AC requires V1 as unit drive"
    );
    let probe = c.node(&c.probe)?;
    let zero = vec![Z::default(); s.size];
    (0..121)
        .map(|i| {
            let hz = 10f64.powf(i as f64 / 20.);
            let (x, _) = s.solve(Analysis::Ac(std::f64::consts::TAU * hz), &zero)?;
            Ok(Frequency {
                hz,
                gain: x[probe].norm(),
                phase_deg: x[probe].arg().to_degrees(),
            })
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn circuit_laws() {
        let p = dc(&example("divider").unwrap()).unwrap();
        assert!((p.voltage["out"] - 10. / 3.).abs() < 1e-12);
        assert!(p.power.values().sum::<f64>().abs() < 1e-14);
        assert!((p.current["V1"] + p.current["R1"]).abs() < 1e-12);
        let mut c = example("rc").unwrap();
        let tr = transient(&c).unwrap();
        let k = 31;
        assert!((tr.output_v[k] - 5. * (1. - (-1f64).exp())).abs() < 0.03);
        let a = ac(&c).unwrap();
        assert!(
            (a[40].gain - 1. / (1. + (0.2 * std::f64::consts::PI).powi(2)).sqrt()).abs() < 1e-12
        );
        c.add_node("float", 0, 0);
        assert!(dc(&c).is_err());
    }
    #[test]
    fn models() {
        for name in EXAMPLES {
            let c = example(name).unwrap();
            dc(&c).unwrap();
            transient(&c).unwrap();
        }
        let c = example("switch").unwrap();
        let t = transient(&c).unwrap();
        assert!(t.output_v.iter().any(|v| *v < 0.06) && t.output_v.iter().any(|v| *v > 4.9));
    }
}
