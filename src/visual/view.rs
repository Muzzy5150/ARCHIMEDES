use super::{Desk, GROUPS, raster::View};
use crate::{app::App, ui::Ink};
use ratatui::{
    Frame,
    layout::{
        Constraint::{Length, Min},
        Layout, Rect,
    },
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Paragraph},
};
use ratatui_image::{Image, Resize};
use std::time::Instant;
pub(crate) fn fixed_image(
    pick: &ratatui_image::picker::Picker,
    pixels: image::DynamicImage,
    canvas: Rect,
    id: u32,
) -> Option<ratatui_image::protocol::Protocol> {
    use ratatui_image::{
        picker::{Capability, ProtocolType},
        protocol::{Protocol, kitty::Kitty},
    };
    if pick.protocol_type() == ProtocolType::Kitty {
        Kitty::new(
            pixels,
            canvas.as_size(),
            id,
            pick.tmux_detected(),
            pick.capabilities().contains(&Capability::KittyCompression),
            pick.capabilities().contains(&Capability::KittySharedMemory),
        )
        .ok()
        .map(Protocol::Kitty)
    } else {
        pick.new_protocol(pixels, canvas.as_size(), Resize::Scale(None))
            .ok()
    }
}
fn text(f: &mut Frame, r: Rect, s: impl Into<String>, color: Color) {
    f.render_widget(Paragraph::new(s.into()).style(Style::new().fg(color)), r)
}
fn at(r: Rect, y: u16) -> Rect {
    Rect::new(
        r.x,
        r.y.saturating_add(y),
        r.width,
        if y < r.height { 1 } else { 0 },
    )
}
fn inspector(f: &mut Frame, r: Rect, d: &Desk, p: Ink) {
    if r.width < 18 {
        return;
    }
    if let super::Source::Astronomy(st) = &d.study.source {
        text(f, at(r, 0), "OBSERVING REGISTER", p.accent);
        if let Ok(lines) = st.inspect() {
            for (i, line) in lines.into_iter().enumerate() {
                text(
                    f,
                    at(r, 2 + i as u16),
                    line,
                    if i == 0 || i == 4 { p.accent } else { p.text },
                );
            }
        }
        return;
    }
    if let super::Source::Matter(st) = &d.study.source {
        text(f, at(r, 0), "MEASUREMENT REGISTER", p.accent);
        for (i, line) in crate::matter::inspect(st, d.selected)
            .into_iter()
            .enumerate()
        {
            text(f, at(r, 2 + i as u16), line, p.text)
        }
        return;
    }
    let (v, t) = d.scene.stats();
    let (lo, hi) = d.scene.bounds();
    let dim = hi - lo;
    let name = &d.scene.objects[d.selected].name;
    let parameter = match &d.study.source {
        super::Source::Mechanical(r) => {
            let (k, u, ..) = r.kind.params()[0];
            format!("{k}  {:.2} {u}", r.p(k))
        }
        super::Source::Profile(p) => format!("{}  {:.2} {}", p.operation, p.value, p.units),
        super::Source::Imported { .. } => "Source mesh".into(),
        _ => format!("Parameter     {:.2}", d.study.parameter),
    };
    let values = [
        ("INSPECTOR".into(), p.accent),
        (format!("{:02}  {}", d.selected + 1, name), p.text),
        (String::new(), p.text),
        ("MESH".into(), p.muted),
        (format!("{v:>6}  vertices"), p.text),
        (format!("{t:>6}  triangles"), p.text),
        (format!("{:>6}  parts", d.scene.objects.len()), p.text),
        (String::new(), p.text),
        ("EXTENTS   X / Y / Z".into(), p.muted),
        (format!("{:.2}  {:.2}  {:.2}", dim.0, dim.1, dim.2), p.text),
        (String::new(), p.text),
        ("CONSTRUCTION".into(), p.muted),
        (parameter, p.text),
        (format!("Sampling      {}", d.study.samples), p.text),
        (String::new(), p.text),
        ("CAMERA".into(), p.muted),
        (
            format!("Scale       {:.0} %", 100. * d.study.camera.zoom),
            p.text,
        ),
        (format!("{} × {} px", d.size.0, d.size.1), p.text),
        (format!("Raster    {:.1} ms", d.render_ms), p.muted),
    ];
    for (i, (s, c)) in values.into_iter().enumerate() {
        text(f, at(r, i as u16), s, c);
    }
    if let Some(v) = d.inspected {
        text(f, at(r, 20), "PICKED COORDINATE", p.accent);
        text(
            f,
            at(r, 21),
            format!("{:.3} {:.3} {:.3}", v.0, v.1, v.2),
            p.text,
        );
    }
}
pub fn draw(f: &mut Frame, r: Rect, a: &mut App, p: Ink) {
    let d = &mut a.visual;
    let astro = matches!(d.study.source, super::Source::Astronomy(_));
    if d.catalogue {
        d.category_rows.clear();
        text(
            f,
            at(r, 0),
            if astro {
                "ASTRONOMICAL OBSERVATORY    /    INSTRUMENT INDEX"
            } else {
                "SCIENTIFIC VISUALIZATION    /    COLLECTION"
            },
            p.accent,
        );
        let collection: Vec<_> = if astro {
            crate::astronomy::station::TITLES
                .into_iter()
                .chain(["Space exploration archive", "Personal observations"])
                .collect()
        } else {
            GROUPS
                .iter()
                .map(|g| g.0)
                .chain(["Imported models", "Personal model collection"])
                .collect()
        };
        for (i, label) in collection.into_iter().enumerate() {
            let target = at(r, 2 + i as u16 * if r.height >= 22 { 2 } else { 1 });
            if !target.is_empty() {
                d.category_rows.push((target.y, i));
            }
            text(
                f,
                target,
                format!(
                    "{}  {:02}   {}",
                    if i == d.category { "›" } else { " " },
                    i + 1,
                    label
                ),
                if i == d.category { p.accent } else { p.text },
            );
        }
        text(
            f,
            at(r, r.height.saturating_sub(1)),
            "↑ ↓ Select collection     Enter Open     M Return to viewport",
            p.blue,
        );
        return;
    }
    let [title, sub, body, caption, status] =
        Layout::vertical([Length(1), Length(2), Min(4), Length(2), Length(1)]).areas(r);
    let group = d.group().map(|i| GROUPS[i].0).unwrap_or(
        if matches!(d.study.source, super::Source::Imported { .. }) {
            "Imported models"
        } else {
            "Personal model collection"
        },
    );
    text(
        f,
        title,
        if matches!(d.study.source, super::Source::Matter(_)) {
            "MATTER & PARTICLE LABORATORY".into()
        } else if let super::Source::Astronomy(st) = &d.study.source {
            format!(
                "ASTRONOMICAL OBSERVATORY     /     {}",
                st.title().to_uppercase()
            )
        } else {
            format!(
                "SCIENTIFIC VISUALIZATION     /     {}",
                group.to_uppercase()
            )
        },
        p.accent,
    );
    f.render_widget(
        Paragraph::new(match &d.study.source {
            super::Source::Astronomy(st) => format!(
                "{}    ·    {}",
                crate::astronomy::data::utc_text(st.jd_tdb),
                st.mode()
            ),
            super::Source::Mechanical(r) => {
                format!("{}   /   MILLIMETRES", r.kind.title().to_uppercase())
            }
            _ => d.study.model.replace('-', " ").to_uppercase(),
        })
        .style(Style::new().fg(p.text).add_modifier(Modifier::BOLD)),
        sub,
    );
    let [canvas, gap, panel] = Layout::horizontal([
        Min(1),
        Length(2),
        Length(
            if matches!(&d.study.source,super::Source::Astronomy(st) if st.full)
                || matches!(d.study.source, super::Source::Matter(_)) && a.matter.full
            {
                0
            } else if body.width >= 83
                && (astro || matches!(d.study.source, super::Source::Matter(_)))
            {
                29
            } else if body.width >= 83 {
                24
            } else {
                0
            },
        ),
    ])
    .areas(body);
    let _ = gap;
    d.canvas = canvas;
    let picker = a.cad_renderer.picker.as_ref();
    let key = (d.revision, canvas, picker.is_some());
    if d.key != Some(key) {
        let (native_w, native_h) = if let Some(p) = picker {
            let cell = p.font_size();
            (
                u32::from(canvas.width) * u32::from(cell.width),
                u32::from(canvas.height) * u32::from(cell.height),
            )
        } else {
            (u32::from(canvas.width), u32::from(canvas.height) * 2)
        };
        let target_pixels = if a.playing { 230_400. } else { 620_000. };
        let scale = (target_pixels / (f64::from(native_w) * f64::from(native_h)).max(1.))
            .sqrt()
            .min(1.);
        let (w, h) = (
            ((native_w as f64 * scale).round() as u32).max(1),
            ((native_h as f64 * scale).round() as u32).max(1),
        );
        d.size = (w, h);
        let now = Instant::now();
        let result = d.raster.render(
            &d.scene,
            View {
                camera: d.study.camera,
                center: d.center,
                radius: d.radius,
                width: w,
                height: h,
            },
            d.study.mode,
            d.study.grid,
            d.study.cull,
        );
        d.render_ms = now.elapsed().as_secs_f64() * 1e3;
        d.protocol = None;
        if let Err(e) = result {
            a.message = e.to_string();
            return;
        }
        let encode = Instant::now();
        if let Some(pick) = picker {
            let pixels = image::DynamicImage::ImageRgb8(d.raster.image.clone());
            d.protocol = fixed_image(
                pick,
                pixels,
                canvas,
                d.image_ids[(d.frame_serial % 2) as usize],
            );
        }
        d.encode_ms = encode.elapsed().as_secs_f64() * 1e3;
        d.key = Some(key);
        d.frame_serial = d.frame_serial.wrapping_add(1);
    }
    if let Some(img) = &d.protocol {
        f.render_widget(Image::new(img), canvas);
    } else {
        let image = &d.raster.image;
        for j in 0..canvas.height {
            for i in 0..canvas.width {
                let px = u32::from(i) * image.width() / u32::from(canvas.width);
                let row = |k: u32| {
                    ((u32::from(j) * 2 + k) * image.height() / (u32::from(canvas.height) * 2))
                        .min(image.height() - 1)
                };
                let top = image.get_pixel(px, row(0u32)).0;
                let bottom = image.get_pixel(px, row(1u32)).0;
                let cell = &mut f.buffer_mut()[(canvas.x + i, canvas.y + j)];
                if a.protocol == "Monochrome luminance" {
                    let ramp = b" .:-=+*#%@";
                    let y = (u16::from(top[1]) + u16::from(bottom[1])) / 2;
                    cell.set_char(ramp[usize::from(y) * 9 / 255] as char);
                } else {
                    cell.set_char('▀')
                        .set_fg(Color::Rgb(top[0], top[1], top[2]))
                        .set_bg(Color::Rgb(bottom[0], bottom[1], bottom[2]));
                }
            }
        }
    }
    inspector(f, panel, d, p);
    f.render_widget(
        Block::new()
            .borders(Borders::TOP)
            .border_style(Style::new().fg(p.muted)),
        caption,
    );
    text(f, at(caption, 1), &d.equation, p.text);
    text(
        f,
        status,
        format!(
            "{}   /   {:?}   /   {}   /   {}",
            if d.study.camera.perspective {
                "PERSPECTIVE"
            } else {
                "ORTHOGRAPHIC"
            },
            d.study.mode,
            if a.playing { "PLAYING" } else { "STILL" },
            if picker.is_some() {
                "NATIVE IMAGE"
            } else {
                "CELL RASTER"
            }
        )
        .to_uppercase(),
        p.blue,
    );
}
