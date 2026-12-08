//! One set of instrument strokes drives terminal pixels, PNG and schematic SVG.
use super::{circuit::Circuit, instruments, solver::Trace};
use font8x8::{BASIC_FONTS, UnicodeFonts};
use image::{DynamicImage, RgbaImage};
use std::fmt::Write;
use tiny_skia::{Paint, PathBuilder, Pixmap, Stroke, Transform};
type XY = (f32, f32);
pub const BG: u32 = 0x101816;
const GRID: u32 = 0x2a3932;
const MINOR: u32 = 0x1d2b25;
pub const INK: u32 = 0xdfdbc7;
const BRASS: u32 = 0xd2b883;
const DIM: u32 = 0x80948b;
const GREEN: u32 = 0xa5d2a0;
const BLUE: u32 = 0x8dbacd;
enum Mark {
    Path(Vec<XY>, u32, f32),
    Text(XY, String, u32, u8),
}
pub struct Plate {
    w: u32,
    h: u32,
    marks: Vec<Mark>,
}
impl Plate {
    pub fn new(w: u32, h: u32) -> Self {
        Self {
            w,
            h,
            marks: vec![],
        }
    }
    fn line(&mut self, a: XY, b: XY, c: u32) {
        self.path(vec![a, b], c, 1.)
    }
    fn path(&mut self, p: Vec<XY>, c: u32, width: f32) {
        self.marks.push(Mark::Path(p, c, width))
    }
    fn text(&mut self, x: f32, y: f32, s: impl Into<String>, c: u32, scale: u8) {
        self.marks.push(Mark::Text((x, y), s.into(), c, scale))
    }
    pub fn image(&self) -> DynamicImage {
        let mut px = Pixmap::new(self.w, self.h).unwrap();
        let rgb = |c: u32| [(c >> 16) as u8, (c >> 8) as u8, c as u8];
        let [r, g, b] = rgb(BG);
        px.fill(tiny_skia::Color::from_rgba8(r, g, b, 255));
        for m in &self.marks {
            match m {
                Mark::Path(points, c, width) => {
                    let mut path = PathBuilder::new();
                    if let Some(((x, y), rest)) = points.split_first() {
                        path.move_to(*x, *y);
                        for (x, y) in rest {
                            path.line_to(*x, *y)
                        }
                        if let Some(path) = path.finish() {
                            let mut pen = Paint::default();
                            let [r, g, b] = rgb(*c);
                            pen.set_color_rgba8(r, g, b, 255);
                            pen.anti_alias = true;
                            px.stroke_path(
                                &path,
                                &pen,
                                &Stroke {
                                    width: *width,
                                    ..Default::default()
                                },
                                Transform::identity(),
                                None,
                            )
                        }
                    }
                }
                Mark::Text((x, y), s, c, scale) => {
                    let color = rgb(*c);
                    let scale = i32::from(*scale);
                    for (i, ch) in s.chars().enumerate() {
                        let Some(glyph) = BASIC_FONTS.get(ch) else {
                            continue;
                        };
                        for (j, row) in glyph.iter().enumerate() {
                            for bit in 0..8 {
                                if row & (1 << bit) == 0 {
                                    continue;
                                }
                                for dy in 0..scale {
                                    for dx in 0..scale {
                                        let xx = *x as i32 + (i as i32 * 8 + bit) * scale + dx;
                                        let yy = *y as i32 + j as i32 * scale + dy;
                                        if (0..self.w as i32).contains(&xx)
                                            && (0..self.h as i32).contains(&yy)
                                        {
                                            let at =
                                                (yy as usize * self.w as usize + xx as usize) * 4;
                                            px.data_mut()[at..at + 3].copy_from_slice(&color)
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        DynamicImage::ImageRgba8(RgbaImage::from_raw(self.w, self.h, px.take()).unwrap())
    }
    pub fn svg(&self) -> String {
        let mut s = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\"><rect width=\"100%\" height=\"100%\" fill=\"#{BG:06x}\"/>\n",
            self.w, self.h
        );
        for m in &self.marks {
            match m {
                Mark::Path(p, c, w) => {
                    let points = p
                        .iter()
                        .map(|(x, y)| format!("{x:.2},{y:.2}"))
                        .collect::<Vec<_>>()
                        .join(" ");
                    let _ = writeln!(
                        s,
                        "<polyline points=\"{points}\" fill=\"none\" stroke=\"#{c:06x}\" stroke-width=\"{w}\"/>"
                    );
                }
                Mark::Text((x, y), t, c, k) => {
                    let t = t
                        .replace('&', "&amp;")
                        .replace('<', "&lt;")
                        .replace('>', "&gt;");
                    let _ = writeln!(
                        s,
                        "<text x=\"{x}\" y=\"{}\" font-family=\"monospace\" font-size=\"{}\" fill=\"#{c:06x}\">{t}</text>",
                        y + 8. * f32::from(*k),
                        10 * u16::from(*k)
                    );
                }
            }
        }
        s + "</svg>\n"
    }
}
#[derive(Clone, Copy)]
pub struct Camera {
    pub zoom: f32,
    pub center: XY,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            zoom: 1.,
            center: (0., 0.),
        }
    }
}
impl Camera {
    fn unit(self, w: u32, h: u32) -> f32 {
        (w as f32 / 16.).min(h as f32 / 10.) * self.zoom
    }
    fn xunit(self, w: u32, h: u32) -> f32 {
        self.unit(w, h).max(w as f32 * self.zoom / 18.)
    }
    pub fn screen(self, w: u32, h: u32, x: i16, y: i16) -> XY {
        let u = self.unit(w, h);
        (
            w as f32 * 0.5 + (x as f32 - self.center.0) * self.xunit(w, h),
            h as f32 * 0.5 - (y as f32 - self.center.1) * u,
        )
    }
    pub fn grid(self, w: u32, h: u32, x: f32, y: f32) -> (i16, i16) {
        let u = self.unit(w, h);
        (
            ((x - w as f32 * 0.5) / self.xunit(w, h) + self.center.0)
                .round()
                .clamp(-100., 100.) as i16,
            ((h as f32 * 0.5 - y) / u + self.center.1)
                .round()
                .clamp(-100., 100.) as i16,
        )
    }
}
fn label(v: f64) -> String {
    for (factor, unit) in [
        (1e9, "G"),
        (1e6, "M"),
        (1e3, "k"),
        (1., ""),
        (1e-3, "m"),
        (1e-6, "u"),
        (1e-9, "n"),
        (1e-12, "p"),
    ] {
        if v.abs() >= factor {
            return format!(
                "{}{}",
                format!("{:.3}", v / factor)
                    .trim_end_matches('0')
                    .trim_end_matches('.'),
                unit
            );
        }
    }
    "0".into()
}
struct Symbol {
    a: XY,
    b: XY,
    terminal_b: XY,
    mid: XY,
    perp: XY,
    offset: f32,
    dist: f32,
    ux: f32,
    uy: f32,
}
fn symbol(c: &Circuit, index: usize, cam: Camera, w: u32, h: u32) -> Symbol {
    let part = &c.parts[index];
    let norm = cam.unit(w, h);
    let a = &c.nodes[c.node(&part.a).unwrap()];
    let b = &c.nodes[c.node(&part.b).unwrap()];
    let a = cam.screen(w, h, a.x, a.y);
    let b = cam.screen(w, h, b.x, b.y);
    let terminal_b = b;
    let b = if a.1 != b.1 { (a.0, b.1) } else { b };
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let dist = dx.hypot(dy).max(1.);
    let (ux, uy) = (dx / dist, dy / dist);
    let perp = (-uy, ux);
    let similar = c.parts[..index]
        .iter()
        .filter(|v| v.a == part.a && v.b == part.b || v.a == part.b && v.b == part.a)
        .count();
    let offset = similar as f32 * norm * 1.3;
    let mid = (
        (a.0 + b.0) / 2. + perp.0 * offset,
        (a.1 + b.1) / 2. + perp.1 * offset,
    );
    Symbol {
        a,
        b,
        terminal_b,
        mid,
        perp,
        offset,
        dist,
        ux,
        uy,
    }
}
pub fn pick(c: &Circuit, cam: Camera, w: u32, h: u32, point: XY) -> Option<String> {
    let limit = cam.unit(w, h) * 0.90;
    c.parts
        .iter()
        .enumerate()
        .filter_map(|(i, p)| {
            let mid = symbol(c, i, cam, w, h).mid;
            let d = (point.0 - mid.0).hypot(point.1 - mid.1);
            (d <= limit).then_some((d, &p.id))
        })
        .min_by(|x, y| x.0.total_cmp(&y.0))
        .map(|(_, id)| id.clone())
}
pub fn sheet(
    c: &Circuit,
    w: u32,
    h: u32,
    cam: Camera,
    selected: &str,
    pending: Option<&str>,
) -> Plate {
    let mut p = Plate::new(w, h);
    let norm = cam.unit(w, h);
    let (ox, oy) = cam.screen(w, h, 0, 0);
    let xunit = cam.xunit(w, h);
    let mut x = ox.rem_euclid(xunit);
    while x < w as f32 {
        let mut y = oy.rem_euclid(norm);
        while y < h as f32 {
            p.line((x - 1., y), (x + 1., y), GRID);
            y += norm
        }
        x += xunit
    }
    for (index, part) in c.parts.iter().enumerate() {
        let Symbol {
            a,
            b,
            terminal_b,
            mid,
            perp,
            offset,
            dist,
            ux,
            uy,
        } = symbol(c, index, cam, w, h);
        let xy = |t: f32, v: f32| (mid.0 + ux * t + perp.0 * v, mid.1 + uy * t + perp.1 * v);
        let size = (norm * 0.59).min(dist * 0.29).clamp(3., 30.);
        let stroke = if part.id == selected { BRASS } else { INK };
        let first = xy(-size, 0.);
        let end = xy(size, 0.);
        p.path(
            vec![a, (a.0 + perp.0 * offset, a.1 + perp.1 * offset), first],
            DIM,
            1.8,
        );
        p.path(
            vec![
                end,
                (b.0 + perp.0 * offset, b.1 + perp.1 * offset),
                b,
                terminal_b,
            ],
            DIM,
            1.8,
        );
        let mut partline = |pts: Vec<(f32, f32)>| {
            p.path(
                pts.into_iter()
                    .map(|(x, y)| xy(x * size, y * size))
                    .collect(),
                stroke,
                2.4,
            )
        };
        match part.kind() {
            'R' => {
                let mut ps = vec![(-1., 0.)];
                for i in 0..7 {
                    ps.push((
                        -0.78 + i as f32 * 0.26,
                        if i % 2 == 0 { -0.28 } else { 0.28 },
                    ))
                }
                ps.push((1., 0.));
                partline(ps)
            }
            'C' => {
                for v in [-0.16, 0.16] {
                    partline(vec![(v, -0.54), (v, 0.54)]);
                    partline(vec![(v, 0.), (v.signum(), 0.)])
                }
            }
            'L' => partline(
                (0..49)
                    .map(|i| {
                        (
                            -1. + i as f32 / 24.,
                            -0.48 * (i as f32 * std::f32::consts::PI / 12.).sin().abs(),
                        )
                    })
                    .collect(),
            ),
            'V' | 'I' => {
                partline(
                    (0..=40)
                        .map(|i| {
                            let t = i as f32 * std::f32::consts::TAU / 40.;
                            (t.cos(), t.sin())
                        })
                        .collect(),
                );
                if part.kind() == 'V' {
                    partline(vec![(-0.52, -0.18), (-0.52, 0.18)]);
                    partline(vec![(-0.7, 0.), (-0.34, 0.)]);
                    partline(vec![(0.52, -0.18), (0.52, 0.18)])
                } else {
                    partline(vec![(-0.6, 0.), (0.6, 0.), (0.22, -0.25)]);
                    partline(vec![(0.6, 0.), (0.22, 0.25)])
                }
            }
            'D' => {
                partline(vec![
                    (-1., 0.),
                    (-0.45, 0.),
                    (-0.45, -0.52),
                    (0.42, 0.),
                    (-0.45, 0.52),
                    (-0.45, 0.),
                ]);
                partline(vec![(0.42, -0.52), (0.42, 0.52)]);
                partline(vec![(0.42, 0.), (1., 0.)])
            }
            'O' => {
                partline(vec![
                    (-1., 0.),
                    (-0.5, 0.),
                    (-0.5, -0.7),
                    (0.7, 0.),
                    (-0.5, 0.7),
                    (-0.5, 0.),
                ]);
                partline(vec![(0.7, 0.), (1., 0.)]);
                for (id, v, sign) in [
                    (part.control.as_ref().unwrap(), -0.38, "+"),
                    (part.minus.as_ref().unwrap(), 0.38, "-"),
                ] {
                    let n = &c.nodes[c.node(id).unwrap()];
                    let at = xy(-size * 0.45, size * v);
                    p.line(at, cam.screen(w, h, n.x, n.y), BLUE);
                    p.text(at.0, at.1, sign, INK, 1)
                }
            }
            'M' => {
                partline(vec![
                    (-1., 0.),
                    (-0.65, 0.),
                    (-0.65, -0.33),
                    (0.65, -0.33),
                    (0.65, 0.),
                    (1., 0.),
                ]);
                partline(vec![(-0.65, -0.62), (0.65, -0.62)]);
                let g = &c.nodes[c.node(part.control.as_ref().unwrap()).unwrap()];
                p.line(xy(0., -size * 0.62), cam.screen(w, h, g.x, g.y), BLUE)
            }
            _ => partline(vec![(-1., 0.), (1., 0.)]),
        }
        let u = match part.kind() {
            'R' => "Ohm",
            'L' => "H",
            'C' => "F",
            'I' => "A",
            'W' => "",
            _ => "V",
        };
        let text = format!("{}  {}{}", part.id, label(part.value), u);
        let k = if w >= 780 && h >= 160 { 2 } else { 1 };
        let y = mid.1 - size * 0.58 - 9. * f32::from(k);
        p.text(
            mid.0
                + if uy.abs() > 0.4 {
                    size + 3.
                } else {
                    -(text.len() as f32) * 4. * f32::from(k)
                },
            y,
            text,
            stroke,
            k,
        );
    }
    for n in &c.nodes {
        let (x, y) = cam.screen(w, h, n.x, n.y);
        let col = if pending == Some(&n.id) { GREEN } else { BRASS };
        p.path(vec![(x - 3., y), (x + 3., y)], col, 5.);
        if n.id == "0" {
            for i in 0..3 {
                let sy = y + 6. + i as f32 * 3.;
                let length = 9. - i as f32 * 3.;
                p.line((x - length, sy), (x + length, sy), BRASS)
            }
        }
        p.text(x + 6., y + 5., &n.id, col, 1)
    }
    p
}
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Scope {
    pub cursor: usize,
    #[serde(default)]
    pub cursor_b: Option<usize>,
    pub gain: f64,
    pub zoom: f64,
    pub pan: f64,
    pub trigger: Option<f64>,
    pub rising: bool,
}
impl Default for Scope {
    fn default() -> Self {
        Self {
            cursor: 64,
            cursor_b: None,
            gain: 1.,
            zoom: 1.,
            pan: 0.,
            trigger: None,
            rising: true,
        }
    }
}
pub fn scope(t: &Trace, settings: Scope, w: u32, h: u32) -> Plate {
    let mut p = Plate::new(w, h);
    let (width, height) = (w as f32, h as f32);
    let left = 48.;
    let right = width - 15.;
    let top = 18.;
    let bottom = height - 21.;
    let full = t.time_s.last().copied().unwrap_or(1.);

    let view = full / settings.zoom;
    let trigger = settings.trigger.and_then(|lv| {
        instruments::edges(t, &t.input_v, lv, settings.rising)
            .first()
            .copied()
    });
    let start = (trigger.unwrap_or(0.) + settings.pan * full).clamp(0., (full - view).max(0.));
    let max = t
        .input_v
        .iter()
        .chain(&t.output_v)
        .map(|v| v.abs())
        .fold(0.001, f64::max)
        * 1.12
        / settings.gain;
    let xx = |v: f64| left + ((v - start) / view) as f32 * (right - left);
    let yy = |v: f64| (top + bottom) * 0.5 - (v / max) as f32 * (bottom - top) * 0.5;
    for i in 0..=50 {
        let x = left + (right - left) * i as f32 / 50.;
        p.line((x, top), (x, bottom), if i % 5 == 0 { GRID } else { MINOR })
    }
    for j in 0..=32 {
        let y = top + (bottom - top) * j as f32 / 32.;
        p.line((left, y), (right, y), if j % 4 == 0 { GRID } else { MINOR })
    }
    p.line((left, yy(0.)), (right, yy(0.)), DIM);
    for j in [0., 0.5, 1.] {
        p.text(
            1.,
            top + (bottom - top) * j - 3.,
            format!("{:.2}", max * (1. - 2. * f64::from(j))),
            DIM,
            1,
        )
    }
    for (src, col) in [(&t.input_v, BRASS), (&t.output_v, GREEN)] {
        let pts = t
            .time_s
            .iter()
            .zip(src)
            .filter(|(t, _)| **t >= start && **t <= start + view)
            .map(|(&t, &v)| (xx(t), yy(v).clamp(top, bottom)))
            .collect();
        p.path(pts, col, 2.3)
    }
    let k = settings.cursor.min(t.time_s.len() - 1);
    let x = xx(t.time_s[k]);
    if (left..=right).contains(&x) {
        p.line((x, top), (x, bottom), BLUE);
        p.text(x + 4., top + 2., "A", BLUE, 1)
    }
    if let Some(b) = settings.cursor_b {
        let bx = xx(t.time_s[b.min(t.time_s.len() - 1)]);
        if (left..=right).contains(&bx) {
            p.line((bx, top), (bx, bottom), BRASS);
            p.text(bx + 4., top + 2., "B", BRASS, 1);
        }
    }
    if let Some(level) = settings.trigger {
        let y = yy(level);
        if y >= top && y <= bottom {
            p.path(
                vec![
                    (left, y),
                    (left - 6., y - 4.),
                    (left - 6., y + 4.),
                    (left, y),
                ],
                BRASS,
                1.5,
            )
        }
    }
    p.text(left, 2., "CH1  DRIVE", BRASS, 1);
    p.text(left + 100., 2., "CH2  PROBE", GREEN, 1);
    p.text(left, bottom + 6., format!("{:.3} ms", start * 1e3), DIM, 1);
    p.text(
        (right - 170.).max(left + 72.),
        bottom + 6.,
        format!("{:.3} ms/div  {:.2} V/div", view * 100., max / 4.),
        DIM,
        1,
    );
    if settings.trigger.is_some() && trigger.is_none() {
        p.text(left + 2., top + 3., "NO CROSSING", BRASS, 1)
    }

    p
}
