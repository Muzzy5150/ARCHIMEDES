//! Discoveries point into existing workspaces. User-authored titles never become commands.
use crate::{
    app::{App, Screen},
    matter::data,
    storage::Store,
};
use anyhow::{Context, Result, ensure};
use serde::Serialize;
use serde_json::{Value, json};
use std::path::Path;

#[derive(Clone, Serialize)]
pub struct Hit {
    pub category: &'static str,
    pub title: String,
    action: Action,
}
#[derive(Clone, Serialize)]
enum Action {
    Article(usize),
    Note(i64),
    Route(String),
    Drawing(String),
    Prefill(String),
}
impl Hit {
    pub fn open(&self, app: &mut App) -> Result<()> {
        match &self.action {
            Action::Article(id) => app.read(*id),
            Action::Note(id) => app.command(&format!("read-note {id}")),
            Action::Route(cmd) => app.command(cmd),
            Action::Prefill(cmd) => {
                app.input = Some(cmd.to_owned());
                app.searching = false;
                Ok(())
            }
            Action::Drawing(name) => {
                app.section(0)?;
                app.command(&format!("example {name}"))
            }
        }
    }
}
fn normalize(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            '₀'..='₉' => char::from(b'0' + (c as u32 - '₀' as u32) as u8),
            other => other,
        })
        .collect::<String>()
        .replace('π', "pi")
}
pub fn find(store: &Store, query: &str) -> Result<Vec<Hit>> {
    ensure!(query.len() <= 512, "Search supports up to 512 bytes");
    let (group, terms) = query.split_once(':').unwrap_or(("", query));
    let terms = normalize(terms.trim());
    let qualifies = |category: &str| group.is_empty() || category.eq_ignore_ascii_case(group);
    let mut hits = vec![];
    if !terms.is_empty() && qualifies("Dossier") {
        for i in store.search(&terms)? {
            hits.push(Hit {
                category: "Dossier",
                title: store.entries[i].title.clone(),
                action: Action::Article(i),
            });
        }
    }
    if qualifies("Notebook") && !terms.is_empty() {
        let tokens = terms
            .split_whitespace()
            .map(|w| format!("\"{}\"*", w.replace('"', "\"\"")))
            .collect::<Vec<_>>()
            .join(" AND ");
        let mut st=store.db.prepare("SELECT r.id,r.book,r.title FROM research_fts JOIN research r ON research_fts.rowid=r.id WHERE research_fts MATCH ?1 ORDER BY rank LIMIT 100")?;
        for row in st.query_map([tokens], |r| {
            Ok(Hit {
                category: "Notebook",
                title: format!("{} / {}", r.get::<_, String>(1)?, r.get::<_, String>(2)?),
                action: Action::Note(r.get(0)?),
            })
        })? {
            hits.push(row?);
        }
    }
    let mut add = |cat: &'static str, title: String, action: Action| {
        let name = normalize(&title);
        if qualifies(cat)
            && terms.split_whitespace().all(|w| {
                name.contains(w)
                    || ((4..=20).contains(&w.len())
                        && name.split_whitespace().any(|part| {
                            w.len().abs_diff(part.len()) <= 1 && strsim::osa_distance(part, w) <= 1
                        }))
            })
        {
            hits.push(Hit {
                category: cat,
                title,
                action,
            });
        }
    };
    for index in store.list(false)? {
        add(
            "Bookmark",
            store.entries[index].title.clone(),
            Action::Article(index),
        );
    }
    for cmd in crate::ui::suggestions(Screen::Index) {
        add(
            "Command",
            format!(":{cmd}"),
            Action::Prefill(cmd.to_string()),
        );
    }
    for e in data::ELEMENTS.iter() {
        let sym = e["symbol"].as_str().unwrap();
        add(
            "Element",
            format!("{} · {sym} · {}", e["name"].as_str().unwrap(), e["number"]),
            Action::Route(format!("matter elements {sym}")),
        );
    }
    for m in data::MANIFEST.iter() {
        let id = m["id"].as_str().unwrap();
        if m["file"]
            .as_str()
            .is_some_and(|f| f.ends_with(".sdf") || f.ends_with(".pdb"))
        {
            add(
                "Molecule",
                format!(
                    "{} · {} · {}",
                    m["name"].as_str().unwrap_or(id),
                    id,
                    m["formula"].as_str().unwrap_or("").replace(' ', "")
                ),
                Action::Route(format!("matter molecules {id}")),
            );
        }
        add(
            "Dataset",
            format!("{} · {}", id, m["organization"].as_str().unwrap_or("")),
            Action::Route(format!("datasets {id}")),
        );
    }
    for particle in data::PARTICLES.iter() {
        let common_name = match particle["id"].as_i64() {
            Some(1) => "down",
            Some(2) => "up",
            Some(3) => "strange",
            Some(4) => "charm",
            Some(5) => "bottom",
            Some(6) => "top",
            Some(11) => "electron",
            Some(12) => "electron neutrino",
            Some(13) => "muon",
            Some(14) => "muon neutrino",
            Some(15) => "tau lepton",
            Some(16) => "tau neutrino",
            Some(21) => "gluon",
            Some(22) => "photon",
            Some(23) => "Z boson",
            Some(24) => "W boson",
            Some(25) => "Higgs boson",
            Some(2112) => "neutron",
            Some(2212) => "proton",
            _ => "",
        };
        add(
            "Particle",
            format!(
                "{common_name} · {} · {}",
                particle["name"].as_str().unwrap(),
                particle["category"].as_str().unwrap()
            ),
            Action::Route(format!("matter particles {}", particle["id"])),
        );
    }
    for star in crate::astronomy::data::STARS
        .iter()
        .filter(|s| !s.1.is_empty())
    {
        add(
            "Star",
            format!("{} · HIP {}", star.1, star.0),
            Action::Route(format!("astronomy planetarium star={}", star.0)),
        );
    }
    for k in crate::workshop::model::KINDS {
        add(
            "Mechanics",
            k.title().into(),
            Action::Route(format!("mechanics {}", k.key())),
        );
    }
    for (group, models) in crate::visual::GROUPS {
        for m in *models {
            add(
                "3D model",
                format!("{m} · {group}"),
                Action::Route(format!("visualize {m}")),
            );
        }
    }
    for c in crate::electrical::circuit::EXAMPLES {
        add(
            "Circuit",
            c.to_string(),
            Action::Route(format!("electrical circuit {c}")),
        );
    }
    for (name, _) in crate::cad::examples::PLATES {
        add("Drawing", name.into(), Action::Drawing(name.into()));
    }
    for name in crate::astronomy::data::NAMES {
        add(
            "Astronomy",
            name.into(),
            Action::Route(format!("astronomy solar body={name}")),
        );
    }
    for topic in [
        "bell", "bloch", "grover", "teleport", "qft", "deutsch", "shor", "slits", "tunnel",
        "crypto",
    ] {
        add(
            "Quantum",
            topic.into(),
            Action::Route(format!("quantum {topic}")),
        );
    }
    for (label, route) in [
        ("Pi · π · polygon bounds", "math"),
        ("Doppler · hydrogen Balmer spectrum", "matter spectra"),
        ("Neuroscience · C. elegans connectome", "neuro"),
        ("Embodied fruit fly · FlyWire and NeuroMechFly", "neuro fly"),
        (
            "Mouse visual cortex · multipatch recordings",
            "neuro recording mouse",
        ),
        (
            "Human cortex · multipatch recordings",
            "neuro recording human",
        ),
        ("Standard Model particle register", "matter particles"),
        ("Ideal gas · thermodynamics", "matter thermo"),
        ("Scientific Discovery Atlas", "atlas"),
        ("Project notebooks", "notes"),
        ("Operator guide and shortcuts", "guide"),
    ] {
        add("Workspace", label.into(), Action::Route(route.into()));
    }
    Ok(hits)
}
pub fn search(a: &mut App, q: &str) -> Result<()> {
    let hits = find(&a.store, q)?;
    a.store.db.execute(
        "INSERT OR REPLACE INTO workstation_state VALUES ('last-search',?1)",
        [q],
    )?;
    a.results(vec![], &format!("Search   /   {q}"));
    a.discoveries = Some(hits);
    Ok(())
}
fn page(a: &mut App, title: &str, body: String) {
    a.screen = Screen::Notes;
    a.playing = false;
    a.research.scroll = 0;
    a.research.doc = format!("{title}\n\n{body}");
    a.message = title.into();
}
pub fn command(a: &mut App, s: &str) -> Result<bool> {
    let (name, arg) = s.split_once(' ').unwrap_or((s, ""));
    match name {
        "directory" => {
            a.screen = Screen::Index;
            a.selected = 0;
            a.playing = false;
        }
        "search" => search(a, arg)?,
        "last-search" => {
            let q = a
                .store
                .db
                .query_row(
                    "SELECT value FROM workstation_state WHERE key='last-search'",
                    [],
                    |r| r.get::<_, String>(0),
                )
                .context("No previous search")?;
            search(a, &q)?;
        }
        "guide" => {
            let guide = match arg.trim() {
                "" | "atlas" => include_str!("../docs/WORKSTATION.md"),
                "cad" => include_str!("../docs/PRECISION.md"),
                "mechanics" => include_str!("../docs/MECHANICS.md"),
                "quantum" => include_str!("../docs/QUANTUM.md"),
                "provider" => include_str!("../docs/PROVIDER.md"),
                "visualization" => include_str!("../docs/VISUALIZATION.md"),
                "astronomy" => include_str!("../docs/ASTRONOMY.md"),
                "electrical" => include_str!("../docs/ELECTRICAL.md"),
                "arc16" => include_str!("../docs/ARC16.md"),
                "neuro" => include_str!("../docs/NEUROSCIENCE.md"),
                "matter" => include_str!("../docs/MATTER.md"),
                "atoms" => include_str!("../docs/ATOMIC_PHYSICS.md"),
                "crystals" => include_str!("../docs/CRYSTAL_DATA.md"),
                "particles" => include_str!("../docs/COLLISION_DATA.md"),
                "formats" => include_str!("../docs/MOLECULAR_FORMATS.md"),
                "recovery" => include_str!("../docs/UPGRADE.md"),
                _ => anyhow::bail!(
                    "Guide topics: atlas cad mechanics quantum provider visualization astronomy electrical arc16 matter atoms crystals particles neuro formats recovery"
                ),
            };
            page(a, "WORKSTATION GUIDE", guide.to_owned());
        }
        "datasets" => {
            let result = crate::datasets::inventory((!arg.is_empty()).then_some(arg))?;
            let body = if arg.is_empty() {
                result["records"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|r| {
                        format!(
                            "{:<22} {:>8} B  {}",
                            r["item"]["id"].as_str().unwrap(),
                            r["item"]["bytes"],
                            r["integrity"].as_str().unwrap()
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            } else {
                serde_json::to_string_pretty(&result)?
            };
            page(
                a,
                "SCIENTIFIC DATA MANAGER",
                format!(
                    "{} bytes · :datasets ID to inspect\n\n{body}",
                    result["embedded_bytes"]
                ),
            );
        }
        "ephemeris" => {
            let args = arg
                .split_whitespace()
                .map(str::to_owned)
                .collect::<Vec<_>>();
            ensure!(
                matches!(
                    args.first().map(String::as_str),
                    Some("coverage" | "dataset-state")
                ),
                "ephemeris coverage NAME or ephemeris dataset-state NAME BODY JD-TDB"
            );
            let r = crate::astronomy::datasets::inspect(&args)?;
            page(a, "INSTALLED EPHEMERIS", serde_json::to_string_pretty(&r)?);
        }
        "project" => {
            ensure!(
                !arg.is_empty() && arg.len() <= 128 && !arg.chars().any(char::is_control),
                "project NAME (1–128 bytes)"
            );
            a.command(&format!("book {arg}"))?;
            a.command("notebook")?;
        }
        "export-project" => {
            export_project(a, Path::new(arg))?;
            a.message = "Research project exported".into();
        }
        "article" => {
            let id = arg.parse::<usize>()?;
            let i = a
                .store
                .entries
                .iter()
                .position(|e| e.id == id)
                .context("Unknown dossier")?;
            a.read(i)?;
        }
        "tours" | "tour" => return crate::tours::command(a, name, arg),
        _ => return Ok(false),
    }
    Ok(true)
}
fn export_project(a: &App, path: &Path) -> Result<()> {
    ensure!(
        path.extension().is_some_and(|e| e == "json"),
        "export-project NEW.json"
    );
    let tx = a.store.db.unchecked_transaction()?;
    let (n,bytes):(i64,i64)=tx.query_row("SELECT count(*),coalesce(sum(length(CAST(attachment AS BLOB))+length(CAST(markdown AS BLOB))+length(CAST(title AS BLOB))+length(CAST(tags AS BLOB))),0) FROM research WHERE book=?1",[&a.research.notebook],|r|Ok((r.get(0)?,r.get(1)?)))?;
    ensure!(
        n > 0 && n <= 10000 && bytes <= 32 * 1024 * 1024,
        "Project must contain 1–10000 records and at most 32 MiB of content"
    );
    let mut records = Vec::new();
    {
        let mut query=tx.prepare("SELECT id,title,created,tags,origin,markdown,attachment,article FROM research WHERE book=?1 ORDER BY id")?;
        let mut rows = query.query([&a.research.notebook])?;
        while let Some(r) = rows.next()? {
            records.push(json!({"id":r.get::<_,i64>(0)?,"title":r.get::<_,String>(1)?,"created_utc":r.get::<_,String>(2)?,"tags":r.get::<_,String>(3)?,"origin":r.get::<_,String>(4)?,"markdown":r.get::<_,String>(5)?,"attachment":serde_json::from_str::<Value>(&r.get::<_,String>(6)?)?,"article":r.get::<_,Option<i64>>(7)?}));
        }
    }
    tx.commit()?;
    let data = json!({"format":"archimedes-research-project","version":1,"exported_by":env!("CARGO_PKG_VERSION"),"project":a.research.notebook,"records":records});
    crate::geometry::atomic_write(path, &serde_json::to_vec(&data)?, false)
}
