use super::{plate, solver, studio::Desk};
use crate::{
    app::App,
    plot::{Plot, Series},
    ui::Ink,
};
use ratatui::{
    Frame,
    layout::{Constraint::*, Layout, Rect},
    style::Style,
    widgets::{Block, Paragraph, Wrap},
};
use ratatui_image::{Image, picker::Picker, protocol::Protocol};
#[derive(Default)]
pub struct Picture {
    toggle: bool,
    key: Option<(u64, Rect, bool, bool, bool)>,
    protocol: Option<Protocol>,
}
fn text(f: &mut Frame, r: Rect, s: impl Into<String>, color: ratatui::style::Color) {
    f.render_widget(
        Paragraph::new(s.into())
            .style(Style::new().fg(color))
            .wrap(Wrap { trim: false }),
        r,
    )
}
fn bar(f: &mut Frame, d: &mut Desk, r: Rect, p: Ink, items: &[(&str, &str)]) {
    let mut x = r.x;
    for &(label, cmd) in items {
        let w = label.chars().count() as u16 + 2;
        if x + w > r.right() {
            break;
        }
        let b = Rect::new(x, r.y, w, 1);
        let active = cmd.strip_prefix("page ") == Some(&d.page)
            || cmd
                .strip_prefix("tool ")
                .is_some_and(|k| k.starts_with(d.tool));
        let style = if active {
            Style::new().fg(p.base).bg(p.accent)
        } else {
            Style::new().fg(p.text).bg(p.panel)
        };
        f.render_widget(Paragraph::new(format!(" {label} ")).style(style), b);
        d.hits.push((b, cmd.into()));
        x += w + 1
    }
}
fn pixels(f: &mut Frame, a: &mut App, r: Rect, scope: bool) {
    if r.is_empty() {
        return;
    }
    let pick = a.cad_renderer.picker.as_ref();
    let d = &mut a.electrical;
    let (cw, ch) = a.studio.cell;
    let dx = (u32::from(r.width) * u32::from(cw)).max(1);
    let dy = (u32::from(r.height) * u32::from(ch)).max(1);
    let budget = if scope && a.playing {
        160_000.
    } else {
        580_000.
    };
    let limit = (budget / (f64::from(dx) * f64::from(dy))).sqrt();
    let scale = (1050. / dx as f64).min(550. / dy as f64).min(1.).min(limit);
    let (w, h) = (
        (f64::from(dx) * scale).round().max(1.) as u32,
        (f64::from(dy) * scale).round().max(1.) as u32,
    );
    if scope && (w < 105 || h < 48) {
        text(
            f,
            r,
            "Scope · enlarge viewport for graticule",
            crate::ui::palette(&a.store.config.theme).muted,
        );
        return;
    }
    if !scope {
        d.sheet_area = r;
        d.sheet_size = (w, h)
    }
    let key = (
        if scope {
            d.revision.wrapping_add(d.acquisitions)
        } else {
            d.revision
        },
        r,
        scope,
        a.protocol == "Monochrome luminance",
        scope && a.playing,
    );
    let i = usize::from(scope);
    if d.images[i].key != Some(key) {
        let frame = if scope {
            let Some(t) = &d.trace else {
                text(
                    f,
                    r,
                    &d.fault,
                    crate::ui::palette(&a.store.config.theme).accent,
                );
                return;
            };
            plate::scope(t, d.scope, w, h)
        } else {
            plate::sheet(d.c(), w, h, d.cam, &d.selected, d.pending.as_deref())
        };
        let mut img = frame.image();
        if key.3 {
            img = img.grayscale()
        }
        let fallback = Picker::halfblocks();
        d.images[i].toggle = !d.images[i].toggle;
        let id = d.native_id ^ (2 * i as u32) ^ u32::from(d.images[i].toggle);
        d.images[i].protocol = crate::visual::fixed_image(pick.unwrap_or(&fallback), img, r, id);
        d.frame_serial = d.frame_serial.wrapping_add(1);
        d.images[i].key = Some(key)
    }
    if let Some(img) = &d.images[i].protocol {
        f.render_widget(Image::new(img), r)
    }
}
fn plot(f: &mut Frame, r: Rect, p: Ink, name: &str, x: &str, y: &str, data: Vec<(f64, f64)>) {
    Plot {
        x: x.into(),
        y: y.into(),
        series: vec![Series {
            name: name.into(),
            data,
        }],
        scatter: false,
    }
    .draw(f, r, p, None, 0)
}
pub const HELP: &str = "ELECTRICAL LABORATORY\n\nCircuit   Choose R, C, L, V or wire. Click two grid positions to connect terminals. Select a junction to probe it. Node 0 is ground.\n\n:el example divider     :el set R2 2k     :el add R3 out 0 1k\n:el save NEW.json       :el open FILE     :el tab 1\n:el undo  /  redo       :el move NODE X Y\n\nScope   [ ] cursor    + - timebase    Space repeat / freeze    . acquire\n:el trigger rise 0      :el set drive sine      :el set hz 250\n\nLogic   :el logic blank    :el gate SUM XOR A B    :el logic dff\nCPU     :el asm MOV R0,7 | ADD R0,5 | HALT    . step    Space run/pause\n\n:capture Title | #tag     :electrical-note ID     :el export NEW.csv\n:electrical archive      :electrical semiconductor      :electrical signals";
pub fn draw(f: &mut Frame, r: Rect, a: &mut App, p: Ink) {
    let d = &mut a.electrical;
    d.hits.clear();
    d.sheet_area = Rect::default();
    let [title, tabs, tools, body] =
        Layout::vertical([Length(2), Length(2), Length(2), Min(1)]).areas(r);
    text(
        f,
        title,
        format!(
            "ELECTRICAL LABORATORY   /   {}     ·     LOCAL MODEL",
            d.page.to_ascii_uppercase()
        ),
        p.accent,
    );
    bar(
        f,
        d,
        tabs,
        p,
        &[
            ("Circuit", "page circuit"),
            ("Scope", "page scope"),
            ("Bode", "page bode"),
            ("Logic", "page logic"),
            ("CPU", "page cpu"),
            ("Spectrum", "page signals"),
            ("Devices", "device"),
            ("3D", "model"),
            ("Field", "field"),
            ("Archive", "archive"),
            ("Notes", "notes"),
        ],
    );
    match d.page.as_str() {
        "cpu" => {
            bar(
                f,
                d,
                tools,
                p,
                &[
                    ("Step", "step"),
                    ("Run / pause", "play"),
                    ("Reset", "reset"),
                    ("Fibonacci", "program fibonacci"),
                    ("Sum", "program sum"),
                ],
            );
            let [rom, reg] = Layout::horizontal([Percentage(54), Min(1)]).areas(body);
            let c = &d.cpu;
            let pc = c.pc.min(c.program.lines.len() - 1);
            let first = pc.saturating_sub((rom.height / 3) as usize);
            let mut cols = String::from("PROGRAM ROM      IR WORDS       ASSEMBLY\n\n");
            for (i, line) in c
                .program
                .lines
                .iter()
                .enumerate()
                .skip(first)
                .take(rom.height.saturating_sub(3) as usize)
            {
                let w = c.program.words[i];
                cols += &format!(
                    "{} {:02X}   {:04X} {:04X}   {}\n",
                    if i == pc { "▸" } else { " " },
                    i,
                    w[0],
                    w[1],
                    line
                )
            }
            if rom.height > 14 {
                cols += "\nRETIRED    PC → NEXT     INSTRUCTION  /  DATA BUS\n";
                for row in c
                    .trace
                    .iter()
                    .rev()
                    .take(7)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                {
                    let bus = row
                        .bus
                        .as_ref()
                        .map_or(String::new(), |(name, addr, value)| {
                            format!("  {name} [{addr:02X}]={value:04X}")
                        });
                    cols += &format!(
                        "           {:02X} → {:02X}       {}{}\n",
                        row.pc, row.next_pc, c.program.lines[row.pc], bus
                    );
                }
            }
            text(f, rom, cols, p.text);
            let mut s = format!(
                "ARC16  /  {}\n\nPC {:04X}    RETIRED {}\nZ {}   N {}   C {}\n\n",
                if c.halted { "HALTED" } else { "READY" },
                c.pc,
                c.trace.len(),
                c.flags.zero as u8,
                c.flags.negative as u8,
                c.flags.carry as u8
            );
            for i in 0..4 {
                s += &format!(
                    "R{i}  {:04X}      R{}  {:04X}\n",
                    c.regs[i],
                    i + 4,
                    c.regs[i + 4]
                )
            }
            s += "\nLAST DATA BUS\n";
            if let Some(op) = c.trace.last().and_then(|t| t.bus.as_ref()) {
                s += &format!("{}  [{:02X}]   {:04X}", op.0, op.1, op.2)
            } else {
                s += "Idle this instruction"
            }
            s += &format!("\n\nDATA RAM   [{:02X}…{:02X}]\n", d.addr, d.addr + 7);
            for ch in c.memory[d.addr..d.addr + 8].chunks(4) {
                s += &format!(
                    "{:04X}  {:04X}  {:04X}  {:04X}\n",
                    ch[0], ch[1], ch[2], ch[3]
                )
            }
            text(f, reg, s, p.blue);
        }
        "logic" => {
            bar(
                f,
                d,
                tools,
                p,
                &[
                    ("Full adder", "logic adder"),
                    ("DFF", "logic dff"),
                    ("Counter", "logic counter"),
                    ("Blank", "logic blank"),
                    ("XOR", "gate-tool XOR"),
                    ("AND", "gate-tool AND"),
                    ("OR", "gate-tool OR"),
                    ("NOT", "gate-tool NOT"),
                    ("DFF", "gate-tool DFF"),
                ],
            );
            let [l, r] = Layout::horizontal([Percentage(49), Min(1)]).areas(body);
            let [ports, l] = Layout::vertical([Length(3), Min(1)]).areas(l);
            let names: Vec<_> = d
                .net
                .inputs
                .iter()
                .chain(d.net.gates.iter().map(|g| &g.out))
                .map(|name| (name.clone(), format!("port {name}")))
                .collect();
            let items = names
                .iter()
                .map(|(label, cmd)| (label.as_str(), cmd.as_str()))
                .collect::<Vec<_>>();
            bar(f, d, ports, p, &items);
            let mut s = String::from("NETLIST   /   SINGLE-DRIVER SIGNALS\n\n");
            for g in &d.net.gates {
                s += &format!(
                    "{:<7} ← {:<5}  {}\n",
                    g.out,
                    format!("{:?}", g.gate).to_uppercase(),
                    g.inputs.join("  ")
                )
            }
            if let Ok(rows) = d.net.table() {
                let mut cols = d.net.inputs.clone();
                cols.extend(
                    d.net
                        .gates
                        .iter()
                        .filter(|gate| {
                            !d.net
                                .gates
                                .iter()
                                .any(|dest| dest.inputs.contains(&gate.out))
                        })
                        .map(|gate| gate.out.clone()),
                );
                s += "\nTRUTH TABLE\n";
                s += &cols.join("   ");
                s.push('\n');
                for v in rows {
                    s += &cols
                        .iter()
                        .map(|n| format!("{:<4}", v[n].digit()))
                        .collect::<String>();
                    s.push('\n')
                }
            }
            text(f, l, s, p.text);
            if let Ok(hist) = d.net.run() {
                let mut s = format!("TIMING DIAGRAM    τ = {} tick(s)\n\n", d.net.delay);
                let last = hist.last().map_or(0, |e| e.tick);
                let width = usize::from(r.width.saturating_sub(9)).clamp(4, 96);
                for name in d
                    .net
                    .inputs
                    .iter()
                    .chain(d.net.gates.iter().map(|g| &g.out))
                {
                    let mut line = String::new();
                    let mut prev = None;
                    for i in 0..width {
                        let t = i * usize::from(last) / (width - 1);
                        let b = hist
                            .iter()
                            .rev()
                            .find(|e| usize::from(e.tick) <= t)
                            .map(|e| e.signals[name].digit())
                            .unwrap_or('X');
                        line.push(if prev.is_some_and(|c| c != b) {
                            '│'
                        } else {
                            match b {
                                '1' => '▀',
                                '0' => '▁',
                                _ => '·',
                            }
                        });
                        prev = Some(b)
                    }
                    s += &format!("{name:<7}{line}\n")
                }
                s += &format!("\n0   …   {last} ticks\n{} recorded changes", hist.len());
                text(f, r, s, p.blue)
            }
        }
        "signals" | "bode" => {
            bar(
                f,
                d,
                tools,
                p,
                &[
                    ("Acquire", "acquire"),
                    ("Hann", "window hann"),
                    ("Rectangular", "window rect"),
                ],
            );
            let [l, r] = Layout::horizontal([Percentage(75), Min(1)]).areas(body);
            if d.page == "bode" {
                match solver::ac(d.c()) {
                    Ok(vals) => {
                        plot(
                            f,
                            l,
                            p,
                            "Voltage transfer",
                            "log10(f / Hz)",
                            "Magnitude / dB",
                            vals.iter()
                                .map(|v| (v.hz.log10(), 20. * v.gain.max(1e-14).log10()))
                                .collect(),
                        );
                        let k = d.scope.cursor.min(vals.len() - 1);
                        text(
                            f,
                            r,
                            format!(
                                "SWEEP REGISTER\n\n{:.3} Hz\n{:.5} V/V\n{:.3}°\n\n[ ] sample\n121 logarithmic points\nV1 drive = 1 V",
                                vals[k].hz, vals[k].gain, vals[k].phase_deg
                            ),
                            p.accent,
                        )
                    }
                    Err(e) => text(f, l, e.to_string(), p.text),
                }
            } else if let Some(t) = &d.trace {
                match super::instruments::spectrum(t, d.window) {
                    Ok(b) => {
                        let peak = b
                            .iter()
                            .skip(1)
                            .max_by(|a, b| a.peak_v.total_cmp(&b.peak_v))
                            .unwrap();
                        text(
                            f,
                            r,
                            format!(
                                "SPECTRUM\n\nPeak bin\n{:.2} Hz\n{:.3} V peak\n\n{} samples\n{} window",
                                peak.hz,
                                peak.peak_v,
                                t.time_s.len(),
                                if d.window { "Hann" } else { "Rectangular" }
                            ),
                            p.accent,
                        );
                        plot(
                            f,
                            l,
                            p,
                            "One-sided spectrum",
                            "Frequency / Hz",
                            "Amplitude / V",
                            b.iter().map(|v| (v.hz, v.peak_v)).collect(),
                        )
                    }
                    Err(e) => text(f, l, e.to_string(), p.text),
                }
            } else {
                text(f, l, &d.fault, p.text)
            }
        }
        _ => {
            bar(
                f,
                d,
                tools,
                p,
                &[
                    ("Pick", "tool ?"),
                    ("R", "tool R"),
                    ("C", "tool C"),
                    ("L", "tool L"),
                    ("V", "tool V"),
                    ("I", "tool I"),
                    ("Wire", "tool W"),
                    ("Node", "tool N"),
                    ("Blank", "blank"),
                    ("Undo", "undo"),
                    ("Redo", "redo"),
                    ("Acquire", "acquire"),
                    ("Next circuit", "next"),
                ],
            );
            let [canvas, ins] =
                Layout::horizontal([Min(1), Length(if body.width >= 80 { 27 } else { 0 })])
                    .areas(body);
            let page = d.page.clone();
            let name = d.c().name.clone();
            let pending = d.pending.clone();
            let mut s = format!(
                "CIRCUIT REGISTER\n\n{}   /   {}\nDocument {} of {}\n{} nodes · {} branches\n\n",
                name.to_uppercase(),
                d.c().probe,
                d.tab + 1,
                d.docs.len(),
                d.c().nodes.len(),
                d.c().parts.len()
            );
            if let Some(pt) = &d.point {
                s += &format!(
                    "DC OPERATING POINT\n{:+.5} V   {}\n",
                    pt.voltage[&d.c().probe],
                    d.c().probe
                );
                if let Some(part) = d.c().parts.iter().find(|v| v.id == d.selected) {
                    s += &format!(
                        "{:+.3} mA   {}\n{:+.4} mW\n",
                        pt.current[&part.id] * 1e3,
                        part.id,
                        pt.power[&part.id] * 1e3
                    )
                }
            } else {
                s += "DC unavailable\n"
            }
            if let Some(t) = &d.trace {
                let m = super::instruments::read(t, &t.output_v);
                let i = d.scope.cursor.min(t.time_s.len() - 1);
                s += &format!(
                    "\nACQUISITION   CH2\n{:.4} V rms\n{:.4} V pk-pk\n\nCURSOR A\n{:.4} ms\n{:+.4} V\n\n{} samples\n{:.3} ms/div",
                    m.rms_v,
                    m.peak_to_peak_v,
                    t.time_s[i] * 1e3,
                    t.output_v[i],
                    t.time_s.len(),
                    d.c().span * 100. / d.scope.zoom
                );
                if let Some(period) = m.period_s {
                    s += &format!("\n{:.2} Hz   {:.3} ms", 1. / period, period * 1000.)
                }
                if let Some(k) = d.scope.cursor_b {
                    let k = k.min(t.time_s.len() - 1);
                    s += &format!(
                        "\nB−A {:+.3} ms\n    {:+.4} V",
                        (t.time_s[k] - t.time_s[i]) * 1000.,
                        t.output_v[k] - t.output_v[i]
                    );
                }
            } else {
                s += &d.fault
            }
            if page == "analog" || page == "semiconductor" {
                let guide = super::circuit::principle(&name);
                s = format!(
                    "MODEL NOTES\n\n{}\n\n{}\n\n{}\n\n{}",
                    guide.0, guide.1, guide.2, s
                );
            }
            text(f, ins, s, p.text);
            let (upper, lower) = if page == "scope" {
                (Rect::default(), canvas)
            } else {
                let [u, l] = Layout::vertical([Percentage(58), Min(1)]).areas(canvas);
                (u, l)
            };
            if !upper.is_empty() {
                let [caption, img] = Layout::vertical([Length(1), Min(1)]).areas(upper);
                text(
                    f,
                    caption,
                    if let Some(n) = pending {
                        format!("FROM {n}   ·   choose the second terminal")
                    } else {
                        format!(
                            "SCHEMATIC   /   {}    ·    TOOL {}",
                            name.to_uppercase(),
                            d.tool
                        )
                    },
                    p.accent,
                );
                pixels(f, a, img, false)
            }
            let [caption, img] = Layout::vertical([Length(1), Min(1)]).areas(lower);
            text(
                f,
                caption,
                if page == "semiconductor" {
                    "MOS SWITCH   ·   threshold channel, insulated gate   /   drain response"
                } else {
                    "OSCILLOSCOPE   /   isolated acquisition    ·    time in milliseconds"
                },
                p.accent,
            );
            pixels(f, a, img, true);
        }
    }
}
pub fn backdrop(f: &mut Frame, r: Rect, p: Ink) {
    f.render_widget(Block::default().style(Style::new().bg(p.panel)), r);
    text(f, r, HELP, p.text)
}
