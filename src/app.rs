use crate::storage::{Store, THEMES};
use anyhow::{Context, Result, bail, ensure};
use ratatui_image::protocol::StatefulProtocol;
pub const SECTIONS: [&str; 15] = [
    "Drafting Studio",
    "Mathematical Laboratory",
    "Mechanical Workshop",
    "Library of Syracuse",
    "Historical Gallery",
    "Intelligence Archive",
    "Quantum Laboratory",
    "Project Archives",
    "Scientific Discovery Atlas",
    "Settings",
    "Scientific Visualization",
    "Astronomical Observatory",
    "Electrical Laboratory",
    "Matter & Particle Laboratory",
    "Neuroscience & Connectome Laboratory",
];
pub const ACTIVE: [usize; 15] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Screen {
    Recording,
    Neuro,
    Matter,
    Electrical,
    ObservationPhoto(i64),
    Visual,
    Mechanics,
    Archive,
    Quantum,
    Notes,
    Graph,
    Index,
    Cad,
    Math,
    Read(usize),
    Gallery,
    Settings,
    Results,
}
pub struct App {
    pub recording: Option<crate::neuro::recording::Recording>,
    pub open_fly: bool,
    pub neuro: Option<crate::neuro::Desk>,
    pub matter: crate::matter::Desk,
    pub electrical: crate::electrical::studio::Desk,
    pub visual: crate::visual::Desk,
    pub hardware: crate::quantum::control::Station,
    pub bench: crate::workshop::Bench,
    pub math_plot: bool,
    pub legacy_lever: bool,
    pub lever: crate::mechanics::Lever,
    pub research: crate::research::Workspace,
    pub quantum: crate::quantum::Lab,
    pub sample_message: String,
    pub illustration: bool,
    pub store: Store,
    pub screen: Screen,
    pub selected: usize,
    pub images: Vec<StatefulProtocol>,
    pub photo: usize,
    pub expanded: bool,
    pub read_width: u16,
    pub monochrome: Vec<image::GrayImage>,
    pub protocol: String,
    pub studio: crate::cad::studio::Studio,
    pub cad_renderer: crate::cad::view::Renderer,
    pub quit_pending: bool,
    pub level: u32,
    pub playing: bool,
    pub scroll: u16,
    pub message: String,
    pub input: Option<String>,
    pub searching: bool,
    pub help: bool,
    pub results: Vec<usize>,
    pub discoveries: Option<Vec<crate::discovery::Hit>>,
    pub history: Vec<String>,
    pub history_cursor: usize,
    pub hitsel: usize,
    pub animation: bool,
    pub intro: bool,
    pub step: u32,
}
impl App {
    pub fn new(store: Store, images: Vec<StatefulProtocol>, protocol: String) -> Self {
        Self {
            recording: None,
            open_fly: false,
            neuro: None,
            matter: Default::default(),
            electrical: Default::default(),
            visual: Default::default(),
            hardware: Default::default(),
            bench: Default::default(),
            math_plot: false,
            legacy_lever: false,
            lever: Default::default(),
            research: Default::default(),
            quantum: crate::quantum::Lab::new(),
            sample_message: "Archimedes".into(),
            illustration: false,
            store,
            images,
            protocol,
            screen: Screen::Index,
            selected: 0,
            photo: 0,
            expanded: false,
            read_width: 76,
            monochrome: vec![],
            studio: Default::default(),
            cad_renderer: Default::default(),
            quit_pending: false,
            level: 0,
            playing: false,
            scroll: 0,
            message: String::new(),
            input: None,
            searching: false,
            help: false,
            results: vec![],
            discoveries: None,
            history: vec![],
            history_cursor: 0,
            hitsel: 0,
            animation: true,
            intro: false,
            step: 0,
        }
    }
    pub fn section(&mut self, n: usize) -> Result<()> {
        if n == 8 {
            return self.command("atlas");
        }
        if n == 14 {
            return crate::neuro::open(self, None);
        }
        if n == 13 {
            return crate::matter::open(self, &[]);
        }
        if n == 11 {
            return crate::astronomy::control::open(self, "solar");
        }
        if n == 10
            && (crate::astronomy::control::session(self).is_some()
                || matches!(self.visual.study.source, crate::visual::Source::Matter(_)))
        {
            return crate::visual::open(self, "geometry");
        }
        if n == 2 {
            self.legacy_lever = false;
        }
        self.selected = n;
        self.research.linked_article = None;
        self.scroll = 0;
        self.message.clear();
        self.playing = false;
        self.screen = match n {
            0 => Screen::Cad,
            1 => Screen::Math,
            2 => Screen::Mechanics,
            3 => Screen::Read(0),
            4 => Screen::Gallery,
            5 => Screen::Archive,
            6 => Screen::Quantum,
            7 => Screen::Read(4),
            9 => Screen::Settings,
            10 => Screen::Visual,
            12 => {
                self.electrical.refresh();
                Screen::Electrical
            }
            _ => bail!("Section scheduled for a later phase"),
        };
        if let Screen::Read(i) = self.screen {
            self.store.visit(i)?
        }
        Ok(())
    }
    pub fn read(&mut self, i: usize) -> Result<()> {
        self.scroll = 0;
        self.message.clear();
        self.playing = false;
        self.illustration = false;
        self.selected = if self.store.entries[i].id == 117 {
            3
        } else {
            match i {
                3 | 5.. => 5,
                4 => 7,
                _ => 3,
            }
        };
        self.screen = Screen::Read(i);
        self.store.visit(i)
    }
    pub fn quantum_topic(&mut self, topic: &str) -> Result<()> {
        if topic == "history" {
            return self.read(
                self.store
                    .entries
                    .iter()
                    .position(|e| e.id == 101)
                    .context("Missing history record")?,
            );
        }
        if let Some(name) = topic.strip_prefix("study ") {
            self.quantum
                .load_study(crate::quantum::science::study(name)?, name)?;
            self.quantum.view = "circuit".into();
        } else {
            self.quantum.select(topic)?;
        }
        if topic == "hardware" {
            crate::quantum::control::enter(self)?;
        }
        self.section(6)
    }
    pub fn results(&mut self, list: Vec<usize>, label: &str) {
        self.playing = false;
        self.discoveries = None;
        self.results = list;
        self.hitsel = 0;
        self.screen = Screen::Results;
        self.message = label.into()
    }
    pub fn cycle(&mut self, d: i32) -> Result<()> {
        match self.screen {
            Screen::Archive => {
                self.research.division = (self.research.division as i32 + d).rem_euclid(10) as usize
            }
            Screen::Quantum => {
                self.quantum.wire = (self.quantum.wire as i32 + d)
                    .rem_euclid(self.quantum.circuit.qubits as i32)
                    as usize
            }
            Screen::Notes => {
                self.research.scroll = self.research.scroll.saturating_add_signed(d as i16)
            }
            Screen::Graph => crate::research::select_node(
                self,
                (self.research.node as i32 + d).rem_euclid(crate::research::node_count() as i32)
                    as usize,
            ),
            Screen::Index => {
                let p = ACTIVE.iter().position(|&i| i == self.selected).unwrap_or(0);
                self.selected = ACTIVE[(p as i32 + d).rem_euclid(ACTIVE.len() as i32) as usize]
            }
            Screen::Read(_) => self.scroll = self.scroll.saturating_add_signed((d * 2) as i16),
            Screen::Gallery => self.photo = (self.photo as i32 + d).rem_euclid(4) as usize,
            Screen::Math => self.level = (self.level as i32 + d).clamp(0, 6) as u32,
            Screen::Settings => {
                let p = THEMES
                    .iter()
                    .position(|&t| t == self.store.config.theme)
                    .unwrap_or(0);
                self.store.config.theme = THEMES[(p as i32 + d).rem_euclid(5) as usize].into();
                self.store.save_config()?
            }
            Screen::Results => {
                self.hitsel = (self.hitsel as i32 + d).clamp(
                    0,
                    self.discoveries
                        .as_ref()
                        .map_or(self.results.len(), Vec::len)
                        .saturating_sub(1) as i32,
                ) as usize
            }
            _ => (),
        }
        Ok(())
    }
    pub fn command(&mut self, s: &str) -> Result<()> {
        let s = s.trim();
        if crate::discovery::command(self, s)? {
            return Ok(());
        }
        if crate::electrical::studio::route(self, s)? {
            return Ok(());
        }
        if crate::astronomy::control::command(self, s)? {
            return Ok(());
        }
        if crate::neuro::command(self, s)? {
            return Ok(());
        }
        if crate::matter::command(self, s)? {
            return Ok(());
        }
        if crate::visual::command(self, s)? {
            return Ok(());
        }
        if crate::quantum::control::command(self, s)? {
            return Ok(());
        }
        if crate::workshop::command(self, s)? {
            return Ok(());
        }
        if let Some(arg) = s.strip_prefix("lever ") {
            self.lever.set(arg)?;
            if self.screen != Screen::Mechanics {
                self.section(2)?;
            }
            self.legacy_lever = true;
            return Ok(());
        }
        if crate::cad::science::route(self, s)? {
            return Ok(());
        }
        if crate::research::command(self, s)? {
            return Ok(());
        }
        if let Some(topic) = s.strip_prefix("quantum ") {
            return self.quantum_topic(topic);
        }
        if let Some(job) = s.strip_prefix("hardware-read ") {
            let data: String = self
                .store
                .db
                .query_row(
                    "SELECT result FROM hardware_job WHERE job=? AND result IS NOT NULL",
                    [job],
                    |r| r.get(0),
                )
                .context("No retrieved hardware receipt for this job")?;
            let value: serde_json::Value = serde_json::from_str(&data)?;
            let bits = value["raw_measurements"]
                .as_array()
                .context("Job has no single-H raw measurements")?;
            ensure!(
                value["origin"] == "PHYSICAL QUANTUM HARDWARE",
                "Incorrect provenance"
            );
            self.quantum_topic("random")?;
            self.quantum.output = format!(
                "PHYSICAL QUANTUM HARDWARE  /  {}\n{} shots, first 64 in returned order\n{}\nRaw outcomes; uncertified entropy.",
                value["backend"],
                bits.len(),
                bits.iter()
                    .take(64)
                    .filter_map(|v| v.as_str())
                    .collect::<String>()
            );
            self.quantum.observation = Some(value);
            return Ok(());
        }
        if let Some(msg) = s.strip_prefix("message ") {
            ensure!(msg.len() <= 4096, "Message exceeds 4096 bytes");
            self.sample_message = msg.into();
            self.message = "Sample message updated".into();
            return Ok(());
        }

        if let Some(theme) = s.strip_prefix("theme ") {
            ensure!(THEMES.contains(&theme), "Unknown theme");
            self.store.config.theme = theme.into();
            return self.store.save_config();
        }
        if let Some(id) = [
            "cad",
            "math",
            "mechanics",
            "library",
            "gallery",
            "archive",
            "quantum",
            "legacy",
            "",
            "settings",
        ]
        .iter()
        .position(|v| !v.is_empty() && *v == s)
        {
            return self.section(id);
        }
        match s {
            "bookmarks" | "recent" => {
                self.results(self.store.list(s == "recent")?, s);
                return Ok(());
            }
            "help" => {
                self.help = true;
                return Ok(());
            }
            _ => (),
        }
        if self.screen == Screen::Quantum {
            self.playing = false;
            return self.quantum.command(s);
        }
        ensure!(
            self.screen == Screen::Cad,
            "Use cad, math, library, gallery, archive, legacy, settings, bookmarks or recent"
        );
        self.message = self.studio.command(&self.store, s)?;
        Ok(())
    }
}
