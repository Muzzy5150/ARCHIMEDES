use super::{edit, io, model::*, query};
use crate::{
    geometry::{Point, atomic, read_limited},
    storage::Store,
};
use anyhow::{Context, Result, bail, ensure};
use ratatui::layout::Rect;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeSet, VecDeque},
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
static COUNTER: AtomicU64 = AtomicU64::new(0);
fn key() -> String {
    format!(
        "{:x}-{:x}-{:x}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos(),
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    )
}
pub struct Tab {
    pub d: Drawing,
    pub path: Option<PathBuf>,
    recovery_origin: Option<PathBuf>,
    pub title: String,
    pub dirty: bool,
    pub selected: BTreeSet<u64>,
    pub camera: Camera,
    pub fit: bool,
    pub key: String,
    lease: std::cell::OnceCell<fs::File>,
    undo: VecDeque<Drawing>,
    redo: VecDeque<Drawing>,
    pub measurement: Option<serde_json::Value>,
}
impl Tab {
    fn new(d: Drawing, title: String, path: Option<PathBuf>) -> Self {
        let view = d.camera;
        Self {
            camera: view.unwrap_or_default(),
            fit: view.is_none() && !d.entities.is_empty(),
            d,
            path,
            recovery_origin: None,
            title,
            dirty: false,
            selected: BTreeSet::new(),
            key: key(),
            lease: Default::default(),
            undo: VecDeque::new(),
            redo: VecDeque::new(),
            measurement: None,
        }
    }
    pub fn snapshot(&self) -> Drawing {
        let mut d = self.d.clone();
        d.camera = Some(self.camera);
        d
    }
}
#[derive(Serialize, Deserialize)]
struct Recovery {
    version: u8,
    title: String,
    path: Option<PathBuf>,
    drawing: Drawing,
}
pub struct Studio {
    pub tabs: Vec<Tab>,
    pub active: usize,
    pub canvas: Rect,
    pub cell: (u16, u16),
    pub grid: f64,
    pub show_grid: bool,
    pub tolerance: f64,
    pub snap: BTreeSet<String>,
    pub ortho: bool,
    pub polar: f64,
    pub tool: String,
    pub points: Vec<Point>,
    pub cursor: Option<Point>,
    pub tag: String,
    pub drag: Option<Point>,
    pub pan: Option<Point>,
    pub full: bool,
    pub panel: bool,
    pub hist: VecDeque<String>,
    pub history_index: usize,
    pub last: String,
    pub tools: bool,
    pub plates: bool,
    pub guide: usize,
    pub pending: Option<String>,
    pub revision: u64,
    pub actions: Vec<(Rect, String)>,
}
impl Default for Studio {
    fn default() -> Self {
        Self {
            tabs: vec![Tab::new(Drawing::default(), "Untitled".into(), None)],
            active: 0,
            canvas: Rect::default(),
            cell: (8, 16),
            grid: 10.,
            show_grid: true,
            tolerance: 1.15,
            snap: ["endpoint", "center", "midpoint", "intersection", "quadrant"]
                .map(String::from)
                .into(),
            ortho: false,
            polar: 0.,
            tool: "select".into(),
            points: vec![],
            cursor: None,
            tag: String::new(),
            drag: None,
            pan: None,
            full: true,
            panel: true,
            hist: VecDeque::new(),
            history_index: 0,
            last: String::new(),
            tools: false,
            plates: false,
            guide: 0,
            pending: None,
            revision: 0,
            actions: vec![],
        }
    }
}
fn recovery_dir(s: &Store) -> PathBuf {
    s.root.join("drawings-recovery")
}
fn recovery_path(s: &Store, id: &str) -> PathBuf {
    recovery_dir(s).join(format!("{id}.json"))
}
fn lock_journal(s: &Store, id: &str) -> Result<fs::File> {
    crate::storage::check_profile_entry(&recovery_dir(s), true)?;
    fs::create_dir_all(recovery_dir(s))?;
    crate::storage::check_profile_entry(&recovery_path(s, id).with_extension("lock"), false)?;
    let file = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(recovery_path(s, id).with_extension("lock"))?;
    file.try_lock()
        .context("Recovery is open in another workstation")?;
    Ok(file)
}
fn autosave(s: &Store, t: &Tab, d: &Drawing) -> Result<()> {
    crate::storage::check_profile_entry(&recovery_dir(s), true)?;
    if t.lease.get().is_none() {
        let lock = lock_journal(s, &t.key)?;
        let _ = t.lease.set(lock);
    }
    let r = Recovery {
        version: 1,
        title: t.title.clone(),
        path: t.path.clone().or_else(|| t.recovery_origin.clone()),
        drawing: {
            let mut v = d.clone();
            v.camera = Some(t.camera);
            v
        },
    };
    atomic(&recovery_path(s, &t.key), &serde_json::to_vec(&r)?)
}
fn forget(s: &Store, tab: &mut Tab) -> Result<()> {
    crate::storage::check_profile_entry(&recovery_dir(s), true)?;
    let p = recovery_path(s, &tab.key);
    if p.try_exists()? {
        fs::remove_file(&p)?
    }
    if tab.lease.take().is_some() {
        let _ = fs::remove_file(p.with_extension("lock"));
    }
    Ok(())
}
fn history(stack: &mut VecDeque<Drawing>, d: Drawing) {
    stack.push_back(d);
    let mut cost = 0;
    let count = stack
        .iter()
        .rev()
        .take(48)
        .take_while(|doc| {
            cost += doc
                .entities
                .iter()
                .map(|e| match &e.shape {
                    Shape::Polygon(v) | Shape::Polyline(v) => v.len() + 8,
                    _ => 12,
                })
                .sum::<usize>();
            cost <= 360000
        })
        .count()
        .max(1);
    stack.drain(..stack.len().saturating_sub(count));
}
fn recent(s: &Store, path: Option<&Path>) -> Result<Vec<String>> {
    s.db.execute_batch(
        "CREATE TABLE IF NOT EXISTS cad_recent(path TEXT PRIMARY KEY,visit INTEGER NOT NULL)",
    )?;
    if let Some(p) = path {
        s.db.execute("INSERT OR REPLACE INTO cad_recent VALUES(?1,COALESCE((SELECT MAX(visit)+1 FROM cad_recent),1))",[p.to_string_lossy().as_ref()])?;
    }
    let mut q =
        s.db.prepare("SELECT path FROM cad_recent ORDER BY visit DESC LIMIT 20")?;
    Ok(q.query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}
impl Studio {
    pub fn tab(&self) -> &Tab {
        &self.tabs[self.active]
    }
    pub fn tab_mut(&mut self) -> &mut Tab {
        &mut self.tabs[self.active]
    }
    pub fn aspect(&self) -> f64 {
        self.cell.1 as f64 / self.cell.0 as f64
    }
    pub fn fit(&mut self, selected: bool) -> Result<()> {
        let t = self.tab();
        let items =
            t.d.entities.iter().filter(|i| {
                t.d.layer(&i.layer).visible && (!selected || t.selected.contains(&i.id))
            });
        let (lo, hi) =
            Drawing::bounds(items.map(|i| &i.shape)).context("No visible geometry to fit")?;
        let (w, h, a) = (self.canvas.width, self.canvas.height, self.aspect());
        self.tab_mut().camera.fit(lo, hi, w.into(), h.into(), a);
        self.tab_mut().fit = false;
        Ok(())
    }
    pub fn cancel(&mut self) {
        self.tool = "select".into();
        self.points.clear();
        self.drag = None;
        self.pan = None;
        self.tools = false;
        self.plates = false;
        self.pending = None;
        self.tag.clear();
    }
    pub fn activate(&mut self, tool: &str) {
        self.cancel();
        self.tool = tool.into();
        self.last = tool.into();
    }
    pub fn prompt(&self) -> String {
        if self.plates {
            return "Select an editable engineering plate".into();
        }
        if self.tools {
            return "Choose a tool · click its name or type a command".into();
        }
        if let Some(cmd) = &self.pending {
            return format!("Confirm {cmd}  ·  :confirm or Esc cancel");
        }
        let i = self.points.len();
        let s = match (self.tool.as_str(), i) {
            ("select", _) => "Click entity · drag → window / ← crossing",
            ("circle", 0) | ("ellipse", 0) => "Specify center",
            ("circle", _) => "Specify radius",
            ("ellipse", 1) => "Specify major axis endpoint",
            ("ellipse", _) => "Specify minor radius",
            ("dimension", 2) => "Place dimension line",
            ("arc", 1) => "Specify point on arc",
            ("arc", 2) => "Specify end point",
            ("text", 0) => "Specify text insertion point",
            ("text", _) => "Type :label CONTENT to finish",
            (_, 0) => "Specify first point",
            ("polygon" | "polyline", _) => "Specify next point · Enter finishes",
            _ => "Specify next point",
        };
        format!("{}: {s}", self.tool.to_uppercase())
    }
    pub fn world(&self, col: u16, row: u16) -> Point {
        let r = self.canvas;
        self.tab().camera.world(
            col as f64 - r.x as f64 + 0.5,
            row as f64 - r.y as f64 + 0.5,
            r.width.into(),
            r.height.into(),
            self.aspect(),
        )
    }
    pub fn pointer(&mut self, p: Point) {
        let tol = self.tolerance * self.tab().camera.scale;
        let (mut q, mut tag) = query::snap(&self.tab().d, p, tol, self.grid, &self.snap);
        if let Some(a) = self.points.last().copied()
            && (self.ortho || self.polar > 0.)
            && (tag.is_empty() || tag == "grid" || tag == "nearest")
        {
            let v = q.minus(a);
            let step = if self.ortho { 90. } else { self.polar }.to_radians();
            let t = (v.angle() / step).round() * step;
            let u = Point::polar(1., t);
            q = a.plus(u.times(u.dot(v)));
            tag = "tracking".into();
        }
        self.cursor = Some(q);
        self.tag = tag;
    }
    pub fn preview(&self, p: Point) -> Option<Shape> {
        let a = *self.points.first()?;
        Some(match self.tool.as_str() {
            "line" => Shape::Line(a, p),
            "ray" => Shape::Ray(a, p),
            "xline" => Shape::Xline(a, p),
            "rectangle" => Shape::Rectangle(a, p),
            "circle" => Shape::Circle(a, a.dist(p)),
            "dimension" if self.points.len() >= 2 => edit::projected_dim(a, self.points[1], p),
            "ellipse" if self.points.len() >= 2 => {
                let v = self.points[1].minus(a);
                Shape::Ellipse(
                    a,
                    v.norm(),
                    p.minus(a).dot(v.unit().normal()).abs(),
                    v.angle().to_degrees(),
                )
            }
            "arc" if self.points.len() >= 2 => edit::three_point_arc(a, self.points[1], p).ok()?,
            "polygon" | "polyline" => {
                let mut v = self.points.clone();
                v.push(p);
                Shape::Polyline(v)
            }
            _ => Shape::Line(a, p),
        })
    }
    pub fn place(&mut self, p: Point, s: &Store) -> Result<String> {
        ensure!(p.valid(), "Point outside model range");
        let n = match self.tool.as_str() {
            "point" => 1,
            "line" | "ray" | "xline" | "circle" | "rectangle" => 2,
            "arc" | "dimension" | "ellipse" => 3,
            "polyline" | "polygon" => 4097,
            "text" => {
                self.points = vec![p];
                return Ok(self.prompt());
            }
            _ => bail!("Choose a drawing tool"),
        };
        if self.points.len() + 1 < n {
            ensure!(self.points.len() < 4096, "Too many points");
            if let Some(last) = self.points.last() {
                ensure!(*last != p, "Coincident point")
            };
            self.points.push(p);
            return Ok(self.prompt());
        }
        let shape = if n == 1 {
            Shape::Point(p)
        } else {
            self.preview(p).context("Invalid construction points")?
        };
        self.add(s, shape)
    }
    fn add(&mut self, s: &Store, shape: Shape) -> Result<String> {
        let mut d = self.tab().d.clone();
        let id = d.add_shape(shape)?;
        self.commit(s, d, [id].into())?;
        self.points.clear();
        Ok(format!("Entity #{id}  ·  recovery saved"))
    }
    fn commit(&mut self, s: &Store, d: Drawing, selected: BTreeSet<u64>) -> Result<()> {
        d.validate()?;
        autosave(s, self.tab(), &d)?;
        let t = self.tab_mut();
        let old = std::mem::replace(&mut t.d, d);
        history(&mut t.undo, old);
        t.redo.clear();
        t.dirty = true;
        t.selected = selected;
        t.measurement = None;
        self.revision += 1;
        Ok(())
    }
    fn undo(&mut self, s: &Store, redo: bool) -> Result<()> {
        let t = self.tab();
        let mut next = if redo { t.redo.back() } else { t.undo.back() }
            .context("No edit available")?
            .clone();
        next.next_id = next.next_id.max(t.d.next_id);
        autosave(s, t, &next)?;
        let t = self.tab_mut();
        let old = std::mem::replace(&mut t.d, next);
        if redo {
            t.redo.pop_back();
            history(&mut t.undo, old)
        } else {
            t.undo.pop_back();
            history(&mut t.redo, old)
        }
        t.dirty = true;
        t.measurement = None;
        t.selected
            .retain(|id| t.d.entities.iter().any(|e| e.id == *id));
        Ok(())
    }
    pub fn open_drawing(&mut self, d: Drawing, title: String, path: Option<PathBuf>) -> Result<()> {
        ensure!(
            self.tabs.len() < 16,
            "Close a document first (16 tabs maximum)"
        );
        d.validate()?;
        ensure!(clean_text(&title), "Invalid document name");
        let t = Tab::new(d, title, path);
        if self.tabs.len() == 1
            && !self.tab().dirty
            && self.tab().path.is_none()
            && self.tab().d.entities.is_empty()
        {
            self.tabs[0] = t
        } else {
            self.tabs.push(t);
            self.active = self.tabs.len() - 1
        }
        self.cancel();
        self.revision += 1;
        Ok(())
    }
    pub fn open(&mut self, s: &Store, p: &Path) -> Result<()> {
        let path = fs::canonicalize(p)?;
        if let Some(i) = self
            .tabs
            .iter()
            .position(|t| t.path.as_ref() == Some(&path))
        {
            self.active = i;
            self.cancel();
            return Ok(());
        }
        let d = Drawing::load(&path)?;
        recent(s, Some(&path))?;
        self.open_drawing(d, basename(&path), Some(path))
    }
    fn confirm(&mut self, cmd: &str, ok: bool) -> bool {
        if ok {
            true
        } else {
            self.pending = Some(cmd.into());
            false
        }
    }
    fn recoveries(s: &Store) -> Result<Vec<String>> {
        let dir = recovery_dir(s);
        crate::storage::check_profile_entry(&dir, true)?;
        if !dir.exists() {
            return Ok(vec![]);
        }
        let mut items = Vec::new();
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|x| x.to_str()) != Some("json") {
                continue;
            }
            ensure!(
                entry.file_type()?.is_file(),
                "Invalid recovery journal file"
            );
            let id = path
                .file_stem()
                .and_then(|x| x.to_str())
                .context("Invalid recovery key")?;
            ensure!(
                !id.is_empty()
                    && id.len() <= 96
                    && id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-'),
                "Invalid recovery key"
            );
            ensure!(
                items.len() < 4096,
                "Recovery directory exceeds 4096 journals"
            );
            items.push(id.to_string());
        }
        items.sort();
        items.reverse();
        Ok(items)
    }
    fn recover(&mut self, s: &Store, arg: &str) -> Result<()> {
        let keys = Self::recoveries(s)?;
        let id = if arg.is_empty() {
            keys.first().map(String::as_str)
        } else {
            ensure!(keys.iter().any(|k| k == arg), "Unknown recovery key");
            Some(arg)
        };
        if let Some(id) = id {
            let current = self.tabs.iter().position(|t| t.key == id);
            let lease = if current.is_none() {
                Some(lock_journal(s, id)?)
            } else {
                None
            };
            let r: Recovery =
                serde_json::from_slice(&read_limited(&recovery_path(s, id), MAX_BYTES)?)?;
            ensure!(r.version == 1 && clean_text(&r.title), "Invalid recovery");
            let d = r.drawing;
            d.validate()?;
            if let Some(index) = current {
                self.active = index;
                self.tab_mut().d = d;
            } else {
                // The original path is journal provenance. Only the operator chooses a save destination.
                self.open_drawing(d, format!("Recovered {}", r.title), None)?;
                self.tab_mut().recovery_origin = r.path;
                self.tab_mut().key = id.into();
                let _ = self.tab_mut().lease.set(lease.unwrap());
            }
            self.tab_mut().dirty = true;
        } else {
            let p = s.root.join("recovery.arc");
            crate::storage::check_profile_entry(&p, false)?;
            self.open_drawing(Drawing::load(&p)?, "Legacy recovery".into(), None)?;
            self.tab_mut().dirty = true;
            autosave(s, self.tab(), &self.tab().d)?;
        }
        Ok(())
    }
    pub fn command(&mut self, s: &Store, cmd: &str) -> Result<String> {
        let mut input = cmd.trim().to_owned();
        let confirmed = input == "confirm";
        if confirmed {
            input = self.pending.take().context("No pending confirmation")?
        } else {
            self.pending = None
        }
        if input == "repeat" {
            input = self.last.clone()
        }
        ensure!(!input.is_empty(), "No previous CAD command");
        if self.hist.back() != Some(&input) {
            self.hist.push_back(input.clone());
            if self.hist.len() > 64 {
                self.hist.pop_front();
            }
        }
        self.history_index = self.hist.len();
        let (name, arg) = input.split_once(' ').unwrap_or((&input, ""));
        let arg = arg.trim();
        self.revision = self.revision.wrapping_add(1);
        match name {
            "label" if self.tool == "text" => {
                let p = *self
                    .points
                    .first()
                    .context("Place text insertion point first")?;
                return self.add(
                    s,
                    Shape::Text(p, self.tab().camera.scale * 1.5, 0., arg.into()),
                );
            }
            "examples" => {
                self.cancel();
                self.plates = true;
            }
            "example" => {
                let (name, d) = super::science::plate(arg)?;
                self.open_drawing(d, name.into(), None)?;
                self.journal_new(s)?;
            }
            "new" => {
                self.open_drawing(
                    Drawing::default(),
                    if arg.is_empty() {
                        format!("Untitled {}", self.tabs.len() + 1)
                    } else {
                        arg.into()
                    },
                    None,
                )?;
            }
            "open" => self.open(s, Path::new(arg))?,
            "import" => {
                let p = Path::new(arg);
                self.open_drawing(io::import(p)?, basename(p), None)?;
                self.tab_mut().dirty = true;
                autosave(s, self.tab(), &self.tab().d)?;
            }
            "tab" => {
                let n = arg.parse::<usize>()?;
                ensure!((1..=self.tabs.len()).contains(&n), "Unknown tab");
                self.active = n - 1;
                self.cancel();
            }
            "save" | "saveas" => {
                let path = if arg.is_empty() {
                    self.tab().path.clone().context("Use save FILE.arc")?
                } else {
                    PathBuf::from(arg)
                };
                if path.try_exists()? && !self.confirm(&input, confirmed) {
                    return Ok(self.prompt());
                }
                if let Ok(canonical) = fs::canonicalize(&path) {
                    ensure!(
                        !self
                            .tabs
                            .iter()
                            .enumerate()
                            .any(|(i, t)| i != self.active && t.path.as_ref() == Some(&canonical)),
                        "Destination belongs to another open tab"
                    );
                }
                self.tab().snapshot().save(&path, confirmed)?;
                let path = fs::canonicalize(path)?;
                recent(s, Some(&path))?;
                forget(s, self.tab_mut())?;
                let t = self.tab_mut();
                t.title = basename(&path);
                t.path = Some(path);
                t.dirty = false;
                if self.guide == 3 {
                    self.guide = 4
                }
                return Ok("Drawing saved".into());
            }
            "export" => {
                let (kind, path) = arg.split_once(' ').context("export FORMAT PATH")?;
                let p = Path::new(path.trim());
                if p.try_exists()? && !self.confirm(&input, confirmed) {
                    return Ok(self.prompt());
                }
                io::export(&self.tab().snapshot(), kind, p, confirmed)?;
                return Ok(format!(
                    "{} {} written",
                    if kind == "svg" { "Vector" } else { "Drawing" },
                    kind.to_uppercase()
                ));
            }
            "close" => {
                if self.tab().dirty && !self.confirm(&input, confirmed) {
                    return Ok(self.prompt());
                }
                forget(s, self.tab_mut())?;
                self.tabs.remove(self.active);
                if self.tabs.is_empty() {
                    self.tabs
                        .push(Tab::new(Drawing::default(), "Untitled".into(), None))
                }
                self.active = self.active.min(self.tabs.len() - 1);
                self.cancel();
            }
            "recent-files" => return Ok(recent(s, None)?.join("  ·  ")),
            "recoveries" => return Ok(Self::recoveries(s)?.join("  ·  ")),
            "recover" => self.recover(s, arg)?,
            "tutorial" => {
                self.guide = 1;
                return Ok("Draw :line 0,0 80,0 then :circle 0,0 12 and :save FILE.arc".into());
            }
            "undo" | "redo" => self.undo(s, name == "redo")?,
            "tools" => {
                self.tools = !self.tools;
            }
            "fullscreen" => self.full = !self.full,
            "panel" => self.panel = !self.panel,
            "cancel" => self.cancel(),
            "zoom" => {
                if arg == "extents" || arg == "selection" {
                    self.fit(arg == "selection")?
                } else {
                    let n = edit::number(arg)?;
                    ensure!(n > 0., "Zoom factor must be positive");
                    let p = self.cursor.unwrap_or(self.tab().camera.center);
                    self.tab_mut().camera.zoom(p, 1. / n);
                }
            }
            "pan" => {
                let p = self.tab().camera.center.plus(Point::parse(arg)?);
                ensure!(p.valid(), "Pan outside model range");
                self.tab_mut().camera.center = p;
            }
            "calibrate" => {
                let (w, h) = arg
                    .split_once('x')
                    .context("calibrate WIDTHxHEIGHT in pixels")?;
                let cell = (w.parse::<u16>()?, h.parse::<u16>()?);
                ensure!(
                    (1..=256).contains(&cell.0) && (1..=256).contains(&cell.1),
                    "Invalid cell metrics"
                );
                self.cell = cell;
            }
            "grid" => match arg {
                "off" => self.show_grid = false,
                "on" => self.show_grid = true,
                _ => {
                    let n = edit::number(arg)?;
                    ensure!(n > 0., "Grid must be positive");
                    self.grid = n;
                    self.show_grid = true
                }
            },
            "tolerance" => {
                let v = edit::number(arg)?;
                ensure!((0.1..=8.).contains(&v), "Aperture in cell widths: 0.1–8");
                self.tolerance = v;
            }
            "snap" => {
                let mut modes = BTreeSet::new();
                if arg != "off" {
                    for v in arg.split([',', ' ']).filter(|v| !v.is_empty()) {
                        ensure!(query::SNAPS.contains(&v), "Unknown snap mode");
                        modes.insert(v.into());
                    }
                }
                self.snap = modes;
            }
            "ortho" => self.ortho = toggle(arg, self.ortho)?,
            "polar" => {
                let n = edit::number(arg)?;
                ensure!((0.0..=180.).contains(&n), "Polar increment 0–180 degrees");
                self.polar = n
            }
            "select" => {
                self.cancel();
                if !arg.is_empty() {
                    let d = &self.tab().d;
                    let ids = if arg == "all" {
                        d.entities
                            .iter()
                            .filter(|e| d.layer(&e.layer).visible)
                            .map(|e| e.id)
                            .collect()
                    } else if arg == "none" {
                        BTreeSet::new()
                    } else {
                        arg.split([',', ' '])
                            .filter(|v| !v.is_empty())
                            .map(str::parse)
                            .collect::<std::result::Result<BTreeSet<u64>, _>>()?
                    };
                    ensure!(
                        ids.iter().all(|id| d
                            .entities
                            .iter()
                            .any(|e| e.id == *id && d.layer(&e.layer).visible)),
                        "Unknown or hidden ID"
                    );
                    self.tab_mut().selected = ids;
                    self.tab_mut().measurement = None;
                }
            }
            "measure" => {
                let (msg, record) = edit::measurement(&self.tab().d, &self.tab().selected, arg)?;
                self.tab_mut().measurement = Some(record);
                return Ok(msg);
            }
            "finish" => {
                ensure!(
                    matches!(self.tool.as_str(), "polyline" | "polygon"),
                    "No open polyline"
                );
                return self.add(
                    s,
                    if self.tool == "polyline" {
                        Shape::Polyline(self.points.clone())
                    } else {
                        Shape::Polygon(self.points.clone())
                    },
                );
            }
            "at" => {
                let p = edit::coordinate(arg, self.tab().d.origin, self.points.last().copied())?;
                return self.place(p, s);
            }
            "layer" | "units" | "origin" | "precision" => {
                let mut d = self.tab().d.clone();
                match name {
                    "layer" => layer(&mut d, arg)?,
                    "units" => {
                        ensure!(
                            ["mm", "cm", "m", "in", "ft"].contains(&arg),
                            "Use mm, cm, m, in or ft"
                        );
                        if !d.entities.is_empty()
                            && d.units != arg
                            && !self.confirm(&input, confirmed)
                        {
                            return Ok(format!(
                                "Relabel {} as {arg}, retaining coordinate values. :confirm",
                                d.units
                            ));
                        }
                        d.units = arg.into()
                    }
                    "origin" => d.origin = Point::parse(arg)?,
                    _ => d.precision = arg.parse()?,
                };
                let ids = self
                    .tab()
                    .selected
                    .iter()
                    .copied()
                    .filter(|id| {
                        d.entities
                            .iter()
                            .any(|e| e.id == *id && d.layer(&e.layer).visible)
                    })
                    .collect();
                self.commit(s, d, ids)?;
            }
            "move" | "copy" | "rotate" | "scale" | "mirror" | "offset" | "trim" | "extend"
            | "fillet" | "chamfer" | "explode" | "delete" => {
                let mut d = self.tab().d.clone();
                let ids = edit::apply(&mut d, &self.tab().selected, name, arg)?;
                self.commit(s, d, ids)?;
                self.last = input.clone();
            }
            v if edit::TOOLS.contains(&v) || v == "dim" => {
                let tool = if v == "dim" { "dimension" } else { v };
                if arg.is_empty() {
                    self.activate(tool);
                    return Ok(self.prompt());
                }
                let shape = edit::construction(tool, arg, self.tab().d.origin)?;
                self.last = input.clone();
                let msg = self.add(s, shape)?;
                if (self.guide == 1 && input == "line 0,0 80,0")
                    || (self.guide == 2 && input == "circle 0,0 12")
                {
                    self.guide += 1
                }
                return Ok(msg);
            }
            _ if !self.points.is_empty() || self.tool != "select" => {
                let p = edit::coordinate(&input, self.tab().d.origin, self.points.last().copied())?;
                return self.place(p, s);
            }
            _ => bail!("Unknown CAD command; use :tools or F1"),
        }
        Ok(self.prompt())
    }
}
fn basename(p: &Path) -> String {
    crate::clean(&p.file_name().unwrap_or_default().to_string_lossy())
}
fn toggle(s: &str, old: bool) -> Result<bool> {
    match s {
        "on" => Ok(true),
        "off" => Ok(false),
        "" => Ok(!old),
        _ => bail!("Use on or off"),
    }
}
fn layer(d: &mut Drawing, arg: &str) -> Result<()> {
    let words = arg.split_whitespace().collect::<Vec<_>>();
    match words.as_slice() {
        ["new", n] => {
            ensure!(!d.layers.iter().any(|l| l.name == *n), "Layer exists");
            d.layers.push(Layer::new(n));
            d.active = n.to_string()
        }
        ["active", n] => {
            ensure!(
                d.layers
                    .iter()
                    .any(|l| l.name == *n && l.visible && !l.locked),
                "Layer unavailable"
            );
            d.active = n.to_string()
        }
        [op, n, rest @ ..] => {
            let i = d
                .layers
                .iter()
                .position(|l| l.name == *n)
                .context("Unknown layer")?;
            let l = &mut d.layers[i];
            match (*op, rest) {
                ("lock", []) => l.locked = true,
                ("unlock", []) => l.locked = false,
                ("hide", []) => l.visible = false,
                ("show", []) => l.visible = true,
                ("rename", [to]) => {
                    ensure!(!l.locked, "Locked layer");
                    l.name = to.to_string();
                    for e in &mut d.entities {
                        if e.layer == *n {
                            e.layer = to.to_string()
                        }
                    }
                    if d.active == *n {
                        d.active = to.to_string()
                    }
                }
                ("delete", []) => {
                    ensure!(
                        !l.locked && d.layers.len() > 1 && d.entities.iter().all(|e| e.layer != *n),
                        "Delete requires an empty unlocked layer and a remaining layer"
                    );
                    d.layers.remove(i);
                    if d.active == *n {
                        d.active = d.layers[0].name.clone()
                    }
                }
                ("color", [v]) => l.color = io::parse_color(v)?,
                ("weight", [v]) => l.weight = edit::number(v)?,
                ("style", ["dashed"]) => l.dashed = true,
                ("style", ["solid"]) => l.dashed = false,
                _ => bail!("Unknown layer operation"),
            }
        }
        _ => bail!(
            "layer new|active|rename|delete|show|hide|lock|unlock|color|style|weight NAME [VALUE]"
        ),
    }
    Ok(())
}
impl Studio {
    pub fn journal_new(&mut self, s: &Store) -> Result<()> {
        autosave(s, self.tab(), &self.tab().d)?;
        self.tab_mut().dirty = true;
        Ok(())
    }
}
