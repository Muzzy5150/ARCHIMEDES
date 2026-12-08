//! Terminal views over cached provider records. All network operations originate in explicit commands.
use super::{provider, science};
use crate::{
    app::{App, Screen},
    storage::Store,
    ui::Ink,
};
use anyhow::{Context, Result, bail, ensure};
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout, Rect},
    style::Style,
    widgets::{
        Paragraph, Wrap,
        canvas::{Canvas, Line},
    },
};
use serde_json::Value;
use std::{
    collections::VecDeque,
    sync::mpsc::{self, Receiver, TryRecvError},
};
const PAGES: [&str; 6] = [
    "Provider",
    "Topology",
    "Preparation",
    "Jobs",
    "Comparison",
    "Science",
];
#[derive(Default)]
pub struct Station {
    pub page: usize,
    pub data: Value,
    pub inventory: Value,
    pub topology: Value,
    pub ledger: Value,
    pub node: usize,
    pub edge: usize,
    pub zoom: i32,
    pub pan: (i32, i32),
    pub scroll: usize,
    pub selected: usize,
    pub drag: Option<(u16, u16)>,
    hits: Vec<(Rect, usize)>,
    nodes: Vec<(u16, u16, usize)>,
    pub source: String,
    work: Option<Receiver<Result<(String, Value), String>>>,
}
pub fn enter(a: &mut App) -> Result<()> {
    a.hardware.ledger = provider::jobs(&a.store)?;
    if let Ok(crn) = provider::selected_instance(&a.store) {
        a.hardware.inventory = provider::cached(&a.store, &format!("inventory:{crn}"))?;
        let p = provider::cached(&a.store, &format!("preparation:{crn}"))?;
        if !p.is_null() {
            load(a, "prepare", p)
        }
        let t = provider::cached(&a.store, &format!("topology:{crn}"))?;
        if !t.is_null() {
            load(a, "topology", t)
        }
    }
    if a.hardware.data.is_null() {
        a.hardware.data =
            provider::local_record(&a.quantum.circuit, a.quantum.noise, a.quantum.shots)?;
    }
    a.hardware.page = 0;
    Ok(())
}
fn load(a: &mut App, action: &str, v: Value) {
    let h = &mut a.hardware;
    h.scroll = 0;
    h.node = 0;
    h.pan = (0, 0);
    h.zoom = 0;
    match action {
        "fixture" | "prepare" => {
            h.source = v["origin"].as_str().unwrap_or("Preparation").to_string();
            h.topology = v["backend_metadata"].clone();
            h.data = v;
            h.page = 2
        }
        "topology" => {
            h.source = "IBM PROVIDER METADATA".into();
            h.topology = v;
            h.page = 1
        }
        "connect" | "backends" => {
            h.inventory = v;
            h.page = 0
        }
        "results" => {
            h.data = v;
            h.page = 4
        }
        _ => {
            a.message = format!("Provider job status {}", v["status"]);
            h.page = 3
        }
    }
}
pub fn pending(a: &App) -> bool {
    a.hardware.work.is_some()
}
pub fn poll(a: &mut App) -> bool {
    let Some(rx) = &a.hardware.work else {
        return false;
    };
    match rx.try_recv() {
        Err(TryRecvError::Empty) => return false,
        Ok(Ok((action, v))) => {
            a.message = format!("{} completed", action);
            load(a, &action, v);
        }
        Ok(Err(e)) => a.message = e,
        Err(_) => a.message = "Provider worker ended. Inspect local receipts.".into(),
    }
    a.hardware.work = None;
    if let Ok(v) = provider::jobs(&a.store) {
        a.hardware.ledger = v;
    }
    true
}
pub fn command(a: &mut App, input: &str) -> Result<bool> {
    let Some(text) = input.strip_prefix("hw ") else {
        return Ok(false);
    };
    let mut parts = text.split_whitespace();
    let cmd = parts.next().context("Missing hardware operation")?;
    if a.screen != Screen::Quantum || a.quantum.view != "hardware" {
        a.quantum_topic("hardware")?;
    }
    let args = parts.collect::<Vec<_>>();
    let h = &mut a.hardware;
    match cmd {
        "page" => {
            let name = args
                .first()
                .context("Choose provider, topology, preparation, jobs, comparison or science")?;
            h.page = PAGES
                .iter()
                .position(|p| p.eq_ignore_ascii_case(name))
                .context("Unknown hardware page")?;
            h.scroll = 0;
        }
        "jobs" => {
            h.ledger = provider::jobs(&a.store)?;
            h.page = 3;
        }
        "compare" => {
            if let Some(id) = args.first() {
                h.data = provider::receipt(&a.store, id)?
            } else {
                h.data =
                    provider::local_record(&a.quantum.circuit, a.quantum.noise, a.quantum.shots)?;
            }
            h.page = 4;
            h.scroll = 0;
        }
        "reopen" => {
            let id: i64 = args.first().context("Specify notebook ID")?.parse()?;
            let s: String =
                a.store
                    .db
                    .query_row("SELECT attachment FROM research WHERE id=?", [id], |r| {
                        r.get(0)
                    })?;
            let v: Value = serde_json::from_str(&s)?;
            ensure!(
                v["comparison"].is_object() || v["study"].is_string(),
                "Entry has no measurement comparison"
            );
            h.page = if v["study"].is_string() { 5 } else { 4 };
            h.data = v;
        }
        "study" => {
            let name = args.first().context("Choose a hardware study")?;
            let c = science::study(name)?;
            a.quantum.load_study(c, name)?;
            a.quantum.view = "hardware".into();
            h.data = provider::local_record(&a.quantum.circuit, a.quantum.noise, a.quantum.shots)?;
            h.selected = science::STUDIES
                .iter()
                .position(|s| s.0 == *name)
                .unwrap_or(0);
            h.page = 5;
            h.scroll = 0;
        }
        "relaxation" | "variational" | "reconstruct" | "tomography" => {
            let mut req = vec![cmd.to_string()];
            req.extend(args.iter().map(|v| v.to_string()));
            let mut v = provider::hardware(&a.store, &req)?;
            v["study"] = serde_json::json!(cmd);
            v["parameters"] = serde_json::json!(args);
            h.data = v;
            h.page = 5;
            h.scroll = 0;
        }
        "editor" => {
            a.quantum.view = "circuit".into();
        }
        "disconnect" => {
            ensure!(h.work.is_none(), "Wait for pending provider request");
            provider::hardware(&a.store, &["disconnect".into()])?;
            a.hardware = Station::default();
            enter(a)?;
        }
        "fixture" | "prepare" | "backends" | "topology" | "status" | "results" | "connect" => {
            ensure!(h.work.is_none(), "A provider request is already running");
            if cmd == "prepare" || cmd == "topology" {
                ensure!(args.len() == 1, "Specify one backend name")
            }
            let mut request = vec![cmd.to_owned()];
            request.extend(args.iter().map(|x| x.to_string()));
            let snapshot = matches!(cmd, "fixture" | "prepare").then(|| a.quantum.circuit.clone());
            let (tx, rx) = mpsc::channel();
            let root = a.store.root.clone();
            let config = a.store.config_file.parent().unwrap().to_owned();
            let shots = a.quantum.shots.min(256);
            let action = cmd.to_string();
            std::thread::spawn(move || {
                let run = || -> Result<Value> {
                    let s = Store::at(&root, &config)?;
                    let file = if let Some(c) = snapshot {
                        let f = tempfile::NamedTempFile::new()?;
                        serde_json::to_writer(f.as_file(), &c)?;
                        request.push(f.path().to_string_lossy().into_owned());
                        request.push(shots.to_string());
                        Some(f)
                    } else {
                        None
                    };
                    let r = provider::hardware(&s, &request);
                    drop(file);
                    r
                };
                let _ = tx.send(
                    run()
                        .map(|v| (action, v))
                        .map_err(|e| crate::clean(&e.to_string())),
                );
            });
            h.work = Some(rx);
            a.message = "Request started".into();
        }
        _ => bail!("Unknown hardware operation"),
    }
    Ok(true)
}
fn display(v: &Value) -> String {
    match v {
        Value::Null => "unavailable".into(),
        Value::String(s) => s.lines().map(crate::clean).collect::<Vec<_>>().join("\n"),
        _ => crate::clean(&v.to_string()),
    }
}
fn rows(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}
pub fn pointer(a: &mut App, x: u16, y: u16, scroll: i32) {
    let h = &mut a.hardware;
    if scroll != 0 {
        if h.page == 1 {
            h.zoom = (h.zoom + scroll).clamp(-4, 9)
        } else {
            h.scroll = h.scroll.saturating_add_signed(-scroll as isize).min(2048)
        };
        return;
    }
    if let Some((_, i)) = h.hits.iter().find(|(r, _)| r.contains((x, y).into())) {
        h.page = *i;
        h.scroll = 0;
    } else if let Some((_, _, n)) = h
        .nodes
        .iter()
        .min_by_key(|(i, j, _)| i.abs_diff(x) + j.abs_diff(y) * 2)
        .filter(|(i, j, _)| i.abs_diff(x) < 4 && j.abs_diff(y) < 2)
    {
        h.node = *n;
    }
}
pub fn drag(a: &mut App, at: (u16, u16), start: bool) {
    let h = &mut a.hardware;
    if h.page != 1 {
        return;
    }
    if !start && let Some((x, y)) = h.drag {
        h.pan.0 = (h.pan.0 + (i32::from(x) - i32::from(at.0)) / 2).clamp(-1000, 1000);
        h.pan.1 = (h.pan.1 + i32::from(at.1) - i32::from(y)).clamp(-1000, 1000);
    }
    h.drag = Some(at);
}
pub fn key(a: &mut App, k: crossterm::event::KeyCode) -> Result<bool> {
    use crossterm::event::KeyCode as K;
    let h = &mut a.hardware;
    match k {
        K::Char(c @ '1'..='6') => {
            h.page = c as usize - '1' as usize;
            h.scroll = 0;
        }
        K::Char('[') if h.page == 1 => h.edge = h.edge.saturating_sub(1),
        K::Char(']') if h.page == 1 => h.edge = h.edge.saturating_add(1),
        K::Tab => {
            h.page = (h.page + 1) % 6;
            h.scroll = 0;
        }
        K::Char('+' | '=') => h.zoom = (h.zoom + 1).min(9),
        K::Char('-') => h.zoom = (h.zoom - 1).max(-4),
        K::Left if h.page == 1 => h.pan.0 -= 1,
        K::Right if h.page == 1 => h.pan.0 += 1,
        K::Up if h.page == 1 => h.pan.1 += 1,
        K::Down if h.page == 1 => h.pan.1 -= 1,
        K::Char('j') | K::Down => {
            if h.page == 1 {
                h.node = (h.node + 1) % rows(&h.topology["nodes"]).len().max(1)
            } else if h.page == 5 {
                h.selected = (h.selected + 1) % science::STUDIES.len()
            } else {
                h.scroll = (h.scroll + 1).min(2048)
            }
        }
        K::Char('k') | K::Up => {
            if h.page == 1 {
                h.node = h.node.saturating_sub(1)
            } else if h.page == 5 {
                h.selected = h.selected.saturating_sub(1)
            } else {
                h.scroll = h.scroll.saturating_sub(1)
            }
        }
        K::Enter if h.page == 5 => {
            let name = science::STUDIES[h.selected].0;
            command(a, &format!("hw study {name}"))?;
        }
        K::Char('e') => {
            a.quantum.view = "circuit".into();
        }
        _ => return Ok(false),
    }
    Ok(true)
}
fn para(f: &mut Frame, r: Rect, t: impl Into<String>, p: Ink, scroll: usize) {
    let para = Paragraph::new(t.into())
        .style(Style::new().fg(p.text))
        .wrap(Wrap { trim: false });
    let n = para.line_count(r.width);
    f.render_widget(
        para.scroll((scroll.min(n.saturating_sub(r.height as usize)) as u16, 0)),
        r,
    );
}
pub fn draw(f: &mut Frame, r: Rect, a: &mut App, p: Ink) {
    let h = &mut a.hardware;
    h.hits.clear();
    h.nodes.clear();
    let [title, tabs, body, hint] =
        Layout::vertical([Length(2), Length(2), Min(3), Length(2)]).areas(r);
    f.render_widget(
        Paragraph::new("QUANTUM HARDWARE    /    IBM QUANTUM COMPUTE")
            .style(Style::new().fg(p.accent)),
        title,
    );
    let mut x = tabs.x;
    for (i, name) in PAGES.iter().enumerate() {
        let label = if tabs.width >= 75 {
            format!(" {} {} ", i + 1, name)
        } else {
            format!(" {} {} ", i + 1, &name[..3])
        };
        let w = label.len() as u16;
        if x + w > tabs.right() {
            break;
        }
        let hit = Rect::new(x, tabs.y, w, 1);
        f.render_widget(
            Paragraph::new(label).style(if i == h.page {
                Style::new().bg(p.accent).fg(p.base)
            } else {
                Style::new().fg(p.text)
            }),
            hit,
        );
        h.hits.push((hit, i));
        x += w;
    }
    let reference = h.data.get("preparation").unwrap_or(&h.data);
    let b = &reference["binding"];
    let mut text: String;
    match h.page {
        0 => {
            let selected = provider::selected_instance(&a.store).ok();
            text = format!(
                "PROVIDER CONFIGURATION\nIMPLEMENTED — PHYSICAL EXECUTION NOT VERIFIED\n\nInstance     {}\nTransport    {}\nPrimitive    Sampler · individual jobs\nLimits       10 logical qubits · 256 physical shots\n\nBACKEND DIRECTORY\n",
                selected.as_deref().unwrap_or("unconfigured"),
                if h.work.is_some() {
                    "request pending"
                } else {
                    "idle"
                }
            );
            for v in rows(&h.inventory["backends"]) {
                text += &format!(
                    "{}   {} qubits   queued {}   operational {}\n",
                    display(&v["backend"]),
                    v["qubits"],
                    display(&v["pending_jobs"]),
                    display(&v["operational"])
                );
            }
            for v in rows(&h.inventory["instances"]) {
                text += &format!(
                    "\nInstance {}   Plan {}\n  {}\n",
                    display(&v["name"]),
                    display(&v["plan"]),
                    display(&v["crn"])
                );
            }
            if h.inventory.is_null() {
                text += "No provider inventory has been retrieved.\n";
            }
            text += &format!(
                "\nInstance usage   {}\n\nUse :hw connect EXISTING_CRN to retrieve inventory. Store a key with the hardware configure command in your shell.\n\n:hw fixture   Inspect Qiskit’s offline reference device with the current circuit.",
                display(&h.inventory["usage"])
            );
        }
        1 => {
            graph(f, body, h, p);
            return_hint(
                f,
                hint,
                "J/K node   Arrows pan   +/− zoom   Click node   :hw topology BACKEND",
                p,
            );
            return;
        }
        2 => {
            text = format!(
                "CIRCUIT PREPARATION   /   {}\n\n",
                display(&reference["origin"])
            );
            if b.is_null() {
                text += "Open a study in the editor, then use :hw fixture for an offline compilation or :hw prepare BACKEND for a selected IBM device.";
            } else {
                text += &format!(
                    "{}    {} logical wires    Depth {} → {}    Two-qubit gates {} → {}\nq → physical   {}     c → physical   {}\nGates   {}\nOptimization {}    Seed {}    Shots {}\nReadout   {}\n\nLOGICAL CIRCUIT\n{}\nCOMPILED ISA\n{}",
                    b["backend"],
                    b["qubits"],
                    b["original_depth"],
                    b["depth"],
                    b["original_two_qubit"],
                    b["two_qubit"],
                    b["logical_to_physical"],
                    b["cbit_to_physical"],
                    b["gates"],
                    b["optimization"],
                    b["seed_transpiler"],
                    b["shots"],
                    display(&b["final_readout"]),
                    display(&b["original_qasm"]),
                    display(&b["physical_qasm"])
                );
            }
        }
        3 => {
            text = "HARDWARE JOB REGISTER\n\n".into();
            if rows(&h.ledger).is_empty() {
                text += "No local submission receipts.\n\nA submission creates a durable intent before network dispatch. An interrupted submission is reconciled by its unique tag."
            }
            for j in rows(&h.ledger) {
                text += &format!(
                    "{}   {}   {}\n  {}\n",
                    display(&j["state"]),
                    display(&j["backend"]),
                    display(&j["job"]),
                    display(&j["digest"])
                );
            }
            text += "\n:hw jobs   Reload register    :hw status JOB   Refresh status    :hw results JOB   Retrieve measurements";
        }
        4 => {
            let c = &h.data["comparison"];
            text = format!(
                "MEASUREMENT COMPARISON   /   {}\n\n{} shots per sample   Seed {}   Local noise {}\n\nOutcome      Ideal             Noisy             Physical\n",
                display(&h.data["origin"]),
                display(&c["shots"]),
                display(&c["seed"]),
                display(&c["noise"])
            );
            let n = rows(&c["ideal_counts"]).len();
            let width = n.max(2).ilog2() as usize;
            for i in 0..n {
                let mut cells = Vec::new();
                for key in ["ideal_counts", "noisy_counts", "physical_counts"] {
                    cells.push(if let Some(k) = c[key][i].as_u64() {
                        format!(
                            "{:>3} {:<9}",
                            k,
                            "━".repeat((k * 9 / c["shots"].as_u64().unwrap_or(1).max(1)) as usize)
                        )
                    } else {
                        "unavailable".into()
                    });
                }
                text += &format!(
                    "{i:0width$b}         {}   {}   {}\n",
                    cells[0], cells[1], cells[2]
                );
            }
            if !c["physical_counts"].is_null() {
                text += &format!(
                    "\nObserved probabilities   {}\nMarginal Wilson 95% intervals   {}\nParity expectation   {}\nAgainst noisy sample   {}",
                    display(&c["physical_probability"]),
                    display(&c["wilson95_marginal"]),
                    display(&c["parity_expectation"]),
                    display(&c["physical_vs_noisy_sample"])
                );
            }
            text += &format!(
                "\nPhysical versus ideal   {}\n\nZ-basis populations alone cannot distinguish a Bell pair from a classical mixture.",
                display(&c["physical_vs_ideal"])
            );
        }
        _ => {
            if h.data["study"].is_string() {
                let v = &h.data;
                text = format!(
                    "{}    /    {}\n\nInputs  {}\n",
                    display(&v["study"]).to_uppercase(),
                    display(&v["origin"]),
                    v["parameters"]
                );
                for key in [
                    "model",
                    "density_matrix_re_im",
                    "purity",
                    "bloch",
                    "raw_expectations",
                    "marginal_wilson95",
                    "expectation_eV",
                    "ground_eV",
                    "optimal_theta_degrees",
                    "assumptions",
                ] {
                    if !v[key].is_null() {
                        text += &format!("\n{}    {}", key, display(&v[key]));
                    }
                }
                text += "\n\n:hw relaxation TIME_US T1_US T2_US\n:hw variational THETA_DEG HOP_EV BIAS_EV\n:hw reconstruct X0 X1 Y0 Y1 Z0 Z1";
            } else {
                text = "MEASUREMENT STUDIES\n\n".into();
                for (i, s) in science::STUDIES.iter().enumerate() {
                    text += &format!(
                        "{}  {:02}   {}\n",
                        if i == h.selected { "›" } else { " " },
                        i + 1,
                        s.1
                    );
                }
                text += &format!(
                    "\n{}\n\nEnter loads the selected study. E opens its gates in the circuit editor.",
                    science::STUDIES[h.selected].2
                );
            }
        }
    }
    para(f, body, text, p, h.scroll);
    return_hint(
        f,
        hint,
        if h.work.is_some() {
            "Provider request in progress · other sections remain available"
        } else {
            "1–6 section    Tab next    J/K inspect    E editor    : Command"
        },
        p,
    );
}
fn return_hint(f: &mut Frame, r: Rect, t: &str, p: Ink) {
    f.render_widget(Paragraph::new(t).style(Style::new().fg(p.muted)), r);
}
fn graph(f: &mut Frame, r: Rect, h: &mut Station, p: Ink) {
    let nodes = rows(&h.topology["nodes"]);
    if nodes.is_empty() {
        para(
            f,
            r,
            "BACKEND CONNECTIVITY\n\nSelect a provider backend with :hw topology NAME or inspect a labeled offline device with :hw fixture.",
            p,
            0,
        );
        return;
    }
    let [graph, details] =
        Layout::vertical([Min(3), Length(if r.height >= 15 { 7 } else { 4 })]).areas(r);
    let n = nodes.len();
    let edges = rows(&h.topology["edges"])
        .iter()
        .filter_map(|e| Some((e[0].as_u64()? as usize, e[1].as_u64()? as usize)))
        .filter(|&(a, b)| a < n && b < n)
        .collect::<Vec<_>>();
    let mut adj = vec![vec![]; n];
    for &(a, b) in &edges {
        adj[a].push(b);
        adj[b].push(a);
    }
    let mut depth = vec![usize::MAX; n];
    let mut levels = vec![];
    for root in 0..n {
        if depth[root] != usize::MAX {
            continue;
        }
        let mut q = VecDeque::from([root]);
        depth[root] = levels.len();
        while let Some(i) = q.pop_front() {
            let k = depth[i];
            if levels.len() <= k {
                levels.resize_with(k + 1, Vec::new)
            }
            levels[k].push(i);
            for &j in &adj[i] {
                if depth[j] == usize::MAX {
                    depth[j] = k + 1;
                    q.push_back(j)
                }
            }
        }
    }
    let mut xy = vec![(0., 0.); n];
    for (k, col) in levels.iter().enumerate() {
        for (j, &id) in col.iter().enumerate() {
            xy[id] = (
                (k as f64 + 0.5) * 100. / levels.len() as f64,
                (j as f64 + 0.5) * 100. / col.len() as f64,
            );
        }
    }
    let width = 110. / 1.23_f64.powi(h.zoom);
    let limits = |pan: i32| {
        let mid = 50. + pan as f64 * width / 12.;
        [mid - width / 2., mid + width / 2.]
    };
    let xx = limits(h.pan.0);
    let yy = limits(h.pan.1);
    for (i, &(x, y)) in xy.iter().enumerate() {
        if x >= xx[0] && x <= xx[1] && y >= yy[0] && y <= yy[1] {
            h.nodes.push((
                graph.x + ((x - xx[0]) / width * f64::from(graph.width.saturating_sub(1))) as u16,
                graph.y + ((yy[1] - y) / width * f64::from(graph.height.saturating_sub(1))) as u16,
                i,
            ));
        }
    }
    let bound = h.data.get("preparation").unwrap_or(&h.data);
    let map = if h.topology["backend"] == bound["binding"]["backend"]
        && h.source == bound["origin"].as_str().unwrap_or("")
    {
        &bound["binding"]["logical_to_physical"]
    } else {
        &Value::Null
    };
    f.render_widget(
        Canvas::default()
            .x_bounds(xx)
            .y_bounds(yy)
            .background_color(p.base)
            .paint(|ctx| {
                for &(a, b) in &edges {
                    let (x1, y1) = xy[a];
                    let (x2, y2) = xy[b];
                    ctx.draw(&Line {
                        x1,
                        y1,
                        x2,
                        y2,
                        color: if a == h.node || b == h.node {
                            p.accent
                        } else {
                            p.muted
                        },
                    });
                }
                for (i, &(x, y)) in xy.iter().enumerate() {
                    if x < xx[0] || x > xx[1] || y < yy[0] || y > yy[1] {
                        continue;
                    }
                    let wire = rows(map).iter().position(|v| v.as_u64() == Some(i as u64));
                    let label = wire.map_or_else(|| format!(" {i} "), |q| format!(" {i}/q{q} "));
                    ctx.print(
                        x,
                        y,
                        ratatui::text::Span::styled(
                            label,
                            if i == h.node {
                                Style::new().bg(p.accent).fg(p.base)
                            } else {
                                Style::new().fg(p.text)
                            },
                        ),
                    );
                }
            }),
        graph,
    );
    let node = &nodes[h.node.min(n - 1)];
    let incident = rows(&h.topology["gate_errors"])
        .iter()
        .filter(|e| {
            rows(&e["edge"])
                .iter()
                .any(|v| v.as_u64() == Some(h.node as u64))
        })
        .collect::<Vec<_>>();
    let e = incident.get(h.edge % incident.len().max(1)).copied();
    let scale = |v: &Value, k: f64| {
        v.as_f64()
            .map_or_else(|| "unavailable".into(), |n| format!("{:.3}", k * n))
    };
    para(
        f,
        details,
        format!(
            "{}    {}    CONNECTIVITY GRAPH LAYOUT\nPhysical {}     T1 {} µs     T2 {} µs\nReadout error {}%     {} {}   error {}%    [ ] next gate\nCalibration {}\nInstructions {}",
            h.source,
            display(&h.topology["backend"]),
            h.node,
            scale(&node["t1_s"], 1e6),
            scale(&node["t2_s"], 1e6),
            scale(&node["readout_error"], 100.),
            display(e.map(|v| &v["gate"]).unwrap_or(&Value::Null)),
            display(e.map(|v| &v["edge"]).unwrap_or(&Value::Null)),
            scale(e.map(|v| &v["error"]).unwrap_or(&Value::Null), 100.),
            display(&h.topology["calibration"]),
            display(&h.topology["instructions"])
        ),
        p,
        0,
    )
}
