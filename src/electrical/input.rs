use super::studio::Desk;
use crate::{app::App, electrical::circuit::Circuit};
use anyhow::{Context, Result, ensure};
use crossterm::event::{KeyCode as K, MouseButton, MouseEvent, MouseEventKind as M};
fn unused(base: &str, used: impl Fn(&str) -> bool) -> String {
    (1..=1000)
        .map(|n| format!("{base}{n}"))
        .find(|s| !used(s))
        .unwrap()
}
fn place(c: &mut Circuit, xy: (i16, i16)) -> String {
    if let Some(n) = c.nodes.iter().find(|n| (n.x, n.y) == xy) {
        return n.id.clone();
    }
    let name = unused("n", |s| c.node(s).is_ok());
    c.add_node(&name, xy.0, xy.1);
    name
}
pub fn mouse(a: &mut App, m: MouseEvent) -> Result<()> {
    let pos = (m.column, m.row).into();
    let d = &mut a.electrical;
    if m.kind == M::Down(MouseButton::Left)
        && let Some((_, cmd)) = d.hits.iter().find(|(r, _)| r.contains(pos))
    {
        let cmd = cmd.clone();
        match cmd.as_str() {
            "play" => a.playing = !a.playing,
            "archive" => super::studio::open(a, "archive")?,
            "model" => super::studio::open(a, "model")?,
            "field" => super::studio::open(a, "fields")?,
            "device" => super::studio::open(a, "semiconductor")?,
            "notes" => a.command("notes")?,
            _ => {
                a.message = d.command(&cmd)?;
                a.playing = false;
            }
        }
        return Ok(());
    }
    let r = d.sheet_area;
    if !r.contains(pos) {
        return Ok(());
    }
    let (w, h) = d.sheet_size;
    let point = (
        (f32::from(m.column - r.x) + 0.5) * w as f32 / f32::from(r.width),
        (f32::from(m.row - r.y) + 0.5) * h as f32 / f32::from(r.height),
    );
    let xy = d.cam.grid(w, h, point.0, point.1);
    match m.kind {
        M::ScrollUp | M::ScrollDown => {
            d.cam.zoom =
                (d.cam.zoom * if m.kind == M::ScrollUp { 1.2 } else { 1. / 1.2 }).clamp(0.25, 5.);
            d.revision += 1
        }
        M::Down(MouseButton::Left) => {
            let tool = d.tool;
            if tool == '?' {
                if let Some(n) = d.c().nodes.iter().find(|n| (n.x, n.y) == xy) {
                    let name = n.id.clone();
                    d.command(&format!("set probe {name}"))?;
                } else {
                    let closest = super::plate::pick(d.c(), d.cam, w, h, point);
                    if let Some(id) = closest {
                        d.selected = id;
                        d.revision += 1
                    }
                }
            } else if tool == 'N' {
                d.edit(|c| {
                    place(c, xy);
                    Ok(())
                })?
            } else if let Some(first) = d.pending.clone() {
                let start = if let Some((x, y)) = first.split_once(',') {
                    (x.parse()?, y.parse()?)
                } else {
                    let n = &d.c().nodes[d.c().node(&first)?];
                    (n.x, n.y)
                };
                ensure!(start != xy, "Choose a different terminal");
                let name = unused(&tool.to_string(), |s| d.c().parts.iter().any(|p| p.id == s));
                let val = match tool {
                    'R' => 1000.,
                    'V' => 5.,
                    'I' => 0.001,
                    'C' => 1e-6,
                    'L' => 0.01,
                    'D' => 0.65,
                    _ => 0.,
                };
                d.edit(|c| {
                    let first = place(c, start);
                    let end = place(c, xy);
                    c.add(&name, &first, &end, val, None);
                    if c.probe == "0" {
                        c.probe = if end == "0" { first.clone() } else { end }
                    }
                    Ok(())
                })?;
                d.pending = None;
                d.selected = name
            } else {
                let id = d
                    .c()
                    .nodes
                    .iter()
                    .find(|n| (n.x, n.y) == xy)
                    .map_or_else(|| format!("{},{}", xy.0, xy.1), |n| n.id.clone());
                d.pending = Some(id);
                d.revision += 1
            }
        }
        _ => (),
    }
    Ok(())
}
pub fn key(a: &mut App, key: K) -> Result<bool> {
    let d = &mut a.electrical;
    let cmd = match key {
        K::Tab => {
            let p = ["circuit", "scope", "bode", "logic", "cpu", "signals"];
            format!(
                "page {}",
                p[(p.iter().position(|s| *s == d.page).unwrap_or(0) + 1) % p.len()]
            )
        }
        K::Char(' ') => {
            if d.page == "cpu" && d.cpu.halted {
                d.command("reset")?;
            }
            if matches!(d.page.as_str(), "scope" | "circuit" | "cpu") {
                a.playing = !a.playing;
                return Ok(true);
            }
            return Ok(false);
        }
        K::Char('.') => if d.page == "cpu" { "step" } else { "acquire" }.into(),
        K::Char('[' | ']') => format!(
            "cursor {}",
            if key == K::Char(']') {
                d.scope.cursor.saturating_add(1)
            } else {
                d.scope.cursor.saturating_sub(1)
            }
        ),
        K::Char('+' | '-') => format!(
            "timezoom {}",
            (d.scope.zoom * if key == K::Char('+') { 1.3 } else { 1. / 1.3 }).clamp(1., 20.)
        ),
        K::Esc if d.pending.is_some() => {
            d.pending = None;
            d.revision += 1;
            return Ok(true);
        }
        K::Char('u') => "undo".into(),
        K::Char('y') => "redo".into(),
        _ => return Ok(false),
    };
    a.message = d.command(&cmd)?;
    a.playing = false;
    Ok(true)
}
pub fn tick(d: &mut Desk) -> Result<bool> {
    if d.page == "cpu" {
        for _ in 0..d.speed {
            if d.cpu.halted {
                return Ok(false);
            }
            d.cpu.step()?;
            if d.breakpoint == Some(d.cpu.pc) {
                return Ok(false);
            }
        }
        return Ok(!d.cpu.halted);
    }
    let mut c = d.c().clone();
    c.phase = (d.acquired_phase.unwrap_or(c.phase) + 360. * c.span * c.hz).rem_euclid(360.);
    let trace = super::solver::transient(&c).context("Repeated acquisition failed")?;
    d.acquired_phase = Some(c.phase);
    d.trace = Some(trace);
    d.acquisitions = d.acquisitions.wrapping_add(1);
    Ok(true)
}
