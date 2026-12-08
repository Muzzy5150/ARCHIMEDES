use crate::{
    app::{App, Screen},
    geometry::{atomic_write, read_limited},
    storage::Store,
    ui::Ink,
};
use anyhow::{Context, Result, bail, ensure};
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout, Rect},
    style::Style,
    widgets::{Paragraph, Wrap},
};
use serde_json::{Value, json};
use std::path::Path;
pub const DIVISIONS: [&str; 10] = [
    "Quantum science",
    "Computing & artificial intelligence",
    "Cryptography & information theory",
    "Space & astronomy",
    "Energy & nuclear physics",
    "Robotics & automation",
    "Advanced engineering",
    "Mathematical discoveries",
    "Experimental technologies",
    "Personal research",
];
pub struct Workspace {
    pub division: usize,
    pub linked_article: Option<usize>,
    pub drag: Option<(u16, u16)>,
    pub notebook: String,
    pub lines: Vec<String>,
    pub doc: String,
    pub scroll: u16,
    pub node: usize,
    pub relation: usize,
    pub zoom: f64,
    pub pan: (i32, i32),
    pub hits: Vec<(Rect, usize)>,
}
impl Default for Workspace {
    fn default() -> Self {
        Self {
            division: 0,
            linked_article: None,
            drag: None,
            notebook: "Field notes".into(),
            lines: vec![],
            doc: String::new(),
            scroll: 0,
            node: 0,
            relation: 0,
            zoom: 1.,
            pan: (0, 0),
            hits: vec![],
        }
    }
}
struct Node(&'static str, i32, i32, usize, Option<&'static str>);
const NODES: [Node; 34] = [
    Node("Bell · 1964", 0, 0, 100, Some("bell")),
    Node("Entangled pair", 22, 4, 100, Some("bell")),
    Node("Teleportation", 14, 9, 100, Some("teleport")),
    Node("Born rule", -12, -5, 101, Some("random")),
    Node("Phase", -30, 2, 101, Some("slits")),
    Node("Fourier transform", -21, 9, 102, Some("qft")),
    Node("Order finding", -12, 15, 102, Some("shor")),
    Node("ML-KEM", 13, 17, 104, Some("crypto")),
    Node("Physical qubits", 37, -2, 103, Some("hardware")),
    Node("Deutsch · 1985", -37, 13, 102, Some("deutsch")),
    Node("Grover · 1996", -40, 20, 102, Some("grover")),
    Node("Shannon entropy", 31, 11, 104, Some("crypto")),
    Node("Archimedes", -53, -8, 2, Some("math")),
    Node("Lever moments", -29, -12, 108, Some("mechanics")),
    Node("Jacobian", -5, -13, 108, Some("mechanics")),
    Node("Hamiltonian", -34, -4, 101, Some("bloch")),
    Node("Voyager link", 50, 15, 106, None),
    Node("Transistor", -46, 8, 105, Some("circuit")),
    Node("Triangular mesh", -62, 3, 109, Some("cad")),
    Node("Kepler ellipse", 40, 24, 124, Some("astronomy orbits")),
    Node("Newtonian gravity", 16, 31, 125, Some("astronomy gravity")),
    Node("Horizons vectors", 64, 32, 125, Some("astronomy solar")),
    Node("Lunar orbit", 65, 21, 126, Some("astronomy gravity")),
    Node(
        "Enceladus",
        86,
        34,
        127,
        Some("astronomy surface body=Enceladus"),
    ),
    Node(
        "Pluto flyby",
        85,
        21,
        128,
        Some("astronomy solar body=Pluto"),
    ),
    Node(
        "MOS channel",
        -64,
        12,
        140,
        Some("electrical semiconductor"),
    ),
    Node("Boolean gates", -64, 20, 142, Some("electrical logic")),
    Node("Instruction decoder", -81, 23, 141, Some("electrical cpu")),
    Node("Carbon chemistry", -74, -5, 152, Some("matter molecules")),
    Node(
        "Crystal diffraction",
        -87,
        2,
        152,
        Some("matter crystals silicon"),
    ),
    Node("Silicon lattice", -70, 7, 140, Some("matter materials")),
    Node("Hydrogen orbital", 13, -8, 151, Some("matter orbitals")),
    Node(
        "Collider tracks",
        47,
        -9,
        153,
        Some("matter collisions candidate"),
    ),
    Node("Radioactive decay", 61, -5, 150, Some("matter nuclear")),
];
const EDGES: [(usize, usize, &str); 35] = [
    (
        28,
        29,
        "Diffraction constrains atomic positions in molecular crystals.",
    ),
    (
        29,
        30,
        "The silicon crystal cell sets its geometric diffraction angles.",
    ),
    (
        30,
        25,
        "Crystalline silicon forms the substrate of the MOS device.",
    ),
    (
        31,
        3,
        "The squared magnitude of an orbital gives its probability density.",
    ),
    (
        32,
        33,
        "Decay products can be reconstructed from detector measurements.",
    ),
    (
        29,
        18,
        "Unit cells and CAD solids both admit Cartesian coordinate models.",
    ),
    (17, 25, "An insulated gate controls the surface channel."),
    (25, 26, "A switch-level inverter implements bit negation."),
    (
        26,
        27,
        "Clocked logic and arithmetic implement processor instructions.",
    ),
    (
        26,
        0,
        "Reversible Boolean maps permute quantum computational basis states.",
    ),
    (
        19,
        20,
        "An inverse-square central force admits Keplerian conic trajectories.",
    ),
    (
        20,
        21,
        "Gravity supplies the dominant acceleration in planetary ephemerides.",
    ),
    (
        21,
        22,
        "Subtracting the Earth state from the Moon state gives a geocentric displacement.",
    ),
    (
        21,
        23,
        "Satellite ephemerides tabulate the position and velocity of Enceladus.",
    ),
    (
        21,
        24,
        "A Pluto ephemeris specifies the moving target of a flyby.",
    ),
    (
        16,
        24,
        "Both deep-space missions stored encounter data for later transmission to Earth.",
    ),
    (
        0,
        1,
        "Bell inequalities constrain correlations; entangled pairs can violate them.",
    ),
    (
        1,
        2,
        "A shared Bell pair supplies the entanglement resource for teleportation.",
    ),
    (
        1,
        3,
        "Born probabilities describe joint measurements of the pair.",
    ),
    (
        3,
        4,
        "Relative phase affects a probability after interference.",
    ),
    (
        4,
        5,
        "The Fourier transform encodes phase gradients into basis amplitudes.",
    ),
    (
        5,
        6,
        "Quantum order finding samples frequencies with a Fourier transform.",
    ),
    (
        6,
        7,
        "The threat to factoring-based exchange motivates lattice-based alternatives.",
    ),
    (
        8,
        1,
        "Controlled interactions can prepare entangled physical qubits.",
    ),
    (9, 5, "Both are described in the quantum circuit model."),
    (9, 10, "Both use coherent calls to reversible oracles."),
    (
        11,
        3,
        "Born probabilities define a classical distribution of measurement outcomes.",
    ),
    (
        7,
        11,
        "KEM security needs unpredictable key material; entropy quantifies uncertainty.",
    ),
    (
        12,
        13,
        "Archimedes studies moments of weights in On the Equilibrium of Planes.",
    ),
    (
        13,
        14,
        "Robot statics generalizes moment balance with τ = JᵀF (Lynch & Park, 2017).",
    ),
    (
        15,
        4,
        "Time evolution under a Hamiltonian accumulates relative phase, U = exp(−iHt/ℏ).",
    ),
    (
        16,
        11,
        "Shannon’s channel capacity relates bandwidth and signal-to-noise ratio to a link’s achievable rate.",
    ),
    (
        17,
        9,
        "Transistor logic and quantum circuits implement different physical models of computation.",
    ),
    (
        18,
        12,
        "Both polygon bounds and triangular meshes approximate continua with finitely many elements; a mathematical analogy.",
    ),
    (
        13,
        15,
        "Torque and Hamiltonian dynamics are descriptions within mechanics. This is a conceptual link.",
    ),
];
pub fn graph_center(a: &App, r: Rect, i: usize) -> (i32, i32) {
    let n = &NODES[i];
    (
        r.x as i32 + r.width as i32 / 2 + (n.1 as f64 * a.research.zoom) as i32 + a.research.pan.0,
        r.y as i32 + r.height as i32 / 2 + (n.2 as f64 * a.research.zoom) as i32 + a.research.pan.1,
    )
}
pub fn node_count() -> usize {
    NODES.len()
}
pub fn select_node(a: &mut App, i: usize) {
    a.research.node = i % NODES.len();
    a.research.relation = 0;
    let n = &NODES[a.research.node];
    a.research.pan = (
        -(n.1 as f64 * a.research.zoom) as i32,
        -(n.2 as f64 * a.research.zoom) as i32,
    )
}
pub fn bookmark_node(a: &mut App) -> Result<()> {
    let id = NODES[a.research.node].3;
    let i = a
        .store
        .entries
        .iter()
        .position(|e| e.id == id)
        .context("Missing atlas dossier")?;
    a.message = if a.store.bookmark(i)? {
        "Dossier bookmarked"
    } else {
        "Bookmark removed"
    }
    .into();
    Ok(())
}
pub fn open_node(a: &mut App) -> Result<()> {
    let id = NODES[a.research.node].3;
    a.read(
        a.store
            .entries
            .iter()
            .position(|e| e.id == id)
            .context("Missing catalogue record")?,
    )
}
pub fn experiment(a: &mut App) -> Result<()> {
    let article = match a.screen {
        Screen::Read(i) => Some(a.store.entries[i].id),
        Screen::Graph => Some(NODES[a.research.node].3),
        _ => None,
    };
    let name = match a.screen {
        Screen::Graph => NODES[a.research.node].4,
        Screen::Read(i) => a.store.entries[i].experiment.as_deref(),
        _ => None,
    }
    .context("No linked experiment for this discovery")?
    .to_owned();
    match name.as_str() {
        "math" => a.section(1),
        "mechanics" => {
            a.section(2)?;
            a.legacy_lever = true;
            Ok(())
        }
        topic
            if topic.starts_with("mechanics ")
                || topic.starts_with("visualize ")
                || topic.starts_with("matter ")
                || topic.starts_with("electrical ")
                || topic.starts_with("astronomy ") =>
        {
            a.command(topic)
        }
        "cad" => a.section(0),
        _ => a.quantum_topic(&name),
    }?;
    a.research.linked_article = article;
    Ok(())
}
pub fn division(a: &mut App) -> Result<()> {
    let d = a.research.division;
    if d == 9 {
        return list(a, "notes", "");
    }
    let ids = a
        .store
        .entries
        .iter()
        .enumerate()
        .filter(|(_, e)| e.division == Some(d))
        .map(|(i, _)| i)
        .collect();
    a.results(ids, DIVISIONS[d]);
    Ok(())
}
pub fn notes(s: &Store, id: usize) -> Result<String> {
    let mut st =
        s.db.prepare("SELECT title FROM research WHERE article=?1 ORDER BY id DESC LIMIT 8")?;
    Ok(st
        .query_map([id as i64], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?
        .join(" · "))
}
fn list(a: &mut App, scope: &str, query: &str) -> Result<()> {
    let terms = query
        .split_whitespace()
        .map(|s| format!("\"{}\"*", s.replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(" AND ");
    let filter = if terms.is_empty() {
        ""
    } else {
        " AND r.id IN (SELECT rowid FROM research_fts WHERE research_fts MATCH :terms)"
    };
    let origin_filter = if scope == "observations" {
        "AND json_valid(r.attachment) AND json_type(r.attachment,'$.astronomy')='object'"
    } else if scope == "model-notes" {
        "AND r.origin='scientific model'"
    } else {
        ""
    };
    let sql = format!(
        "SELECT r.id,r.book,r.title FROM research r
        WHERE (:book IS NULL OR r.book=:book)
        AND (:marked=0 OR r.id IN (SELECT id FROM research_bookmark))
        {filter} {origin_filter} ORDER BY r.id DESC LIMIT 150"
    );
    let mut stmt = a.store.db.prepare(&sql)?;
    let book = (scope == "notebook").then_some(&a.research.notebook);
    let marked = scope == "marked-notes";
    let mut rows = if terms.is_empty() {
        stmt.query(rusqlite::named_params! {":book":book,":marked":marked})?
    } else {
        stmt.query(rusqlite::named_params! {":book":book,":marked":marked,":terms":terms})?
    };
    let mut items = vec![];
    while let Some(r) = rows.next()? {
        items.push(format!(
            "{:04}  {}   /   {}",
            r.get::<_, i64>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?
        ))
    }
    a.research.lines = items;
    a.research.doc.clear();
    a.research.scroll = 0;
    a.selected = 5;
    a.screen = Screen::Notes;
    a.playing = false;
    Ok(())
}
fn snapshot(a: &App) -> Result<Value> {
    Ok(match a.screen {
        Screen::Recording => a.recording.as_ref().context("Open a recording")?.capture(),
        Screen::Neuro => a.neuro.as_ref().context("Open a neural circuit")?.record(),
        Screen::Matter => crate::matter::selected_record(a)?,
        Screen::Electrical => a.electrical.capture()?,
        Screen::Visual => crate::visual::capture(&a.visual)?,
        Screen::Quantum if a.quantum.view == "hardware" => {
            ensure!(a.hardware.data.is_object(), "Open a hardware study first");
            a.hardware.data.clone()
        }
        Screen::Quantum if matches!(a.quantum.view.as_str(), "circuit" | "bloch") => {
            a.quantum.record()
        }
        Screen::Math => {
            let n = 6 << a.level;
            json!({"origin":"analytical calculation","model":"regular polygons v1","sides":n,"bounds":crate::math::bounds(n)})
        }
        Screen::Quantum if matches!(a.quantum.view.as_str(), "slits" | "tunnel") => {
            json!({"origin":"analytical calculation","model":a.quantum.view,"dimensionless_parameter":a.quantum.parameter,"center_value":crate::quantum::view::wave(&a.quantum,0.)})
        }
        Screen::Quantum if matches!(a.quantum.view.as_str(), "random" | "crypto") => a
            .quantum
            .observation
            .clone()
            .context("Run a sample first")?,
        Screen::Mechanics if !a.legacy_lever => crate::workshop::captured(&a.bench.run)?,
        Screen::Mechanics => a.lever.record(),
        Screen::Cad => {
            let mut data = json!({"origin":"CAD document","document":a.studio.tab().snapshot(),"measurement":a.studio.tab().measurement,"simulator":"ARCHIMEDES 2D geometry v2"});
            if let Some(raw) = a.studio.tab().d.source.strip_prefix("Mechanical run v1 ") {
                let run: crate::workshop::model::Run = serde_json::from_str(raw)?;
                data["mechanical_experiment"] = run.record()?;
            }
            data
        }
        _ => bail!("Capture from a circuit, mathematics or drafting view"),
    })
}
pub fn save_entry(
    store: &mut Store,
    book: &str,
    title: &str,
    md: &str,
    origin: &str,
    attachment: &Value,
    article: Option<i64>,
) -> Result<i64> {
    let tags = md
        .split_whitespace()
        .filter(|s| s.starts_with('#'))
        .collect::<Vec<_>>()
        .join(" ");
    let tx = store.db.transaction()?;
    tx.execute("INSERT INTO research(book,title,tags,markdown,origin,attachment,article) VALUES(?,?,?,?,?,?,?)",rusqlite::params![book,title,tags,md,origin,attachment.to_string(),article])?;
    let id = tx.last_insert_rowid();
    tx.execute(
        "INSERT INTO research_fts(rowid,book,title,tags,markdown) VALUES(?,?,?,?,?)",
        rusqlite::params![id, book, title, tags, md],
    )?;
    tx.commit()?;
    Ok(id)
}
pub fn command(a: &mut App, s: &str) -> Result<bool> {
    let (cmd, arg) = s.split_once(' ').unwrap_or((s, ""));
    match cmd {
        "graph" | "atlas" => {
            if arg.is_empty()
                && let Screen::Read(i) = a.screen
                && let Some(index) = NODES.iter().position(|n| n.3 == a.store.entries[i].id)
            {
                select_node(a, index)
            }
            a.selected = 8;
            a.message.clear();
            a.screen = Screen::Graph;
            a.playing = false;
            if !arg.is_empty() {
                let i = NODES
                    .iter()
                    .position(|n| n.0.to_lowercase().contains(&arg.to_lowercase()))
                    .context("No matching graph node")?;
                select_node(a, i)
            }
        }
        "book" => {
            ensure!(!arg.is_empty(), "book NAME");
            a.research.notebook = arg.into();
            a.message = format!("Notebook · {arg}")
        }
        "notes" | "notebook" | "marked-notes" | "model-notes" | "observations" => {
            list(a, cmd, arg)?
        }
        "mark-note" => {
            let id = arg.parse::<i64>()?;
            let tx = a.store.db.transaction()?;
            let removed = tx.execute("DELETE FROM research_bookmark WHERE id=?1", [id])?;
            if removed == 0 {
                ensure!(
                    tx.execute(
                        "INSERT INTO research_bookmark SELECT id FROM research WHERE id=?1",
                        [id]
                    )? == 1,
                    "Unknown note"
                );
            }
            tx.commit()?;
            a.message = if removed == 0 {
                "Research bookmark saved"
            } else {
                "Research bookmark removed"
            }
            .into()
        }
        "related" => {
            let Screen::Read(i) = a.screen else {
                bail!("Open a dossier first")
            };
            let ids = &a.store.entries[i].related;
            let items = a
                .store
                .entries
                .iter()
                .enumerate()
                .filter(|(_, e)| ids.contains(&e.id))
                .map(|(i, _)| i)
                .collect();
            a.results(items, "Related research records");
        }
        "edit-note" => {
            let (id, md) = arg
                .split_once('|')
                .context("edit-note ID | replacement Markdown")?;
            let id = id.trim().parse::<i64>()?;
            let md = md.trim();
            let tags = md
                .split_whitespace()
                .filter(|s| s.starts_with('#'))
                .collect::<Vec<_>>()
                .join(" ");
            let tx = a.store.db.transaction()?;
            ensure!(
                tx.execute(
                    "UPDATE research SET markdown=?1,tags=?2 WHERE id=?3",
                    rusqlite::params![md, tags, id]
                )? == 1,
                "Unknown note"
            );
            tx.execute(
                "UPDATE research_fts SET markdown=?1,tags=?2 WHERE rowid=?3",
                rusqlite::params![md, tags, id],
            )?;
            tx.commit()?;
            a.message = format!("Revised note {id}");
        }
        "attach-cad" | "attach-circuit" | "note" | "dossier" | "equation" | "capture"
        | "import-note" | "hardware-note" | "observe" => {
            let (title, body) = arg.split_once('|').unwrap_or((arg, ""));
            let (title, body) = (title.trim(), body.trim());
            ensure!(!title.is_empty(), "Use note TITLE | Markdown text #tag");
            let mut md = body.to_string();
            let mut attachment = Value::Null;
            let origin = match cmd {
                "attach-cad" => {
                    attachment =
                        serde_json::to_value(crate::cad::model::Drawing::load(Path::new(body))?)?;
                    md = String::new();
                    "imported CAD document"
                }
                "attach-circuit" => {
                    let bytes = read_limited(Path::new(body), 262144)?;
                    let c: crate::quantum::engine::Circuit = if body.ends_with(".qasm") {
                        crate::quantum::qasm::import(std::str::from_utf8(&bytes)?)?
                    } else {
                        serde_json::from_slice(&bytes)?
                    };
                    c.validate()?;
                    attachment = serde_json::to_value(c)?;
                    md = String::new();
                    "imported quantum circuit"
                }
                "observe" => {
                    ensure!(
                        a.screen == Screen::Visual
                            && crate::astronomy::control::session(a).is_some()
                            && !body.is_empty(),
                        "Open an observatory plate and supply your observation notes"
                    );
                    attachment = snapshot(a)?;
                    attachment["record_type"] = "PERSONAL OBSERVATION".into();
                    "personal observation"
                }
                "capture" => {
                    attachment = snapshot(a)?;
                    if attachment.is_object() {
                        attachment["software_version"] = env!("CARGO_PKG_VERSION").into();
                    }
                    match attachment["origin"].as_str() {
                        Some("recorded electrophysiology") => "recorded electrophysiology",
                        Some("scientific visualization") => "scientific model",
                        Some("PHYSICAL QUANTUM HARDWARE") => "physical hardware receipt",
                        Some("OFFLINE SDK FIXTURE") => "offline SDK reference compilation",
                        Some("IBM PROVIDER PREPARATION") => "provider-targeted compilation",
                        _ => "local experiment",
                    }
                }
                "import-note" => {
                    let bytes = read_limited(Path::new(body), 131072)?;
                    md = String::from_utf8(bytes)?;
                    ensure!(
                        md.chars().all(|c| !c.is_control() || "\n\t\r".contains(c)),
                        "Control character in note"
                    );
                    "imported Markdown"
                }
                "hardware-note" => {
                    let data: String = a
                        .store
                        .db
                        .query_row(
                            "SELECT result FROM hardware_job WHERE job=?1 AND result IS NOT NULL",
                            [body],
                            |r| r.get(0),
                        )
                        .context("A retrieved hardware receipt is required")?;
                    attachment = serde_json::from_str(&data)?;
                    "physical hardware receipt"
                }
                "equation" => "user-authored equation reference",
                "dossier" => "personal research dossier",
                _ => "user-authored Markdown",
            };
            let article = if let Screen::Read(i) = a.screen {
                Some(a.store.entries[i].id as i64)
            } else if cmd == "capture" && a.screen == Screen::Mechanics && !a.legacy_lever {
                Some(a.bench.run.kind.dossier() as i64)
            } else if cmd == "capture"
                && a.screen == Screen::Quantum
                && a.quantum.view == "hardware"
            {
                Some(118)
            } else if matches!(cmd, "capture" | "observe") && a.screen == Screen::Visual {
                attachment["dossier"].as_i64()
            } else if cmd == "capture" && a.screen == Screen::Cad {
                a.studio.tab().d.dossier.map(|id| id as i64)
            } else if cmd == "capture" {
                a.research.linked_article.map(|id| id as i64)
            } else {
                None
            };
            let id = save_entry(
                &mut a.store,
                &a.research.notebook,
                title,
                &md,
                origin,
                &attachment,
                article,
            )?;
            a.message = format!("Saved research entry {id} in {}", a.research.notebook);
        }
        "read-note" | "export-note" | "drawing-note" => {
            let (id, path) = arg.split_once(' ').unwrap_or((arg, ""));
            let id = id.parse::<i64>()?;
            let data=a.store.db.query_row("SELECT created,book,title,tags,markdown,origin,attachment,article FROM research WHERE id=?1",[id],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,String>(4)?,r.get::<_,String>(5)?,r.get::<_,String>(6)?,r.get::<_,Option<i64>>(7)?)))?;
            let (created, book, title, tags, md, origin, attach, article) = data;
            let data = json!({"format_version":1,"id":id,"created_utc":created,"book":book,"title":title,"tags":tags,"markdown":md,"origin":origin,"article_id":article,"attachment":serde_json::from_str::<Value>(&attach)?});
            let attachment = &data["attachment"];
            let drawing = if attachment["origin"] == "CAD document"
                || matches!(
                    attachment["origin"].as_str(),
                    Some("LOCAL ANALYTICAL MODEL" | "LOCAL SAMPLED CONTROL")
                ) {
                Some(&attachment["document"])
            } else if origin == "imported CAD document" {
                Some(attachment)
            } else {
                None
            };
            if cmd == "drawing-note" {
                let document = drawing.context("Research entry has no CAD attachment")?;
                let d = crate::cad::model::Drawing::parse(&serde_json::to_vec(document)?)?;
                a.section(0)?;
                a.studio.open_drawing(d, title, None)?;
                a.studio.journal_new(&a.store)?;
                a.message = "Editable notebook copy opened".into();
            } else if cmd == "export-note" {
                ensure!(!path.is_empty(), "export-note ID PATH");
                if attachment["origin"] == "electrical simulation" && path.ends_with(".md") {
                    crate::geometry::atomic_write(Path::new(path),format!("# {title}\n\n{created} UTC · native electrical model v1\n\n{md}\n\n```json\n{}\n```\n",serde_json::to_string_pretty(attachment)?).as_bytes(),false)?;
                } else if let Some(record) = attachment.get("matter")
                    && path.ends_with(".csv")
                {
                    crate::geometry::atomic_write(
                        Path::new(path),
                        crate::astronomy::report::csv(record).as_bytes(),
                        false,
                    )?;
                } else if let Some(record) = attachment.get("matter")
                    && path.ends_with(".md")
                {
                    crate::geometry::atomic_write(
                        Path::new(path),
                        format!(
                            "# {title}\n\n{created} UTC\n\n{md}\n\n```json\n{}\n```\n",
                            serde_json::to_string_pretty(record)?
                        )
                        .as_bytes(),
                        false,
                    )?;
                } else if attachment.get("astronomy").is_some() && path.ends_with(".csv") {
                    atomic_write(
                        Path::new(path),
                        crate::astronomy::report::csv(&attachment["astronomy"]).as_bytes(),
                        false,
                    )?;
                } else if attachment.get("astronomy").is_some() && path.ends_with(".md") {
                    atomic_write(Path::new(path),format!("# {title}\n\n{created} UTC · {origin}\n\n{md}\n\n{}\n\n```json\n{}\n```\n",attachment["equation"].as_str().unwrap_or(""),serde_json::to_string_pretty(&attachment["astronomy"])?).as_bytes(),false)?;
                } else {
                    atomic_write(Path::new(path), &serde_json::to_vec_pretty(&data)?, false)?;
                }
                a.message = "Research entry exported".into()
            } else {
                let detail = if attachment["origin"] == "electrical simulation" {
                    format!(
                        "ELECTRICAL REGISTER   /   {}\n{}   ·   model v1\n\n:electrical-note {id}   Reopen a working copy",
                        attachment["page"], attachment["project"]["name"]
                    )
                } else if attachment.get("matter").is_some() {
                    format!(
                        "MATTER REGISTER\n{}\n\n:model-note {id}   Reopen study",
                        attachment["equation"].as_str().unwrap_or("")
                    )
                } else if let Some(record) = attachment.get("astronomy") {
                    format!(
                        "ASTRONOMICAL REGISTER\n{}\n\n:model-note {id}   Reopen this plate",
                        record["readouts"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|v| v.as_str())
                            .collect::<Vec<_>>()
                            .join("\n")
                    )
                } else if attachment.get("run").is_some()
                    && attachment.get("model_version") == Some(&json!(1))
                {
                    let r: crate::workshop::model::Run =
                        serde_json::from_value(attachment["run"].clone())?;
                    r.validate()?;
                    let measurements = r
                        .readings(r.time())
                        .into_iter()
                        .map(|v| format!("{:<22} {:>9.4} {}", v.name, v.value, v.unit))
                        .collect::<Vec<_>>()
                        .join("\n");
                    format!(
                        "EXPERIMENT RECORD   /   {}\n{} · model v1 · {:.3} s · {} steps\n\n{}\n\n:run-note {id}   Reopen experiment\n:drawing-note {id}   Open recorded assembly",
                        r.kind.title(),
                        r.origin(),
                        r.time(),
                        r.step,
                        measurements
                    )
                } else if attachment["comparison"].is_object() {
                    let b = attachment
                        .get("preparation")
                        .unwrap_or(attachment)
                        .get("binding")
                        .unwrap_or(attachment);
                    let c = &attachment["comparison"];
                    format!(
                        "QUANTUM EXPERIMENT RECORD\n{}\n\nLogical digest   {}\nBackend   {}    Shots   {}    Seed   {}\nMapping   {}\nJob   {}\n\nIdeal counts   {}\nNoisy counts   {}\nPhysical counts   {}\n\n:hw reopen {id}   Inspect saved comparison",
                        attachment["origin"].as_str().unwrap_or("unavailable"),
                        b["logical_digest"].as_str().unwrap_or("unavailable"),
                        b["backend"].as_str().unwrap_or("unavailable"),
                        c["shots"],
                        c["seed"],
                        b["logical_to_physical"],
                        attachment["job"].as_str().unwrap_or("unavailable"),
                        c["ideal_counts"],
                        c["noisy_counts"],
                        if c["physical_counts"].is_null() {
                            "unavailable".into()
                        } else {
                            c["physical_counts"].to_string()
                        }
                    )
                } else if let Some(d) = drawing {
                    let m = &attachment["measurement"];
                    let measure = if m.is_null() {
                        String::new()
                    } else {
                        format!(
                            "\n\nMEASUREMENT\n{}    {} {}",
                            m["kind"].as_str().unwrap_or(""),
                            m["values"],
                            m["units"].as_str().unwrap_or("")
                        )
                    };
                    format!(
                        "DRAWING RECORD\nEntities  {}     Layers  {}     Units  {}\n{}{}\n\n:drawing-note {id}   Open editable copy",
                        d["entities"].as_array().map_or(0, Vec::len),
                        d["layers"].as_array().map_or(1, Vec::len),
                        d["units"].as_str().unwrap_or("legacy units"),
                        d["source"].as_str().unwrap_or(""),
                        measure
                    )
                } else {
                    serde_json::to_string_pretty(attachment)?
                };
                a.research.doc = format!(
                    "{title}\n{book}   /   {created} UTC\n{origin}\n\n{md}\n\n{}",
                    detail
                );
                a.research.scroll = 0;
                a.message = format!("Research record {id}");
                a.screen = Screen::Notes
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}
pub fn draw(f: &mut Frame, r: Rect, a: &mut App, p: Ink) {
    let write = |f: &mut Frame, area, s: String, c| {
        f.render_widget(
            Paragraph::new(s)
                .style(Style::new().fg(c))
                .wrap(Wrap { trim: false }),
            area,
        )
    };
    if a.screen == Screen::Notes {
        let [tag, body] = Layout::vertical([Length(2), Min(1)]).areas(r);
        write(
            f,
            tag,
            format!("PERSONAL RESEARCH    /    {}", a.research.notebook),
            p.accent,
        );
        let s = if a.research.doc.is_empty() {
            format!(
                "{} entries\n\n{}\n\n:note Title | Markdown #tag\n:read-note ID     :export-note ID path.json",
                a.research.lines.len(),
                a.research.lines.join("\n")
            )
        } else {
            a.research.doc.clone()
        };
        let widget = Paragraph::new(s)
            .style(Style::new().fg(p.text))
            .wrap(Wrap { trim: false });
        a.research.scroll = a.research.scroll.min(
            widget
                .line_count(body.width)
                .saturating_sub(body.height as usize)
                .min(65535) as u16,
        );
        f.render_widget(widget.scroll((a.research.scroll, 0)), body);
        return;
    }
    if a.screen == Screen::Archive {
        let [head, body] = Layout::vertical([Length(3), Min(1)]).areas(r);
        write(
            f,
            head,
            "INTELLIGENCE ARCHIVE\nScientific research divisions".into(),
            p.accent,
        );
        let [index, plate] =
            Layout::horizontal([Percentage(if body.width > 58 { 55 } else { 100 }), Min(0)])
                .areas(body);
        for (i, title) in DIVISIONS.iter().enumerate() {
            if i as u16 >= index.height {
                break;
            }
            write(
                f,
                Rect::new(index.x, index.y + i as u16, index.width, 1),
                format!(
                    "{} {:02}  {title}",
                    if a.research.division == i { "›" } else { " " },
                    i + 1
                ),
                if a.research.division == i {
                    p.accent
                } else {
                    p.text
                },
            )
        }
        if plate.width > 0 {
            let [img, cap] = Layout::vertical([Min(2), Length(3)]).areas(plate);
            crate::ui::photo(f, img, a, 2, p);
            write(
                f,
                cap,
                "Albert Einstein, Vienna · 1921\nFerdinand Schmutzer".into(),
                p.muted,
            )
        }
        return;
    }
    let [tag, map, legend] = Layout::vertical([Length(2), Min(3), Length(4)]).areas(r);
    write(
        f,
        tag,
        "SCIENTIFIC DISCOVERY ATLAS    /    KNOWLEDGE GRAPH".into(),
        p.accent,
    );
    a.research.hits.clear();
    let mut relations = vec![];
    for &(i, j, rel) in &EDGES {
        let (x, y) = graph_center(a, map, i);
        let (u, v) = graph_center(a, map, j);
        let steps = (x - u).abs().max((y - v).abs()).max(1);
        for k in 0..steps {
            let pos = (x + (u - x) * k / steps, y + (v - y) * k / steps);
            if pos.0 >= map.x.into()
                && pos.0 < map.right().into()
                && pos.1 >= map.y.into()
                && pos.1 < map.bottom().into()
            {
                f.buffer_mut()[(pos.0 as u16, pos.1 as u16)]
                    .set_symbol("·")
                    .set_fg(p.blue);
            }
        }
        if i == a.research.node || j == a.research.node {
            relations.push((NODES[i].0, NODES[j].0, rel))
        }
    }
    for (i, n) in NODES.iter().enumerate() {
        let (x, y) = graph_center(a, map, i);
        let w = n.0.chars().count() as i32 + 2;
        if x >= map.x.into()
            && x + w <= map.right().into()
            && y >= map.y.into()
            && y < map.bottom().into()
        {
            let rect = Rect::new(x as u16, y as u16, w as u16, 1);
            write(
                f,
                rect,
                format!("{} {}", if i == a.research.node { "◆" } else { "○" }, n.0),
                if i == a.research.node {
                    p.accent
                } else {
                    p.text
                },
            );
            a.research.hits.push((rect, i));
        }
    }
    if !relations.is_empty() {
        let index = a.research.relation % relations.len();
        let (from, to, explanation) = relations[index];
        write(
            f,
            legend,
            format!(
                "{from}  ↔  {to}     [{} / {}]\n{explanation}",
                index + 1,
                relations.len()
            ),
            p.text,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{quantum::engine::Gate, ui};
    use ratatui::{Terminal, backend::TestBackend};
    #[test]
    fn catalogue_to_experiment_to_notebook() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let s = Store::at(tmp.path(), tmp.path())?;
        let mut a = App::new(s, vec![], "Test".into());
        a.section(5)?;
        division(&mut a)?;
        assert!(a.results.contains(&3));
        a.read(3)?;
        experiment(&mut a)?;
        a.command("gate z 0")?;
        a.command("run")?;
        a.command("book Interference")?;
        a.command("capture Shifted Bell | relative phase #trial")?;
        a.command("notes trial")?;
        assert_eq!(a.research.lines.len(), 1);
        let dest = tmp.path().join("entry.json");
        a.command(&format!("export-note 1 {}", dest.display()))?;
        let value: Value = serde_json::from_slice(&std::fs::read(&dest)?)?;
        assert_eq!(value["article_id"], 100);
        assert_eq!(value["attachment"]["origin"], "LOCAL SIMULATION");
        assert_eq!(value["attachment"]["shots"], 256);
        assert_eq!(value["attachment"]["circuit"]["ops"][2]["gate"], "z");
        assert!(value["created_utc"].is_string());
        let old = std::fs::read(&dest)?;
        assert!(
            a.command(&format!("export-note 1 {}", dest.display()))
                .is_err()
        );
        assert_eq!(std::fs::read(&dest)?, old);
        a.command("edit-note 1 | Changed #second")?;
        a.command("notes trial")?;
        assert!(a.research.lines.is_empty());
        a.command("notes second")?;
        assert_eq!(a.research.lines.len(), 1);
        a.command("mark-note 1")?;
        a.command("marked-notes second")?;
        assert_eq!(a.research.lines.len(), 1);
        a.command("book Another")?;
        a.command("notebook")?;
        assert!(a.research.lines.is_empty());
        a.command("graph Fourier")?;
        open_node(&mut a)?;
        assert_eq!(a.screen, Screen::Read(6));
        a.command("lever 0.4 0.8 20 10")?;
        assert_eq!(a.lever.torque(), 0.);
        a.command("capture Torques")?;
        a.quantum_topic("circuit")?;
        let r = Rect::new(0, 0, 60, 22);
        let title = crate::quantum::view::parts(r, 1)[1];
        crate::quantum::view::circuit_hit(&mut a.quantum, r, title.x, title.y + 1)?;
        assert_eq!(a.quantum.circuit.ops[0].gate, Gate::H);
        for (w, h) in [(42, 18), (90, 23), (122, 38)] {
            let mut term = Terminal::new(TestBackend::new(w, h))?;
            term.draw(|f| ui::draw(f, &mut a))?;
        }
        Ok(())
    }
    #[test]
    fn catalogue_integrity() -> Result<()> {
        let entries: Vec<crate::storage::Entry> =
            serde_json::from_str(include_str!("../content/catalog.json"))?;
        let ids: std::collections::HashSet<_> = entries.iter().map(|e| e.id).collect();
        assert_eq!(ids.len(), entries.len());
        for e in &entries {
            assert!(e.related.iter().all(|k| ids.contains(k)));
            if let Some(p) = e.plate {
                assert!(p < crate::storage::PHOTOS.len() && !e.plate_caption.is_empty())
            }
        }
        for n in &NODES {
            assert!(ids.contains(&n.3))
        }
        Ok(())
    }
}
