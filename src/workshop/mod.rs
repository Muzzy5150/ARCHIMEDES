pub mod control;
pub mod model;
pub mod scene;
use anyhow::{Result, ensure};
use model::{DT, MAX_STEP, Run};
use serde_json::{Value, json};

impl Run {
    /// A uniform deterministic series with an explicit final sample at the requested step.
    pub fn ticks(&self) -> Vec<u32> {
        let stride = self.step.div_ceil(600).max(1);
        let mut ticks = (0..=self.step).step_by(stride as usize).collect::<Vec<_>>();
        if ticks.last() != Some(&self.step) {
            ticks.push(self.step)
        }
        ticks
    }
    pub fn sampled(&self) -> Vec<(f64, model::Readings)> {
        let ticks = self.ticks();
        let rows = if self.kind == model::Kind::Control {
            control::samples(self, &ticks)
        } else {
            ticks
                .iter()
                .map(|k| self.readings(*k as f64 * DT))
                .collect()
        };
        ticks
            .into_iter()
            .zip(rows)
            .map(|(k, v)| (k as f64 * DT, v))
            .collect()
    }
    pub fn origin(&self) -> &'static str {
        if self.kind == model::Kind::Control {
            "LOCAL SAMPLED CONTROL"
        } else {
            "LOCAL ANALYTICAL MODEL"
        }
    }
    pub fn record(&self) -> Result<Value> {
        self.validate()?;
        let series=self.sampled().into_iter().map(|(t,row)|json!({"t_s":t,"values":row.into_iter().map(|r|r.value).collect::<Vec<_>>()})).collect::<Vec<_>>();
        let (eq, limits) = self.kind.theory();
        Ok(json!({"origin":self.origin(),"model_version":1,"run":self,
            "parameter_units":self.kind.params().iter().map(|d|(d.0,d.1)).collect::<std::collections::BTreeMap<_,_>>(),
            "duration_s":self.time(),"timestep_s":DT,"seed":null,"related_dossier":self.kind.dossier(),
            "equation":eq,"assumptions":limits,"outputs":self.readings(self.time()),"series":series}))
    }
    pub fn advance(&mut self, n: u32) -> Result<()> {
        ensure!(
            n <= MAX_STEP - self.step,
            "Run reached 600 s; reset to begin another"
        );
        self.step += n;
        Ok(())
    }
}

use crate::{
    app::{App, Screen},
    cad::{studio::Studio, view::Renderer},
    geometry::{Point, atomic_write},
    plot::{Plot, Series},
};
use anyhow::{Context, bail};
use ratatui::layout::Rect;
use std::path::Path;
pub mod view;
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum Page {
    #[default]
    Assembly,
    Plot,
    Theory,
    Index,
}
pub struct Bench {
    pub run: Run,
    pub page: Page,
    pub speed: u32,
    pub selected: usize,
    pub metric: usize,
    pub cursor: usize,
    pub panel: bool,
    pub compact_inspector: bool,
    pub index_cursor: usize,
    pub theory_scroll: u16,
    pub overlay: bool,
    pub range: Option<[f64; 2]>,
    pub scatter: bool,
    pub viewport: Studio,
    pub renderer: Renderer,
    pub hits: Vec<(Rect, String)>,
    pub scene_dirty: bool,
    pub previous: Option<Run>,
}
impl Default for Bench {
    fn default() -> Self {
        Self {
            run: Run::new(model::Kind::Gears),
            page: Page::Assembly,
            speed: 1,
            selected: 0,
            metric: 0,
            cursor: 0,
            panel: true,
            compact_inspector: false,
            index_cursor: 0,
            theory_scroll: 0,
            overlay: true,
            range: None,
            scatter: false,
            viewport: Studio::default(),
            renderer: Renderer::default(),
            hits: vec![],
            scene_dirty: true,
            previous: None,
        }
    }
}
impl Bench {
    pub fn load(&mut self, run: Run) {
        self.run = run;
        self.compact_inspector = false;
        self.theory_scroll = 0;
        self.page = Page::Assembly;
        self.selected = 0;
        self.metric = 0;
        self.cursor = 0;
        self.range = None;
        self.previous = None;
        self.scene_dirty = true;
        self.viewport.tab_mut().fit = true;
    }
    pub fn changed(&mut self) {
        self.scene_dirty = true;
        self.cursor = 0;
        self.range = None;
        self.viewport.tab_mut().fit = true;
    }
    pub fn advance(&mut self, steps: u32) -> Result<()> {
        self.run.advance(steps)?;
        self.scene_dirty = true;
        Ok(())
    }
    pub fn plot(&self) -> Plot {
        let r = &self.run;
        if r.kind == model::Kind::Beam {
            let i = self.metric % 3;
            let unit = ["N", "N m", "mm"][i];
            let label = ["Shear", "Bending moment", "Deflection"][i];
            let series_for = |r: &Run, name: &str| Series {
                name: name.into(),
                data: (0..=200)
                    .map(|k| {
                        let x = r.p("span") * k as f64 / 200.;
                        let (v, m, d) = r.beam_at(x);
                        (x, [v, m, d * 1000.][i])
                    })
                    .collect(),
            };
            let mut series = vec![series_for(r, label)];
            if let Some(prev) = &self.previous {
                series.push(series_for(prev, "Recorded beam"));
            }
            return Plot {
                x: "Station (m)".into(),
                y: format!("{label} ({unit})"),
                series,
                scatter: self.scatter,
            };
        }
        let readings = r.readings(r.time());
        let i = self.metric % readings.len();
        let field = &readings[i];
        let series_for = |r: &Run, name: &str| Series {
            name: name.into(),
            data: r
                .sampled()
                .into_iter()
                .map(|(t, values)| (t, values[i].value))
                .collect(),
        };
        let mut series = vec![series_for(r, field.name)];
        if r.kind == model::Kind::Control && i == 0 {
            series.push(Series {
                name: "Setpoint".into(),
                data: vec![(0., r.p("target")), (r.time(), r.p("target"))],
            });
        }
        if let Some(prev) = &self.previous {
            series.push(series_for(prev, "Recorded run"));
        }
        Plot {
            x: "Time (s)".into(),
            y: format!("{} ({})", field.name, field.unit),
            series,
            scatter: self.scatter,
        }
    }
}
pub fn captured(r: &Run) -> Result<Value> {
    let mut record = r.record()?;
    record["document"] = serde_json::to_value(scene::snapshot(r, true)?)?;
    Ok(record)
}
fn recorded(a: &App, arg: &str) -> Result<Run> {
    let raw: String = a.store.db.query_row(
        "SELECT attachment FROM research WHERE id=?1",
        [arg.parse::<i64>()?],
        |r| r.get(0),
    )?;
    let mut record: Value = serde_json::from_str(&raw)?;
    if record.get("mechanical_experiment").is_some() {
        record = record["mechanical_experiment"].take();
    }
    ensure!(
        record["model_version"] == 1
            && matches!(
                record["origin"].as_str(),
                Some("LOCAL ANALYTICAL MODEL" | "LOCAL SAMPLED CONTROL")
            ),
        "This entry has no supported mechanical run"
    );
    let run: Run = serde_json::from_value(record["run"].take())?;
    run.validate()?;
    ensure!(record["origin"] == run.origin(), "Run provenance mismatch");
    Ok(run)
}
pub fn select(a: &mut App, run: Run) -> Result<()> {
    run.validate()?;
    a.section(2)?;
    a.legacy_lever = false;
    a.bench.load(run);
    Ok(())
}
pub fn command(a: &mut App, input: &str) -> Result<bool> {
    let (cmd, args) = input.split_once(' ').unwrap_or((input, ""));
    let args = args.trim();
    if cmd == "mechanics" {
        select(
            a,
            Run::new(if args.is_empty() {
                model::Kind::Gears
            } else {
                model::Kind::from_name(args)?
            }),
        )?;
        return Ok(true);
    }
    if cmd == "run-note" {
        select(a, recorded(a, args)?)?;
        return Ok(true);
    }
    if cmd == "plot-pi" && a.screen == Screen::Math {
        if args.is_empty() {
            a.math_plot = !a.math_plot;
        } else {
            atomic_write(
                Path::new(args),
                crate::plot::pi().svg(None).as_bytes(),
                false,
            )?;
        }
        return Ok(true);
    }
    if a.screen != Screen::Mechanics || a.legacy_lever {
        return Ok(false);
    }
    let bench = &mut a.bench;
    match cmd {
        "set" => {
            bench.run.set(args)?;
            bench.changed();
            a.playing = false;
        }
        "ik" => {
            let v = args
                .split_whitespace()
                .map(str::parse::<f64>)
                .collect::<Result<Vec<_>, _>>()?;
            let [x, y, b, h] = v[..] else {
                bail!("ik X_MM Y_MM ±1 HEADING_DEG")
            };
            bench.run.ik(x, y, b, h)?;
            bench.changed();
            a.playing = false;
        }
        "play" => {
            ensure!(a.animation, "Animation disabled; use :step");
            a.playing = !a.playing;
        }
        "pause" => a.playing = false,
        "reset" => {
            bench.run.step = 0;
            bench.scene_dirty = true;
            bench.cursor = 0;
            a.playing = false;
        }
        "step" => {
            let n = if args.is_empty() { 1 } else { args.parse()? };
            bench.advance(n)?;
            a.playing = false;
        }
        "speed" => {
            let v = args.parse()?;
            ensure!((1..=8).contains(&v), "Speed is 1–8");
            bench.speed = v;
        }
        "parameters" => {
            bench.panel = !bench.panel;
            bench.compact_inspector = !bench.compact_inspector;
        }
        "overlay" => {
            bench.overlay = !bench.overlay;
            bench.scene_dirty = true;
        }
        "grid" => {
            bench.viewport.show_grid = !bench.viewport.show_grid;
            bench.viewport.revision += 1;
        }
        "experiments" => {
            bench.index_cursor = model::KINDS
                .iter()
                .position(|k| *k == bench.run.kind)
                .unwrap_or(0);
            bench.page = Page::Index;
            a.playing = false;
        }
        "equations" => {
            bench.theory_scroll = 0;
            bench.page = Page::Theory;
            a.playing = false;
        }
        "view" => bench.page = Page::Assembly,
        "plot" => bench.page = Page::Plot,
        "series" => {
            bench.metric = bench.metric.wrapping_add(1);
            bench.range = None;
            bench.page = Page::Plot;
        }
        "scatter" => {
            bench.scatter = !bench.scatter;
            bench.page = Page::Plot;
        }
        "range" => {
            if args == "auto" {
                bench.range = None;
            } else {
                let (a, b) = args.split_once(' ').context("range X_MIN X_MAX or auto")?;
                let (a, b): (f64, f64) = (a.parse()?, b.trim().parse()?);
                ensure!(
                    a.is_finite() && b.is_finite() && b > a && (b - a).is_finite(),
                    "Invalid plot range"
                );
                bench.range = Some([a, b]);
            }
            bench.page = Page::Plot;
        }
        "cursor" => {
            bench.cursor = args.parse()?;
            bench.page = Page::Plot;
        }
        "fit" if bench.page == Page::Plot => bench.range = None,
        "fit" => bench.viewport.tab_mut().fit = true,
        "zoom" => {
            let z: f64 = args.parse()?;
            ensure!(z.is_finite() && z > 0., "Zoom must be positive");
            if bench.page == Page::Plot {
                let ([lo, hi], _) = bench.plot().bounds(bench.range);
                let mid = lo * 0.5 + hi * 0.5;
                let width = (hi - lo) * 0.5 / z;
                let (lo, hi) = (mid - width, mid + width);
                ensure!(lo < hi && (hi - lo).is_finite(), "Plot zoom limit");
                bench.range = Some([lo, hi]);
            } else {
                let c = bench.viewport.tab_mut();
                c.camera.zoom(c.camera.center, 1. / z);
            }
        }
        "pan" => {
            let d = Point::parse(args)?;
            let c = &mut bench.viewport.tab_mut().camera;
            let v = c.center.plus(d);
            ensure!(v.valid(), "Pan limit");
            c.center = v;
        }
        "parameter" => {
            let n: usize = args.parse()?;
            ensure!(n < bench.run.kind.params().len(), "Unknown parameter");
            bench.selected = n;
            let (k, u, _, lo, hi) = bench.run.kind.params()[n];
            a.message = format!(
                "{k} = {} {u}  ·  range {lo} … {hi}  ·  :set {k}=VALUE",
                bench.run.p(k)
            );
        }
        "adjust" => {
            let (k, unit, _, lo, hi) = bench.run.kind.params()[bench.selected];
            let v = bench.run.p(k);
            let delta = if args == "+" {
                1.
            } else if args == "-" {
                -1.
            } else {
                bail!("adjust + or -")
            };
            let step = if unit == "sign" {
                2.
            } else if ["case", "teeth", "count"].contains(&unit) {
                1.
            } else {
                (v.abs() * 0.1).max((hi - lo) * 0.0005)
            };
            bench
                .run
                .set(&format!("{k}={}", (v + delta * step).clamp(lo, hi)))?;
            bench.changed();
            a.playing = false;
        }
        "assembly" => {
            let d = scene::snapshot(&bench.run, bench.overlay)?;

            d.validate()?;
            let title = bench.run.kind.title().to_owned();
            a.section(0)?;
            a.studio.open_drawing(d, title, None)?;
            a.studio.journal_new(&a.store)?;
            a.message = "Editable assembly snapshot opened".into();
        }
        "dossier" if args.is_empty() => {
            let id = bench.run.kind.dossier();
            let index = a
                .store
                .entries
                .iter()
                .position(|e| e.id == id)
                .context("Missing source dossier")?;
            a.read(index)?;
        }
        "compare" => {
            let prev = recorded(a, args)?;
            ensure!(
                prev.kind == a.bench.run.kind,
                "Choose a run of the same experiment"
            );
            a.bench.previous = Some(prev);
            a.bench.page = Page::Plot;
            a.playing = false;
        }
        "data" => {
            let (kind, path) = args.split_once(' ').context("data csv|json|svg PATH")?;
            let r = &bench.run;
            let bytes = match kind {
                "json" => serde_json::to_vec_pretty(&captured(r)?)?,
                "svg" => bench.plot().svg(bench.range).into_bytes(),
                "csv" => {
                    let header = r
                        .readings(0.)
                        .iter()
                        .map(|v| format!("{} ({})", v.name, v.unit))
                        .collect::<Vec<_>>()
                        .join(",");
                    let mut csv = format!("time (s),{header}\n");
                    for (t, values) in r.sampled() {
                        csv += &format!(
                            "{t},{}\n",
                            values
                                .into_iter()
                                .map(|r| r.value.to_string())
                                .collect::<Vec<_>>()
                                .join(",")
                        );
                    }
                    csv.into_bytes()
                }
                _ => bail!("Use csv, json or svg"),
            };
            atomic_write(Path::new(path), &bytes, false)?;
            a.message = format!("{kind} written");
        }
        _ => return Ok(false),
    }
    Ok(true)
}
