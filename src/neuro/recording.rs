use super::*;
use crate::ui::Ink;
use crossterm::event::KeyCode as K;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Style,
    widgets::{
        Block, Borders, Paragraph,
        canvas::{Canvas, Line, Points},
    },
};
#[derive(Deserialize, Serialize)]
struct Cell {
    id: u32,
    electrode: String,
    xyz_um: [f64; 3],
}
#[derive(Deserialize, Serialize)]
struct Pair {
    id: u32,
    pre_cell_id: u32,
    post_cell_id: u32,
    has_synapse: Option<i32>,
    has_electrical: Option<i32>,
    synapse_type: Option<String>,
    psp_v: Option<f64>,
    latency_s: Option<f64>,
}
#[derive(Deserialize, Serialize)]
struct Wave {
    id: u32,
    pair: u32,
    holding_mv: f64,
    responses: usize,
    start_s: f64,
    mv: Vec<f64>,
}
#[derive(Deserialize, Serialize)]
struct Data {
    source_sha256: String,
    file_id: u32,
    version: String,
    species: String,
    experiment_id: u32,
    experiment: String,
    project: String,
    cells: Vec<Cell>,
    pairs: Vec<Pair>,
    traces: Vec<Wave>,
    classification: String,
}
pub struct Recording {
    data: Data,
    index: usize,
    yaw: f64,
    digest: String,
}
impl Recording {
    fn load(key: &str, dir: Option<&Path>) -> Result<Self> {
        let expected = match key {
            "mouse" => "38c309432ded136426c6ed6b5e3ffae04f05af0cd6cd7e2d45bb3f91def27735",
            "human" => "909a07b3cde9b0fa3ca2d3fa1305ae58e287849f27f98c8c997dee4a7ceddcfb",
            _ => bail!("Choose mouse or human multipatch recordings"),
        };
        let base = install_prefix()?.join("packs/synphys");
        let raw = read_limited(
            &dir.unwrap_or(&base).join(format!("{key}.json")),
            128 * 1024,
        )
        .context("Verify the local synphys edition using docs/NEUROSCIENCE.md")?;
        let digest = format!("{:x}", Sha256::digest(&raw));
        ensure!(digest == expected, "Unrecognized recording edition");
        Ok(Self {
            data: serde_json::from_slice(&raw)?,
            index: 0,
            yaw: 0.,
            digest,
        })
    }
    pub fn capture(&self) -> Value {
        let wave = &self.data.traces[self.index];
        json!({"origin":"recorded electrophysiology","source":"Allen Institute for Brain Science / Synaptic Physiology","source_url":"https://api.brain-map.org/api/v2/well_known_file_download/937779595","pack_sha256":self.digest,"recording":self.data,"selected_average":wave.id,"camera_yaw":self.yaw})
    }
}
pub fn open(a: &mut App, name: &str, dir: Option<&Path>) -> Result<()> {
    a.recording = Some(Recording::load(name, dir)?);
    a.screen = Screen::Recording;
    a.selected = 14;
    a.playing = false;
    a.research.linked_article = None;
    a.message.clear();
    Ok(())
}
pub fn info(name: &str, dir: Option<&Path>) -> Result<Value> {
    Ok(Recording::load(name, dir)?.capture())
}
pub fn key(a: &mut App, k: K) -> bool {
    if a.screen != Screen::Recording {
        return false;
    }
    let d = a.recording.as_mut().unwrap();
    let n = d.data.traces.len();
    match k {
        K::Down | K::Tab => d.index = (d.index + 1) % n,
        K::Up => d.index = (d.index + n - 1) % n,
        K::Left => d.yaw -= 0.15,
        K::Right => d.yaw += 0.15,
        _ => return false,
    }
    true
}
pub fn draw(f: &mut Frame, r: Rect, a: &App, p: Ink) {
    let d = a.recording.as_ref().unwrap();
    let data = &d.data;
    let wave = &data.traces[d.index];
    let pair = data.pairs.iter().find(|p| p.id == wave.pair).unwrap();
    let [top, plot] = Layout::vertical([Constraint::Percentage(50), Constraint::Min(4)]).areas(r);
    let [slice, side] =
        Layout::horizontal([Constraint::Percentage(55), Constraint::Min(10)]).areas(top);
    let project = |cell: &Cell| {
        let [x, y, z] = cell.xyz_um;
        (d.yaw.cos() * x + d.yaw.sin() * z, y)
    };
    let points = data.cells.iter().map(project).collect::<Vec<_>>();
    let bounds = |v: Vec<f64>| {
        let lo = v.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let pad = ((hi - lo) * 0.15).max(0.001);
        [lo - pad, hi + pad]
    };
    let block = |s: String| {
        Block::new()
            .borders(Borders::ALL)
            .title(s)
            .border_style(Style::new().fg(p.blue))
    };
    f.render_widget(
        Canvas::default()
            .block(block(format!(" {}  /  multipatch sites ", data.project)))
            .background_color(p.base)
            .x_bounds(bounds(points.iter().map(|q| q.0).collect()))
            .y_bounds(bounds(points.iter().map(|q| q.1).collect()))
            .paint(|ctx| {
                for link in data.pairs.iter().filter(|l| l.has_synapse == Some(1)) {
                    let pos = |id| project(data.cells.iter().find(|c| c.id == id).unwrap());
                    let (x1, y1) = pos(link.pre_cell_id);
                    let (x2, y2) = pos(link.post_cell_id);
                    ctx.draw(&Line {
                        x1,
                        y1,
                        x2,
                        y2,
                        color: if link.id == pair.id { p.accent } else { p.blue },
                    });
                }
                ctx.draw(&Points {
                    coords: &points,
                    color: p.text,
                });
            }),
        slice,
    );
    let id = |i| {
        data.cells
            .iter()
            .find(|c| c.id == i)
            .unwrap()
            .electrode
            .as_str()
    };
    f.render_widget(Paragraph::new(format!("Experiment {}\n{} cells · {} tested pairs\n{} confirmed chemical connections\n\nElectrode {} → {}\nPair {} · average {}\nHolding {} mV · {} responses",data.experiment,data.cells.len(),data.pairs.len(),data.pairs.iter().filter(|s|s.has_synapse==Some(1)).count(),id(pair.pre_cell_id),id(pair.post_cell_id),pair.id,wave.id,wave.holding_mv,wave.responses)).block(block(" RECORDING ".into())).style(Style::new().fg(p.text)),side);
    let n = wave.mv.len();
    let range = bounds(wave.mv.clone());
    f.render_widget(
        Canvas::default()
            .block(block(format!(
                " MEASURED MEAN PSP  /  {:.3} to {:.3} mV  /  samples 0–{} ",
                range[0],
                range[1],
                n - 1
            )))
            .background_color(p.base)
            .x_bounds([0., (n - 1) as f64])
            .y_bounds(range)
            .paint(|ctx| {
                for (i, v) in wave.mv.windows(2).enumerate() {
                    ctx.draw(&Line {
                        x1: i as f64,
                        y1: v[0],
                        x2: (i + 1) as f64,
                        y2: v[1],
                        color: p.accent,
                    });
                }
            }),
        plot,
    );
}
