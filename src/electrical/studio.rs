use super::{
    circuit::*,
    cpu, logic,
    plate::{Camera, Scope},
    solver,
};
use crate::{
    app::{App, Screen},
    geometry::{atomic_write, read_limited},
};
use anyhow::{Context, Result, bail, ensure};
use ratatui::layout::Rect;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub struct Doc {
    pub c: Circuit,
    pub undo: Vec<Circuit>,
    pub redo: Vec<Circuit>,
    pub slot: String,
    pub path: Option<PathBuf>,
    pub dirty: bool,
}
impl Doc {
    fn new(c: Circuit) -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static SERIAL: AtomicU64 = AtomicU64::new(0);
        Self {
            c,
            undo: vec![],
            redo: vec![],
            path: None,
            dirty: false,
            slot: format!(
                "{}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis(),
                SERIAL.fetch_add(1, Ordering::Relaxed)
            ),
        }
    }
}
pub struct Desk {
    pub docs: Vec<Doc>,
    pub tab: usize,
    pub page: String,
    pub selected: String,
    pub tool: char,
    pub pending: Option<String>,
    pub cam: Camera,
    pub scope: Scope,
    pub sheet_area: Rect,
    pub sheet_size: (u32, u32),
    pub hits: Vec<(Rect, String)>,
    pub images: [super::screen::Picture; 2],
    pub revision: u64,
    pub acquired_phase: Option<f64>,
    pub trace: Option<solver::Trace>,
    pub point: Option<solver::Point>,
    pub fault: String,
    pub net: logic::Network,
    pub assembly: String,
    pub cpu: cpu::Cpu,
    pub breakpoint: Option<usize>,
    pub addr: usize,
    pub speed: usize,
    pub window: bool,
    pub frame_serial: u64,
    pub native_id: u32,
    pub acquisitions: u64,
    pub frames: Vec<[f64; 2]>,
    pub last_frame: Option<std::time::Instant>,
    pub gate_tool: Option<logic::Gate>,
    pub gate_inputs: Vec<String>,
    pub clipboard: Option<Part>,
}
impl Default for Desk {
    fn default() -> Self {
        let assembly = cpu::PROGRAMS[0].1.to_string();
        Self {
            docs: vec![Doc::new(example("lowpass").unwrap())],
            tab: 0,
            page: "circuit".into(),
            selected: "R1".into(),
            tool: '?',
            pending: None,
            cam: Camera::default(),
            scope: Scope::default(),
            sheet_area: Rect::default(),
            sheet_size: (1, 1),
            hits: vec![],
            images: Default::default(),
            revision: 0,
            acquired_phase: None,
            trace: None,
            point: None,
            fault: String::new(),
            net: logic::Network::example(false),
            cpu: cpu::Cpu::new(cpu::assemble(&assembly).unwrap()),
            assembly,
            breakpoint: None,
            addr: 32,
            speed: 1,
            window: true,
            frame_serial: 0,
            native_id: rand::random::<u32>() | 4,
            acquisitions: 0,
            frames: vec![],
            last_frame: None,
            gate_tool: None,
            gate_inputs: vec![],
            clipboard: None,
        }
    }
}
impl Desk {
    pub fn c(&self) -> &Circuit {
        &self.docs[self.tab].c
    }
    pub fn refresh(&mut self) {
        self.revision += 1;
        self.acquired_phase = None;
        self.fault.clear();
        self.point = solver::dc(self.c()).ok();
        match solver::transient(self.c()) {
            Ok(t) => self.trace = Some(t),
            Err(e) => {
                self.trace = None;
                self.fault = e.to_string()
            }
        }
    }
    fn install(&mut self, c: Circuit, path: Option<PathBuf>) -> Result<()> {
        c.validate()?;
        ensure!(self.docs.len() < 12, "12 open circuit documents");
        let mut doc = Doc::new(c);
        doc.path = path;
        self.docs.push(doc);
        self.tab = self.docs.len() - 1;
        self.pending = None;
        self.cam = Camera::default();
        self.refresh();
        Ok(())
    }
    fn persist(&self, c: &Circuit) -> Result<()> {
        let d = crate::storage::Store::dirs()?
            .data_local_dir()
            .join("electrical-recovery");
        crate::storage::check_profile_entry(&d, true)?;
        std::fs::create_dir_all(&d)?;
        atomic_write(
            &d.join(format!("{}.json", self.docs[self.tab].slot)),
            &serde_json::to_vec(c)?,
            true,
        )
    }
    pub(super) fn edit(&mut self, change: impl FnOnce(&mut Circuit) -> Result<()>) -> Result<()> {
        let mut c = self.c().clone();
        change(&mut c)?;
        c.validate()?;
        self.persist(&c)?;
        let d = &mut self.docs[self.tab];
        if d.undo.len() == 64 {
            d.undo.remove(0);
        }
        d.undo.push(std::mem::replace(&mut d.c, c));
        d.redo.clear();
        d.dirty = true;
        self.refresh();
        Ok(())
    }
    fn history(&mut self, undo: bool) -> Result<()> {
        let d = &self.docs[self.tab];
        let next = if undo { d.undo.last() } else { d.redo.last() }
            .context("No history in this direction")?;
        self.persist(next)?;
        let d = &mut self.docs[self.tab];
        let (from, to) = if undo {
            (&mut d.undo, &mut d.redo)
        } else {
            (&mut d.redo, &mut d.undo)
        };
        d.dirty = true;
        to.push(std::mem::replace(&mut d.c, from.pop().unwrap()));
        self.refresh();
        Ok(())
    }
    pub fn command(&mut self, s: &str) -> Result<String> {
        let (cmd, rest) = s.trim().split_once(' ').unwrap_or((s.trim(), ""));
        let f: Vec<_> = rest.split_whitespace().collect();
        match cmd {
            "page" => {
                ensure!(
                    [
                        "circuit",
                        "analog",
                        "scope",
                        "bode",
                        "signals",
                        "logic",
                        "cpu",
                        "semiconductor"
                    ]
                    .contains(&rest),
                    "Unknown electrical instrument"
                );
                self.page = rest.into();
                self.pending = None;
                self.revision += 1;
            }
            "example" | "open" => {
                let c = super::project(rest)?;
                self.install(
                    c,
                    (cmd == "open" && Path::new(rest).is_file()).then(|| rest.into()),
                )?;
                self.page = "circuit".into();
            }
            "close" => {
                ensure!(
                    !self.docs[self.tab].dirty || rest == "confirm",
                    "Unsaved edits have a recovery copy. Use close confirm"
                );
                self.docs.remove(self.tab);
                if self.docs.is_empty() {
                    self.docs.push(Doc::new(Circuit::empty()))
                }
                self.tab = self.tab.min(self.docs.len() - 1);
                self.pending = None;
                self.refresh();
            }
            "next" | "previous" => {
                let i = EXAMPLES
                    .iter()
                    .position(|s| *s == self.c().name)
                    .unwrap_or(0);
                let step = if cmd == "next" { 1 } else { EXAMPLES.len() - 1 };
                let c = example(EXAMPLES[(i + step) % EXAMPLES.len()])?;
                if self.docs[self.tab].dirty {
                    self.install(c, None)?
                } else {
                    self.docs[self.tab] = Doc::new(c);
                    self.pending = None;
                    self.refresh()
                }
            }
            "blank" => {
                self.install(Circuit::empty(), None)?;
                self.page = "circuit".into();
            }
            "tab" => {
                let i = rest.parse::<usize>()?;
                ensure!((1..=self.docs.len()).contains(&i), "Unknown document");
                self.tab = i - 1;
                self.pending = None;
                self.refresh()
            }
            "tool" => {
                let t = rest.chars().next().context("Tool")?.to_ascii_uppercase();
                ensure!(
                    "?RCLVIWDN".contains(t),
                    "Tool is select, node or a two-pin component"
                );
                self.tool = t;
                self.pending = None;
            }
            "node" => {
                ensure!(f.len() == 3, "node NAME X Y");
                let (x, y) = (f[1].parse()?, f[2].parse()?);
                self.edit(|c| {
                    c.add_node(f[0], x, y);
                    Ok(())
                })?
            }
            "move" => {
                ensure!(f.len() == 3, "move NODE X Y");
                let (x, y) = (f[1].parse()?, f[2].parse()?);
                self.edit(|c| {
                    let i = c.node(f[0])?;
                    c.nodes[i].x = x;
                    c.nodes[i].y = y;
                    Ok(())
                })?
            }
            "add" => {
                ensure!((4..=6).contains(&f.len()), "add ID A B VALUE [GATE]");
                let v = number(f[3])?;
                self.edit(|c| {
                    c.add(f[0], f[1], f[2], v, f.get(4).copied());
                    c.parts.last_mut().unwrap().minus = f.get(5).map(|s| s.to_string());
                    Ok(())
                })?;
                self.selected = f[0].to_ascii_uppercase()
            }
            "set" => {
                ensure!(f.len() == 2, "set COMPONENT|PARAMETER VALUE");
                self.edit(|c| super::set(c, f[0], f[1]))?
            }
            "select" => {
                ensure!(
                    self.c().parts.iter().any(|p| p.id == rest),
                    "Unknown component"
                );
                self.selected = rest.into();
                self.revision += 1
            }
            "delete" | "reverse" => {
                let id = if rest.is_empty() {
                    self.selected.clone()
                } else {
                    rest.into()
                };
                self.edit(|c| {
                    let j = c
                        .parts
                        .iter()
                        .position(|p| p.id == id)
                        .context("Select a component")?;
                    if cmd == "delete" {
                        c.parts.remove(j);
                    } else {
                        let part = &mut c.parts[j];
                        std::mem::swap(&mut part.a, &mut part.b);
                    }
                    Ok(())
                })?
            }
            "copy" => {
                self.clipboard = Some(
                    self.c()
                        .parts
                        .iter()
                        .find(|p| p.id == self.selected)
                        .context("Select a component")?
                        .clone(),
                )
            }
            "paste" => {
                ensure!(f.len() == 3, "paste NEW-ID A B");
                let p = self.clipboard.clone().context("Copy a component first")?;
                ensure!(
                    f[0].to_ascii_uppercase().starts_with(p.kind()),
                    "Identifier must preserve component kind"
                );
                self.edit(|c| {
                    c.add(f[0], f[1], f[2], p.value, p.control.as_deref());
                    c.parts.last_mut().unwrap().minus = p.minus.clone();
                    Ok(())
                })?
            }
            "undo" | "redo" => self.history(cmd == "undo")?,
            "save" | "replace" => {
                let path = if rest.is_empty() {
                    self.docs[self.tab]
                        .path
                        .clone()
                        .context("save NEW-PATH.json")?
                } else {
                    PathBuf::from(rest)
                };
                ensure!(
                    path.extension().is_some_and(|e| e == "json"),
                    "Use .json for native projects"
                );
                atomic_write(
                    &path,
                    &serde_json::to_vec_pretty(self.c())?,
                    cmd == "replace",
                )?;
                self.docs[self.tab].path = Some(path);
                self.docs[self.tab].dirty = false;
                return Ok("Circuit saved".into());
            }
            "recoveries" | "recover" => {
                let dir = crate::storage::Store::dirs()?
                    .data_local_dir()
                    .join("electrical-recovery");
                crate::storage::check_profile_entry(&dir, true)?;
                if cmd == "recoveries" {
                    let mut names = vec![];
                    if dir.exists() {
                        for e in std::fs::read_dir(dir)?.take(256) {
                            if let Some(n) = e?.path().file_stem().and_then(|s| s.to_str())
                                && n.bytes().all(|b| b == b'-' || b.is_ascii_digit())
                            {
                                names.push(n.to_owned())
                            }
                        }
                    }
                    names.sort();
                    return Ok(names.join("  "));
                }
                ensure!(
                    !rest.is_empty()
                        && rest.len() < 80
                        && rest.bytes().all(|b| b == b'-' || b.is_ascii_digit()),
                    "Invalid recovery ID"
                );
                let path = dir.join(format!("{rest}.json"));
                crate::storage::check_profile_entry(&path, false)?;
                self.install(Circuit::load(&path)?, None)?
            }
            "zoom" => {
                let v = number(rest)?;
                ensure!((0.25..=5.).contains(&v), "Zoom range 0.25–5");
                self.cam.zoom = v as f32;
                self.revision += 1
            }
            "pan" => {
                ensure!(f.len() == 2, "pan X Y");
                self.cam.center = (
                    number(f[0])?.clamp(-100., 100.) as f32,
                    number(f[1])?.clamp(-100., 100.) as f32,
                );
                self.revision += 1
            }
            "trigger" => {
                if rest == "off" {
                    self.scope.trigger = None
                } else {
                    ensure!(
                        f.len() == 2 && matches!(f[0], "rise" | "fall"),
                        "trigger rise|fall VOLTS"
                    );
                    self.scope.trigger = Some(number(f[1])?);
                    self.scope.rising = f[0] == "rise";
                }
                self.revision += 1
            }
            "cursor-b" => {
                self.scope.cursor_b = if rest == "off" {
                    None
                } else {
                    Some(rest.parse::<usize>()?.min(self.c().samples - 1))
                };
                self.revision += 1
            }
            "gain" | "timezoom" | "scroll" | "cursor" => {
                let v = number(rest)?;
                match cmd {
                    "gain" => {
                        ensure!((0.1..=10.).contains(&v), "Gain 0.1–10");
                        self.scope.gain = v
                    }
                    "timezoom" => {
                        ensure!((1.0..=20.).contains(&v), "Zoom 1–20");
                        self.scope.zoom = v
                    }
                    "scroll" => self.scope.pan = v.clamp(-1., 1.),
                    _ => self.scope.cursor = (v as usize).min(self.c().samples - 1),
                }
                self.revision += 1
            }
            "acquire" => self.refresh(),
            "window" => {
                ensure!(matches!(rest, "hann" | "rect"), "window hann|rect");
                self.window = rest == "hann"
            }
            "metrics" => {
                atomic_write(
                    Path::new(rest),
                    &serde_json::to_vec(
                        &json!({"columns":["interval_ms","terminal_draw_flush_ms"],"frames":self.frames}),
                    )?,
                    false,
                )?;
                return Ok("Frame samples saved".into());
            }
            "gate-tool" => {
                self.gate_tool = Some(logic::Gate::parse(rest)?);
                self.gate_inputs.clear();
                return Ok("Click input signal names in port order".into());
            }
            "port" => {
                let gate = self.gate_tool.context("Choose a gate first")?;
                ensure!(
                    self.net
                        .inputs
                        .iter()
                        .chain(self.net.gates.iter().map(|g| &g.out))
                        .any(|x| x == rest),
                    "Unknown signal"
                );
                self.gate_inputs.push(rest.into());
                if self.gate_inputs.len() == gate.arity() {
                    let name = (1..=64)
                        .map(|i| format!("G{i}"))
                        .find(|s| !self.net.gates.iter().any(|g| g.out == *s))
                        .unwrap();
                    let mut n = self.net.clone();
                    n.gate(
                        &name,
                        gate,
                        &self
                            .gate_inputs
                            .iter()
                            .map(String::as_str)
                            .collect::<Vec<_>>(),
                    );
                    self.gate_inputs.clear();
                    n.validate()?;
                    self.net = n;
                    self.gate_tool = None;
                    return Ok(format!("Connected {name}"));
                }
                return Ok(format!(
                    "{:?} input {} of {}",
                    gate,
                    self.gate_inputs.len() + 1,
                    gate.arity()
                ));
            }
            "logic" => {
                self.gate_tool = None;
                self.gate_inputs.clear();
                let net = match rest {
                    "blank" => logic::Network::blank(),
                    "adder" => logic::Network::example(false),
                    "dff" => logic::Network::example(true),
                    "counter" => logic::Network::counter(),
                    "register" => logic::Network::register(),
                    _ => serde_json::from_slice(&read_limited(Path::new(rest), 16384)?)?,
                };
                net.validate()?;
                self.net = net;
                self.page = "logic".into()
            }
            "gate" | "delay" => {
                let mut n = self.net.clone();
                if cmd == "gate" {
                    ensure!(f.len() >= 3, "gate OUT TYPE INPUTS");
                    n.gate(f[0], logic::Gate::parse(f[1])?, &f[2..])
                } else {
                    n.delay = rest.parse()?
                }
                n.validate()?;
                self.net = n;
                self.page = "logic".into()
            }
            "line" => {
                let (n, line) = rest.split_once(' ').context("line N REPLACEMENT")?;
                let idx = n
                    .parse::<usize>()?
                    .checked_sub(1)
                    .context("Lines start at 1")?;
                let mut lines: Vec<_> = self.assembly.lines().collect();
                *lines.get_mut(idx).context("Unknown source line")? = line;
                let text = lines.join("\n");
                self.cpu = cpu::Cpu::new(cpu::assemble(&text)?);
                self.assembly = text;
                self.page = "cpu".into();
            }
            "program" | "asm" => {
                let text = if cmd == "asm" {
                    rest.replace('|', "\n")
                } else {
                    cpu::source(rest)?
                };
                let cpu = cpu::Cpu::new(cpu::assemble(&text)?);
                self.assembly = text;
                self.cpu = cpu;
                self.page = "cpu".into();
                self.breakpoint = None
            }
            "reset" => self.cpu = cpu::Cpu::new(cpu::assemble(&self.assembly)?),
            "step" => self.cpu.step()?,
            "run" => self.cpu.run(
                if rest.is_empty() { 4096 } else { rest.parse()? },
                self.breakpoint,
            )?,
            "break" => {
                self.breakpoint = if rest == "off" {
                    None
                } else {
                    let v = rest.parse()?;
                    ensure!(v < self.cpu.program.words.len(), "Outside ROM");
                    Some(v)
                }
            }
            "memory" => self.addr = rest.parse::<usize>()?.min(248),
            "speed" => {
                let n = rest.parse()?;
                ensure!((1..=64).contains(&n), "1–64 instructions per tick");
                self.speed = n
            }
            "export" => {
                self.export(Path::new(rest))?;
                return Ok("Export written".into());
            }
            _ => bail!("Unknown electrical command. Press F1 for the instrument guide"),
        };
        Ok(String::new())
    }
    pub fn presented(&mut self, start: std::time::Instant, playing: bool) {
        let now = std::time::Instant::now();
        if playing {
            if let Some(t) = self.last_frame.replace(now) {
                if self.frames.len() >= 120 {
                    self.frames.remove(0);
                }
                self.frames.push([
                    (now - t).as_secs_f64() * 1000.,
                    (now - start).as_secs_f64() * 1000.,
                ]);
            }
        } else {
            self.last_frame = None
        }
    }
    pub fn capture(&self) -> Result<Value> {
        let mut out = json!({"model_version":1,"origin":"electrical simulation","page":self.page,"project":self.c(),"scope":self.scope,"acquisition_phase_deg":self.acquired_phase.unwrap_or(self.c().phase),"source":"ARCHIMEDES electrical laboratory, native model v1","local_only":true});
        match self.page.as_str() {
            "cpu" => {
                out["assembly"] = json!(self.assembly);
                out["processor"] = self.cpu.report()
            }
            "logic" => {
                out["network"] = json!(self.net);
                out["events"] = json!(self.net.run()?)
            }
            "bode" => out["sweep"] = json!(solver::ac(self.c())?),
            _ => {
                let t = self
                    .trace
                    .as_ref()
                    .context("Solve a connected circuit first")?;
                out["trace"] = json!(t);
                out["midlevel_lag_deg"] = json!(super::instruments::phase_lag(t));
                out["dc"] = json!(self.point);
                out["measurements"] = json!(super::instruments::read(t, &t.output_v));
                if self.page == "signals" {
                    out["spectrum"] = json!(super::instruments::spectrum(t, self.window)?);
                    out["hann"] = json!(self.window)
                }
            }
        }
        Ok(out)
    }
    pub fn export(&self, path: &Path) -> Result<()> {
        use std::fmt::Write;
        let data = match path.extension().and_then(|v| v.to_str()) {
            Some("cir") => self.c().netlist()?.into_bytes(),
            Some("svg") => super::plate::sheet(self.c(), 1000, 560, self.cam, &self.selected, None)
                .svg()
                .into_bytes(),
            Some("png") => {
                ensure!(
                    matches!(
                        self.page.as_str(),
                        "circuit" | "analog" | "scope" | "semiconductor"
                    ),
                    "PNG export supports the schematic and scope views"
                );
                let plate = if self.page == "scope" {
                    super::plate::scope(
                        self.trace.as_ref().context("No acquisition")?,
                        self.scope,
                        1000,
                        500,
                    )
                } else {
                    super::plate::sheet(self.c(), 1000, 560, self.cam, &self.selected, None)
                };
                let mut b = std::io::Cursor::new(Vec::new());
                plate.image().write_to(&mut b, image::ImageFormat::Png)?;
                b.into_inner()
            }
            Some("json") => serde_json::to_vec_pretty(&self.capture()?)?,
            Some("csv") => {
                let mut s = String::new();
                if self.page == "cpu" {
                    s += "retired,pc,opcode_word,operand_word,next_pc,r0,r1,r2,r3,r4,r5,r6,r7,z,n,c,bus,address,data\n";
                    for (i, row) in self.cpu.trace.iter().enumerate() {
                        write!(
                            s,
                            "{i},{},{},{},{}",
                            row.pc, row.ir[0], row.ir[1], row.next_pc
                        )?;
                        for reg in row.registers {
                            write!(s, ",{reg}")?
                        }
                        write!(
                            s,
                            ",{},{},{}",
                            row.flags.zero as u8, row.flags.negative as u8, row.flags.carry as u8
                        )?;
                        if let Some((dir, addr, v)) = &row.bus {
                            writeln!(s, ",{dir},{addr},{v}")?
                        } else {
                            s += ",,,\n"
                        }
                    }
                } else if self.page == "logic" {
                    let events = self.net.run()?;
                    let cols: Vec<_> = self
                        .net
                        .inputs
                        .iter()
                        .chain(self.net.gates.iter().map(|g| &g.out))
                        .collect();
                    s += "tick";
                    for n in &cols {
                        write!(s, ",{n}")?
                    }
                    s.push('\n');
                    for e in events {
                        write!(s, "{}", e.tick)?;
                        for n in &cols {
                            write!(s, ",{}", e.signals[*n].digit())?
                        }
                        s.push('\n');
                    }
                } else if self.page == "signals" {
                    s += "frequency_hz,peak_v\n";
                    for b in super::instruments::spectrum(
                        self.trace.as_ref().context("No acquisition")?,
                        self.window,
                    )? {
                        writeln!(s, "{},{}", b.hz, b.peak_v)?
                    }
                } else if self.page == "bode" {
                    s += "frequency_hz,gain_v_v,phase_deg\n";
                    for v in solver::ac(self.c())? {
                        writeln!(s, "{},{},{}", v.hz, v.gain, v.phase_deg)?
                    }
                } else {
                    let tr = self.trace.as_ref().context("No acquisition")?;
                    s += "time_s,drive_v,probe_v\n";
                    for (i, t) in tr.time_s.iter().enumerate() {
                        writeln!(s, "{t},{},{}", tr.input_v[i], tr.output_v[i])?
                    }
                }
                s.into_bytes()
            }
            _ => bail!("Use .cir, .svg, .png, .json or .csv"),
        };
        atomic_write(path, &data, false)
    }
}
pub fn open(a: &mut App, args: &str) -> Result<()> {
    let (topic, rest) = args.trim().split_once(' ').unwrap_or((args.trim(), ""));
    if matches!(topic, "fields" | "model") {
        return crate::visual::open(
            a,
            if topic == "fields" {
                "dipole"
            } else {
                "mos-section"
            },
        );
    }
    if topic == "archive" {
        return a.read(
            a.store
                .entries
                .iter()
                .position(|e| e.id == 140)
                .context("Missing electronics dossier")?,
        );
    }
    if topic == "notes" {
        return a.command("notes");
    }
    a.section(12)?;
    let d = &mut a.electrical;
    match topic {
        "" | "circuit" => {
            d.page = "circuit".into();
            if !rest.is_empty() {
                d.command(&format!("example {rest}"))?;
            }
        }
        "open" => {
            d.command(&format!("open {rest}"))?;
        }
        "cpu" if !rest.is_empty() => {
            d.command(&format!("program {rest}"))?;
        }
        "logic" if !rest.is_empty() => {
            d.command(&format!("logic {rest}"))?;
        }
        "instruments" => d.page = "scope".into(),
        "semiconductor" => {
            d.command("example switch")?;
            d.page = "semiconductor".into()
        }
        s => {
            d.command(&format!("page {s}"))?;
        }
    }
    d.refresh();
    Ok(())
}
pub fn route(a: &mut App, s: &str) -> Result<bool> {
    if s == "electrical" || s.starts_with("electrical ") {
        open(a, s.strip_prefix("electrical").unwrap().trim())?;
        return Ok(true);
    }
    if let Some(pair) = s.strip_prefix("compare-electrical ") {
        let ids: Vec<_> = pair.split_whitespace().collect();
        ensure!(ids.len() == 2, "compare-electrical FIRST SECOND");
        let get = |id: &str| -> Result<Value> {
            let text: String = a.store.db.query_row(
                "SELECT attachment FROM research WHERE id=?1 AND length(attachment)<8000000",
                [id.parse::<i64>()?],
                |r| r.get(0),
            )?;
            let value: Value = serde_json::from_str(&text)?;
            ensure!(
                value["origin"] == "electrical simulation",
                "Expected electrical research record"
            );
            Ok(value)
        };
        let (first, second) = (get(ids[0])?, get(ids[1])?);
        let report = if let (Some(x), Some(y)) = (
            first["processor"]["trace"].as_array(),
            second["processor"]["trace"].as_array(),
        ) {
            let common = x.iter().zip(y).take_while(|(a, b)| a == b).count();
            format!(
                "CPU traces: {} and {} instructions; {} identical retired instructions from reset",
                x.len(),
                y.len(),
                common
            )
        } else if let (Some(x), Some(y)) = (first["sweep"].as_array(), second["sweep"].as_array()) {
            ensure!(
                x.len() == y.len() && x.iter().zip(y).all(|(a, b)| a["hz"] == b["hz"]),
                "Frequency grids differ"
            );
            let diff = x
                .iter()
                .zip(y)
                .map(|(a, b)| {
                    (a["gain"].as_f64().unwrap_or_default()
                        - b["gain"].as_f64().unwrap_or_default())
                    .abs()
                })
                .fold(0., f64::max);
            format!(
                "{} common frequencies; maximum gain difference {diff:.6} V/V",
                x.len()
            )
        } else {
            let x = first["measurements"]["rms_v"]
                .as_f64()
                .context("Expected analogue measurements")?;
            let y = second["measurements"]["rms_v"]
                .as_f64()
                .context("Expected matching analogue measurements")?;
            format!(
                "CH2 RMS: {x:.5} V and {y:.5} V; second minus first {:+.5} V",
                y - x
            )
        };
        a.message = report;
        return Ok(true);
    }
    if let Some(id) = s.strip_prefix("electrical-note ") {
        let id = id.parse::<i64>()?;
        let text: String = a.store.db.query_row(
            "SELECT attachment FROM research WHERE id=?1 AND length(attachment)<8000000",
            [id],
            |r| r.get(0),
        )?;
        let data: Value = serde_json::from_str(&text)?;
        ensure!(
            data["origin"] == "electrical simulation" && data["model_version"] == 1,
            "Expected electrical study v1"
        );
        let c: Circuit = serde_json::from_value(data["project"].clone())?;
        let page = data["page"].as_str().context("Missing page")?;
        let mut cpu = None;
        let mut net = None;
        if page == "cpu" {
            let asm = data["assembly"].as_str().context("Missing assembly")?;
            let mut machine = cpu::Cpu::new(cpu::assemble(asm)?);
            let count = data["processor"]["trace"]
                .as_array()
                .context("Missing processor trace")?
                .len();
            if count > 0 {
                machine.run(count, None)?
            }
            cpu = Some((asm.to_owned(), machine))
        }
        if page == "logic" {
            let n: logic::Network = serde_json::from_value(data["network"].clone())?;
            n.validate()?;
            net = Some(n)
        }
        a.electrical.install(c, None)?;
        if let Some((s, m)) = cpu {
            a.electrical.assembly = s;
            a.electrical.cpu = m
        }
        if let Some(n) = net {
            a.electrical.net = n
        }
        a.section(12)?;
        a.electrical.command(&format!("page {page}"))?;
        if let Some(raw) = data.get("scope") {
            let sc: Scope = serde_json::from_value(raw.clone())?;
            ensure!(
                (0.1..=10.).contains(&sc.gain)
                    && (1.0..=20.).contains(&sc.zoom)
                    && sc.pan.abs() <= 1.
                    && sc.trigger.is_none_or(f64::is_finite),
                "Invalid scope settings"
            );
            a.electrical.scope = sc;
        }
        if let Some(phase) = data["acquisition_phase_deg"].as_f64() {
            let mut c = a.electrical.c().clone();
            c.phase = phase;
            c.validate()?;
            a.electrical.trace = solver::transient(&c).ok();
            a.electrical.acquired_phase = Some(phase);
        }
        a.electrical.revision += 1;
        if let Some(w) = data["hann"].as_bool() {
            a.electrical.window = w
        }
        return Ok(true);
    }
    if let Some(cmd) = s.strip_prefix("el ") {
        ensure!(
            a.screen == Screen::Electrical,
            "Open the Electrical Laboratory"
        );
        a.message = a.electrical.command(cmd)?;
        a.playing = false;
        return Ok(true);
    }
    Ok(false)
}
