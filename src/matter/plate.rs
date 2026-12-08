use super::{data, event::Event, molecule, orbit};
use crate::visual::{
    math::V,
    mesh::{BLUE, BRASS, IVORY, Mesh, OLIVE, Scene},
    surface,
};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
#[derive(Clone, Serialize, Deserialize)]
pub enum Plate {
    Structure {
        id: String,
        format: String,
        raw: String,
        #[serde(default)]
        edits: molecule::Edits,
        space_fill: bool,
        measure: Vec<usize>,
    },
    Experiment(super::experiment::Experiment),
    Spectrum(super::spectra::Spectrum),
    Cell {
        raw: String,
        replicas: usize,
    },
    Candidate,
    Collision {
        index: usize,
        digest: String,
    },
    Orbital {
        state: String,
    },
    Crystal {
        kind: String,
        a: f64,
        hkl: [i32; 3],
        wavelength: f64,
    },
}
pub(super) fn ball(scene: &mut Scene, label: &str, p: V, r: f64, color: [u8; 3]) {
    let mut mesh = surface::sphere(14);
    for v in &mut mesh.vertices {
        *v = p + *v * r;
    }
    scene.add(label, mesh, color);
}
fn stick(scene: &mut Scene, label: &str, a: V, b: V, r: f64, color: [u8; 3]) {
    let axis = (b - a).unit();
    let u = axis
        .cross(if axis.2.abs() < 0.9 {
            V(0., 0., 1.)
        } else {
            V(1., 0., 0.)
        })
        .unit();
    let v = axis.cross(u);
    let mesh = surface::patch(10, 1, true, false, |t, h| {
        let (s, c) = (t * std::f64::consts::TAU).sin_cos();
        a + (b - a) * h + (u * c + v * s) * r
    });
    scene.add(label, mesh, color);
}
impl Plate {
    pub fn molecule(id: &str) -> Result<Self> {
        let format = match id {
            "1CRN" => "crambin",
            "1BNA" => "dna",
            _ => "sdf",
        };
        Ok(Self::Structure {
            id: id.into(),
            format: format.into(),
            raw: data::raw(id)?.into(),
            edits: Default::default(),
            space_fill: false,
            measure: vec![],
        })
    }
    pub fn collision(index: usize) -> Result<Self> {
        Event::load(index)?;
        Ok(Self::Collision {
            index,
            digest: data::digest(data::raw("CMS-301")?),
        })
    }
    pub fn title(&self) -> &str {
        match self {
            Self::Experiment(e) => match e.kind.as_str() {
                "thermo" => "Ideal gas chamber",
                "nuclear" => "Statistical decay",
                _ => "Harmonic dimer",
            },
            Self::Spectrum(_) => "Atomic spectroscopy",
            Self::Cell { raw, .. } => {
                if data::silicon_source(raw).is_some() {
                    "Silicon · single crystal"
                } else {
                    "Crystalline unit cell"
                }
            }
            Self::Candidate => "Diphoton candidate",
            Self::Structure { id, .. } => data::meta(id)
                .ok()
                .and_then(|m| m["name"].as_str())
                .unwrap_or("Imported molecule"),
            Self::Collision { .. } => "Dimuon momenta",
            Self::Orbital { state } => state,
            Self::Crystal { kind, .. } => kind,
        }
    }
    pub fn report(&self) -> Result<Value> {
        Ok(match self {
            Self::Structure {
                id,
                format,
                raw,
                measure,
                edits,
                ..
            } => {
                let source = if id == "operator" {
                    Value::Null
                } else {
                    ensure!(raw == data::raw(id)?, "Source digest mismatch");
                    data::meta(id)?.clone()
                };
                let model = edits.model(raw, format)?;
                let value = if measure.is_empty() {
                    None
                } else {
                    Some(model.measure(measure)?)
                };
                json!({"model":model,"edits":edits,"valence_warning":model.overbonded(),"dataset":source,"sha256":data::digest(raw),"atom_indices":measure,"measurement":value,"coordinates":"angstrom","bond_indices":"zero-based","annotations":"Only element, coordinate, charge code and bond order interpreted. Other V2000 fields retained in original record.","original":raw})
            }
            Self::Cell { raw, replicas } => {
                let cell = super::crystal::Cell::parse(raw)?;
                ensure!(
                    (1..=3).contains(replicas) && cell.sites.len() * replicas.pow(3) <= 200,
                    "Crystal replication limit"
                );
                let mut r = cell.report();
                r["source_sha256"] = json!(data::digest(raw));
                r["replicas_per_axis"] = json!(replicas);
                if let Some(source) = data::silicon_source(raw) {
                    r["dataset"] = source.clone();
                    r["material"] = serde_json::from_str(data::raw("Si-100")?)?;
                    r["property_source"] = data::meta("Si-100")?.clone();
                }
                r
            }
            Self::Spectrum(st) => st.report()?,
            Self::Experiment(e) => e.evaluate()?.report,
            Self::Candidate => {
                json!({"dataset":data::meta("CMS-300")?,"event":serde_json::from_str::<Value>(data::raw("CMS-300")?)?})
            }
            Self::Collision { index, digest } => {
                ensure!(
                    data::meta("CMS-301")?["sha256"] == *digest,
                    "Dataset changed"
                );
                json!({"dataset":data::meta("CMS-301")?,"pair":Event::load(*index)?,"mass_units":"GeV/c²","formula":"M²=(E1+E2)²-|p1+p2|², c=1"})
            }
            Self::Crystal {
                kind,
                a,
                hkl,
                wavelength,
            } => {
                ensure!(
                    ["sc", "bcc", "fcc", "diamond"].contains(&kind.as_str())
                        && (1.0..=20.).contains(a)
                        && (0.01..=10.).contains(wavelength)
                        && hkl.iter().all(|j| (-12..=12).contains(j))
                        && *hkl != [0; 3],
                    "Invalid cubic cell or Miller indices"
                );
                let d = a / (hkl.iter().map(|x| f64::from(*x).powi(2)).sum::<f64>()).sqrt();
                let sine = wavelength / (2. * d);
                json!({"classification":"ANALYTICAL MODEL","unit_cell":kind,"a_angstrom":a,"volume_angstrom3":a.powi(3),"hkl":hkl,"d_angstrom":d,"lambda_angstrom":wavelength,"geometric_2theta_deg":(sine<=1.).then(||2.*sine.asin().to_degrees())})
            }
            Self::Orbital { state } => {
                ensure!(orbit::STATES.contains(&state.as_str()), "Unknown orbital");
                let n = state[..1].parse::<usize>()?;
                let l = match &state[1..2] {
                    "s" => 0,
                    "p" => 1,
                    _ => 2,
                };
                json!({"classification":"ANALYTICAL MODEL","orbital":state,"n":n,"l":l,"radial_nodes":n-l-1,"angular_nodes":l,"E_hartree":-0.5/(n*n) as f64,"model":"Nonrelativistic hydrogen, infinite nuclear mass, real Cartesian basis"})
            }
        })
    }
    pub fn draw(&self, s: &mut Scene) -> Result<String> {
        if let Self::Experiment(e) = self {
            return e.draw(s);
        }
        let report = self.report()?;
        match self {
            Self::Structure {
                format,
                raw,
                space_fill,
                edits,
                measure,
                id,
            } => {
                let m = edits.model(raw, format)?;
                for atom in &m.atoms {
                    let (color, r) = match atom.symbol.as_str() {
                        "H" => (IVORY, 1.2),
                        "C" => ([116, 126, 132], 1.7),
                        "O" => ([207, 85, 72], 1.52),
                        "N" => ([97, 140, 209], 1.55),
                        _ => (BRASS, 1.65),
                    };
                    ball(
                        s,
                        &atom.label,
                        atom.position,
                        if m.backbone {
                            0.6
                        } else if *space_fill {
                            r
                        } else {
                            r * 0.24
                        },
                        color,
                    );
                }
                if !space_fill {
                    for &(i, j, order) in &m.bonds {
                        let (a, b) = (&m.atoms[i], &m.atoms[j]);
                        ensure!(
                            (a.position - b.position).norm() > 1e-9,
                            "Overlapping bonded sites"
                        );
                        stick(
                            s,
                            &format!("{}–{} · {order}", a.label, b.label),
                            a.position,
                            b.position,
                            if m.backbone { 0.23 } else { 0.11 },
                            if m.backbone { OLIVE } else { BRASS },
                        );
                    }
                }
                let classification = if edits.applied > 0 {
                    if m.overbonded() {
                        "EDITED · valence warning"
                    } else {
                        "EDITED GEOMETRY"
                    }
                } else {
                    report["dataset"]["classification"]
                        .as_str()
                        .unwrap_or("OPERATOR COORDINATES · origin unspecified")
                };
                Ok(if !measure.is_empty() {
                    let (v, u) = m.measure(measure)?;
                    format!("{classification}  ·  {measure:?}   {v:.5} {u}")
                } else {
                    format!(
                        "{classification}  ·  {id}  ·  {} sites  ·  Å",
                        m.atoms.len()
                    )
                })
            }
            Self::Experiment(_) => unreachable!(),
            Self::Cell { raw, replicas } => {
                let c = super::crystal::Cell::parse(raw)?;
                c.draw(s, *replicas)?;
                Ok(format!(
                    "{}   ·   {}   ·   {} sites / cell   ·   {} × {} × {}",
                    if raw == data::SILICON {
                        "COMPUTED STRUCTURE · Materials Project mp-149"
                    } else if data::silicon_source(raw).is_some() {
                        "EXPERIMENTALLY DETERMINED · COD 9008565 · local historical copy"
                    } else {
                        "OPERATOR CIF"
                    },
                    c.group,
                    c.sites.len(),
                    replicas,
                    replicas,
                    replicas
                ))
            }
            Self::Spectrum(st) => st.draw(s),
            Self::Candidate => super::candidate::draw(s),
            Self::Collision { index, .. } => {
                let ev = Event::load(*index)?;
                let scale = ev
                    .muons
                    .iter()
                    .map(|m| m.momentum.norm())
                    .fold(0., f64::max);
                for (i, m) in ev.muons.iter().enumerate() {
                    let c = if i == 0 { BRASS } else { BLUE };
                    stick(
                        s,
                        &format!("Muon {} momentum", i + 1),
                        V::default(),
                        m.momentum,
                        scale * 0.012,
                        c,
                    );
                    ball(
                        s,
                        &format!("Muon {} tip", i + 1),
                        m.momentum,
                        scale * 0.028,
                        c,
                    );
                }
                for (i, c) in ["px", "py", "pz"].iter().enumerate() {
                    let mut v = [0.; 3];
                    v[i] = scale * 0.85;
                    let p = V(v[0], v[1], v[2]);
                    s.add(c, Mesh::curve(vec![-p, p]), [83, 94, 98]);
                }
                Ok(format!(
                    "CMS 2010   ·   run {}   ·   event {}   ·   Mμμ = {:.5} GeV/c²",
                    ev.run, ev.event, ev.mass
                ))
            }
            Self::Orbital { state } => orbit::draw(state, s),
            Self::Crystal { kind, a, hkl, .. } => {
                super::crystal::plane(s, *hkl, *a);
                let mut sites = vec![];
                for x in 0..=2 {
                    for y in 0..=2 {
                        for z in 0..=2 {
                            let odd = (x % 2 + y % 2 + z % 2) as usize;
                            if odd == 0
                                || kind == "bcc" && odd == 3
                                || (kind == "fcc" || kind == "diamond") && odd == 2
                            {
                                sites.push(V(x as f64, y as f64, z as f64) * 0.5)
                            }
                        }
                    }
                }
                if kind == "diamond" {
                    for (x, y, z) in [(1, 1, 1), (1, 3, 3), (3, 1, 3), (3, 3, 1)] {
                        sites.push(V(x as f64, y as f64, z as f64) * 0.25)
                    }
                }
                for (i, p) in sites.iter().enumerate() {
                    ball(s, &format!("Site {}", i + 1), *p * *a, 0.055 * a, BLUE)
                }
                for p in &sites[..] {
                    for q in &sites {
                        let diff = *q - *p;
                        if diff == V(1., 0., 0.) || diff == V(0., 1., 0.) || diff == V(0., 0., 1.) {
                            s.add("Translation", Mesh::curve(vec![*p * *a, *q * *a]), BRASS);
                        }
                    }
                }
                Ok(format!(
                    "IDEAL CUBIC CELL   ·   a = {a:.3} Å   ·   d = {:.4} Å   ·   first-order Bragg geometry",
                    report["d_angstrom"].as_f64().unwrap()
                ))
            }
        }
    }
}
