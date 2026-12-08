use super::{
    model::*,
    query::{Linear, lines},
    studio::Studio,
};
use crate::{geometry::Point, ui::Ink};
use font8x8::{BASIC_FONTS, UnicodeFonts};
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Paragraph, Wrap},
};
use ratatui_image::{Image, Resize, picker::Picker, protocol::Protocol};
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Stroke, StrokeDash, Transform};
#[derive(Default)]
pub struct Renderer {
    pub picker: Option<Picker>,
    cache: Option<Protocol>,
    key: String,
}
fn rgb(c: Color) -> [u8; 3] {
    match c {
        Color::Rgb(r, g, b) => [r, g, b],
        _ => [200; 3],
    }
}
struct Sheet<'a> {
    pix: Pixmap,
    studio: &'a Studio,
    lo: Point,
    hi: Point,
    sx: f64,
    sy: f64,
    background: [u8; 3],
}
impl<'a> Sheet<'a> {
    fn pixel(&self, p: Point) -> Point {
        let r = self.studio.canvas;
        let cell = self.studio.tab().camera.screen(
            p,
            r.width.into(),
            r.height.into(),
            self.studio.aspect(),
        );
        Point(
            cell.0 * self.pix.width() as f64 / r.width as f64,
            cell.1 * self.pix.height() as f64 / r.height as f64,
        )
    }
    fn pen(c: [u8; 3]) -> Paint<'static> {
        let mut p = Paint::default();
        p.set_color_rgba8(c[0], c[1], c[2], 255);
        p.anti_alias = true;
        p
    }
    fn strokes(
        &mut self,
        paths: impl IntoIterator<Item = Linear>,
        color: [u8; 3],
        width: f32,
        dashed: bool,
    ) {
        let mut path = PathBuilder::new();
        for l in paths {
            if let Some((a, b)) = l.clip(self.lo, self.hi) {
                let (a, b) = (self.pixel(a), self.pixel(b));
                path.move_to(a.0 as f32, a.1 as f32);
                path.line_to(b.0 as f32, b.1 as f32);
            }
        }
        if let Some(path) = path.finish() {
            let stroke = Stroke {
                width,
                dash: if dashed {
                    StrokeDash::new(vec![6. * width, 4. * width], 0.)
                } else {
                    None
                },
                ..Default::default()
            };
            self.pix.stroke_path(
                &path,
                &Self::pen(color),
                &stroke,
                Transform::identity(),
                None,
            )
        }
    }
    fn label(&mut self, a: Point, h: f64, angle: f64, s: &str, col: [u8; 3]) {
        let size = h * self.sy / 8.;
        if size < 0.35 {
            return;
        }
        let base = self.pixel(a);
        let rad = -angle.to_radians();
        let mut pb = PathBuilder::new();
        for (i, c) in s.chars().take(160).enumerate() {
            let Some(glyph) = BASIC_FONTS.get(c).or_else(|| BASIC_FONTS.get('?')) else {
                continue;
            };
            for (row, bits) in glyph.into_iter().enumerate() {
                for x in 0..8 {
                    if bits & (1 << x) == 0 {
                        continue;
                    }
                    let pos = Point(i as f64 * 8. + x as f64, row as f64 - 8.);
                    for (j, off) in [Point(0., 0.), Point(1., 0.), Point(1., 1.), Point(0., 1.)]
                        .into_iter()
                        .enumerate()
                    {
                        let local = pos.plus(off);
                        let q = base.plus(Point(local.0 * 0.7, local.1).times(size).rotate(rad));
                        if j == 0 {
                            pb.move_to(q.0 as f32, q.1 as f32)
                        } else {
                            pb.line_to(q.0 as f32, q.1 as f32)
                        }
                    }
                    pb.close()
                }
            }
        }
        if let Some(p) = pb.finish() {
            self.pix.fill_path(
                &p,
                &Self::pen(col),
                FillRule::Winding,
                Transform::identity(),
                None,
            )
        }
    }
    fn shape(&mut self, s: &Shape, col: [u8; 3], w: f32, dashed: bool) {
        let (l, h) = s.bounds();
        if !matches!(s, Shape::Ray(..) | Shape::Xline(..))
            && (l.0 > self.hi.0 || h.0 < self.lo.0 || l.1 > self.hi.1 || h.1 < self.lo.1)
        {
            return;
        }
        match s {
            Shape::Point(p) => {
                let r = 3. / self.sx;
                self.strokes(
                    [
                        Linear::segment(p.minus(Point(r, 0.)), p.plus(Point(r, 0.))),
                        Linear::segment(p.minus(Point(0., r)), p.plus(Point(0., r))),
                    ],
                    col,
                    w,
                    false,
                )
            }
            Shape::Circle(..) | Shape::Arc(..) | Shape::Ellipse(..) => {
                let diameter = (h.0 - l.0).max(h.1 - l.1) * self.sx;
                let n = (diameter.sqrt() * 5.).clamp(16., 1024.) as usize;
                self.strokes(
                    s.paths(n)[0]
                        .windows(2)
                        .map(|w| Linear::segment(w[0], w[1])),
                    col,
                    w,
                    dashed,
                )
            }
            Shape::Text(p, h, t, text) => self.label(*p, *h, *t, text, col),
            Shape::Dimension(a, b, d) => {
                self.strokes(lines(s), col, w, dashed);
                let (x, y) = dim_points(*a, *b, *d);
                let mut angle = b.minus(*a).angle().to_degrees();
                if angle > 90. || angle < -90. {
                    angle += 180.
                }
                let h = (a.dist(*b) * 0.055).max(9. / self.sy);
                self.label(
                    x.plus(y).times(0.5).plus(Point(0., 2. / self.sy)),
                    h,
                    angle,
                    &format!("{:.*}", self.studio.tab().d.precision, a.dist(*b)),
                    col,
                )
            }
            _ => self.strokes(lines(s), col, w, dashed),
        }
    }
    fn grid(&mut self, blue: [u8; 3]) {
        let st = self.studio;
        let origin = st.tab().d.origin;
        let (mut step, mut major) = (st.grid, 5);
        while step * self.sx < 9. {
            step *= 5.;
            major = 5
        }
        let color = |v: f64| {
            std::array::from_fn(|i| {
                ((1. - v) * self.background[i] as f64 + v * blue[i] as f64) as u8
            })
        };
        let (minor, bold, axis) = (color(0.12), color(0.25), color(0.57));
        let mut small = vec![];
        let mut big = vec![];
        if st.show_grid {
            for dir in 0..2 {
                let (a, b, o) = if dir == 0 {
                    (self.lo.0, self.hi.0, origin.0)
                } else {
                    (self.lo.1, self.hi.1, origin.1)
                };
                let first = ((a - o) / step).ceil();
                let n = ((b - a) / step).ceil().min(2048.) as usize + 1;
                for i in 0..n {
                    let k = first + i as f64;
                    let v = o + k * step;
                    let line = if dir == 0 {
                        Linear::segment(Point(v, self.lo.1), Point(v, self.hi.1))
                    } else {
                        Linear::segment(Point(self.lo.0, v), Point(self.hi.0, v))
                    };
                    if (k as i64) % major == 0 {
                        big.push(line)
                    } else {
                        small.push(line)
                    }
                }
            }
        }
        self.strokes(small, minor, 0.8, false);
        self.strokes(big, bold, 1., false);
        self.strokes(
            [
                Linear::segment(Point(origin.0, self.lo.1), Point(origin.0, self.hi.1)),
                Linear::segment(Point(self.lo.0, origin.1), Point(self.hi.0, origin.1)),
            ],
            axis,
            1.,
            false,
        );
    }
}
pub(super) fn raster(st: &Studio, w: u32, h: u32, p: Ink) -> Option<Pixmap> {
    let r = st.canvas;
    let camera = st.tab().camera;
    let a = st.aspect();
    let lo = camera.world(0., r.height.into(), r.width.into(), r.height.into(), a);
    let hi = camera.world(r.width.into(), 0., r.width.into(), r.height.into(), a);
    if hi.0 <= lo.0 || hi.1 <= lo.1 {
        return None;
    }
    let bg = rgb(p.base);
    let mut sh = Sheet {
        pix: Pixmap::new(w, h)?,
        studio: st,
        lo,
        hi,
        sx: w as f64 / (hi.0 - lo.0),
        sy: h as f64 / (hi.1 - lo.1),
        background: bg,
    };
    sh.pix
        .fill(tiny_skia::Color::from_rgba8(bg[0], bg[1], bg[2], 255));
    sh.grid(rgb(p.blue));
    let t = st.tab();
    for e in &t.d.entities {
        let l = t.d.layer(&e.layer);
        if !l.visible {
            continue;
        }
        let sel = t.selected.contains(&e.id);
        let col = if sel {
            rgb(p.accent)
        } else if l.color == [231, 223, 201] {
            rgb(p.text)
        } else {
            l.color
        };
        sh.shape(
            &e.shape,
            col,
            (if sel { 2. } else { 1.2 }) * l.weight as f32,
            l.dashed,
        );
    }
    if let Some(pos) = st.cursor {
        if let Some(q) = st.preview(pos)
            && q.validate().is_ok()
        {
            sh.shape(&q, rgb(p.blue), 1.6, true)
        }
        if let Some(start) = st.drag {
            sh.shape(&Shape::Rectangle(start, pos), rgb(p.accent), 1.4, true)
        }
        if st.tool != "select" || !st.tag.is_empty() {
            let gap = camera.scale * 0.75;
            sh.shape(
                &Shape::Rectangle(pos.minus(Point(gap, gap)), pos.plus(Point(gap, gap))),
                rgb(p.accent),
                1.3,
                false,
            );
            sh.shape(&Shape::Point(pos), rgb(p.accent), 1.4, false)
        }
    }
    Some(sh.pix)
}
pub(crate) fn render_canvas(f: &mut Frame, st: &Studio, renderer: &mut Renderer, p: Ink) {
    let r = st.canvas;
    if r.is_empty() {
        return;
    }
    let key = format!(
        "{}:{}:{:?}:{:?}:{:?}:{:?}:{}:{:?}:{:?}",
        st.revision,
        st.active,
        r,
        st.tab().camera,
        st.cursor,
        st.drag,
        st.tool,
        st.points,
        p.base
    );
    if let Some(picker) = renderer.picker.as_ref() {
        if renderer.key != key {
            let cell = picker.font_size();
            let (w, h) = (
                u32::from(r.width) * u32::from(cell.width),
                u32::from(r.height) * u32::from(cell.height),
            );
            let factor = (1_800_000. / (w as f64 * h as f64)).sqrt().min(1.);
            if let Some(map) = raster(
                st,
                (w as f64 * factor).max(1.) as u32,
                (h as f64 * factor).max(1.) as u32,
                p,
            ) {
                let (w, h) = (map.width(), map.height());
                let img = image::RgbaImage::from_raw(w, h, map.take()).unwrap();
                renderer.cache = picker
                    .new_protocol(
                        image::DynamicImage::ImageRgba8(img),
                        r.as_size(),
                        Resize::Scale(None),
                    )
                    .ok();
                renderer.key = key;
            }
        }
        if let Some(img) = &renderer.cache {
            f.render_widget(Image::new(img), r);
            return;
        }
    }
    let Some(map) = raster(st, u32::from(r.width) * 2, u32::from(r.height) * 4, p) else {
        return;
    };
    let bg = rgb(p.base);
    let dots = [[1, 8], [2, 16], [4, 32], [64, 128]];
    for y in 0..r.height {
        for x in 0..r.width {
            let (mut mask, mut contrast, mut col) = (0, 0, p.text);
            for (dy, row) in dots.iter().enumerate() {
                for (dx, bit) in row.iter().enumerate() {
                    let v = map
                        .pixel(u32::from(x) * 2 + dx as u32, u32::from(y) * 4 + dy as u32)
                        .unwrap();
                    let c = [v.red(), v.green(), v.blue()];
                    let bright = (0..3).map(|i| c[i].abs_diff(bg[i]) as i32).sum::<i32>();
                    if bright > 48 {
                        mask |= bit;
                        if bright > contrast {
                            col = Color::Rgb(c[0], c[1], c[2]);
                            contrast = bright
                        }
                    }
                }
            }
            if mask != 0 {
                f.buffer_mut()[(r.x + x, r.y + y)]
                    .set_char(char::from_u32(0x2800 + mask).unwrap())
                    .set_fg(col);
            }
        }
    }
}
fn write(f: &mut Frame, r: Rect, text: impl Into<String>, color: Color) {
    f.render_widget(
        Paragraph::new(text.into())
            .style(Style::new().fg(color))
            .wrap(Wrap { trim: false }),
        r,
    )
}
fn row(r: Rect, i: u16) -> Rect {
    Rect::new(r.x, r.y.saturating_add(i), r.width, u16::from(i < r.height))
}
fn button(f: &mut Frame, s: &mut Studio, r: Rect, title: &str, cmd: &str, active: bool, p: Ink) {
    if r.is_empty() {
        return;
    }
    f.render_widget(
        Paragraph::new(title).style(if active {
            Style::new()
                .bg(p.accent)
                .fg(p.base)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::new().fg(p.text)
        }),
        r,
    );
    s.actions.push((r, cmd.into()))
}
pub fn draw(f: &mut Frame, r: Rect, s: &mut Studio, renderer: &mut Renderer, p: Ink) {
    s.actions.clear();
    let [tabs, tools, body, status] =
        Layout::vertical([Length(2), Length(2), Min(2), Length(2)]).areas(r);
    let mut x = tabs.x;
    if tabs.width >= 80 {
        write(f, Rect::new(x, tabs.y, 17, 1), "DRAFTING STUDIO", p.accent);
        x += 17;
    }
    for i in 0..s.tabs.len() {
        let title = format!(
            " {} {}{} ",
            i + 1,
            s.tabs[i].title,
            if s.tabs[i].dirty { " *" } else { "" }
        );
        let w = (title.chars().count() as u16).min(24).min(tabs.right() - x);
        button(
            f,
            s,
            Rect::new(x, tabs.y, w, 1),
            &title,
            &format!("tab {}", i + 1),
            s.active == i,
            p,
        );
        x += w;
        if x >= tabs.right() {
            break;
        }
    }
    x = tools.x;
    for (label, cmd) in [
        (" Select ", "select"),
        (" Line ", "line"),
        (" Circle ", "circle"),
        (" Rect ", "rectangle"),
        (" Arc ", "arc"),
        (" Dim ", "dimension"),
        (" Tools ", "tools"),
        (" Fit ", "zoom extents"),
        (" Layers ", "panel"),
        (" Plates ", "examples"),
    ] {
        let w = label.len() as u16;
        if x + w > tools.right() {
            break;
        }
        button(
            f,
            s,
            Rect::new(x, tools.y, w, 1),
            label,
            cmd,
            s.tool == cmd,
            p,
        );
        x += w + 1;
    }
    if s.plates {
        write(
            f,
            row(body, 0),
            "ENGINEERING COLLECTION    /    EDITABLE RECONSTRUCTIONS",
            p.accent,
        );
        for (i, (name, _)) in super::examples::PLATES.iter().enumerate() {
            let line = row(body, 2 + i as u16);
            button(
                f,
                s,
                line,
                &name.replace('-', "   "),
                &format!("example {name}"),
                false,
                p,
            )
        }
        return;
    }
    if s.tools {
        let list = [
            "point",
            "line",
            "xline",
            "ray",
            "circle",
            "arc",
            "ellipse",
            "rectangle",
            "polygon",
            "polyline",
            "text",
            "dimension",
        ];
        for (i, cmd) in list.iter().enumerate() {
            let y = body.y + (i / 3) as u16 * 2;
            let w = body.width / 3;
            button(
                f,
                s,
                Rect::new(body.x + (i % 3) as u16 * w, y, w, 1),
                cmd,
                cmd,
                false,
                p,
            )
        }
        return;
    }
    let [plot, panel] = Layout::horizontal([
        Min(2),
        Length(if s.panel && body.width >= 74 { 26 } else { 0 }),
    ])
    .areas(body);
    s.canvas = plot;
    if s.tab().fit {
        let _ = s.fit(false);
    }
    render_canvas(f, s, renderer, p);
    if !panel.is_empty() {
        f.render_widget(Block::default().style(Style::new().bg(p.panel)), panel);
        let inner = panel.inner(ratatui::layout::Margin::new(1, 0));
        write(f, row(inner, 0), "LAYERS", p.accent);
        let layer_count = s
            .tab()
            .d
            .layers
            .len()
            .min(8)
            .min(inner.height.saturating_sub(8) as usize);
        for i in 0..layer_count {
            let l = &s.tab().d.layers[i];
            let name = l.name.clone();
            let label = format!(
                "{} {} {}",
                if l.visible { "●" } else { "○" },
                if l.locked { "L" } else { " " },
                name
            );
            let current = s.tab().d.active == name;
            button(
                f,
                s,
                row(inner, i as u16 + 2),
                &label,
                &format!("layer active {name}"),
                current,
                p,
            )
        }
        let y = layer_count as u16 + 4;
        write(f, row(inner, y), "ENTITY INSPECTOR", p.accent);
        let t = s.tab();
        let ids = &t.selected;
        let mut details = format!("{} selected", ids.len());
        for i in t.d.entities.iter().filter(|i| ids.contains(&i.id)).take(3) {
            details += &format!("\n#{:04}  {}", i.id, i.shape.name());
        }
        if let Some(m) = &t.measurement {
            details += &format!(
                "\n\nMEASUREMENT\n{}\n{} {}",
                m["kind"].as_str().unwrap_or(""),
                m["values"],
                m["units"].as_str().unwrap_or("")
            )
        } else if let Some(id) = ids.first()
            && let Some(e) = t.d.entities.iter().find(|e| e.id == *id)
            && let Some(l) = e.shape.length()
        {
            details += &format!("\nLength {:.*} {}", t.d.precision, l, t.d.units);
        }
        let layer = t.d.layer(&t.d.active);
        if inner.height > y + 12 {
            details += &format!(
                "\n\nACTIVE LAYER\n{}\n{}  ·  {:.2} mm\n#{:02X}{:02X}{:02X}",
                layer.name,
                if layer.dashed { "Dashed" } else { "Solid" },
                layer.weight * 0.22,
                layer.color[0],
                layer.color[1],
                layer.color[2]
            );
        }
        let mut area = inner;
        area.y += y + 2;
        area.height = inner.bottom().saturating_sub(area.y);
        write(f, area, details, p.text);
    }
    let t = s.tab();
    let q = s.cursor.unwrap_or(t.camera.center).minus(t.d.origin);
    write(
        f,
        row(status, 0),
        format!(
            "Model space  ·  {} entities   X {:.*}  Y {:.*} {}   {}   {:.4} {}/cell",
            t.d.entities.len(),
            t.d.precision,
            q.0,
            t.d.precision,
            q.1,
            t.d.units,
            s.tag.to_uppercase(),
            t.camera.scale,
            t.d.units
        ),
        p.muted,
    );
    let hint = match s.guide {
        1 => "Tutorial 1/3 · :line 0,0 80,0".into(),
        2 => "Tutorial 2/3 · :circle 0,0 12".into(),
        3 => "Tutorial 3/3 · :save lever.arc".into(),
        4 => "Tutorial complete · :export svg lever.svg".into(),
        _ => s.prompt(),
    };
    write(f, row(status, 1), hint, p.accent);
}
