use super::{TOPICS, data, open};
use crate::{app::App, ui::Ink};
use anyhow::Result;
use crossterm::event::{KeyCode as K, MouseButton, MouseEvent, MouseEventKind};
use ratatui::{
    Frame,
    layout::Rect,
    style::Style,
    widgets::{Paragraph, Wrap},
};
#[derive(Default)]
pub struct Desk {
    pub full: bool,
    pub table: bool,
    pub particles: bool,
    pub(super) particle: usize,
    pub element: usize,
    pub compare: Option<usize>,
    cursor: usize,
    targets: Vec<(Rect, usize)>,
    color: bool,
}
fn temperature(e: &serde_json::Value, key: &str) -> String {
    e[key].as_f64().map_or("unavailable".into(), |value| {
        format!(
            "{value} K{}",
            if e["number"].as_u64().unwrap_or(0) > 103 {
                " (estimated)"
            } else {
                ""
            }
        )
    })
}
pub fn draw(f: &mut Frame, r: Rect, a: &mut App, p: Ink) {
    let d = &mut a.matter;
    d.targets.clear();
    let line = |y: u16| Rect::new(r.x, r.y.saturating_add(y), r.width, u16::from(y < r.height));
    f.render_widget(
        Paragraph::new(if d.particles {
            "STANDARD MODEL    /    PARTICLE REGISTER"
        } else if d.table {
            "PERIODIC TABLE    /    ATOMIC REGISTER"
        } else {
            "MATTER & PARTICLE LABORATORY"
        })
        .style(Style::new().fg(p.accent)),
        line(0),
    );
    if d.particles {
        let stride = (r.width / 5).max(6);
        for (i, e) in data::PARTICLES.iter().enumerate() {
            let row = match e["category"].as_str() {
                Some("Quark") => 0,
                Some("Lepton") => 2,
                Some("Gauge boson") => 4,
                Some("Scalar boson") => 5,
                _ => 7,
            };
            let offset = data::PARTICLES[..i]
                .iter()
                .filter(|v| v["category"] == e["category"])
                .count() as u16;
            let area = Rect::new(
                r.x + (offset % 5) * stride,
                r.y + 2 + row + offset / 5,
                stride,
                1,
            )
            .intersection(r);
            d.targets.push((area, i));
            f.render_widget(
                Paragraph::new(e["name"].as_str().unwrap()).style(if i == d.particle {
                    Style::new().bg(p.accent).fg(p.base)
                } else {
                    Style::new().fg(p.text)
                }),
                area,
            );
        }
        let e = &data::PARTICLES[d.particle];
        let txt = format!(
            "{}   ·   {}    |    charge {} e    spin {} ħ\nMass {}  (+{} / {}) GeV/c²\nPDG 2024   ·   MC identifier {}   ·   null = unavailable",
            e["name"],
            e["category"],
            e["charge"],
            e["spin"],
            e["mass_GeV"],
            e["mass_plus"],
            e["mass_minus"],
            e["id"]
        );
        f.render_widget(
            Paragraph::new(txt.replace('"', ""))
                .wrap(Wrap { trim: false })
                .style(Style::new().fg(p.text)),
            Rect::new(r.x, r.y + 10, r.width, r.height.saturating_sub(10)),
        );
        return;
    }
    if !d.table {
        for (i, (_, title)) in TOPICS.iter().enumerate() {
            let area = line(
                2 + i as u16
                    * if r.height as usize >= 2 * TOPICS.len() + 2 {
                        2
                    } else {
                        1
                    },
            );
            d.targets.push((area, i));
            f.render_widget(
                Paragraph::new(format!(
                    "{}  {title}",
                    if i == d.cursor { "›" } else { " " }
                ))
                .style(if i == d.cursor {
                    Style::new().fg(p.accent)
                } else {
                    Style::new().fg(p.text)
                }),
                area,
            )
        }
        return;
    }
    let width = (r.width / 18).clamp(2, 6);
    for (i, e) in data::ELEMENTS.iter().enumerate() {
        let x = e["xpos"].as_u64().unwrap() as u16;
        let y = e["ypos"].as_u64().unwrap() as u16;
        let at = Rect::new(r.x + (x - 1) * width, r.y + y, width, 1).intersection(r);
        d.targets.push((at, i));
        let chi = e["electronegativity_pauling"].as_f64();
        let color = if !d.color {
            p.text
        } else if chi.is_some_and(|v| v >= 2.5) {
            p.accent
        } else if chi.is_some() {
            p.blue
        } else {
            p.muted
        };
        let style = if i == d.element {
            Style::new().fg(p.base).bg(p.accent)
        } else {
            Style::new().fg(color)
        };
        f.render_widget(
            Paragraph::new(e["symbol"].as_str().unwrap()).style(style),
            at,
        )
    }
    let mut rows = Vec::new();
    for index in std::iter::once(d.element).chain(d.compare) {
        let e = &data::ELEMENTS[index];
        let val = |k: &str| e[k].as_str().unwrap_or("unavailable");
        let weight = data::WEIGHTS[val("symbol")].as_str().unwrap_or("undefined");
        rows.push(format!(
            "{}  {}  ·  {}   |   period {}   group {}   |   {}",
            index + 1,
            val("name"),
            val("symbol"),
            e["period"],
            e["group"],
            val("category")
        ));
        rows.push(format!(
            "Aᵣ  {weight}    ·    {}    ·    Pauling χ  {}",
            val("electron_configuration_semantic"),
            e["electronegativity_pauling"]
                .as_f64()
                .map_or("unavailable".to_string(), |x| x.to_string())
        ));
        rows.push(format!(
            "Melting {}   ·   boiling {}   ·   discovery credit {}",
            temperature(e, "melt"),
            temperature(e, "boil"),
            val("discovered_by")
        ));
    }
    rows.push("Weights · CIAAW 2021   /   Classification · Periodic-Table-JSON".into());
    let offset = 11.min(r.height.saturating_sub(2));
    f.render_widget(
        Paragraph::new(rows.join("\n"))
            .wrap(Wrap { trim: false })
            .style(Style::new().fg(p.text)),
        Rect::new(r.x, r.y + offset, r.width, r.height - offset),
    )
}
pub fn mouse(a: &mut App, m: MouseEvent) -> Result<()> {
    if m.kind == MouseEventKind::Down(MouseButton::Left)
        && let Some(&(_, i)) = a
            .matter
            .targets
            .iter()
            .find(|(r, _)| r.contains((m.column, m.row).into()))
    {
        if a.matter.particles {
            a.matter.particle = i;
        } else if a.matter.table {
            a.matter.element = i
        } else {
            a.matter.cursor = i;
            open(a, &[TOPICS[i].0])?
        }
    }
    Ok(())
}
pub fn key(a: &mut App, k: K) -> Result<bool> {
    let d = &mut a.matter;
    if d.particles {
        let n = data::PARTICLES.len();
        match k {
            K::Right | K::Down | K::Tab => d.particle = (d.particle + 1) % n,
            K::Left | K::Up | K::BackTab => d.particle = (d.particle + n - 1) % n,
            K::Char('m') => d.particles = false,
            _ => return Ok(false),
        }
        return Ok(true);
    }
    if d.table {
        match k {
            K::Left | K::BackTab => d.element = (d.element + 117) % 118,
            K::Right | K::Tab => d.element = (d.element + 1) % 118,
            K::Home => d.element = 0,
            K::End => d.element = 117,
            K::Up | K::Down => {
                let e = &data::ELEMENTS[d.element];
                let step = if k == K::Up { -1 } else { 1 };
                let cur = e["ypos"].as_i64().unwrap();
                if let Some((i, _)) = data::ELEMENTS
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| {
                        v["xpos"] == e["xpos"] && (v["ypos"].as_i64().unwrap() - cur) * step > 0
                    })
                    .min_by_key(|(_, v)| (v["ypos"].as_i64().unwrap() - cur).abs())
                {
                    d.element = i;
                }
            }
            K::Char('c') => {
                d.compare = if d.compare.is_some() {
                    None
                } else {
                    Some(d.element)
                }
            }
            K::Char('t') => d.color = !d.color,
            K::Char('/') => {
                a.input = Some("matter elements ".into());
                a.searching = false;
            }
            K::Char('m') => d.table = false,
            _ => return Ok(false),
        }
    } else {
        match k {
            K::Up | K::BackTab => d.cursor = (d.cursor + TOPICS.len() - 1) % TOPICS.len(),
            K::Down | K::Tab => d.cursor = (d.cursor + 1) % TOPICS.len(),
            K::Enter => {
                let name = TOPICS[d.cursor].0;
                open(a, &[name])?;
            }
            _ => return Ok(false),
        }
    }
    Ok(true)
}
