use super::Lab;
use crate::ui::Ink;
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout, Rect},
    style::Style,
    symbols::Marker,
    widgets::{
        Block, Paragraph, Wrap,
        canvas::{Canvas, Line},
    },
};
use std::f64::consts::{PI, TAU};
fn text(f: &mut Frame, r: Rect, s: impl Into<String>, color: ratatui::style::Color) {
    f.render_widget(
        Paragraph::new(s.into())
            .style(Style::new().fg(color))
            .wrap(Wrap { trim: false }),
        r,
    )
}
fn line(r: Rect, n: u16) -> Rect {
    Rect::new(r.x, r.y + n, r.width, u16::from(n < r.height))
}
pub fn parts(r: Rect, n: usize) -> [Rect; 5] {
    Layout::vertical([
        Length(1),
        Length(2),
        Length((n as u16 + 3).min(r.height / 3)),
        Min(2),
        Length(3),
    ])
    .areas(r)
}
const CELL: u16 = 6;
const TOOLS: [&str; 9] = ["H", "X", "Y", "Z", "S", "T", "DEL", "↶", "↷"];
pub fn circuit_hit(l: &mut Lab, r: Rect, x: u16, y: u16) -> anyhow::Result<()> {
    let [_, title, wires, _, _] = parts(r, l.circuit.qubits);
    if matches!(l.view.as_str(), "bloch" | "circuit")
        && y == title.y + 1
        && x >= title.x
        && x < title.right()
    {
        let i = ((x - title.x) / 5) as usize;
        if let Some(g) = TOOLS.get(i) {
            match *g {
                "DEL" => l.command("delete")?,
                "↶" => l.command("undo")?,
                "↷" => l.command("redo")?,
                g => l.insert(&format!("{} {}", g.to_lowercase(), l.wire))?,
            }
        }
        return Ok(());
    }
    if l.view == "circuit"
        && x >= wires.x + 5
        && x < wires.right()
        && y > wires.y
        && y < wires.bottom()
    {
        let wire = first_wire(l, wires) + (y - wires.y - 1) as usize;
        if wire < l.circuit.qubits {
            l.wire = wire;
            let first = start(l, wires);
            l.step = (first + ((x - wires.x - 5) / CELL) as usize).min(l.circuit.ops.len());
            l.refresh()?;
        }
    }
    Ok(())
}
fn first_wire(l: &Lab, r: Rect) -> usize {
    l.wire.saturating_sub(r.height.saturating_sub(2) as usize)
}
fn start(l: &Lab, r: Rect) -> usize {
    l.step
        .saturating_sub((r.width.saturating_sub(6) / CELL).saturating_sub(1) as usize)
}
fn sphere(f: &mut Frame, r: Rect, l: &Lab, p: Ink) {
    if r.is_empty() {
        return;
    }
    let v = l.state.bloch(l.wire);
    let aspect = (r.width as f64 / (2. * r.height as f64)).max(0.15);
    let project = |v: [f64; 3]| {
        let (s, c) = l.rotation.sin_cos();
        let x = c * v[0] - s * v[1];
        let y = s * v[0] + c * v[1];
        (x, 0.94 * v[2] + 0.34 * y)
    };
    f.render_widget(
        Canvas::default()
            .background_color(p.panel)
            .marker(Marker::Braille)
            .x_bounds([-1.17 * aspect.max(1.), 1.17 * aspect.max(1.)])
            .y_bounds([-1.17 / aspect.min(1.), 1.17 / aspect.min(1.)])
            .paint(|ctx| {
                let mut stroke = |a, b, col| {
                    let (x1, y1) = project(a);
                    let (x2, y2) = project(b);
                    ctx.draw(&Line {
                        x1,
                        y1,
                        x2,
                        y2,
                        color: col,
                    });
                };
                for k in 0..5 {
                    for j in 0..60 {
                        let pt = |i: usize| {
                            let t = TAU * i as f64 / 60.;
                            let m = PI * k as f64 / 4.;
                            if k == 4 {
                                [t.cos(), t.sin(), 0.]
                            } else {
                                [t.cos() * m.cos(), t.cos() * m.sin(), t.sin()]
                            }
                        };
                        stroke(pt(j), pt(j + 1), if k == 4 { p.blue } else { p.muted })
                    }
                }
                stroke([0.; 3], v, p.accent);
                let (x, y) = project(v);
                ctx.print(x, y, "●")
            }),
        r,
    )
}
pub(crate) fn wave(l: &Lab, t: f64) -> f64 {
    if l.view == "slits" {
        ((PI * t * l.parameter).cos()).powi(2)
    } else {
        let e: f64 = 0.5;
        1. / (1. + ((t + 1.) * l.parameter * (1. - e).sqrt()).sinh().powi(2) / (4. * e * (1. - e)))
    }
}
pub fn draw(f: &mut Frame, r: Rect, l: &Lab, p: Ink) {
    let [tag, title, wires, plot, caption] = parts(r, l.circuit.qubits);
    text(
        f,
        tag,
        match l.view.as_str() {
            "crypto" => "QUANTUM LABORATORY   /   LOCAL CRYPTOGRAPHY",
            "hardware" => "QUANTUM LABORATORY   /   PROVIDER DIRECTORY",
            "random" => "QUANTUM LABORATORY   /   RANDOMNESS SOURCES",
            _ => "QUANTUM LABORATORY   /   LOCAL SIMULATION",
        },
        p.accent,
    );
    if ["random", "crypto", "hardware", "slits", "tunnel"].contains(&l.view.as_str()) {
        let area = Rect::new(r.x, title.y, r.width, r.bottom() - title.y);
        match l.view.as_str() {
            "slits" | "tunnel" => {
                let [t, g, foot] = Layout::vertical([Length(3), Min(2), Length(4)]).areas(area);
                let slit = l.view == "slits";
                text(
                    f,
                    t,
                    if slit {
                        "Two coherent paths  /  interference fringes"
                    } else {
                        "Transmission through a rectangular barrier"
                    },
                    p.text,
                );
                f.render_widget(
                    Canvas::default()
                        .background_color(p.panel)
                        .marker(Marker::Braille)
                        .x_bounds([-1., 1.])
                        .y_bounds([0., 1.1])
                        .paint(|ctx| {
                            ctx.draw(&Line {
                                x1: -1.,
                                x2: 1.,
                                y1: if slit { 0.5 } else { 0. },
                                y2: if slit { 0.5 } else { 0. },
                                color: p.blue,
                            });
                            ctx.print(0., wave(l, 0.), "●");
                            for k in 0..200 {
                                let x = k as f64 / 100. - 1.;
                                let dx = x + 0.01;
                                ctx.draw(&Line {
                                    x1: x,
                                    y1: wave(l, x),
                                    x2: dx,
                                    y2: wave(l, dx),
                                    color: p.accent,
                                })
                            }
                        }),
                    g,
                );
                text(
                    f,
                    foot,
                    if slit {
                        format!(
                            "I/Imax = cos²(π d sinθ / λ)   d/λ = {:.2}\nIncoherent equal paths give a flat ½. ← → change separation.",
                            l.parameter
                        )
                    } else {
                        format!(
                            "E/V₀ = ½    width = {:.2} ℏ/√(2mV₀)    T = {:.4}\nWidth runs from zero to twice the selected width. Classical T = 0. ← → adjust.",
                            l.parameter,
                            wave(l, 0.)
                        )
                    },
                    p.text,
                )
            }
            "random" => text(
                f,
                area,
                format!(
                    "Randomness bench\n\n1   Seeded classical generator\n2   Operating-system cryptographic randomness\n3   Simulated measurement of independent |+⟩ states\n:hardware-read JOB  Read a previously retrieved physical sample\n\nSeed {}   ·   :seed N to change\n\n{}",
                    l.seed, l.output
                ),
                p.text,
            ),
            "crypto" => text(
                f,
                area,
                format!(
                    "Cryptography & information theory\n\n1  X25519 key agreement     2  ML-KEM-768\n3  ML-DSA-65 signature      4  Hybrid derivation\n5  SHA-256 & entropy        6  Caesar cipher\n7  Repetition code          8  BB84 basis sifting\n9  Noisy lattice sample\n\nEnter :message followed by text to change the sample.\n\n{}",
                    l.output
                ),
                p.text,
            ),
            _ => text(
                f,
                area,
                "Physical quantum hardware   /   IBM Quantum\n\nThe offline workstation has no active hardware session.\nUse the explicit provider CLI in your shell.\n\narchimedes quantum hardware list\narchimedes quantum hardware validate BACKEND FILE\narchimedes quantum hardware submit BACKEND FILE SHOTS\narchimedes quantum hardware status JOB\narchimedes quantum hardware result JOB\n\nCredentials are supplied through IBM_QUANTUM_TOKEN and IBM_QUANTUM_INSTANCE. Submission requires typed approval.",
                p.text,
            ),
        }
        return;
    }
    text(
        f,
        title,
        format!(
            "{}    /    {} wires     seed {}    {} B vector",
            l.title,
            l.circuit.qubits,
            l.seed,
            l.state.amplitudes.len() * 16
        ),
        p.text,
    );
    text(
        f,
        line(title, 1),
        TOOLS
            .iter()
            .map(|s| format!("[{s:^3}]"))
            .collect::<String>(),
        p.blue,
    );
    text(
        f,
        line(wires, 0),
        format!(
            "GATE REGISTER    {}/{} complete",
            l.step,
            l.circuit.ops.len()
        ),
        p.muted,
    );
    let first = start(l, wires);
    let top = first_wire(l, wires);
    for (row, w) in (top..l.circuit.qubits)
        .take(wires.height.saturating_sub(1) as usize)
        .enumerate()
    {
        let mut s = format!("{}q{w:<2} ", if l.wire == w { "›" } else { " " });
        for op in l
            .circuit
            .ops
            .iter()
            .skip(first)
            .take((wires.width / CELL) as usize)
        {
            let symbol = if op.wires.contains(&w) {
                if op.wires.len() > 1 && op.wires.last() != Some(&w) && op.gate.name() != "swap" {
                    "●".into()
                } else {
                    op.gate
                        .name()
                        .to_uppercase()
                        .chars()
                        .take(3)
                        .collect::<String>()
                }
            } else if op.wires.iter().min() < Some(&w) && op.wires.iter().max() > Some(&w) {
                "│".into()
            } else {
                "─".into()
            };
            s.push_str(&format!("─{symbol:─^4}─"));
        }
        text(
            f,
            line(wires, 1 + row as u16),
            s,
            if l.wire == w { p.accent } else { p.blue },
        )
    }
    let cursor = l.step.saturating_sub(first) as u16 * CELL + 5;
    if cursor < wires.width && wires.height > 1 + l.circuit.qubits as u16 {
        text(
            f,
            Rect::new(
                wires.x + cursor,
                wires.y + 1 + l.circuit.qubits as u16,
                1,
                1,
            ),
            "▲",
            p.accent,
        )
    }
    let [left, right] = Layout::horizontal([
        Percentage(if plot.width >= 50 {
            48
        } else if l.view == "bloch" {
            100
        } else {
            0
        }),
        Min(0),
    ])
    .areas(plot);
    if left.width > 0 {
        let [h, graph, b] = Layout::vertical([Length(1), Min(1), Length(1)]).areas(left);
        text(f, h, format!("REDUCED STATE    q{}", l.wire), p.muted);
        sphere(f, graph, l, p);
        let [x, y, z] = l.state.bloch(l.wire);
        text(f, b, format!("x {x:+.2}  y {y:+.2}  z {z:+.2}"), p.blue)
    }
    if right.width > 0 {
        let right = Rect {
            x: right.x + 1,
            width: right.width.saturating_sub(1),
            ..right
        };
        f.render_widget(Block::new().style(Style::new().bg(p.panel)), right);
        text(
            f,
            line(right, 0),
            if l.counts.is_empty() {
                " BASIS     |α|     P      φ (rad)"
            } else {
                " BASIS    OBSERVED SHOTS"
            },
            p.accent,
        );
        let mut ids = (0..l.state.amplitudes.len()).collect::<Vec<_>>();
        ids.sort_by(|&a, &b| {
            if !l.counts.is_empty() {
                return l.counts[b].cmp(&l.counts[a]);
            }
            l.state.amplitudes[b]
                .norm_sqr()
                .total_cmp(&l.state.amplitudes[a].norm_sqr())
        });
        for (j, i) in ids
            .into_iter()
            .take(right.height.saturating_sub(2) as usize)
            .enumerate()
        {
            let a = l.state.amplitudes[i];
            let prob = a.norm_sqr();
            let label = format!("{i:0width$b}", width = l.circuit.qubits);
            let (v, detail) = if l.counts.is_empty() {
                (
                    prob,
                    format!(
                        "{:.2}  {:5.1}%  {:+.2}",
                        a.norm(),
                        prob * 100.,
                        if prob < 1e-14 { 0. } else { a.arg() }
                    ),
                )
            } else {
                let n = l.counts[i];
                (n as f64 / l.shots as f64, format!("{n}/{}", l.shots))
            };
            text(
                f,
                line(right, j as u16 + 2),
                format!(
                    " {label}   {:<8} {detail}",
                    "━".repeat((v * 8.).round() as usize)
                ),
                p.text,
            )
        }
    }
    text(f, caption, &l.info, p.muted)
}
