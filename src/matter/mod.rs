mod candidate;
mod crystal;
pub(crate) mod data;
mod event;
mod experiment;
mod molecule;
mod orbit;
mod plate;
mod screen;
mod spectra;
use self::event::Event;
use crate::{
    app::{App, Screen},
    visual::{Source, Study, raster::Mode},
};
use anyhow::{Context, Result, bail, ensure};
use crossterm::event::KeyCode as K;
pub use plate::Plate;
pub use screen::{Desk, draw, mouse};
use serde_json::{Value, json};
use std::{fs::File, io::Read, path::Path};
const MOLECULES: [&str; 18] = [
    "CFF", "HOH", "EOH", "BNZ", "CO2", "OXY", "NH3", "BGC", "GLY", "ALA", "URA", "ADN", "1CRN",
    "1BNA", "AIN", "TYL", "ASC", "IBP",
];
pub const TOPICS: [(&str, &str); 14] = [
    ("elements", "01   Periodic table"),
    ("molecules", "02   Molecular studio"),
    ("orbitals", "03   Atomic physics · orbitals"),
    ("spectra", "       Atomic spectra"),
    ("dynamics", "04   Molecular dynamics"),
    ("crystals", "05   Crystallography"),
    ("materials", "06   Materials science"),
    ("thermo", "07   Thermodynamics"),
    ("nuclear", "08   Nuclear physics"),
    ("particles", "09   Standard Model"),
    ("collisions", "10   Collision observatory"),
    ("candidate", "       Diphoton event display"),
    ("archive", "11   Scientific archive"),
    ("notes", "12   Personal experiments"),
];
fn load(args: &[&str]) -> Result<Plate> {
    match args {
        [kind @ ("dynamics" | "thermo" | "nuclear"), rest @ ..] => {
            let mut e = experiment::Experiment::new(kind);
            match rest {
                [] => (),
                [step] => e.step = step.parse()?,
                [step, scale] => {
                    e.step = step.parse()?;
                    e.scale = scale.parse()?;
                }
                [step, scale, count, seed] if *kind != "dynamics" => {
                    e.step = step.parse()?;
                    e.scale = scale.parse()?;
                    e.count = count.parse()?;
                    e.seed = seed.parse()?;
                }
                _ => bail!(
                    "Expected step, model parameter, and optional count and seed for ensembles"
                ),
            }
            e.evaluate()?;
            Ok(Plate::Experiment(e))
        }
        ["spectra", rest @ ..] => {
            let (species, csv, beta) = match rest {
                [] => ("H", None, 0.),
                [b] => ("H", None, b.parse()?),
                ["open", species, file, tail @ ..] if tail.len() <= 1 => {
                    let bytes = crate::geometry::read_limited(Path::new(file), 65536)?;
                    (
                        *species,
                        Some(String::from_utf8(bytes)?),
                        tail.first().unwrap_or(&"0").parse()?,
                    )
                }
                _ => bail!("Expected spectra [beta] or spectra open SPECIES FILE [beta]"),
            };
            let st = spectra::Spectrum {
                species: species.into(),
                csv,
                beta,
            };
            st.report()?;
            Ok(Plate::Spectrum(st))
        }
        ["materials"] | ["materials", "silicon"] | ["crystals", "silicon"] => Ok(Plate::Cell {
            raw: data::SILICON.into(),
            replicas: 1,
        }),
        ["crystals", "open", file] => {
            let raw = String::from_utf8(crate::geometry::read_limited(Path::new(file), 65536)?)?;
            crystal::Cell::parse(&raw)?;
            Ok(Plate::Cell { raw, replicas: 1 })
        }
        ["molecules"] => Plate::molecule("CFF"),
        ["molecules", id] => {
            let id = MOLECULES
                .iter()
                .find(|s| {
                    s.eq_ignore_ascii_case(id)
                        || data::meta(s)
                            .ok()
                            .and_then(|m| m["name"].as_str())
                            .is_some_and(|n| n.eq_ignore_ascii_case(id))
                })
                .context("Unknown molecule")?;
            Plate::molecule(id)
        }
        ["molecule", "open", path] => {
            let path = Path::new(path);
            let format = path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            ensure!(
                ["xyz", "mol", "sdf"].contains(&format.as_str()),
                "Expected XYZ, MOL or SDF"
            );
            ensure!(path.metadata()?.is_file(), "Expected regular file");
            let mut raw = String::new();
            File::open(path)?.take(65537).read_to_string(&mut raw)?;
            molecule::parse(&raw, &format)?;
            Ok(Plate::Structure {
                id: "operator".into(),
                raw,
                format,
                measure: vec![],
                edits: Default::default(),
                space_fill: false,
            })
        }
        ["atom" | "orbitals", rest @ ..] if rest.len() <= 1 => {
            let state = rest.first().copied().unwrap_or("2pz");
            ensure!(
                orbit::STATES.contains(&state),
                "Expected 1s, 2s, 2pz, 3s, 3pz, 3dz2 or 3dxy"
            );
            Ok(Plate::Orbital {
                state: state.into(),
            })
        }
        ["collisions", "candidate"] | ["candidate"] => Ok(Plate::Candidate),
        ["collisions", rest @ ..] if rest.len() <= 1 => {
            Plate::collision(rest.first().unwrap_or(&"2").parse()?)
        }
        ["crystals", rest @ ..] => {
            let (kind, a, hkl, wavelength) = match rest {
                [] => ("diamond", 5.43, [1, 1, 1], 1.5406),
                [kind] => (*kind, 5.43, [1, 1, 1], 1.5406),
                [kind, a, h, k, l, w] => (
                    *kind,
                    a.parse()?,
                    [h.parse()?, k.parse()?, l.parse()?],
                    w.parse()?,
                ),
                _ => bail!("Expected crystals KIND [a h k l wavelength]"),
            };
            let p = Plate::Crystal {
                kind: kind.into(),
                a,
                hkl,
                wavelength,
            };
            p.report()?;
            Ok(p)
        }
        _ => bail!(
            "Use elements, molecules, molecule open FILE, orbitals, crystals, collisions or datasets"
        ),
    }
}
fn element_report(s: &str) -> Result<Value> {
    let e = &data::ELEMENTS[data::element(s)?];
    let mut out = e.clone();
    out["standard_atomic_weight"] = data::WEIGHTS[e["symbol"].as_str().unwrap()].clone();
    out["sources"] = json!([data::meta("elements")?, data::meta("weights")?]);
    Ok(out)
}
pub fn selected_record(a: &App) -> Result<Value> {
    if a.matter.table {
        let entry = &data::ELEMENTS[a.matter.element];
        return Ok(
            json!({"origin":"element reference","element":element_report(entry["symbol"].as_str().context("Missing symbol")?)?}),
        );
    }
    if a.matter.particles {
        return Ok(
            json!({"origin":"particle reference","particle":data::PARTICLES[a.matter.particle],"dataset":data::meta("PDG-2024")?}),
        );
    }
    bail!("Select an element or particle before capture")
}
pub fn batch(args: &[String], structured: bool) -> Result<bool> {
    let words = args.iter().map(String::as_str).collect::<Vec<_>>();
    let result = match words.as_slice() {
        ["particles"] if structured => {
            json!({"dataset":data::meta("PDG-2024")?,"particles":*data::PARTICLES})
        }
        ["orbitals", "sample", state, x, y, z] => {
            ensure!(orbit::STATES.contains(state), "Unknown orbital");
            let p = crate::visual::math::V(x.parse()?, y.parse()?, z.parse()?);
            ensure!(p.valid(), "Invalid atomic-unit coordinate");
            let psi = orbit::amplitude(state, p);
            json!({"state":state,"position_a0":p,"psi_a0_pow_minus_3_over_2":psi,"density_a0_pow_minus_3":psi*psi,"phase_rad":if psi==0.{None}else if psi<0.{Some(std::f64::consts::PI)}else{Some(0.)}})
        }
        ["datasets"] => {
            for m in data::MANIFEST.iter() {
                data::raw(m["id"].as_str().unwrap())?;
            }
            json!(*data::MANIFEST)
        }
        ["measure", id, indices @ ..] => {
            let mut p = load(&["molecules", id])?;
            set_measure(&mut p, indices)?;
            p.report()?
        }
        _ if !structured => return Ok(false),
        ["elements", names @ ..] if !names.is_empty() => json!(
            names
                .iter()
                .map(|n| element_report(n))
                .collect::<Result<Vec<_>>>()?
        ),
        ["elements"] => json!(
            (1..=118)
                .map(|i| element_report(&i.to_string()))
                .collect::<Result<Vec<_>>>()?
        ),
        [] => json!(TOPICS),
        _ => load(&words)?.report()?,
    };
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(true)
}
fn set_measure(p: &mut Plate, args: &[&str]) -> Result<()> {
    let Plate::Structure {
        measure,
        edits,
        format,
        raw,
        ..
    } = p
    else {
        bail!("Select a molecule first")
    };
    let ids = args
        .iter()
        .map(|i| i.parse())
        .collect::<std::result::Result<Vec<_>, _>>()?;
    edits.model(raw, format)?.measure(&ids)?;
    *measure = ids;
    Ok(())
}
fn display(a: &mut App, p: Plate) -> Result<()> {
    a.visual.replace(
        Study {
            model: p.title().into(),
            source: Source::Matter(p),
            grid: false,
            mode: Mode::Shaded,
            ..Default::default()
        },
        true,
    )?;
    if matches!(a.visual.study.source, Source::Matter(Plate::Spectrum(_))) {
        a.visual.study.camera.rotation = Default::default();
    }
    a.visual.catalogue = false;
    a.selected = 13;
    a.screen = Screen::Visual;
    a.playing = false;
    Ok(())
}
pub fn open(a: &mut App, args: &[&str]) -> Result<()> {
    match args {
        [] => {
            a.selected = 13;
            a.playing = false;
            a.screen = Screen::Matter;
            a.matter.particles = false;
            a.matter.table = false;
            Ok(())
        }
        ["particles", rest @ ..] if rest.len() <= 1 => {
            if let Some(id) = rest.first() {
                a.matter.particle = data::PARTICLES
                    .iter()
                    .position(|p| {
                        id.parse::<i64>().is_ok_and(|n| p["id"] == n)
                            || p["name"]
                                .as_str()
                                .is_some_and(|n| n.eq_ignore_ascii_case(id))
                    })
                    .context("Unknown particle identifier")?;
            }
            open(a, &[])?;
            a.matter.particles = true;
            Ok(())
        }
        ["elements", rest @ ..] if rest.len() <= 2 => {
            a.matter.particles = false;
            if let Some(s) = rest.first() {
                a.matter.element = data::element(s)?;
            }
            a.matter.compare = rest.get(1).map(|s| data::element(s)).transpose()?;
            a.selected = 13;
            a.playing = false;
            a.screen = Screen::Matter;
            a.matter.table = true;
            Ok(())
        }
        ["archive"] => {
            let ids = a
                .store
                .entries
                .iter()
                .enumerate()
                .filter_map(|(i, e)| (150..=153).contains(&e.id).then_some(i))
                .collect();
            a.results(ids, "Matter and particle dossiers");
            Ok(())
        }
        ["notes"] => a.command("model-notes"),
        _ => display(a, load(args)?),
    }
}
pub fn command(a: &mut App, s: &str) -> Result<bool> {
    let parts = s.split_whitespace().collect::<Vec<_>>();
    match parts.as_slice() {
        ["matter", op @ ("edit" | "undo" | "redo"), args @ ..] => {
            ensure!(a.screen == Screen::Visual, "Open a structure first");
            let mut study = a.visual.study.clone();
            let Source::Matter(Plate::Structure { edits, measure, .. }) = &mut study.source else {
                bail!("Open a molecular structure")
            };
            match *op {
                "undo" => {
                    ensure!(edits.applied > 0, "No edits to undo");
                    edits.applied -= 1;
                }
                "redo" => {
                    ensure!(edits.applied < edits.commands.len(), "No edits to redo");
                    edits.applied += 1;
                }
                _ => {
                    ensure!(edits.applied < 64, "Edit history full");
                    edits.commands.truncate(edits.applied);
                    edits.commands.push(args.join(" "));
                    edits.applied += 1;
                }
            }
            measure.clear();
            a.visual.replace(study, false)?;
            a.message = "Geometry edited · energies and chemical stability unevaluated".into();
        }
        ["matter", "replicate", n] => {
            let mut study = a.visual.study.clone();
            let Source::Matter(Plate::Cell { replicas, .. }) = &mut study.source else {
                bail!("Open a CIF first")
            };
            *replicas = n.parse()?;
            a.visual.replace(study, true)?;
        }
        ["matter", "beam"] => {
            let Source::Matter(Plate::Cell { raw, .. }) = &a.visual.study.source else {
                bail!("Inspect silicon first")
            };
            ensure!(a.screen == Screen::Visual, "Inspect silicon first");
            let crystal = data::silicon_source(raw).context("Inspect silicon first")?;
            let mut run = crate::workshop::model::Run::new(crate::workshop::model::Kind::Beam);
            let props: Value = serde_json::from_str(data::raw("Si-100")?)?;
            run.set(&format!("modulus={}", props["young_GPa"]))?;
            run.material = Some(
                json!({"id":"Si-100","orientation":"[100]","reference":"10.1107/S1600577514004962","property_sha256":data::meta("Si-100")?["sha256"],"crystal_id":crystal["id"],"crystal_sha256":crystal["sha256"]}),
            );
            crate::workshop::select(a, run)?;
        }
        ["matter", "lineshift", b] => {
            let mut s = a.visual.study.clone();
            let Source::Matter(Plate::Spectrum(st)) = &mut s.source else {
                bail!("Open spectroscopy first")
            };
            st.beta = b.parse()?;
            a.visual.replace(s, false)?;
        }
        ["matter", "measure", args @ ..] => {
            let mut study = a.visual.study.clone();
            let Source::Matter(p) = &mut study.source else {
                bail!("Open a matter study")
            };
            set_measure(p, args)?;
            a.visual.replace(study, false)?;
        }
        ["matter", "export", path] => {
            if let Source::Matter(Plate::Cell { raw, .. }) = &a.visual.study.source {
                let path = Path::new(path);
                ensure!(path.extension().is_some_and(|ext| ext == "cif"), "Use .cif");
                crate::geometry::atomic_write(path, raw.as_bytes(), false)?;
                return Ok(true);
            }
            let Source::Matter(Plate::Structure {
                format, raw, edits, ..
            }) = &a.visual.study.source
            else {
                bail!("Open a molecule first")
            };
            ensure!(
                edits.applied == 0,
                "Save edited structures with v export PROJECT.json"
            );
            let path = Path::new(path);
            ensure!(
                path.extension().and_then(|s| s.to_str())
                    == Some(if matches!(format.as_str(), "crambin" | "dna") {
                        "pdb"
                    } else {
                        format
                    }),
                "Use the original structure extension"
            );
            crate::geometry::atomic_write(path, raw.as_bytes(), false)?;
        }
        ["matter", args @ ..] => open(a, args)?,
        _ => return Ok(false),
    }
    Ok(true)
}
pub fn key(a: &mut App, k: K) -> Result<bool> {
    if a.screen == Screen::Matter {
        return screen::key(a, k);
    }
    let Source::Matter(p) = &a.visual.study.source else {
        return Ok(false);
    };
    if a.screen != Screen::Visual {
        return Ok(false);
    }
    match k {
        K::Char('0') if matches!(p, Plate::Experiment(_)) => {
            let mut s = a.visual.study.clone();
            if let Source::Matter(Plate::Experiment(e)) = &mut s.source {
                e.step = 0;
            }
            a.playing = false;
            a.visual.replace(s, false)?;
        }
        K::Char('i') => a.matter.full = !a.matter.full,
        K::Char('x') if matches!(p, Plate::Orbital { .. }) => a.quantum_topic("slits")?,
        K::Char('x') if matches!(p, Plate::Spectrum(_)) => {
            crate::astronomy::control::open(a, "deep-space")?
        }
        K::Char('x') if matches!(p, Plate::Cell { .. }) => {
            crate::electrical::studio::open(a, "archive")?
        }
        K::Char('m') => open(a, &[])?,
        K::Char('b') => {
            let mut study = a.visual.study.clone();
            if let Source::Matter(Plate::Structure { space_fill, .. }) = &mut study.source {
                *space_fill = !*space_fill;
                a.visual.replace(study, false)?;
            }
        }
        K::Tab | K::BackTab => {
            let forward = k == K::Tab;
            let cycle = |i, n| {
                if forward {
                    (i + 1) % n
                } else {
                    (i + n - 1) % n
                }
            };
            let next = match p {
                Plate::Structure { id, .. } => Plate::molecule(
                    MOLECULES[cycle(
                        MOLECULES.iter().position(|n| n == id).unwrap_or(0),
                        MOLECULES.len(),
                    )],
                )?,
                Plate::Collision { index, .. } => Plate::collision(cycle(*index, 32))?,
                Plate::Experiment(e) => {
                    Plate::Experiment(experiment::Experiment::new(match e.kind.as_str() {
                        "thermo" => "nuclear",
                        "nuclear" => "dynamics",
                        _ => "thermo",
                    }))
                }
                Plate::Cell { .. } => load(&["crystals", "diamond"])?,
                Plate::Spectrum(_) => load(&["spectra"])?,
                Plate::Candidate => Plate::collision(2)?,
                Plate::Orbital { state } => load(&[
                    "orbitals",
                    orbit::STATES[cycle(
                        orbit::STATES.iter().position(|n| n == state).unwrap_or(0),
                        orbit::STATES.len(),
                    )],
                ])?,
                Plate::Crystal { kind, .. } => {
                    let names = ["sc", "bcc", "fcc", "diamond"];
                    load(&[
                        "crystals",
                        names[cycle(names.iter().position(|n| n == kind).unwrap_or(0), 4)],
                    ])?
                }
            };
            display(a, next)?;
        }
        _ => return Ok(false),
    }
    Ok(true)
}
pub fn inspect(p: &Plate, selected: usize) -> Vec<String> {
    let mut lines = vec![p.title().into()];
    match p {
        Plate::Structure {
            id,
            raw,
            format,
            edits,
            ..
        } => {
            if let Ok(m) = edits.model(raw, format) {
                if let Some(a) = m.atoms.get(selected) {
                    let v = a.position;
                    lines.extend([
                        a.label.clone(),
                        format!("x  {:9.4} Å", v.0),
                        format!("y  {:9.4} Å", v.1),
                        format!("z  {:9.4} Å", v.2),
                        format!(
                            "Formal charge  {}",
                            a.charge.map_or("n/a".into(), |n| n.to_string())
                        ),
                    ]);
                } else if let Some(&(i, j, b)) = m.bonds.get(selected - m.atoms.len()) {
                    lines.extend([
                        format!("{} – {}", m.atoms[i].label, m.atoms[j].label),
                        if m.backbone {
                            "Backbone segment".into()
                        } else {
                            format!("Bond order  {b}")
                        },
                        format!(
                            "{:.4} Å",
                            (m.atoms[i].position - m.atoms[j].position).norm()
                        ),
                    ]);
                }
                lines.push(String::new());
                if let Ok(meta) = data::meta(id) {
                    lines.push(format!("wwPDB   {id}"));
                    if edits.applied > 0 {
                        lines.push("Edited geometry".into());
                    } else if let Some(formula) = meta["formula"].as_str() {
                        lines.push(formula.into());
                        lines.push(format!("{} Da", meta["mass"]));
                    } else {
                        lines.extend([
                            "X-ray diffraction".into(),
                            format!("Resolution {} Å", meta["resolution_angstrom"]),
                            if id == "1BNA" {
                                "Chains A/B · C4′ trace"
                            } else {
                                "Chain A · Cα trace"
                            }
                            .into(),
                        ]);
                    }
                }
                lines.extend(["B   sphere radii".into(), ":matter measure 1 2 3".into()]);
            }
        }
        Plate::Collision { index, .. } => {
            if let Ok(ev) = Event::load(*index) {
                let i = (selected / 2).min(1);
                let m = &ev.muons[i];
                lines.extend([
                    format!("Muon {}  q={:+}", i + 1, m.charge),
                    format!("E   {:.4} GeV", m.energy),
                    format!("pT  {:.4} GeV/c", m.pt),
                    format!("η   {:.4}", m.eta),
                    format!("φ   {:.4} rad", m.phi),
                    String::new(),
                    format!("M   {:.5} GeV/c²", ev.mass),
                    format!("CSV {:.5} GeV/c²", ev.reference_mass),
                    format!("ΔR  {:.4}", ev.delta_r),
                    "Reconstructed momenta".into(),
                    "CMS record 301".into(),
                ]);
            }
        }
        Plate::Experiment(e) => {
            if let Ok(f) = e.evaluate() {
                lines.extend(f.readout)
            }
        }
        Plate::Spectrum(st) => {
            if let Ok(list) = st.lines() {
                let l = &list[selected.min(list.len() - 1)];
                lines.extend([
                    format!("{} I", st.species),
                    l.label.clone(),
                    format!("{:.6} nm {}", l.nm, l.medium),
                    format!(
                        "± {} nm",
                        l.uncertainty_nm.map_or("n/a".into(), |v| v.to_string())
                    ),
                    format!(
                        "E = {} eV",
                        l.photon_ev.map_or("n/a".into(), |v| format!("{v:.5}"))
                    ),
                    format!("β = {:.4}", st.beta),
                    if st.csv.is_some() {
                        "OBSERVED · local CSV".into()
                    } else {
                        "ANALYTICAL MODEL".into()
                    },
                    l.reference.clone(),
                ]);
                if let Some(f) = l.frequency_hz {
                    let pred = 299792458e9 / f * ((1. + st.beta) / (1. - st.beta)).sqrt();
                    lines.push(format!("Shift λvac {pred:.4} nm"));
                }
            }
        }
        Plate::Cell { raw, replicas } => {
            if let Ok(c) = crystal::Cell::parse(raw) {
                lines.extend([
                    c.group,
                    format!("Sites / cell   {}", c.sites.len()),
                    format!("Replicas   {replicas}³"),
                    format!("a   {:.5} Å", c.axes[0].norm()),
                ]);
                if let Some(source) = data::silicon_source(raw) {
                    lines.extend([
                        format!(
                            "{} · {}",
                            source["id"].as_str().unwrap(),
                            source["classification"].as_str().unwrap()
                        ),
                        "E[100]  130 GPa".into(),
                        "Zhang et al. (2014)".into(),
                        ":matter beam".into(),
                        ":matter replicate 2".into(),
                    ]);
                }
            }
        }
        Plate::Candidate => lines.extend([
            "CMS record 300".into(),
            "2012 · diphoton".into(),
            "130 track segments".into(),
            "32 barrel hit cells".into(),
            "Charge − blue / + brass".into(),
            "Interpolated tangents".into(),
        ]),
        Plate::Orbital { .. } => {
            if let Ok(r) = p.report() {
                lines.extend([
                    format!("n = {}   l = {}", r["n"], r["l"]),
                    format!("Radial nodes  {}", r["radial_nodes"]),
                    format!("Angular nodes {}", r["angular_nodes"]),
                    format!("E = {:.4} Eh", r["E_hartree"].as_f64().unwrap()),
                    "Hydrogen · real ψ".into(),
                    "Equal-density surface".into(),
                    "Infinite nuclear mass".into(),
                ]);
            }
        }
        Plate::Crystal { hkl, .. } => {
            if let Ok(r) = p.report() {
                lines.extend([
                    format!("Planes {hkl:?}"),
                    format!("d = {:.4} Å", r["d_angstrom"].as_f64().unwrap()),
                    format!("λ = {} Å", r["lambda_angstrom"]),
                    format!(
                        "2θ = {}°",
                        r["geometric_2theta_deg"]
                            .as_f64()
                            .map_or("unavailable".into(), |v| format!("{v:.3}"))
                    ),
                    "2d sin θ = λ".into(),
                    "Geometric condition".into(),
                ]);
            }
        }
    }
    lines
}

#[cfg(test)]
mod acceptance {
    use super::*;
    #[test]
    fn matter_to_beam_to_capture() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let store = crate::storage::Store::at(tmp.path(), tmp.path())?;
        let mut a = App::new(store, vec![], "character".into());
        open(&mut a, &["materials"])?;
        command(&mut a, "matter beam")?;
        let record = crate::workshop::captured(&a.bench.run)?;
        assert_eq!(record["run"]["params"]["modulus"], 130.);
        assert_eq!(
            record["run"]["material"]["property_sha256"],
            data::meta("Si-100")?["sha256"]
        );
        Ok(())
    }
}
