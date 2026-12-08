mod engineering;
mod exchange;
mod operations;
mod science;
use crate::workshop::model::{Kind, Run};
pub use operations::{batch, capture, command};
pub mod math;
pub mod mesh;
mod profile;
pub mod raster;
pub mod surface;
pub mod texture;
mod view;
pub use view::draw;
pub(crate) use view::fixed_image;

use crate::app::{App, Screen};
use anyhow::{Context, Result, ensure};
use crossterm::event::{KeyCode as K, MouseButton, MouseEvent, MouseEventKind as M};
use math::{Camera, Matrix, Q, V};
use mesh::{BRASS, Scene};
use raster::{Framebuffer, MODES, Mode};
use ratatui::layout::Rect;
use ratatui_image::protocol::Protocol;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::f64::consts::{FRAC_PI_2, PI};
pub(crate) const GROUPS: &[(&str, &[&str])] = &[
    (
        "Geometry and surfaces",
        &[
            "torus",
            "saddle",
            "gaussian",
            "paraboloid",
            "sphere",
            "helix",
            "sinusoid",
            "mobius",
            "spiral",
            "revolution",
            "cube",
            "prism",
            "cylinder",
            "cone",
            "pyramid",
            "plane",
            "field",
            "dipole",
        ],
    ),
    (
        "Engineering assemblies",
        &[
            "gear",
            "gears",
            "compound",
            "lever",
            "pulley",
            "mos-section",
        ],
    ),
    (
        "Mechanical systems",
        &["screw", "linkage", "fourbar", "hydraulics", "robotics"],
    ),
    (
        "Quantum visualization",
        &[
            "bloch",
            "distribution",
            "oscillator",
            "orbital",
            "interference",
        ],
    ),
    ("Astronomical models", &["orbit"]),
    (
        "Historical reconstructions",
        &["column", "temple", "sphere-cylinder"],
    ),
];
#[derive(Clone, Serialize, Deserialize, Default)]
pub enum Source {
    #[default]
    Catalogue,
    Morphology(crate::neuro::morphology::Morphology),
    Mechanical(Run),
    Matter(crate::matter::Plate),
    Astronomy(crate::astronomy::station::Session),
    Quantum(science::Quantum),
    Profile(profile::Profile),
    Imported {
        file: String,
        digest: String,
        scene: Scene,
    },
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Study {
    pub version: u8,
    pub source: Source,
    pub ticks: u32,
    pub incline: f64,
    pub overlay: bool,
    pub section: Option<f64>,
    pub box_visible: bool,
    pub model: String,
    pub parameter: f64,
    pub samples: usize,
    pub camera: Camera,
    #[serde(default)]
    pub framing: Option<(V, f64)>,
    pub mode: Mode,
    pub grid: bool,
    pub cull: bool,
    pub transforms: BTreeMap<usize, Matrix>,
}
impl Default for Study {
    fn default() -> Self {
        Self {
            version: 1,
            source: Source::Catalogue,
            ticks: 0,
            incline: 32.,
            overlay: false,
            section: None,
            box_visible: false,
            model: "torus".into(),
            parameter: 1.,
            samples: 48,
            camera: Camera::default(),
            framing: None,
            mode: Mode::Technical,
            grid: true,
            cull: true,
            transforms: Default::default(),
        }
    }
}
impl Study {
    fn build(&self) -> Result<(Scene, String)> {
        ensure!(
            self.version == 1
                && (0.15..=2.5).contains(&self.parameter)
                && (12..=96).contains(&self.samples)
                && self.camera.valid()
                && self
                    .framing
                    .is_none_or(|(p, r)| p.valid() && (1e-12..=4e10).contains(&r)),
            "Invalid study parameters"
        );
        let mut scene = Scene::default();
        ensure!(
            crate::cad::model::clean_text(&self.model)
                && self.ticks <= 36_000
                && (-180.0..=180.0).contains(&self.incline)
                && self.section.is_none_or(|p| (0.0..=1.0).contains(&p)),
            "Invalid model metadata"
        );
        let eq = match &self.source {
            Source::Morphology(m) => m.draw(&mut scene)?,
            Source::Imported {
                file,
                scene: imported,
                ..
            } => {
                ensure!(crate::cad::model::clean_text(file), "Invalid mesh filename");
                scene = imported.clone();
                format!("Imported triangle geometry   ·   {file}   ·   source units unspecified")
            }
            Source::Matter(p) => {
                ensure!(
                    self.transforms.is_empty(),
                    "Matter coordinates use the source frame"
                );
                p.draw(&mut scene)?
            }
            Source::Profile(p) => {
                scene.add("Derived profile", p.mesh(self.samples)?, BRASS);
                format!(
                    "{}  ·  {} #{}   ·   {:.3} {}",
                    p.operation, p.drawing, p.entity, p.value, p.units
                )
            }
            Source::Astronomy(a) => {
                ensure!(
                    self.transforms.is_empty() && self.model == a.title(),
                    "Invalid derived scientific study"
                );
                a.draw(&mut scene)?
            }
            Source::Mechanical(run) => {
                engineering::mechanism(&mut scene, run, &self.model, self.samples, self.overlay)?
            }
            Source::Quantum(q) => {
                science::bloch(&mut scene, self.samples, self.parameter, 0., Some(q))?
            }
            Source::Catalogue => match self.model.as_str() {
                "mos-section" => engineering::mos_section(&mut scene, self.parameter),
                "dipole" => science::dipole(&mut scene, self.parameter)?,
                "distribution" => science::distribution(&mut scene, self.parameter)?,
                "orbit" => science::astronomy(
                    &mut scene,
                    self.parameter * 0.33,
                    self.ticks as f64 / 60.,
                    self.incline.to_radians(),
                ),
                "bloch" => science::bloch(
                    &mut scene,
                    self.samples,
                    self.parameter,
                    self.ticks as f64 / 60.,
                    None,
                )?,
                "column" | "temple" | "sphere-cylinder" => {
                    engineering::historic(&mut scene, &self.model, self.samples, self.parameter)?
                }
                "field" => {
                    science::field(&mut scene, self.samples, self.parameter);
                    "Gradient field   ∇z = 0.7a (x, −y)   ·   arrows in the XY plane".into()
                }
                name => {
                    let (eq, m) = surface::surface(name, self.samples, self.parameter)
                        .context("Unknown scientific model")?;
                    scene.add(name, m, BRASS);
                    scene.objects[0].double_sided = !matches!(
                        name,
                        "sphere" | "torus" | "cube" | "prism" | "cone" | "cylinder" | "pyramid"
                    );
                    eq.into()
                }
            },
        };
        scene.validate()?;
        for (&i, &mat) in &self.transforms {
            let o = scene
                .objects
                .get_mut(i)
                .context("Unknown transformed object")?;
            o.matrix = mat.compose(o.matrix);
        }
        scene.validate()?;
        operations::construction(&mut scene, self.section, self.box_visible)?;
        Ok((scene, eq))
    }
}
pub struct Desk {
    pub study: Study,
    pub scene: Scene,
    pub equation: String,
    pub selected: usize,
    pub inspected: Option<V>,
    center: V,
    radius: f64,
    raster: Framebuffer,
    protocol: Option<Protocol>,
    key: Option<(u64, Rect, bool)>,
    revision: u64,
    pub canvas: Rect,
    drag: Option<(u16, u16)>,
    pub render_ms: f64,
    pub encode_ms: f64,
    pub size: (u32, u32),
    pub speed: u32,
    pub catalogue: bool,
    pub category: usize,
    pub category_rows: Vec<(u16, usize)>,
    pub timings: std::collections::VecDeque<[f64; 4]>,
    last_frame: Option<std::time::Instant>,
    pub frame_serial: u64,
    image_ids: [u32; 2],
}
impl Default for Desk {
    fn default() -> Self {
        let mut d = Self {
            study: Default::default(),
            scene: Default::default(),
            equation: String::new(),
            selected: 0,
            inspected: None,
            center: V::default(),
            radius: 1.,
            raster: Default::default(),
            protocol: None,
            key: None,
            revision: 0,
            canvas: Default::default(),
            drag: None,
            render_ms: 0.,
            encode_ms: 0.,
            size: (0, 0),
            speed: 1,
            catalogue: false,
            category: 0,
            category_rows: Vec::new(),
            timings: Default::default(),
            last_frame: None,
            frame_serial: 0,
            image_ids: {
                let id = rand::random::<u32>() | 2;
                [id, id ^ 1]
            },
        };
        d.replace(Study::default(), true).expect("built-in torus");
        d
    }
}
impl Desk {
    pub(crate) fn replace(&mut self, s: Study, fit: bool) -> Result<()> {
        let (scene, eq) = s.build()?;
        self.study = s;
        self.scene = scene;
        self.equation = eq;
        self.selected = self.selected.min(self.scene.objects.len() - 1);
        self.inspected = None;
        if fit {
            if let Some((c, r)) = self.study.framing {
                self.center = c;
                self.radius = r;
            } else {
                self.fit();
            }
        }
        if let Source::Astronomy(st) = &self.study.source
            && st.track
            && let Some(m) = self.scene.plate.as_ref().and_then(|p| {
                p.marks.iter().find(|m| {
                    m.target
                        == Some(if st.topic == "planetarium" {
                            st.star
                        } else {
                            st.body
                        })
                })
            })
        {
            self.center = m.at;
        }
        self.changed();
        Ok(())
    }
    fn fit(&mut self) {
        let (lo, hi) = self.scene.bounds();
        self.center = (lo + hi) * 0.5;
        self.radius = ((hi - lo).norm() * 0.5).max(1e-12);
        self.study.camera.pan = [0.; 2];
        let aspect = if self.size.1 > 0 {
            self.size.0 as f64 / self.size.1 as f64
        } else {
            1.55
        };
        let mut extent = 0.01_f64;
        for (o, mat) in self.scene.objects.iter().zip(self.scene.transforms()) {
            for v in &o.mesh.vertices {
                let camera = self
                    .study
                    .camera
                    .rotation
                    .rotate((mat.point(*v) - self.center) * (1. / self.radius));
                let k = if self.study.camera.perspective {
                    3. / (3. - camera.2)
                } else {
                    1.
                };
                extent = extent.max(
                    k * (camera.0.abs() / aspect.max(1.)).max(camera.1.abs() * aspect.min(1.)),
                );
            }
        }
        self.study.camera.zoom = (0.91 / extent).clamp(0.08, 4.);
    }
    pub fn presented(&mut self, started: std::time::Instant) {
        let now = std::time::Instant::now();
        if self.timings.len() == 120 {
            self.timings.pop_front();
        }
        self.timings.push_back([
            self.render_ms,
            self.encode_ms,
            now.duration_since(started).as_secs_f64() * 1e3,
            self.last_frame
                .map_or(0., |t| now.duration_since(t).as_secs_f64() * 1e3),
        ]);
        self.last_frame = Some(now);
    }
    fn changed(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }
    fn zoom(&mut self, k: f64) {
        self.study.camera.zoom = (self.study.camera.zoom * k).clamp(0.08, 12.);
        self.changed();
    }
    fn rotate(&mut self, axis: V, step: f64) {
        self.study.camera.rotation = self.study.camera.rotation.then(Q::axis(axis, step));
        self.changed();
    }
    fn group(&self) -> Option<usize> {
        GROUPS
            .iter()
            .position(|(_, models)| models.contains(&self.study.model.as_str()))
    }
    fn orbit_ball(&self, x: u16, y: u16) -> V {
        let r = self.canvas;
        let scale = r.width.min(r.height.saturating_mul(2)).max(1) as f64;
        let x = (2. * (x as f64 - r.x as f64) - r.width as f64) / scale;
        let y = (r.height as f64 - 2. * (y as f64 - r.y as f64)) * 2. / scale;
        V(x, y, (1. - x * x - y * y).max(0.).sqrt()).unit()
    }
}
pub fn mouse(a: &mut App, m: MouseEvent) {
    if a.visual.catalogue {
        let key = match m.kind {
            M::ScrollUp => Some(K::Up),
            M::ScrollDown => Some(K::Down),
            M::Down(MouseButton::Left) => a
                .visual
                .category_rows
                .iter()
                .find(|(row, _)| *row == m.row)
                .map(|(_, i)| {
                    a.visual.category = *i;
                    K::Enter
                }),
            _ => None,
        };
        if let Some(k) = key
            && let Err(e) = operations::catalogue_key(a, k)
        {
            a.message = e.to_string();
        }
        return;
    }
    let d = &mut a.visual;
    let r = d.canvas;
    let (x, y) = (m.column, m.row);
    if !r.contains((x, y).into()) {
        d.drag = None;
        return;
    }
    match m.kind {
        M::Down(button) => {
            d.drag = Some((x, y));
            if button == MouseButton::Left && r.width > 0 && r.height > 0 {
                let px = u32::from(x - r.x) * d.size.0 / u32::from(r.width);
                let py = u32::from(y - r.y) * d.size.1 / u32::from(r.height);
                if let Source::Astronomy(st) = &d.study.source
                    && let Some(plate) = &d.scene.plate
                    && let Some(view) = &d.raster.view
                {
                    let target = plate
                        .marks
                        .iter()
                        .filter_map(|m| {
                            let id = m.target?;
                            let eye = view.eye(m.at);
                            if eye.2 < 0.12 {
                                return None;
                            }
                            let q = view.project(eye);
                            let dist = (q.0 - f64::from(px)).hypot(q.1 - f64::from(py));
                            (dist < (view.height as f64 * 0.026).max(2.)).then_some((dist, id))
                        })
                        .min_by(|a, b| a.0.total_cmp(&b.0));
                    if let Some((_, id)) = target {
                        let mut updated = st.clone();
                        if st.topic == "planetarium" {
                            updated.star = id;
                        } else {
                            updated.body = id;
                        }
                        let mut study = d.study.clone();
                        study.source = Source::Astronomy(updated);
                        if let Err(e) = d.replace(study, false) {
                            a.message = e.to_string();
                        }
                        return;
                    }
                }
                if let Some((id, p)) = d.raster.pick(px, py) {
                    d.selected = id;
                    d.inspected = Some(p);
                }
            }
        }
        M::Drag(button) => {
            if let Some((ox, oy)) = d.drag.replace((x, y)) {
                if button == MouseButton::Left {
                    let u = d.orbit_ball(ox, oy);
                    let v = d.orbit_ball(x, y);
                    let axis = u.cross(v);
                    if axis.norm() > 1e-9 {
                        d.rotate(axis, u.dot(v).clamp(-1., 1.).acos());
                    }
                } else {
                    let pan = &mut d.study.camera.pan;
                    pan[0] = (pan[0] + (x as f64 - ox as f64) / r.width as f64).clamp(-10., 10.);
                    pan[1] = (pan[1] + (y as f64 - oy as f64) / r.height as f64).clamp(-10., 10.);
                    d.changed();
                }
            }
        }
        M::Up(_) => d.drag = None,
        M::ScrollUp => d.zoom(1.12),
        M::ScrollDown => d.zoom(1. / 1.12),
        _ => {}
    }
}
fn study(name: &str) -> Result<Study> {
    let name = match name {
        "" | "geometry" => "torus",
        "engineering" => "gears",
        "mechanics" => "linkage",
        "quantum" => "bloch",
        "astronomy" => "orbit",
        "history" => "column",
        other => other,
    };
    let source = if let Some(path) = name.strip_prefix("open ") {
        return operations::load(std::path::Path::new(path));
    } else if matches!(
        name,
        "gear"
            | "gears"
            | "compound"
            | "screw"
            | "linkage"
            | "fourbar"
            | "hydraulics"
            | "robotics"
            | "lever"
            | "pulley"
    ) {
        let mut r = Run::new(if matches!(name, "gear" | "compound") {
            Kind::Gears
        } else {
            Kind::from_name(name)?
        });
        if name == "compound" {
            r.set("train=3")?;
        }
        Source::Mechanical(r)
    } else {
        Source::Catalogue
    };
    Ok(Study {
        model: name.into(),
        source,
        ..Default::default()
    })
}
pub fn open(a: &mut App, name: &str) -> Result<()> {
    let s = study(name)?;
    a.visual.replace(s, true)?;
    a.visual.catalogue = false;
    if matches!(a.visual.study.source, Source::Matter(_)) {
        a.selected = 13;
        a.playing = false;
        a.screen = Screen::Visual;
        Ok(())
    } else if matches!(a.visual.study.source, Source::Astronomy(_)) {
        a.selected = 11;
        a.screen = Screen::Visual;
        a.playing = false;
        Ok(())
    } else {
        a.section(10)
    }
}
pub fn advance(a: &mut App, n: u32) -> Result<()> {
    let mut s = a.visual.study.clone();
    match &mut s.source {
        Source::Matter(crate::matter::Plate::Experiment(e)) => e.step = (e.step + n).min(4096),
        Source::Astronomy(a) => a.advance(n)?,
        Source::Mechanical(r) => r.advance(n.min(36_000 - r.step))?,
        Source::Quantum(q) => q.step = (q.step + 1).min(q.circuit.ops.len()),
        Source::Catalogue if matches!(s.model.as_str(), "bloch" | "orbit") => {
            s.ticks = (s.ticks + n).min(36_000)
        }
        _ => anyhow::bail!("This model is static"),
    };
    let end = match &s.source {
        Source::Matter(crate::matter::Plate::Experiment(e)) => e.step == 4096,
        Source::Mechanical(r) => r.step == 36_000,
        Source::Quantum(q) => q.step == q.circuit.ops.len(),
        _ => s.ticks == 36_000,
    };
    a.visual.replace(s, false)?;
    if end {
        a.playing = false;
    }
    Ok(())
}
pub fn key(a: &mut App, k: K) -> Result<bool> {
    if a.visual.catalogue {
        return operations::catalogue_key(a, k);
    }
    if crate::astronomy::control::key(a, k)? {
        return Ok(true);
    }
    let d = &mut a.visual;
    match k {
        K::Char('m') => {
            d.category = d.group().unwrap_or(6);
            d.catalogue = true;
            a.playing = false;
        }
        K::Char('o') => {
            d.selected = (d.selected + 1) % d.scene.objects.len();
            d.inspected = None;
        }
        K::Char(' ') => {
            ensure!(a.animation, "Animation disabled for this session");
            ensure!(
                matches!(
                    d.study.source,
                    Source::Mechanical(_)
                        | Source::Quantum(_)
                        | Source::Matter(crate::matter::Plate::Experiment(_))
                ) || matches!(&d.study.source,Source::Astronomy(st) if matches!(st.topic.as_str(),"solar"|"surface"|"planetarium"|"orbits"|"gravity"))
                    || matches!(d.study.model.as_str(), "bloch" | "orbit"),
                "Static model"
            );
            a.playing = !a.playing;
            d.changed();
        }
        K::Char('.') => advance(a, 1)?,

        K::Left => d.rotate(V(0., 1., 0.), -0.14),
        K::Right => d.rotate(V(0., 1., 0.), 0.14),
        K::Up => d.rotate(V(1., 0., 0.), -0.14),
        K::Down => d.rotate(V(1., 0., 0.), 0.14),
        K::Char('+') => d.zoom(1.2),
        K::Char('-') => d.zoom(1. / 1.2),
        K::Char('p') => {
            d.study.camera.perspective = !d.study.camera.perspective;
            d.changed();
        }
        K::Char('g') => {
            d.study.grid = !d.study.grid;
            d.changed();
        }
        K::Char('w') => {
            let i = MODES.iter().position(|m| m == &d.study.mode).unwrap_or(0);
            d.study.mode = MODES[(i + 1) % MODES.len()];
            d.changed();
        }
        K::Char('f') => {
            d.fit();
            d.changed();
        }
        K::Char('r') => {
            d.study.camera = Camera::default();
            d.fit();
            d.changed();
        }
        K::Char('1'..='7') => {
            let K::Char(c) = k else { unreachable!() };
            d.study.camera.rotation = match c {
                '1' => Q::axis(V(1., 0., 0.), -FRAC_PI_2),
                '2' => Q::axis(V(0., 0., 1.), PI).then(Q::axis(V(1., 0., 0.), -FRAC_PI_2)),
                '3' => Q::default(),
                '4' => Q::axis(V(1., 0., 0.), PI),
                '5' | '6' => Q::axis(V(0., 0., 1.), if c == '5' { FRAC_PI_2 } else { -FRAC_PI_2 })
                    .then(Q::axis(V(1., 0., 0.), -FRAC_PI_2)),
                _ => Camera::default().rotation,
            };
            d.changed();
        }
        K::Tab | K::BackTab => {
            if let Some(group) = d.group() {
                let models = GROUPS[group].1;
                let i = models.iter().position(|&m| m == d.study.model).unwrap();
                let delta = if k == K::Tab { 1 } else { models.len() - 1 };
                open(a, models[(i + delta) % models.len()])?;
            }
        }
        K::Char('[' | ']') => {
            let mut s = d.study.clone();
            if let Source::Mechanical(run) = &mut s.source {
                let (name, unit, _, lo, hi) = run.kind.params()[0];
                let step = if matches!(unit, "teeth" | "count" | "case" | "sign") {
                    1.
                } else {
                    (hi - lo) / 100.
                };
                let value =
                    (run.p(name) + if k == K::Char(']') { step } else { -step }).clamp(lo, hi);
                run.set(&format!("{name}={value}"))?;
            } else if let Source::Quantum(q) = &mut s.source {
                q.step = if k == K::Char(']') {
                    (q.step + 1).min(q.circuit.ops.len())
                } else {
                    q.step.saturating_sub(1)
                };
            } else if let Source::Imported { .. } = &s.source {
                anyhow::bail!("Use v scale K on a selected imported object");
            } else if let Source::Profile(p) = &mut s.source {
                p.value += if k == K::Char(']') { 1. } else { -1. };
            } else {
                s.parameter =
                    (s.parameter + if k == K::Char(']') { 0.1 } else { -0.1 }).clamp(0.15, 2.5);
            }
            d.replace(s, false)?;
        }
        _ => return Ok(false),
    }
    Ok(true)
}

#[cfg(test)]
mod tests;
