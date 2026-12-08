use super::*;
use crate::geometry::{atomic_write, read_limited};
use anyhow::bail;
use base64::Engine;
use mesh::{BLUE, IVORY, Mesh};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{io::Cursor, path::Path, time::Instant};

pub fn load(path: &Path) -> Result<Study> {
    let bytes = read_limited(path, 4 * 1024 * 1024)?;
    if path.extension().and_then(|s| s.to_str()) == Some("json") {
        let s: Study = serde_json::from_slice(&bytes)?;
        s.build()?;
        return Ok(s);
    }
    let scene = exchange::import(path, &bytes)?;
    let file = path
        .file_name()
        .and_then(|p| p.to_str())
        .context("Invalid filename")?
        .to_owned();
    Ok(Study {
        model: file.clone(),
        source: Source::Imported {
            file,
            digest: format!("{:x}", Sha256::digest(bytes)),
            scene,
        },
        ..Default::default()
    })
}
pub fn construction(s: &mut Scene, section: Option<f64>, bounds: bool) -> Result<()> {
    if section.is_none() && !bounds {
        return Ok(());
    }
    let (lo, hi) = s.bounds();
    if let Some(t) = section {
        let z = lo.2 + t * (hi.2 - lo.2);
        let mut cut = Mesh::default();
        for (obj, m) in s.objects.iter().zip(s.transforms()) {
            for f in &obj.mesh.faces {
                let p = f.map(|i| m.point(obj.mesh.vertices[i]));
                let mut cross = Vec::new();
                for i in 0..3 {
                    let (a, b) = (p[i], p[(i + 1) % 3]);
                    if (a.2 <= z) != (b.2 <= z) {
                        cross.push(a + (b - a) * ((z - a.2) / (b.2 - a.2)));
                    }
                }
                if cross.len() == 2 && (cross[0] - cross[1]).norm() > 1e-12 {
                    let n = cut.vertices.len();
                    ensure!(n + 2 <= mesh::MAX_VERTS, "Section edge limit");
                    cut.vertices.extend(cross);
                    cut.lines.push([n, n + 1]);
                }
            }
        }
        ensure!(
            !cut.lines.is_empty(),
            "Plane does not intersect the surface interior"
        );
        let mut projection = cut.clone();
        for p in &mut projection.vertices {
            p.2 = lo.2 - (hi.2 - lo.2) * 0.06;
        }
        s.add("Contour projection", projection, BLUE);
        s.add("Section trace", cut, IVORY);
    }
    if bounds {
        let v = (0..8)
            .map(|i| {
                V(
                    if i & 1 == 0 { lo.0 } else { hi.0 },
                    if i & 2 == 0 { lo.1 } else { hi.1 },
                    if i & 4 == 0 { lo.2 } else { hi.2 },
                )
            })
            .collect();
        let mut lines = vec![];
        for i in 0..8 {
            for bit in [1, 2, 4] {
                if i & bit == 0 {
                    lines.push([i, i + bit]);
                }
            }
        }
        s.add(
            "Bounding box",
            Mesh {
                vertices: v,
                faces: vec![],
                lines,
            },
            BLUE,
        );
    }
    s.validate()
}
fn image(d: &Desk, w: u32, h: u32) -> Result<Vec<u8>> {
    let mut f = Framebuffer::default();
    f.render(
        &d.scene,
        raster::View {
            camera: d.study.camera,
            center: d.center,
            radius: d.radius,
            width: w,
            height: h,
        },
        d.study.mode,
        d.study.grid,
        d.study.cull,
    )?;
    let mut bytes = Cursor::new(Vec::new());
    f.image.write_to(&mut bytes, image::ImageFormat::Png)?;
    Ok(bytes.into_inner())
}
pub fn capture(d: &Desk) -> Result<Value> {
    let thumb = image(d, 320, 220)?;
    let (v, f) = d.scene.stats();
    let mut attachment = json!({"origin":"scientific visualization","study":d.study,"camera_center":d.center,"camera_radius":d.radius,"equation":d.equation,"vertices":v,"triangles":f,"renderer":env!("CARGO_PKG_VERSION"),"dossier":dossier(&d.study),"preview_png":base64::engine::general_purpose::STANDARD.encode(thumb)});
    if let Source::Matter(st) = &d.study.source {
        attachment["matter"] = st.report()?;
    }
    if let Source::Astronomy(st) = &d.study.source {
        attachment["astronomy"] = crate::astronomy::report::record(st)?;
    }
    ensure!(
        serde_json::to_vec(&attachment)?.len() <= 8 * 1024 * 1024,
        "Model exceeds notebook attachment limit"
    );
    Ok(attachment)
}
fn dossier(s: &Study) -> Option<usize> {
    match &s.source {
        Source::Astronomy(st) => Some(if st.topic == "missions" { 106 } else { 125 }),
        Source::Mechanical(r) => Some(r.kind.dossier()),
        Source::Matter(p) => Some(match p {
            crate::matter::Plate::Experiment(e) if e.kind == "nuclear" => 150,
            crate::matter::Plate::Orbital { .. } | crate::matter::Plate::Spectrum(_) => 151,
            crate::matter::Plate::Candidate | crate::matter::Plate::Collision { .. } => 153,
            crate::matter::Plate::Cell { .. } => 140,
            _ => 152,
        }),
        Source::Quantum(_) => Some(100),
        Source::Profile(p) => p.document.dossier,
        _ => match s.model.as_str() {
            "bloch" => Some(100),
            "column" | "temple" => Some(123),
            "orbit" => Some(124),
            "sphere-cylinder" => Some(0),
            _ => None,
        },
    }
}
fn save(d: &Desk, p: &Path) -> Result<()> {
    match p.extension().and_then(|s| s.to_str()) {
        Some("svg") => {
            use std::fmt::Write;
            let view = raster::View {
                camera: d.study.camera,
                center: d.center,
                radius: d.radius,
                width: 1000,
                height: 680,
            };
            let mut out = String::from(
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 680"><title>Scientific wire projection</title><rect width="1000" height="680" fill="#161a18"/>"##,
            );
            for (o, m) in d.scene.objects.iter().zip(d.scene.transforms()) {
                let p: Vec<_> = o
                    .mesh
                    .vertices
                    .iter()
                    .map(|v| view.eye(m.point(*v)))
                    .collect();
                let [r, g, b] = o.color;
                write!(
                    out,
                    r##"<path fill="none" stroke="#{r:02x}{g:02x}{b:02x}" d=""##
                )?;
                let mut edges = std::collections::BTreeSet::new();
                if o.mesh.lines.is_empty() {
                    for &[a, b, c] in &o.mesh.faces {
                        for (i, j) in [(a, b), (b, c), (c, a)] {
                            edges.insert([i.min(j), i.max(j)]);
                        }
                    }
                } else {
                    edges.extend(o.mesh.lines.iter().copied());
                }
                for [i, j] in edges {
                    if let Some([a, b]) = view.project_segment(p[i], p[j]) {
                        write!(out, "M{:.2},{:.2}L{:.2},{:.2}", a.0, a.1, b.0, b.1)?;
                    }
                }
                out.push_str(r#""/>"#);
            }
            out.push_str("</svg>");
            atomic_write(p, out.as_bytes(), false)
        }
        Some("csv") if matches!(d.study.source, Source::Matter(_)) => {
            let Source::Matter(st) = &d.study.source else {
                unreachable!()
            };
            atomic_write(
                p,
                crate::astronomy::report::csv(&st.report()?).as_bytes(),
                false,
            )
        }
        Some("csv") if matches!(d.study.source, Source::Astronomy(_)) => {
            let Source::Astronomy(st) = &d.study.source else {
                unreachable!()
            };
            atomic_write(
                p,
                crate::astronomy::report::csv(&crate::astronomy::report::record(st)?).as_bytes(),
                false,
            )
        }
        Some("png") => atomic_write(p, &image(d, 1000, 680)?, false),
        Some("json") => {
            let mut portable = d.study.clone();
            portable.framing = Some((d.center, d.radius));
            let v = serde_json::to_vec(&portable)?;
            ensure!(v.len() <= 4 * 1024 * 1024, "Study exceeds file size limit");
            atomic_write(p, &v, false)
        }
        Some("md") => {
            let (v, f) = d.scene.stats();
            let text = format!(
                "# {}\n\n{}\n\nModel version {}. {v} vertices and {f} triangles.\n\nProjection: {}. Render mode: {:?}.\n\n## Generation and camera\n\n```json\n{}\n```\n",
                d.study.model,
                d.equation,
                d.study.version,
                if d.study.camera.perspective {
                    "perspective"
                } else {
                    "orthographic"
                },
                d.study.mode,
                serde_json::to_string_pretty(&d.study)?
            );
            atomic_write(p, text.as_bytes(), false)
        }
        _ => exchange::export(p, &d.scene),
    }
}
fn restore(a: &mut App, id: i64) -> Result<()> {
    let raw:String=a.store.db.query_row("SELECT attachment FROM research WHERE id=? AND length(CAST(attachment AS BLOB))<=8388608",[id],|r|r.get(0)).context("Model notebook entry unavailable")?;
    let record: Value = serde_json::from_str(&raw)?;
    ensure!(
        record["origin"] == "scientific visualization",
        "Notebook entry has no scientific model"
    );
    let s: Study = serde_json::from_value(record["study"].clone())?;
    let center: V = serde_json::from_value(record["camera_center"].clone())?;
    let radius = record["camera_radius"]
        .as_f64()
        .context("Missing view extent")?;
    ensure!(
        center.valid() && (1e-12..=4e10).contains(&radius),
        "Invalid captured view volume"
    );
    a.visual.replace(s, false)?;
    a.visual.center = center;
    a.visual.radius = radius;
    a.visual.catalogue = false;
    if matches!(a.visual.study.source, Source::Matter(_)) {
        a.selected = 13;
        a.screen = Screen::Visual;
        a.playing = false;
        Ok(())
    } else if matches!(a.visual.study.source, Source::Astronomy(_)) {
        a.screen = Screen::Visual;
        a.selected = 11;
        a.playing = false;
        Ok(())
    } else {
        a.section(10)
    }
}
pub fn catalogue_key(a: &mut App, k: K) -> Result<bool> {
    let astro = crate::astronomy::control::session(a).is_some();
    let n = if astro {
        crate::astronomy::station::TOPICS.len() + 2
    } else {
        GROUPS.len() + 2
    };
    match k {
        K::Down | K::Tab => a.visual.category = (a.visual.category + 1) % n,
        K::Up | K::BackTab => a.visual.category = (a.visual.category + n - 1) % n,
        K::Esc | K::Char('m') => a.visual.catalogue = false,
        K::Enter => {
            let i = a.visual.category;
            if astro {
                let name = crate::astronomy::station::TOPICS
                    .iter()
                    .copied()
                    .chain(["archive", "observations"])
                    .nth(i)
                    .context("Unknown plate")?;
                a.visual.catalogue = false;
                crate::astronomy::control::open(a, name)?;
            } else if i < GROUPS.len() {
                open(a, GROUPS[i].1[0])?;
            } else if i == GROUPS.len() {
                a.visual.catalogue = false;
                a.input = Some("visualize open ".into());
                a.searching = false;
            } else {
                a.visual.catalogue = false;
                a.screen = Screen::Notes;
                crate::research::command(a, "model-notes")?;
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}
fn derive(a: &mut App, op: &str, args: &str) -> Result<()> {
    ensure!(a.screen == Screen::Cad, "Open the source CAD drawing first");
    let mut args = args.split_whitespace();
    let tab = a.studio.tab();
    let entity = match args.next() {
        Some("selected") => {
            ensure!(tab.selected.len() == 1, "Select exactly one profile");
            *tab.selected.first().unwrap()
        }
        Some(id) => id.parse()?,
        None => bail!("Specify entity ID and extrusion depth or axis offset"),
    };
    let value = args
        .next()
        .context("Specify generation value in drawing units")?
        .parse()?;
    ensure!(args.next().is_none(), "Unexpected generation argument");
    let shape = tab
        .d
        .entities
        .iter()
        .find(|e| e.id == entity)
        .context("Unknown CAD entity")?
        .shape
        .clone();
    let profile = profile::Profile {
        drawing: tab.title.clone(),
        document: Box::new(tab.d.clone()),
        digest: format!("{:x}", Sha256::digest(serde_json::to_vec(&tab.d)?)),
        units: tab.d.units.clone(),
        entity,
        shape,
        operation: op.into(),
        value,
    };
    let s = Study {
        model: format!("{} · entity {}", tab.title, entity),
        source: Source::Profile(profile),
        ..Default::default()
    };
    a.visual.replace(s, true)?;
    a.section(10)
}
pub fn command(a: &mut App, s: &str) -> Result<bool> {
    let (cmd, args) = s.split_once(' ').unwrap_or((s, ""));
    match cmd {
        "visualize" => open(a, args)?,
        "model-note" => restore(a, args.parse()?)?,
        "extrude" | "revolve-x" | "revolve-y" => derive(a, cmd, args)?,
        "view3d" => match a.screen {
            Screen::Mechanics => {
                let r = a.bench.run.clone();
                a.visual.replace(
                    Study {
                        model: r.kind.key().into(),
                        source: Source::Mechanical(r),
                        ..Default::default()
                    },
                    true,
                )?;
                a.section(10)?;
            }
            Screen::Quantum => {
                let q = &a.quantum;
                let source = Source::Quantum(science::Quantum {
                    circuit: q.circuit.clone(),
                    wire: q.wire,
                    step: q.step,
                    noise: q.noise,
                    seed: q.seed,
                });
                a.visual.replace(
                    Study {
                        model: "bloch".into(),
                        source,
                        ..Default::default()
                    },
                    true,
                )?;
                a.section(10)?;
            }
            Screen::Read(i) => {
                let model = match a.store.entries[i].id {
                    123 => "column",
                    124 => "orbit",
                    117 => "screw",
                    111 => "lever",
                    112 => "gears",
                    113 => "screw",
                    115 => "linkage",
                    116 => "robotics",
                    100..=102 => "bloch",
                    0..=2 => "sphere-cylinder",
                    _ => bail!("This dossier has no linked 3D model"),
                };
                open(a, model)?;
            }
            Screen::Gallery => open(
                a,
                match a.photo {
                    2 => "pulley",
                    3 => "screw",
                    _ => "sphere-cylinder",
                },
            )?,
            _ => open(a, "engineering")?,
        },
        "v" if a.screen == Screen::Visual => {
            let (action, value) = args.split_once(' ').unwrap_or((args, ""));
            if matches!(a.visual.study.source, Source::Astronomy(_)) {
                ensure!(
                    matches!(action, "export" | "metrics" | "speed" | "models" | "style"),
                    "Use :astro to edit the scientific parameters"
                );
            }
            let d = &mut a.visual;
            let mut s = d.study.clone();
            match action {
                "models" => {
                    d.catalogue = true;
                    a.playing = false;
                    return Ok(true);
                }
                "export" => {
                    save(d, Path::new(value))?;
                    a.message = "Visualization exported".into();
                    return Ok(true);
                }
                "metrics" => {
                    atomic_write(
                        Path::new(value),
                        &serde_json::to_vec_pretty(
                            &json!({"units":"ms","columns":["raster","protocol_setup","draw_and_flush","frame_interval"],"frames":d.timings,"resolution":d.size}),
                        )?,
                        false,
                    )?;
                    return Ok(true);
                }
                "speed" => {
                    let n = value.parse()?;
                    ensure!((1..=8).contains(&n), "Speed range 1–8");
                    d.speed = n;
                    return Ok(true);
                }
                "reset-time" => {
                    s.ticks = 0;
                    match &mut s.source {
                        Source::Mechanical(r) => r.step = 0,
                        Source::Quantum(q) => q.step = 0,
                        _ => (),
                    }
                    a.playing = false;
                }
                "2d" | "cad" => {
                    match &s.source {
                        Source::Mechanical(r) => {
                            crate::workshop::select(a, r.clone())?;
                            if action == "cad" {
                                a.command("assembly")?;
                            }
                        }
                        Source::Profile(profile) => {
                            let existing =
                                a.studio.tabs.iter().position(|t| t.d == *profile.document);
                            a.section(0)?;
                            if let Some(i) = existing {
                                a.studio.active = i;
                            } else {
                                a.studio.open_drawing(
                                    *profile.document.clone(),
                                    profile.drawing.clone(),
                                    None,
                                )?;
                                a.studio.journal_new(&a.store)?;
                            }
                        }
                        Source::Quantum(q) => {
                            a.quantum
                                .load_study(q.circuit.clone(), "Notebook circuit")?;
                            a.quantum.step = q.step;
                            a.quantum.wire = q.wire;
                            a.quantum.noise = q.noise;
                            a.quantum.seed = q.seed;
                            a.quantum.refresh()?;
                            a.section(6)?;
                        }
                        _ => bail!("No linked 2D experiment"),
                    }
                    return Ok(true);
                }
                "dossier" | "plate" => {
                    let id = dossier(&s).context("This model has no linked dossier")?;
                    let i = a
                        .store
                        .entries
                        .iter()
                        .position(|e| e.id == id)
                        .context("Dossier unavailable")?;
                    a.read(i)?;
                    a.illustration = action == "plate";
                    return Ok(true);
                }
                "style" => {
                    s.mode = *MODES
                        .iter()
                        .find(|m| format!("{m:?}").eq_ignore_ascii_case(value))
                        .context("Use Technical, Shaded, Wire, Hidden, Blueprint or Normals")?
                }
                "samples" => s.samples = value.parse()?,
                "parameter" => {
                    ensure!(
                        matches!(s.source, Source::Catalogue),
                        "Use the source model parameters or selected object transform"
                    );
                    s.parameter = value.parse()?;
                }
                "inclination" => {
                    ensure!(
                        s.model == "orbit",
                        "Inclination applies to the orbital study"
                    );
                    s.incline = value.parse()?;
                }
                "overlay" => {
                    ensure!(
                        matches!(s.source,Source::Mechanical(ref r) if matches!(r.kind,Kind::Lever|Kind::Linkage|Kind::Fourbar|Kind::Robotics)),
                        "Load-path and motion overlays apply to levers, linkages and arms"
                    );
                    s.overlay = !s.overlay;
                }
                "box" => s.box_visible = !s.box_visible,
                "cull" => s.cull = !s.cull,
                "section" => {
                    s.section = if value == "off" {
                        None
                    } else {
                        Some(value.parse()?)
                    }
                }
                "set" => {
                    let Source::Mechanical(r) = &mut s.source else {
                        bail!("Open a mechanical assembly")
                    };
                    r.set(value)?;
                    a.playing = false;
                }
                "depth" => {
                    let Source::Profile(p) = &mut s.source else {
                        bail!("Open a derived CAD profile")
                    };
                    p.value = value.parse()?;
                }
                "select" => {
                    let i = value.parse::<usize>()?;
                    ensure!(
                        (1..=d.scene.objects.len()).contains(&i),
                        "Object number outside scene"
                    );
                    d.selected = i - 1;
                    d.inspected = None;
                    return Ok(true);
                }
                "move" | "scale" | "rotate" => {
                    let xyz = value
                        .split(',')
                        .map(str::parse::<f64>)
                        .collect::<Result<Vec<_>, _>>()?;
                    let m = match (action, xyz.as_slice()) {
                        ("move", [x, y, z]) => {
                            Matrix::trs(V(*x, *y, *z), Q::default(), V(1., 1., 1.))
                        }
                        ("scale", [v]) => {
                            ensure!(*v > 0., "Scale must be positive");
                            Matrix::trs(V::default(), Q::default(), V(*v, *v, *v))
                        }
                        ("rotate", [x, y, z, angle]) => {
                            let axis = V(*x, *y, *z);
                            ensure!(axis.valid() && axis.norm() > 0., "Invalid rotation axis");
                            Matrix::trs(
                                V::default(),
                                Q::axis(axis, angle.to_radians()),
                                V(1., 1., 1.),
                            )
                        }
                        _ => bail!("Use move X,Y,Z, scale K or rotate AX,AY,AZ,DEGREES"),
                    };
                    let old = s.transforms.entry(d.selected).or_default();
                    *old = m.compose(*old);
                }
                _ => bail!("Use v models, samples, parameter, style, set, section, export or 2d"),
            }
            d.replace(s, false)?;
        }
        _ => return Ok(false),
    }
    Ok(true)
}
pub fn batch(args: &[String]) -> Result<bool> {
    let Some(op) = args.first().map(String::as_str) else {
        return Ok(false);
    };
    if op == "list" {
        for (name, models) in GROUPS {
            println!("{name}   {}", models.join("  "));
        }
        return Ok(true);
    }
    if !matches!(op, "render" | "inspect" | "benchmark") {
        return Ok(false);
    }
    let target = args.get(1).context("Supply a model name or mesh path")?;
    let t = Instant::now();
    let mut s = if let Some(topic) = target.strip_prefix("observatory/") {
        crate::astronomy::control::study(crate::astronomy::station::Session {
            topic: topic.into(),
            ..Default::default()
        })
    } else if Path::new(target).is_file() {
        load(Path::new(target))?
    } else {
        study(target)?
    };
    let args = &args[2..];
    let settings = if op == "render" {
        args.get(1..).context("Supply a new output path")?
    } else {
        args
    };
    for item in settings {
        let (k, v) = item
            .split_once('=')
            .context("Use parameter=VALUE or samples=N")?;
        if let Source::Astronomy(st) = &mut s.source {
            st.set(k, v)?;
            continue;
        }
        match k {
            "samples" => s.samples = v.parse()?,
            "parameter" => s.parameter = v.parse()?,
            "ticks" => {
                let n = v.parse()?;
                if let Source::Mechanical(r) = &mut s.source {
                    r.advance(n)?;
                } else {
                    s.ticks = n;
                }
            }
            "inclination" => s.incline = v.parse()?,
            _ => bail!("Unknown render setting"),
        }
    }
    let mut d = Desk::default();
    d.replace(s, true)?;
    let load_ms = t.elapsed().as_secs_f64() * 1000.;
    if op == "render" {
        save(&d, Path::new(&args[0]))?;
    } else if op == "inspect" {
        println!(
            "{}",
            json!({"model":d.study.model,"mesh":d.scene.stats(),"bounds":d.scene.bounds(),"equation":d.equation,"source_dossier":dossier(&d.study),"load_ms":load_ms})
        );
    } else {
        let mut rows = vec![];
        let mut fb = Framebuffer::default();
        for (w, h) in [(320, 200), (640, 400), (1000, 650)] {
            let mut ms = vec![];
            for i in 0..16 {
                let now = Instant::now();
                let camera = Camera {
                    rotation: d
                        .study
                        .camera
                        .rotation
                        .then(Q::axis(V(0., 1., 0.), i as f64 * 0.025)),
                    ..d.study.camera
                };
                fb.render(
                    &d.scene,
                    raster::View {
                        camera,
                        center: d.center,
                        radius: d.radius,
                        width: w,
                        height: h,
                    },
                    d.study.mode,
                    d.study.grid,
                    d.study.cull,
                )?;
                ms.push(now.elapsed().as_secs_f64() * 1000.);
            }
            ms.sort_by(f64::total_cmp);
            rows.push(json!({"width":w,"height":h,"median_ms":(ms[7]+ms[8])/2.,"max_ms":ms[15]}));
        }
        println!(
            "{}",
            json!({"model":d.study.model,"triangles":d.scene.stats().1,"load_ms":load_ms,"raster":rows})
        );
    }
    Ok(true)
}
