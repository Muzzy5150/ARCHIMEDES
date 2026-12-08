use super::*;
use crate::ui::Ink;
use crossterm::event::{KeyCode as K, MouseButton, MouseEvent, MouseEventKind};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    widgets::{
        Block, Borders, Paragraph, Wrap,
        canvas::{Canvas, Line, Points},
    },
};
use ratatui_image::{Image, Resize};
use tiny_skia::{Paint, PathBuilder, Pixmap, Stroke, Transform};
pub(super) type CacheKey = (usize, u64, u64, u64, Rect, Color);
fn panel(title: &str, p: Ink) -> Block<'_> {
    Block::new()
        .borders(Borders::ALL)
        .title(format!(" {title} "))
        .border_style(Style::new().fg(p.blue))
}
impl Desk {
    fn project(&self, q: [f64; 3], w: f64, h: f64) -> [f64; 3] {
        let [x, y, z] = std::array::from_fn(|i| q[i] - self.center[i]);
        let (s, c) = self.yaw.sin_cos();
        let (u, v) = self.pitch.sin_cos();
        let a = c * x + s * z;
        let b = -s * x + c * z;
        let scale = self.zoom * w.min(h) / (2. * self.radius);
        [
            w / 2. + a * scale,
            h / 2. - (v * y - u * b) * scale,
            u * y + v * b,
        ]
    }
    fn segments(&self, w: f64, h: f64) -> Vec<(usize, [f64; 3], [f64; 3])> {
        let mut seg = vec![];
        for (i, c) in self.pack.cells.iter().enumerate() {
            for path in &c.paths {
                for pair in path.windows(2) {
                    seg.push((i, self.project(pair[0], w, h), self.project(pair[1], w, h)));
                }
            }
        }
        seg.sort_by(|a, b| {
            (a.0 == self.selected)
                .cmp(&(b.0 == self.selected))
                .then_with(|| (a.1[2] + a.2[2]).total_cmp(&(b.1[2] + b.2[2])))
        });
        seg
    }
    fn colors(&self, p: Ink) -> Vec<Color> {
        (0..self.pack.cells.len())
            .map(|i| {
                if i == self.selected {
                    p.accent
                } else if self
                    .pack
                    .edges
                    .iter()
                    .any(|e| e.0 == self.selected && e.1 == i)
                {
                    p.blue
                } else {
                    p.muted
                }
            })
            .collect()
    }
}
fn rgb(c: Color) -> (u8, u8, u8) {
    if let Color::Rgb(r, g, b) = c {
        (r, g, b)
    } else {
        (190, 190, 180)
    }
}
fn anatomy(f: &mut Frame, a: &mut App, r: Rect, p: Ink) {
    let d = a.neuro.as_mut().unwrap();
    d.viewport = r;
    if r.width < 2 || r.height < 2 {
        return;
    }
    let colors = d.colors(p);
    if let Some(picker) = a.cad_renderer.picker.as_ref() {
        let key = (
            d.selected,
            d.yaw.to_bits(),
            d.pitch.to_bits(),
            d.zoom.to_bits(),
            r,
            p.base,
        );
        if d.cache_key != Some(key) {
            let cell = picker.font_size();
            let w = f64::from(cell.width) * f64::from(r.width);
            let h = f64::from(cell.height) * f64::from(r.height);
            let scale = (650000. / (w * h).max(1.)).sqrt().min(1.);
            let w = (w * scale).max(1.) as u32;
            let h = (h * scale).max(1.) as u32;
            if let Some(mut map) = Pixmap::new(w, h) {
                let (r0, g, b) = rgb(p.base);
                map.fill(tiny_skia::Color::from_rgba8(r0, g, b, 255));
                for (i, a, b) in d.segments(w as f64, h as f64) {
                    let (r, g, blue) = rgb(colors[i]);
                    let mut paint = Paint::default();
                    let intensity = if i == d.selected {
                        1.
                    } else {
                        (0.64 + (a[2] + b[2]) / (6. * d.radius)).clamp(0.32, 0.95)
                    };
                    paint.set_color_rgba8(r, g, blue, (255. * intensity) as u8);
                    paint.anti_alias = true;
                    let mut path = PathBuilder::new();
                    path.move_to(a[0] as f32, a[1] as f32);
                    path.line_to(b[0] as f32, b[1] as f32);
                    if let Some(path) = path.finish() {
                        map.stroke_path(
                            &path,
                            &paint,
                            &Stroke {
                                width: if i == d.selected { 3.0 } else { 1.4 },
                                line_cap: tiny_skia::LineCap::Round,
                                ..Default::default()
                            },
                            Transform::identity(),
                            None,
                        );
                    }
                }
                let img = image::RgbaImage::from_raw(w, h, map.take()).unwrap();
                d.cache = picker
                    .new_protocol(
                        image::DynamicImage::ImageRgba8(img),
                        r.as_size(),
                        Resize::Scale(None),
                    )
                    .ok();
                d.cache_key = Some(key);
            }
        }
        if let Some(image) = &d.cache {
            f.render_widget(Image::new(image), r);
            return;
        }
    }
    let w = f64::from(r.width);
    let h = f64::from(r.height) * 2.;
    f.render_widget(
        Canvas::default()
            .background_color(p.base)
            .x_bounds([0., w])
            .y_bounds([0., h])
            .paint(|ctx| {
                for (i, a, b) in d.segments(w, h) {
                    ctx.draw(&Line {
                        x1: a[0],
                        y1: h - a[1],
                        x2: b[0],
                        y2: h - b[1],
                        color: colors[i],
                    });
                }
            }),
        r,
    )
}
pub fn draw(f: &mut Frame, r: Rect, a: &mut App, p: Ink) {
    let [top, graphs] = Layout::vertical([Constraint::Percentage(69), Constraint::Min(3)]).areas(r);
    let [brain, side] =
        Layout::horizontal([Constraint::Percentage(64), Constraint::Min(15)]).areas(top);
    let b = panel("C. ELEGANS  /  HEAD NEUROPIL  •  EM", p);
    let inner = b.inner(brain);
    f.render_widget(b, brain);
    anatomy(f, a, inner, p);
    let d = a.neuro.as_ref().unwrap();
    let i = d.selected;
    let partners = |incoming| {
        let pairs = d.pack.partners(i, incoming);
        if pairs.is_empty() {
            return "None within this subset".to_owned();
        }
        pairs
            .iter()
            .map(|(s, w)| format!("{s} {w}"))
            .collect::<Vec<_>>()
            .join("   ")
    };
    let txt = format!(
        "{}    {}/24\nDataset 8 · adult hermaphrodite\n\nIncoming contacts\n{}\n\nOutgoing contacts\n{}\n\nDrive {}   Extra {}   Silenced {}\nTrial {} ms   Spikes {} / {}",
        d.pack.cells[i].name,
        i + 1,
        partners(true),
        partners(false),
        d.settings.drive,
        d.settings.extra.as_deref().unwrap_or("—"),
        d.settings.silence.as_deref().unwrap_or("—"),
        d.t,
        d.base.counts[i],
        d.trial.counts[i]
    );
    f.render_widget(
        Paragraph::new(txt)
            .block(panel("NEURON", p))
            .style(Style::new().fg(p.text))
            .wrap(Wrap { trim: true }),
        side,
    );
    let [volts, raster] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Min(10)]).areas(graphs);
    let n = d.trial.history.len();
    let span = HISTORY as f64;
    let start = d.t.saturating_sub(n);
    f.render_widget(
        Canvas::default()
            .block(panel(
                &format!(
                    "{}  ·  mV  [−65, −50]  /  {}–{} ms",
                    d.pack.cells[i].name,
                    start,
                    start + HISTORY
                ),
                p,
            ))
            .background_color(p.base)
            .x_bounds([0., span])
            .y_bounds([REST - 1., THRESHOLD + 1.])
            .paint(|ctx| {
                for (trace, color) in [(&d.base, p.blue), (&d.trial, p.accent)] {
                    for k in 1..n {
                        ctx.draw(&Line {
                            x1: (k - 1) as f64,
                            y1: trace.history[k - 1].0[i],
                            x2: k as f64,
                            y2: trace.history[k].0[i],
                            color,
                        });
                    }
                }
            }),
        volts,
    );
    f.render_widget(
        Canvas::default()
            .block(panel("SPIKES  /  24 cells  ·  modified trial", p))
            .background_color(p.base)
            .x_bounds([0., span])
            .y_bounds([-1., 24.])
            .paint(|ctx| {
                let pts = d
                    .trial
                    .history
                    .iter()
                    .enumerate()
                    .flat_map(|(k, (_, s))| {
                        s.iter()
                            .enumerate()
                            .filter(|e| *e.1)
                            .map(move |(i, _)| (k as f64, i as f64))
                    })
                    .collect::<Vec<_>>();
                ctx.draw(&Points {
                    coords: &pts,
                    color: p.accent,
                });
            }),
        raster,
    );
}
pub fn key(a: &mut App, k: K) -> Result<bool> {
    if a.screen != Screen::Neuro {
        return Ok(false);
    }
    let d = a.neuro.as_mut().unwrap();
    let n = d.pack.cells.len();
    let name = d.pack.cells[d.selected].name.clone();
    match k {
        K::Char('f') => {
            a.open_fly = true;
            a.playing = false;
        }
        K::Up => d.selected = (d.selected + n - 1) % n,
        K::Down | K::Tab => d.selected = (d.selected + 1) % n,
        K::Left => d.yaw -= 0.18,
        K::Right => d.yaw += 0.18,
        K::Char('[') => d.pitch -= 0.16,
        K::Char(']') => d.pitch += 0.16,
        K::Char('+') | K::Char('=') => d.zoom = (d.zoom * 1.15).min(5.),
        K::Char('-') => d.zoom = (d.zoom / 1.15).max(0.3),
        K::Char(' ') => a.playing = !a.playing && d.t < LIMIT,
        K::Char('.') => d.advance(1.min(LIMIT - d.t))?,
        K::Char('r') => {
            d.reset();
            a.playing = false;
        }
        K::Char('s') | K::Char('x') | K::Char('d') => {
            if k == K::Char('d') {
                d.settings.drive = name;
            } else {
                let param = if k == K::Char('s') {
                    &mut d.settings.extra
                } else {
                    &mut d.settings.silence
                };
                *param = if param.as_ref() == Some(&name) {
                    None
                } else {
                    Some(name)
                };
            }
            d.replay(d.t)?;
            a.message = "Recomputed paired trials from identical initial conditions".into();
        }
        _ => return Ok(false),
    };
    Ok(true)
}
pub fn mouse(a: &mut App, m: MouseEvent) {
    let d = a.neuro.as_mut().unwrap();
    let r = d.viewport;
    if !r.contains((m.column, m.row).into()) {
        return;
    }
    match m.kind {
        MouseEventKind::ScrollUp => d.zoom = (d.zoom * 1.1).min(5.),
        MouseEventKind::ScrollDown => d.zoom = (d.zoom / 1.1).max(0.3),
        MouseEventKind::Down(MouseButton::Left) => {
            let (cw, ch) = a
                .cad_renderer
                .picker
                .as_ref()
                .map(|p| {
                    let f = p.font_size();
                    (f64::from(f.width), f64::from(f.height))
                })
                .unwrap_or((1., 2.));
            let (w, h) = (f64::from(r.width) * cw, f64::from(r.height) * ch);
            let x = (f64::from(m.column - r.x) + 0.5) * cw;
            let y = (f64::from(m.row - r.y) + 0.5) * ch;
            let mut nearest = (cw.max(ch).powi(2), d.selected);
            for (i, a, b) in d.segments(w, h) {
                let dx = b[0] - a[0];
                let dy = b[1] - a[1];
                let t = (((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy).max(1e-15))
                    .clamp(0., 1.);
                let dist = (x - a[0] - t * dx).powi(2) + (y - a[1] - t * dy).powi(2);
                if dist < nearest.0 {
                    nearest = (dist, i)
                }
            }
            d.selected = nearest.1;
        }
        _ => {}
    }
}
