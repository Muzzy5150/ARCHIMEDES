pub mod morphology;
pub mod recording;
mod view;
use crate::{
    app::{App, Screen},
    geometry::read_limited,
    storage::Store,
};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
};

const PACK_SHA: &str = "2e72925740375c4ed305c51c5571e2ff7c31fedfc8e7845006eb5eb4082ce7ec";
const MODEL: &str = "archimedes-pulse-lif/1";
const LIMIT: usize = 4000;
const REST: f64 = -65.;
const THRESHOLD: f64 = -50.;
const DRIVE: f64 = 32.;
const GAIN: f64 = 1.25;
const HISTORY: usize = 160;
pub use view::{draw, key, mouse};

#[derive(Deserialize)]
struct Cell {
    name: String,
    paths: Vec<Vec<[f64; 3]>>,
}
#[derive(Deserialize)]
struct Pack {
    schema: u32,
    id: String,
    revision: String,
    cells: Vec<Cell>,
    edges: Vec<(usize, usize, u32)>,
}
fn install_prefix() -> Result<PathBuf> {
    Ok(std::env::current_exe()?
        .canonicalize()?
        .parent()
        .and_then(Path::parent)
        .context("Missing installation prefix")?
        .to_path_buf())
}
fn pack_path() -> Result<PathBuf> {
    Ok(Store::dirs()?
        .data_local_dir()
        .join("connectomes/witvliet-d8-head24-v1.json"))
}
impl Pack {
    fn load(path: &Path) -> Result<Self> {
        let raw = read_limited(path, 128 * 1024).context(
            "Install Dataset 8 with scripts/witvliet_pack.py (see docs/NEUROSCIENCE.md)",
        )?;
        ensure!(
            format!("{:x}", Sha256::digest(&raw)) == PACK_SHA,
            "Connectome digest differs from the pinned local edition"
        );
        let data: Self = serde_json::from_slice(&raw)?;
        ensure!(
            data.schema == 1 && data.cells.len() == 24 && data.edges.len() == 104,
            "Unsupported connectome edition"
        );
        Ok(data)
    }
    fn index(&self, name: &str) -> Result<usize> {
        self.cells
            .iter()
            .position(|c| c.name.eq_ignore_ascii_case(name))
            .context("Unknown neuron name in Dataset 8 subset")
    }
    fn partners(&self, index: usize, incoming: bool) -> Vec<(&str, u32)> {
        let mut v = self
            .edges
            .iter()
            .filter_map(|&(from, to, w)| {
                if incoming && to == index {
                    Some((self.cells[from].name.as_str(), w))
                } else if !incoming && from == index {
                    Some((self.cells[to].name.as_str(), w))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        v.sort_by_key(|&(s, w)| (std::cmp::Reverse(w), s));
        v
    }
}
#[derive(Clone, Serialize, Deserialize)]
struct Settings {
    drive: String,
    extra: Option<String>,
    silence: Option<String>,
}
#[derive(Clone, Default)]
struct Trace {
    v: Vec<f64>,
    refractory: Vec<u8>,
    fired: Vec<bool>,
    counts: Vec<u32>,
    history: VecDeque<(Vec<f64>, Vec<bool>)>,
}
impl Trace {
    fn new(n: usize) -> Self {
        Self {
            v: vec![REST; n],
            refractory: vec![0; n],
            fired: vec![false; n],
            counts: vec![0; n],
            history: VecDeque::new(),
        }
    }
    fn step(&mut self, pack: &Pack, drive: usize, extra: Option<usize>, silence: Option<usize>) {
        let mut jump = vec![0.; self.v.len()];
        for &(source, target, w) in &pack.edges {
            if self.fired[source] {
                jump[target] += f64::from(w) * GAIN
            }
        }
        let leak = (-1.0_f64 / 20.0).exp();
        for (i, v) in self.v.iter_mut().enumerate() {
            self.fired[i] = false;
            if silence == Some(i) || self.refractory[i] > 0 {
                *v = REST;
                self.refractory[i] = self.refractory[i].saturating_sub(1);
                continue;
            }
            let input = DRIVE * (usize::from(i == drive) + usize::from(extra == Some(i))) as f64;
            *v = REST + input + (*v - REST - input) * leak + jump[i];
            if *v >= THRESHOLD {
                self.fired[i] = true;
                self.counts[i] += 1;
                *v = REST;
                self.refractory[i] = 2;
            }
        }
        if self.history.len() == HISTORY {
            self.history.pop_front();
        }
        self.history.push_back((self.v.clone(), self.fired.clone()));
    }
}
pub struct Desk {
    pack: Pack,
    settings: Settings,
    base: Trace,
    trial: Trace,
    t: usize,
    selected: usize,
    yaw: f64,
    pitch: f64,
    zoom: f64,
    viewport: ratatui::layout::Rect,
    center: [f64; 3],
    radius: f64,
    cache: Option<ratatui_image::protocol::Protocol>,
    cache_key: Option<view::CacheKey>,
}
impl Desk {
    fn load(path: &Path) -> Result<Self> {
        let pack = Pack::load(path)?;
        let selected = pack.index("ASHL")?;
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for point in pack.cells.iter().flat_map(|c| c.paths.iter().flatten()) {
            for i in 0..3 {
                lo[i] = lo[i].min(point[i]);
                hi[i] = hi[i].max(point[i]);
            }
        }
        let center = std::array::from_fn(|i| (lo[i] + hi[i]) / 2.);
        let radius = (0..3).map(|i| (hi[i] - lo[i]).powi(2)).sum::<f64>().sqrt() / 2.;
        let base = Trace::new(pack.cells.len());
        Ok(Self {
            pack,
            selected,
            center,
            radius,
            base: base.clone(),
            trial: base,
            t: 0,
            settings: Settings {
                drive: "ASHL".into(),
                extra: None,
                silence: None,
            },
            yaw: 0.55,
            pitch: -0.25,
            zoom: 1.25,
            viewport: Default::default(),
            cache: None,
            cache_key: None,
        })
    }
    fn advance(&mut self, n: usize) -> Result<()> {
        ensure!(n <= LIMIT - self.t, "Trial duration exceeds 4000 ms");
        let d = self.pack.index(&self.settings.drive)?;
        let extra = self
            .settings
            .extra
            .as_deref()
            .map(|s| self.pack.index(s))
            .transpose()?;
        let silence = self
            .settings
            .silence
            .as_deref()
            .map(|s| self.pack.index(s))
            .transpose()?;
        for _ in 0..n {
            self.base.step(&self.pack, d, None, None);
            self.trial.step(&self.pack, d, extra, silence);
        }
        self.t += n;
        Ok(())
    }
    fn reset(&mut self) {
        self.t = 0;
        self.base = Trace::new(self.pack.cells.len());
        self.trial = self.base.clone();
    }
    fn replay(&mut self, t: usize) -> Result<()> {
        self.reset();
        self.advance(t)
    }
    pub fn record(&self) -> Value {
        json!({"origin":"numerical simulation","model":MODEL,"software":env!("CARGO_PKG_VERSION"),"classification":"EM reconstruction and simulated threshold events",
        "dataset":self.pack.id,"source_revision":self.pack.revision,"pack_sha256":PACK_SHA,"source":"Witvliet et al., Nature 596 (2021), doi:10.1038/s41586-021-03778-8, Dataset 8",
        "settings":self.settings,"elapsed_ms":self.t,"dt_ms":1,"tau_ms":20,"rest_mv":REST,"threshold_mv":THRESHOLD,"drive_equivalent_mv":DRIVE,"mv_per_contact":GAIN,"refractory_ms":2,"delay_ms":1,"selected":self.pack.cells[self.selected].name,
        "cell_order":self.pack.cells.iter().map(|c|&c.name).collect::<Vec<_>>(),"baseline":{"counts":self.base.counts,"voltage_mv":self.base.v},"modified":{"counts":self.trial.counts,"voltage_mv":self.trial.v}})
    }
    fn restore(&mut self, note: &Value) -> Result<()> {
        ensure!(
            note["model"] == MODEL
                && note["pack_sha256"] == PACK_SHA
                && note["dataset"] == self.pack.id,
            "Historical model or dataset differs; original results are available in read-note"
        );
        self.settings = serde_json::from_value(note["settings"].clone())?;
        self.selected = self
            .pack
            .index(note["selected"].as_str().context("Missing neuron")?)?;
        self.replay(usize::try_from(
            note["elapsed_ms"].as_u64().context("Missing duration")?,
        )?)?;
        let current = self.record();
        ensure!(
            current["baseline"] == note["baseline"] && current["modified"] == note["modified"],
            "Replayed results differ from the saved record"
        );
        Ok(())
    }
}
pub fn open(a: &mut App, path: Option<&Path>) -> Result<()> {
    if a.neuro.is_none() || path.is_some() {
        a.neuro = Some(Desk::load(
            &path.map(PathBuf::from).unwrap_or(pack_path()?),
        )?);
    }
    a.selected = 14;
    a.screen = Screen::Neuro;
    a.playing = false;
    a.research.linked_article = None;
    a.message.clear();
    Ok(())
}
pub fn tick(a: &mut App) -> Result<()> {
    let d = a.neuro.as_mut().context("Missing circuit")?;
    d.advance(4.min(LIMIT - d.t))?;
    if d.t == LIMIT {
        a.playing = false;
    }
    Ok(())
}
pub fn command(a: &mut App, s: &str) -> Result<bool> {
    if let Some(name) = s.strip_prefix("neuro recording ") {
        recording::open(a, name, None)?;
        return Ok(true);
    }
    if let Some(name) = s.strip_prefix("neuro morphology ") {
        morphology::open(a, name, None)?;
        return Ok(true);
    }
    if s == "neuro fly" {
        a.open_fly = true;
        a.playing = false;
        return Ok(true);
    }
    if s == "neuro" {
        open(a, None)?;
        return Ok(true);
    }
    if let Some(id) = s.strip_prefix("neuro-note ") {
        let raw: String = a.store.db.query_row(
            "SELECT attachment FROM research WHERE id=?1 AND length(CAST(attachment AS BLOB))<=262144",
            [id.parse::<i64>()?],
            |r| r.get(0),
        )?;
        let mut d = Desk::load(&pack_path()?)?;
        d.restore(&serde_json::from_str(&raw)?)?;
        a.neuro = Some(d);
        open(a, None)?;
        a.message = "Reproduced both saved trials in an editable copy".into();
        return Ok(true);
    }
    if let Some(name) = s.strip_prefix("neuron ") {
        open(a, None)?;
        let d = a.neuro.as_mut().unwrap();
        d.selected = d.pack.index(name)?;
        return Ok(true);
    }
    Ok(false)
}
// Python runs in isolated mode. Only compile-time module sources enter this loader.
const PYTHON_LOADER: &str = "import types,sys
for name in sys.argv.pop(1).split(','):
    module = types.ModuleType(name)
    sys.modules[name] = module
    exec(sys.argv.pop(1), module.__dict__)
exec(sys.argv.pop(1))
";
const PACK_IO: &str = include_str!("../../adapters/neuroscience/pack_io.py");

pub fn fly(args: &[String], pack: Option<&Path>, book: &str) -> Result<()> {
    let install = install_prefix()?;
    let python = install.join("python/bin/python");
    ensure!(
        python.is_file(),
        "Install the optional fly environment beside bin/ as documented in docs/NEUROSCIENCE.md"
    );
    let default_pack = install.join("packs/flywire630");
    let mut receipt = tempfile::NamedTempFile::new()?;
    let mut child_args = args.to_vec();
    if let [cmd, id, tail @ ..] = args
        && ((matches!(cmd.as_str(), "replay" | "playback") && tail.is_empty())
            || (cmd == "export" && tail.len() == 1))
    {
        let id = id.parse::<i64>()?;
        let data: String = Store::open()?.db.query_row(
            "SELECT attachment FROM research WHERE id=?1 AND length(CAST(attachment AS BLOB))<=262144",
            [id],
            |r| r.get(0),
        )?;
        let attachment: Value = serde_json::from_str(&data)?;
        serde_json::to_writer(
            &mut receipt,
            attachment
                .get("fly")
                .context("Notebook contains no fly trial")?,
        )?;
        child_args = vec![cmd.clone()];
        child_args.extend_from_slice(tail);
    } else if args
        .first()
        .is_some_and(|s| matches!(s.as_str(), "replay" | "playback" | "export"))
    {
        bail!("Use neuro fly replay NOTE_ID");
    }
    let result = std::process::Command::new(python)
        .env("ARCHIMEDES_FLY_RECEIPT", receipt.path())
        .args([
            "-I",
            "-c",
            PYTHON_LOADER,
            "pack_io,fly_atlas,fly_world",
            PACK_IO,
            include_str!("../../adapters/neuroscience/fly_atlas.py"),
            include_str!("../../adapters/neuroscience/fly_world.py"),
            include_str!("../../adapters/neuroscience/fly.py"),
        ])
        .arg(pack.unwrap_or(&default_pack))
        .args(&child_args)
        .status()?;
    ensure!(result.success(), "Fly adapter exited with {result}");
    if !child_args
        .first()
        .is_some_and(|s| matches!(s.as_str(), "replay" | "playback" | "export"))
        && receipt.as_file().metadata()?.len() > 0
    {
        let fly: Value = serde_json::from_slice(&read_limited(receipt.path(), 262144)?)?;
        let data = json!({"origin":"numerical simulation","software_version":env!("CARGO_PKG_VERSION"),"fly":fly});
        let id = crate::research::save_entry(
            &mut Store::open()?,
            book,
            "Embodied fly trial",
            "FlyWire v630 / NeuroMechFly. Engineered sensory and motor mapping.",
            "local experiment",
            &data,
            None,
        )?;
        eprintln!("Saved fly trial in notebook {book} as record {id}");
    }
    Ok(())
}
pub fn batch(args: &[String], pack: Option<&Path>, json_output: bool) -> Result<bool> {
    if let [cmd, name] = args
        && matches!(cmd.as_str(), "morphology" | "recording")
    {
        if json_output {
            println!(
                "{}",
                serde_json::to_string_pretty(&if cmd == "morphology" {
                    morphology::info(name, pack)?
                } else {
                    recording::info(name, pack)?
                })?
            );
            return Ok(true);
        }
        return Ok(false);
    }
    if let Some(cmd) = args.first()
        && matches!(cmd.as_str(), "adult-worm" | "cell")
    {
        let install = install_prefix()?;
        let (dirname, script) = if cmd == "cell" {
            (
                "glif",
                include_str!("../../adapters/neuroscience/glif_cell.py"),
            )
        } else {
            (
                "worm-adult",
                include_str!("../../adapters/neuroscience/adult_worm.py"),
            )
        };
        let default_pack = install.join("packs").join(dirname);
        let directory = pack.unwrap_or(&default_pack);
        ensure!(
            directory.is_dir(),
            "Install the optional {dirname} edition using docs/NEUROSCIENCE.md"
        );
        let python = install.join("python/bin/python");
        ensure!(
            python.is_file(),
            "Set up the optional Python environment beside bin/ using docs/NEUROSCIENCE.md"
        );
        let status = std::process::Command::new(python)
            .args(["-I", "-c", PYTHON_LOADER, "pack_io", PACK_IO, script])
            .arg(directory)
            .args(&args[1..])
            .status()?;
        ensure!(status.success(), "{cmd} explorer exited with {status}");
        return Ok(true);
    }
    if args.first().is_some_and(|s| s == "fly") {
        fly(&args[1..], pack, "Field notes")?;
        return Ok(true);
    }
    if args.is_empty() && !json_output {
        return Ok(false);
    }
    let mut d = Desk::load(&pack.map(PathBuf::from).unwrap_or(pack_path()?))?;
    let parts = args.iter().map(String::as_str).collect::<Vec<_>>();
    let output = match parts.as_slice() {
        [] | ["info"] => {
            json!({"id":d.pack.id,"sha256":PACK_SHA,"neurons":d.pack.cells.len(),"directed_pairs":d.pack.edges.len(),"partner_contacts":d.pack.edges.iter().map(|e|e.2).sum::<u32>(),"cells":d.pack.cells.iter().map(|c|&c.name).collect::<Vec<_>>()})
        }
        ["inspect", name] => {
            let i = d.pack.index(name)?;
            json!({"name":d.pack.cells[i].name,"incoming":d.pack.partners(i,true),"outgoing":d.pack.partners(i,false),"units":"micrometre","paths":d.pack.cells[i].paths})
        }
        ["run", duration, rest @ ..] if rest.len() <= 3 => {
            if let Some(s) = rest.first() {
                d.settings.drive = s.to_string();
            }
            if let Some(s) = rest.get(1).filter(|s| **s != "-") {
                d.settings.silence = Some(s.to_string());
            }
            if let Some(s) = rest.get(2) {
                d.settings.extra = Some(s.to_string());
            }
            d.advance(duration.parse()?)?;
            d.record()
        }
        _ => bail!("Use neuro info, inspect NAME, or run MS [DRIVE [SILENCE|- [EXTRA]]]"),
    };
    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(true)
}
