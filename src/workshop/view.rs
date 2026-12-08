use super::{Bench, Page, model::KINDS, scene};
use crate::{cad::view::render_canvas, ui::Ink};
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Paragraph, Wrap},
};
fn line(f: &mut Frame, r: Rect, s: impl Into<String>, c: Color) {
    f.render_widget(Paragraph::new(s.into()).style(Style::default().fg(c)), r);
}
fn row(r: Rect, n: u16) -> Rect {
    Rect::new(r.x, r.y + n.min(r.height), r.width, u16::from(n < r.height))
}
fn button(f: &mut Frame, b: &mut Bench, r: Rect, name: &str, cmd: String, selected: bool, p: Ink) {
    if r.is_empty() {
        return;
    }
    let style = if selected {
        Style::new()
            .bg(p.accent)
            .fg(p.base)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::new().fg(p.text)
    };
    f.render_widget(Paragraph::new(name).style(style), r);
    b.hits.push((r, cmd));
}
pub fn draw(f: &mut Frame, r: Rect, b: &mut Bench, playing: bool, p: Ink) {
    b.hits.clear();
    let wide = r.width >= 83;
    let [heading, toolbar, body, foot] =
        Layout::vertical([Length(2), Length(2), Min(3), Length(2)]).areas(r);
    line(
        f,
        row(heading, 0),
        format!(
            "MECHANICAL WORKSHOP    /    {}",
            b.run.kind.title().to_uppercase()
        ),
        p.accent,
    );
    let mut x = toolbar.x;
    for (label, cmd, active) in [
        (" Assembly ", "view", b.page == Page::Assembly),
        (" Plot ", "plot", b.page == Page::Plot),
        (" Equations ", "equations", b.page == Page::Theory),
        (" Experiments ", "experiments", b.page == Page::Index),
        (if playing { " Pause " } else { " Run " }, "play", playing),
        (" Step ", "step", false),
        (" CAD ", "assembly", false),
        (" Inspector ", "parameters", false),
    ] {
        let w = label.len() as u16;
        if x + w > toolbar.right() {
            break;
        }
        button(
            f,
            b,
            Rect::new(x, toolbar.y, w, 1),
            label,
            cmd.into(),
            active,
            p,
        );
        x += w + 1;
    }
    let status = format!(
        "{}   {:7.3} s     Δt 1/60 s     {}×     Step {}",
        if playing { "RUNNING" } else { "PAUSED" },
        b.run.time(),
        b.speed,
        b.run.step
    );
    line(f, row(foot, 1), status, p.muted);
    if b.page == Page::Index {
        for (i, k) in KINDS.into_iter().enumerate() {
            let cols = if body.width >= 72 { 2 } else { 1 };
            let w = body.width / cols;
            let n = i as u16;
            let y = n / cols;
            if y >= body.height {
                break;
            }
            let rr = Rect::new(body.x + n % cols * w, body.y + y, w, 1);
            button(
                f,
                b,
                rr,
                &format!(" {:02}   {}", i + 1, k.title()),
                format!("mechanics {}", k.key()),
                i == b.index_cursor,
                p,
            );
        }
        line(f, row(foot, 0), "Arrows select   Enter opens", p.blue);
        return;
    }
    if b.page == Page::Theory {
        let (eq, notes) = b.run.kind.theory();
        let mut text = format!(
            "GOVERNING EQUATIONS\n{eq}\n\nASSUMPTIONS AND LIMITS\n{notes}\n\nPARAMETER RANGES\n"
        );
        for &(k, u, _, lo, hi) in b.run.kind.params() {
            text += &format!("{k:12} {lo} … {hi} {u}\n");
        }
        text += "\n:dossier   Open associated research";
        let para = Paragraph::new(text).wrap(Wrap { trim: false });
        let lines = para.line_count(body.width);
        b.theory_scroll = b
            .theory_scroll
            .min(lines.saturating_sub(body.height as usize) as u16);
        line(f, row(foot, 0), "↑ ↓ scroll   V assembly", p.blue);
        f.render_widget(
            para.scroll((b.theory_scroll, 0))
                .style(Style::new().fg(p.text)),
            body,
        );
        return;
    }
    let [plot, inspector] = if b.panel && wide {
        Layout::horizontal([Min(25), Length(38)]).areas(body)
    } else {
        if !wide && b.compact_inspector {
            [Rect::default(), body]
        } else {
            [body, Rect::default()]
        }
    };
    b.viewport.canvas = plot;
    let fields = b.run.readings(b.run.time());
    if !plot.is_empty() && b.page == Page::Plot {
        let graph = b.plot();
        graph.draw(f, plot, p, b.range, b.cursor);
        line(
            f,
            row(foot, 0),
            "M next quantity   [ ] inspect sample   :range X_MIN X_MAX   :scatter",
            p.blue,
        );
    } else if !plot.is_empty() {
        if b.scene_dirty {
            match scene::snapshot(&b.run, b.overlay) {
                Ok(d) => {
                    b.viewport.tab_mut().d = d;
                    b.viewport.revision += 1;
                    b.scene_dirty = false;
                }
                Err(e) => {
                    line(f, plot, format!("Assembly: {e}"), p.text);
                    return;
                }
            }
        }
        if b.viewport.tab().fit {
            let _ = b.viewport.fit(false);
        }
        render_canvas(f, &b.viewport, &mut b.renderer, p);
        let v = &fields[b.metric % fields.len()];
        line(
            f,
            row(foot, 0),
            format!(
                "{}   {:.4} {}     ·     {} editable entities",
                v.name,
                v.value,
                v.unit,
                b.viewport.tab().d.entities.len()
            ),
            p.blue,
        );
    }
    if inspector.is_empty() {
        return;
    }
    f.render_widget(Block::default().style(Style::new().bg(p.panel)), inspector);
    let inner = inspector.inner(ratatui::layout::Margin::new(1, 0));
    line(f, row(inner, 0), "CONTROL SETTINGS", p.accent);
    if inner.width >= 27 {
        for (offset, sign) in [(6, "-"), (3, "+")] {
            button(
                f,
                b,
                Rect::new(inner.right() - offset, inner.y, 3, 1),
                &format!(" {sign} "),
                format!("adjust {sign}"),
                false,
                p,
            );
        }
    }
    let count = b.run.kind.params().len();
    let visible = (inner.height.saturating_sub(6) as usize).min(count);
    let offset = (b.selected + 1).saturating_sub(visible);
    for (i, &(key, unit, _, _, _)) in b
        .run
        .kind
        .params()
        .iter()
        .enumerate()
        .skip(offset)
        .take(visible)
    {
        button(
            f,
            b,
            row(inner, (i - offset + 2) as u16),
            &format!(" {:10} {:>8.3} {}", key, b.run.p(key), unit),
            format!("parameter {i}"),
            i == b.selected,
            p,
        );
    }
    let y = visible as u16 + 3;
    line(f, row(inner, y), "MEASUREMENTS", p.accent);
    for (i, v) in fields.iter().enumerate() {
        line(
            f,
            row(inner, y + 2 + i as u16),
            format!("{:<17} {:>7.2} {}", v.name, v.value, v.unit),
            p.text,
        );
    }
}
