#![forbid(unsafe_code)]
mod adapter;
mod app;
mod astronomy;
mod cad;
mod datasets;
mod discovery;
mod electrical;
mod geometry;
mod math;
mod matter;
mod mechanics;
mod neuro;
mod plot;
mod quantum;
mod research;
mod storage;
mod tours;
mod ui;
mod visual;
mod workshop;
use anyhow::{Context, Result, bail, ensure};
use app::{ACTIVE, App, Screen};
use clap::{Parser, Subcommand};
use crossterm::{
    cursor::Show,
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode as K, KeyEventKind,
        KeyModifiers, MouseButton, MouseEventKind,
    },
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{Terminal, backend::CrosstermBackend, layout::Rect};
use ratatui_image::picker::Picker;
use std::{
    io::{self, IsTerminal},
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use storage::{Store, THEMES};
#[derive(Parser)]
#[command(
    name = "archimedes",
    version,
    about = "An offline-first, terminal-native scientific workstation for engineering, mathematics, quantum computing, astronomy, electronics and the exploration of matter"
)]
struct Args {
    #[arg(long, global = true)]
    skip_intro: bool,
    #[arg(long, global = true)]
    no_animation: bool,
    #[arg(long,global=true,value_parser=clap::builder::PossibleValuesParser::new(THEMES))]
    theme: Option<String>,
    #[arg(
        long,
        global = true,
        help = "Use Unicode half-block images without terminal probing"
    )]
    halfblocks: bool,
    #[arg(
        long,
        global = true,
        help = "JSON for diagnostics, catalogue search, mechanics and quantum results"
    )]
    json: bool,
    #[command(subcommand)]
    command: Option<Cmd>,
}
#[derive(Subcommand)]
enum Cmd {
    /// Open the Scientific Discovery Atlas.
    Atlas,
    /// Search local scientific records and notebook titles.
    Search {
        query: String,
    },
    /// Inspect and checksum embedded scientific datasets and visual assets.
    Datasets {
        id: Option<String>,
    },
    /// Molecular structures, periodic table, atomic orbitals, crystals and CMS events.
    Matter {
        #[arg(allow_negative_numbers = true)]
        args: Vec<String>,
    },
    /// Inspect a reconstructed neural circuit or compare simulated interventions.
    Neuro {
        #[arg(long)]
        pack: Option<PathBuf>,
        args: Vec<String>,
    },
    /// Electrical schematics, circuit analysis and educational computing.
    Electrical {
        args: Vec<String>,
    },
    /// Offline astronomical observatory, geometric states and sky charts.
    Astronomy {
        #[arg(allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Interactive scientific 3D viewport.
    Visualize {
        args: Vec<String>,
    },
    Cad {
        #[command(subcommand)]
        action: Option<Cad>,
    },
    Math {
        #[arg(value_parser=["pi"])]
        experiment: Option<String>,
    },
    Library {
        #[command(subcommand)]
        action: Option<Library>,
    },
    /// Open the circuit editor, quantum experiments or hardware adapter.
    #[command(
        after_help = "Topics: circuit, bloch, bell, deutsch, grover, qft, teleport, shor, slits, tunnel, random, crypto, history, hardware.
Use quantum run FILE --json for a local result. Use quantum hardware for the offline-first control center or quantum hardware doctor for adapter diagnostics."
    )]
    Quantum {
        #[arg(allow_negative_numbers = true)]
        args: Vec<String>,
    },
    /// Open an analytical mechanical experiment, or print its reproducible run record.
    Mechanics {
        #[arg(value_enum, default_value = "gears")]
        experiment: workshop::model::Kind,
        #[arg(long = "param", value_name = "NAME=VALUE")]
        parameters: Vec<String>,
        #[arg(long, default_value_t = 0)]
        steps: u32,
    },
    Simulate {
        #[arg(value_parser=["lever"])]
        model: String,
    },
    Gallery,
    Archive,
    Legacy,
    Doctor,
    Config,
}
#[derive(Subcommand)]
enum Cad {
    Open {
        file: PathBuf,
    },
    Example {
        name: String,
    },
    /// Export a drawing or supported exchange file; overwrite requires --force.
    Convert {
        input: PathBuf,
        output: PathBuf,
        #[arg(long)]
        force: bool,
    },
    Examples,
}
#[derive(Subcommand)]
enum Library {
    Search { query: String },
}
fn clean(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}
fn no_color() -> bool {
    std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty())
}
fn picker(force: bool) -> Picker {
    if force {
        Picker::halfblocks()
    } else {
        Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks())
    }
}
fn run() -> Result<()> {
    let args = Args::parse();
    let tty = io::stdin().is_terminal() && io::stdout().is_terminal();
    if let Some(Cmd::Neuro { args: parts, pack }) = &args.command
        && neuro::batch(parts, pack.as_deref(), args.json)?
    {
        return Ok(());
    }
    if let Some(Cmd::Matter { args: parts }) = &args.command
        && matter::batch(parts, args.json)?
    {
        return Ok(());
    }
    if let Some(Cmd::Datasets { id }) = &args.command {
        println!(
            "{}",
            serde_json::to_string_pretty(&datasets::inventory(id.as_deref())?)?
        );
        return Ok(());
    }
    if let Some(Cmd::Electrical { args }) = &args.command
        && electrical::batch(args)?
    {
        return Ok(());
    }
    if let Some(Cmd::Astronomy { args: parts }) = &args.command
        && astronomy::batch(parts)?
    {
        return Ok(());
    }
    if let Some(Cmd::Visualize { args: parts }) = &args.command
        && visual::batch(parts)?
    {
        return Ok(());
    }
    if matches!(args.command, Some(Cmd::Doctor)) {
        let store = Store::open();
        let images = storage::assets();
        let health = store.as_ref().ok().and_then(|s| {
            s.db.query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0))
                .ok()
        });
        let protocol = if tty {
            format!("{:?}", picker(args.halfblocks).protocol_type())
        } else {
            "unprobed (noninteractive)".into()
        };
        let ok = images.is_ok() && health.as_deref() == Some("ok");
        let dirs = Store::dirs()?;
        let config_file = dirs.config_dir().join("workstation.json");
        let report = serde_json::json!({
            "version":env!("CARGO_PKG_VERSION"),"host":std::env::consts::ARCH,
            "tty":tty,"cells":tty.then(crossterm::terminal::size).and_then(Result::ok),
            "term":std::env::var("TERM").ok(),"image_protocol":protocol,
            "renderer":if !tty{"unprobed".into()}else if no_color(){"Monochrome luminance".into()}else{protocol.clone()},
            "fallback":"Unicode halfblocks","asset_integrity":images.is_ok(),
            "database":health,"config_valid":storage::Config::load(&config_file).is_ok(),
            "storage":dirs.data_local_dir(),"config_file":config_file,
            "startup_error":store.err().map(|e|clean(&e.to_string()))
        });
        println!("{}", serde_json::to_string_pretty(&report)?);
        ensure!(ok, "Readiness check failed");
        return Ok(());
    }
    let mut store = Store::open()?;
    if let Some(Cmd::Search { query }) = &args.command {
        let hits = discovery::find(&store, query)?;
        println!("{}", serde_json::to_string_pretty(&hits)?);
        return Ok(());
    }
    if let Some(Cmd::Quantum { args: topics }) = &args.command {
        if topics.first().is_some_and(|t| t == "hardware") && topics.len() > 1 {
            println!(
                "{}",
                serde_json::to_string_pretty(&quantum::provider::hardware(&store, &topics[1..])?)?
            );
            return Ok(());
        }
        if args.json {
            let mut lab = quantum::Lab::new();
            match topics.as_slice() {
                [t, file] if t == "run" => lab.command(&format!(
                    "{} {file}",
                    if file.ends_with(".qasm") {
                        "import"
                    } else {
                        "load"
                    }
                ))?,
                [t] => lab.select(t)?,
                [] => (),
                _ => bail!("Use quantum run FILE --json or quantum bell --json"),
            };
            ensure!(
                matches!(lab.view.as_str(), "circuit" | "bloch"),
                "JSON state output requires a circuit"
            );
            lab.sample()?;
            println!("{}", serde_json::to_string_pretty(&lab.record())?);
            return Ok(());
        }
        ensure!(topics.len() <= 1, "Expected a single quantum topic");
    }
    if let Some(Cmd::Library {
        action: Some(Library::Search { query }),
    }) = &args.command
    {
        let found = store
            .search(query)?
            .into_iter()
            .map(|i| &store.entries[i])
            .collect::<Vec<_>>();
        if args.json {
            println!("{}", serde_json::to_string_pretty(&found)?)
        } else {
            for e in found {
                println!("{}  ·  {}", e.title, e.confidence)
            }
        }
        return Ok(());
    }
    if matches!(args.command, Some(Cmd::Config)) {
        println!(
            "{}",
            serde_json::to_string_pretty(
                &serde_json::json!({"path":store.config_file,"preferences":store.config})
            )?
        );
        return Ok(());
    }
    if let Some(Cmd::Mechanics {
        experiment,
        parameters,
        steps,
    }) = &args.command
        && args.json
    {
        let mut run = workshop::model::Run::new(*experiment);
        run.set(&parameters.join(" "))?;
        run.advance(*steps)?;
        println!("{}", serde_json::to_string_pretty(&run.record()?)?);
        return Ok(());
    }
    ensure!(
        !args.json,
        "JSON is available for doctor, config and library search"
    );
    if let Some(Cmd::Cad {
        action:
            Some(Cad::Convert {
                input,
                output,
                force,
            }),
    }) = &args.command
    {
        ensure!(
            *force || !output.try_exists()?,
            "Destination exists; use --force to authorize replacement"
        );
        let d = cad::io::import(input)?;
        cad::io::export(
            &d,
            output
                .extension()
                .and_then(|x| x.to_str())
                .context("Output needs a format extension")?,
            output,
            *force,
        )?;
        return Ok(());
    }
    if matches!(
        args.command,
        Some(Cmd::Cad {
            action: Some(Cad::Examples)
        })
    ) {
        for (n, _) in cad::examples::PLATES {
            println!("{n}")
        }
        return Ok(());
    }
    ensure!(tty, "Interactive mode requires a terminal");
    if let Some(theme) = args.theme {
        store.config.theme = theme
    }
    storage::assets()?;
    let photos = storage::PHOTOS
        .iter()
        .map(|bytes| image::load_from_memory(bytes))
        .collect::<image::ImageResult<Vec<_>>>()?;
    let cancelled = Arc::new(AtomicBool::new(false));
    #[cfg(unix)]
    for sig in [
        signal_hook::consts::SIGINT,
        signal_hook::consts::SIGTERM,
        signal_hook::consts::SIGHUP,
    ] {
        signal_hook::flag::register(sig, Arc::clone(&cancelled))?;
    }
    let _guard = enter_terminal()?;
    let mono = no_color();
    let pick = if !args.halfblocks
        && !mono
        && matches!(
            args.command,
            Some(
                Cmd::Neuro { .. }
                    | Cmd::Matter { .. }
                    | Cmd::Visualize { .. }
                    | Cmd::Astronomy { .. }
                    | Cmd::Electrical { .. }
            )
        ) {
        Picker::from_query_stdio_with_options(
            ratatui_image::picker::cap_parser::QueryStdioOptions {
                kitty_compression: true,
                ..Default::default()
            },
        )
        .unwrap_or_else(|_| Picker::halfblocks())
    } else {
        picker(args.halfblocks)
    };
    let protocol = format!("{:?}", pick.protocol_type());
    let thumbnails = if mono {
        photos
            .iter()
            .map(|im| im.thumbnail(320, 320).to_luma8())
            .collect()
    } else {
        vec![]
    };
    let images = photos
        .into_iter()
        .map(|img| pick.new_resize_protocol(img))
        .collect();
    let mut a = App::new(store, images, protocol);
    let cell = pick.font_size();
    a.studio.cell = (cell.width.max(1), cell.height.max(1));
    if !mono
        && !args.halfblocks
        && pick.protocol_type() != ratatui_image::picker::ProtocolType::Halfblocks
    {
        a.bench.renderer.picker = Some(pick.clone());
        a.cad_renderer.picker = Some(pick);
    }
    a.bench.viewport.cell = a.studio.cell;
    a.monochrome = thumbnails;
    if mono {
        a.protocol = "Monochrome luminance".into()
    }
    a.animation = !args.no_animation;
    a.intro = !args.skip_intro && args.command.is_none();
    match args.command {
        None | Some(Cmd::Atlas) => {
            a.command("atlas Archimedes")?;
        }
        Some(Cmd::Neuro { args, pack }) => {
            if let [cmd, name] = args.as_slice()
                && cmd == "recording"
            {
                neuro::recording::open(&mut a, name, pack.as_deref())?
            } else if let [cmd, name] = args.as_slice()
                && cmd == "morphology"
            {
                neuro::morphology::open(&mut a, name, pack.as_deref())?
            } else {
                neuro::open(&mut a, pack.as_deref())?
            }
        }
        Some(Cmd::Matter { args }) => {
            matter::open(&mut a, &args.iter().map(String::as_str).collect::<Vec<_>>())?
        }
        Some(Cmd::Electrical { args }) => electrical::studio::open(&mut a, &args.join(" "))?,
        Some(Cmd::Astronomy { args }) => astronomy::control::open(&mut a, &args.join(" "))?,
        Some(Cmd::Visualize { args }) => visual::open(&mut a, &args.join(" "))?,
        Some(Cmd::Cad { action }) => {
            a.section(0)?;
            if let Some(Cad::Example { name }) = &action {
                a.command(&format!("example {name}"))?;
            }
            if let Some(Cad::Open { file }) = action {
                a.studio.open(&a.store, &file)?
            }
        }
        Some(Cmd::Math { .. }) => a.section(1)?,
        Some(Cmd::Library { .. }) => a.section(3)?,
        Some(Cmd::Quantum { args }) => {
            a.quantum_topic(args.first().map_or("bell", String::as_str))?
        }
        Some(Cmd::Mechanics {
            experiment,
            parameters,
            steps,
        }) => {
            let mut r = workshop::model::Run::new(experiment);
            r.set(&parameters.join(" "))?;
            r.advance(steps)?;
            workshop::select(&mut a, r)?;
        }
        Some(Cmd::Simulate { .. }) => {
            a.section(2)?;
            a.legacy_lever = true;
        }
        Some(Cmd::Gallery) => a.section(4)?,
        Some(Cmd::Archive) => a.section(5)?,
        Some(Cmd::Legacy) => a.section(7)?,
        _ => (),
    }
    let mut term = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    term.clear()?;
    let mut dirty = true;
    let mut tick = Instant::now();
    let mut pending_event = None;
    while !cancelled.load(Ordering::Relaxed) {
        if std::mem::take(&mut a.open_fly) {
            restore();
            let run = neuro::fly(&[], None, &a.research.notebook);
            activate_terminal()?;
            term.clear()?;
            a.message = run.map_or_else(
                |e| clean(&e.to_string()),
                |()| "Returned from the embodied fly".into(),
            );
            dirty = true;
        }
        dirty |= quantum::control::poll(&mut a);
        if dirty {
            let electric_frame = a.electrical.frame_serial;
            let frame = a.visual.frame_serial;
            let started = Instant::now();
            term.draw(|f| ui::draw(f, &mut a))?;
            if a.electrical.frame_serial != electric_frame {
                a.electrical.presented(started, a.playing)
            }
            if a.visual.frame_serial != frame {
                a.visual.presented(started);
            }
            dirty = false
        }
        let mechanical = a.screen == Screen::Mechanics && !a.legacy_lever;
        let active = a.intro
            || a.playing
                && (a.screen != Screen::Neuro || a.input.is_none() && !a.help)
                && (a.screen != Screen::Electrical || a.input.is_none() && !a.help)
                && (a.screen != Screen::Visual
                    || a.input.is_none() && !a.help && !a.visual.catalogue)
                && (!mechanical
                    || (a.input.is_none()
                        && !a.help
                        && matches!(
                            a.bench.page,
                            workshop::Page::Assembly | workshop::Page::Plot
                        )));
        let interval = if a.intro {
            100
        } else if mechanical
            || matches!(
                a.screen,
                Screen::Visual | Screen::Electrical | Screen::Neuro
            )
        {
            83
        } else {
            650
        };
        let timeout = if active {
            Duration::from_millis(interval).saturating_sub(tick.elapsed())
        } else {
            Duration::from_millis(300)
        };
        if pending_event.is_some() || event::poll(timeout)? {
            let size = term.size()?;
            let r = Rect::new(0, 0, size.width, size.height);
            let next = match pending_event.take() {
                Some(e) => e,
                None => event::read()?,
            };
            let drag = match next {
                Event::Mouse(m)
                    if a.screen == Screen::Visual && matches!(m.kind, MouseEventKind::Drag(_)) =>
                {
                    Some(m.kind)
                }
                _ => None,
            };
            let passive = a.screen == Screen::Visual
                && matches!(next,Event::Mouse(m) if m.kind==MouseEventKind::Moved);
            match input(&mut a, next, r) {
                Ok(true) => break,
                Ok(false) => (),
                Err(e) => a.message = clean(&e.to_string()),
            }
            if !a.animation && a.playing {
                a.playing = false;
                a.message = "Continuous playback disabled by reduced motion. Use the workspace step control.".into();
            }
            dirty |= !passive;
            // Apply queued orbit samples in order, then present their most recent pose.
            if let Some(kind) = drag {
                for _ in 0..32 {
                    if !event::poll(Duration::ZERO)? {
                        break;
                    }
                    let next = event::read()?;
                    if let Event::Mouse(m) = next
                        && m.kind == kind
                    {
                        visual::mouse(&mut a, m);
                    } else {
                        pending_event = Some(next);
                        break;
                    }
                }
            }
        }
        if active && tick.elapsed() >= Duration::from_millis(interval) {
            tick = Instant::now();
            if a.intro {
                a.step += if a.animation { 1 } else { 9 };
                if a.step >= 9 {
                    a.intro = false
                }
            } else if a.playing
                && a.screen == Screen::Visual
                && a.input.is_none()
                && !a.help
                && !a.visual.catalogue
            {
                let n = if a.selected == 11 {
                    a.visual.speed
                } else {
                    5 * a.visual.speed
                };
                if let Err(e) = visual::advance(&mut a, n) {
                    a.playing = false;
                    a.message = clean(&e.to_string());
                }
            } else if a.playing && a.screen == Screen::Neuro {
                neuro::tick(&mut a)?;
            } else if a.playing && a.screen == Screen::Electrical {
                match electrical::input::tick(&mut a.electrical) {
                    Ok(on) => a.playing = on,
                    Err(e) => {
                        a.playing = false;
                        a.message = clean(&e.to_string())
                    }
                }
            } else if a.playing && a.screen == Screen::Quantum {
                a.quantum.move_step(1)?;
                a.playing = a.quantum.step < a.quantum.circuit.ops.len();
            } else if mechanical && a.playing && a.input.is_none() && !a.help {
                let count = (5 * a.bench.speed).min(workshop::model::MAX_STEP - a.bench.run.step);
                a.bench.advance(count)?;
                if a.bench.run.step == workshop::model::MAX_STEP {
                    a.playing = false;
                }
            } else if a.playing && a.screen == Screen::Math {
                a.level = (a.level + 1) % 7
            }
            dirty = true
        }
    }
    Ok(())
}
static TERMINAL_ACTIVE: AtomicBool = AtomicBool::new(false);
struct Guard;
fn enter_terminal() -> Result<Guard> {
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        restore();
        old(p)
    }));
    let guard = Guard;
    activate_terminal()?;
    Ok(guard)
}
fn activate_terminal() -> Result<()> {
    TERMINAL_ACTIVE.store(true, Ordering::SeqCst);
    crossterm::terminal::enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen, EnableMouseCapture)?;
    Ok(())
}
impl Drop for Guard {
    fn drop(&mut self) {
        restore()
    }
}
fn restore() {
    if !TERMINAL_ACTIVE.swap(false, Ordering::SeqCst) {
        return;
    }
    let _ = execute!(
        io::stdout(),
        DisableMouseCapture,
        Show,
        LeaveAlternateScreen
    );
    let _ = crossterm::terminal::disable_raw_mode();
}
fn input(a: &mut App, e: Event, r: Rect) -> Result<bool> {
    if let Event::Mouse(m) = e {
        if a.input.is_some() || a.help {
            return Ok(false);
        }
        if a.screen == Screen::Neuro {
            neuro::mouse(a, m);
            return Ok(false);
        }
        if a.screen == Screen::Matter {
            matter::mouse(a, m)?;
            return Ok(false);
        }
        if a.screen == Screen::Electrical {
            electrical::input::mouse(a, m)?;
            return Ok(false);
        }
        if a.screen == Screen::Visual {
            visual::mouse(a, m);
            return Ok(false);
        }
        if a.screen == Screen::Quantum && a.quantum.view == "hardware" {
            match m.kind {
                MouseEventKind::Down(MouseButton::Right) => {
                    quantum::control::drag(a, (m.column, m.row), true)
                }
                MouseEventKind::Drag(MouseButton::Right) => {
                    quantum::control::drag(a, (m.column, m.row), false)
                }
                MouseEventKind::Up(MouseButton::Right) => a.hardware.drag = None,
                MouseEventKind::Down(MouseButton::Left) => {
                    quantum::control::pointer(a, m.column, m.row, 0)
                }
                MouseEventKind::ScrollUp => quantum::control::pointer(a, m.column, m.row, 1),
                MouseEventKind::ScrollDown => quantum::control::pointer(a, m.column, m.row, -1),
                _ => (),
            }
            return Ok(false);
        }
        if a.screen == Screen::Mechanics && !a.legacy_lever {
            use crossterm::event::MouseEventKind as M;
            let pos = (m.column, m.row).into();
            if m.kind == M::Down(MouseButton::Left)
                && let Some((_, cmd)) = a.bench.hits.iter().find(|(r, _)| r.contains(pos))
            {
                let cmd = cmd.clone();
                a.command(&cmd)?;
            } else if a.bench.page == workshop::Page::Plot
                && a.bench.viewport.canvas.contains(pos)
                && matches!(m.kind, M::ScrollUp | M::ScrollDown)
            {
                a.command(if m.kind == M::ScrollUp {
                    "zoom 1.25"
                } else {
                    "zoom 0.8"
                })?;
            } else if a.bench.viewport.canvas.contains(pos)
                && a.bench.page == workshop::Page::Assembly
            {
                let v = &mut a.bench.viewport;
                let at = v.world(m.column, m.row);
                match m.kind {
                    M::ScrollUp | M::ScrollDown => v
                        .tab_mut()
                        .camera
                        .zoom(at, if m.kind == M::ScrollUp { 0.8 } else { 1.25 }),
                    M::Down(MouseButton::Right) => v.pan = Some(at),
                    M::Drag(MouseButton::Right) => {
                        if let Some(anchor) = v.pan {
                            let c = v.tab().camera.center.plus(anchor.minus(at));
                            if c.valid() {
                                v.tab_mut().camera.center = c;
                            }
                        }
                    }
                    M::Up(MouseButton::Right) => v.pan = None,
                    _ => (),
                }
            }
            return Ok(false);
        }
        if a.screen == Screen::Cad
            && (a.studio.full
                || a.studio.canvas.contains((m.column, m.row).into())
                || a.studio
                    .actions
                    .iter()
                    .any(|(r, _)| r.contains((m.column, m.row).into())))
        {
            if let Some(msg) = a.studio.mouse(m, &a.store)? {
                a.message = msg
            }
            return Ok(false);
        }
        let (_, side, main, _) = ui::areas(r);
        let nav = if side.width == 0 && a.screen == Screen::Index {
            main
        } else {
            side
        };
        if a.screen == Screen::Graph && main.contains((m.column, m.row).into()) {
            match m.kind {
                MouseEventKind::ScrollDown | MouseEventKind::ScrollUp => {
                    a.research.zoom = (a.research.zoom
                        * if m.kind == MouseEventKind::ScrollUp {
                            1.2
                        } else {
                            1. / 1.2
                        })
                    .clamp(0.4, 2.5);
                    return Ok(false);
                }
                MouseEventKind::Down(MouseButton::Left) => {
                    a.research.drag = Some((m.column, m.row))
                }
                MouseEventKind::Drag(MouseButton::Left) => {
                    if let Some((x, y)) = a.research.drag.replace((m.column, m.row)) {
                        a.research.pan.0 += (m.column as i32) - (x as i32);
                        a.research.pan.1 += m.row as i32 - y as i32;
                    }
                    return Ok(false);
                }
                MouseEventKind::Up(_) => a.research.drag = None,
                _ => (),
            }
        }
        match m.kind {
            MouseEventKind::ScrollDown => a.cycle(1)?,
            MouseEventKind::ScrollUp => a.cycle(-1)?,
            MouseEventKind::Down(MouseButton::Left)
                if m.column >= nav.x && m.column < nav.right() =>
            {
                for i in ACTIVE {
                    if ui::nav_y(nav, i) == m.row {
                        a.section(i)?;
                        break;
                    }
                }
            }
            MouseEventKind::Down(MouseButton::Left) if a.screen == Screen::Quantum => {
                let body = main.inner(ratatui::layout::Margin::new(
                    if main.width > 60 { 3 } else { 1 },
                    1,
                ));
                quantum::view::circuit_hit(&mut a.quantum, body, m.column, m.row)?
            }
            MouseEventKind::Down(MouseButton::Left) if a.screen == Screen::Graph => {
                if let Some((_, i)) = a
                    .research
                    .hits
                    .iter()
                    .find(|(r, _)| r.contains((m.column, m.row).into()))
                {
                    a.research.node = *i;
                    a.research.relation = 0
                }
            }
            _ => (),
        }
        return Ok(false);
    }
    let Event::Key(k) = e else { return Ok(false) };
    if k.kind == KeyEventKind::Release {
        return Ok(false);
    }
    if k.modifiers.contains(KeyModifiers::CONTROL) && k.code == K::Char('c') {
        return Ok(true);
    }
    a.intro = false;
    if let Some(buf) = &mut a.input {
        match k.code {
            K::Esc => a.input = None,
            K::Up | K::Down if a.screen == Screen::Cad && !a.searching => {
                let n = a.studio.hist.len();
                a.studio.history_index = if k.code == K::Up {
                    a.studio.history_index.saturating_sub(1)
                } else {
                    (a.studio.history_index + 1).min(n)
                };
                *buf = a
                    .studio
                    .hist
                    .get(a.studio.history_index)
                    .cloned()
                    .unwrap_or_default();
            }
            K::Up | K::Down if !a.searching => {
                a.history_cursor = if k.code == K::Up {
                    a.history_cursor.saturating_sub(1)
                } else {
                    (a.history_cursor + 1).min(a.history.len())
                };
                *buf = a.history.get(a.history_cursor).cloned().unwrap_or_default();
            }
            K::Tab if !a.searching => {
                if let Some(name) = ui::suggestions(a.screen)
                    .into_iter()
                    .find(|name| name.starts_with(buf.as_str()))
                {
                    *buf = name.to_string();
                }
            }
            K::Backspace => {
                buf.pop();
            }
            K::Char(c) if !c.is_control() && buf.len() < 1024 => buf.push(c),
            K::Enter => {
                let s = a.input.take().unwrap_or_default();
                if a.searching {
                    discovery::search(a, &s)?
                } else {
                    if !s.is_empty() {
                        if a.history.len() == 64 {
                            a.history.remove(0);
                        }
                        a.history.push(s.clone());
                        a.history_cursor = a.history.len();
                    }
                    a.command(&s)?
                }
            }
            _ => (),
        }
        return Ok(false);
    }
    if k.code == K::F(1) {
        a.help = !a.help;
        return Ok(false);
    }
    if a.help {
        a.help = false;
        return Ok(false);
    }
    if matches!(k.code, K::Char('q' | 'Q')) && a.studio.tabs.iter().any(|t| t.dirty) {
        if a.quit_pending {
            return Ok(true);
        }
        a.quit_pending = true;
        a.message =
            "Unsaved drawings have recovery copies. Q again to leave, any other key to stay."
                .into();
        return Ok(false);
    }
    a.quit_pending = false;
    if k.code == K::Char('v')
        && matches!(
            a.screen,
            Screen::Mechanics | Screen::Quantum | Screen::Gallery | Screen::Read(_)
        )
    {
        a.command("view3d")?;
        return Ok(false);
    }
    if neuro::recording::key(a, k.code) || neuro::key(a, k.code)? {
        return Ok(false);
    }
    if matter::key(a, k.code)? {
        return Ok(false);
    }
    if a.screen == Screen::Electrical && electrical::input::key(a, k.code)? {
        return Ok(false);
    }
    if a.screen == Screen::Visual && visual::key(a, k.code)? {
        return Ok(false);
    }
    if a.screen == Screen::Mechanics && !a.legacy_lever {
        use workshop::{Page, model::KINDS};
        if a.bench.page == Page::Index {
            let n = KINDS.len();
            match k.code {
                K::Up | K::Left => {
                    a.bench.index_cursor = (a.bench.index_cursor + n - 1) % n;
                    return Ok(false);
                }
                K::Tab | K::Down | K::Right => {
                    a.bench.index_cursor = (a.bench.index_cursor + 1) % n;
                    return Ok(false);
                }
                K::Enter => {
                    a.command(&format!("mechanics {}", KINDS[a.bench.index_cursor].key()))?;
                    return Ok(false);
                }
                _ => {}
            }
        }
        if a.bench.page == Page::Theory && matches!(k.code, K::Up | K::Down) {
            a.bench.theory_scroll = if k.code == K::Up {
                a.bench.theory_scroll.saturating_sub(1)
            } else {
                a.bench.theory_scroll.saturating_add(1)
            };
            return Ok(false);
        }
        let cmd = match k.code {
            K::Char(' ') => Some("play"),
            K::Char('.') => Some("step"),
            K::Char('r') => Some("reset"),
            K::Char('p') => Some("plot"),
            K::Char('v') => Some("view"),
            K::Char('e') => Some("equations"),
            K::Char('m') => Some("series"),
            K::Char('x') => Some("experiments"),
            K::Char('a') => Some("assembly"),
            K::Char('o') => Some("overlay"),
            K::F(2) => Some("parameters"),
            K::Char('+') => Some("adjust +"),
            K::Char('-') => Some("adjust -"),
            K::Tab | K::Down | K::Up => {
                let n = a.bench.run.kind.params().len();
                let i = if k.code == K::Up {
                    (a.bench.selected + n - 1) % n
                } else {
                    (a.bench.selected + 1) % n
                };
                a.command(&format!("parameter {i}"))?;
                return Ok(false);
            }
            K::Char('[') | K::Char(']') => {
                let c = &mut a.bench.cursor;
                *c = if k.code == K::Char('[') {
                    c.saturating_sub(1)
                } else {
                    c.saturating_add(1)
                };
                return Ok(false);
            }
            _ => None,
        };
        if let Some(cmd) = cmd {
            a.command(cmd)?;
            return Ok(false);
        }
    }
    if a.screen == Screen::Cad {
        let action = match k.code {
            K::Esc
                if a.studio.tool != "select"
                    || a.studio.plates
                    || a.studio.tools
                    || a.studio.pending.is_some() =>
            {
                Some("cancel")
            }
            K::F(2) => Some("panel"),
            K::F(3) => Some("fullscreen"),
            K::Delete => Some("delete"),
            K::Enter
                if matches!(a.studio.tool.as_str(), "polygon" | "polyline")
                    && !a.studio.points.is_empty() =>
            {
                Some("finish")
            }
            K::Enter => Some("repeat"),
            K::Char('+') => Some("zoom 1.25"),
            K::Char('-') => Some("zoom 0.8"),
            K::Tab => {
                let n = (a.studio.active + 1) % a.studio.tabs.len() + 1;
                a.command(&format!("tab {n}"))?;
                return Ok(false);
            }
            K::Left | K::Right | K::Up | K::Down => {
                let (x, y) = match k.code {
                    K::Left => (-3., 0.),
                    K::Right => (3., 0.),
                    K::Up => (0., 2.),
                    _ => (0., -2.),
                };
                a.studio.pan_cells(x, y);
                return Ok(false);
            }
            _ => None,
        };
        if let Some(cmd) = action {
            a.command(cmd)?;
            return Ok(false);
        }
    }
    if a.screen == Screen::Quantum && quantum_key(a, k.code)? {
        return Ok(false);
    }
    if a.screen == Screen::Graph {
        match k.code {
            K::Char(']') => a.research.relation = a.research.relation.wrapping_add(1),
            K::Right => a.research.pan.0 -= 3,
            K::Left => a.research.pan.0 += 3,
            K::Up => a.research.pan.1 += 2,
            K::Down => a.research.pan.1 -= 2,
            K::Char('+') => a.research.zoom = (a.research.zoom * 1.2).min(2.5),
            K::Char('-') => a.research.zoom = (a.research.zoom / 1.2).max(0.4),
            K::Enter => research::open_node(a)?,
            K::Char('e') => research::experiment(a)?,
            _ => {}
        }
        if matches!(
            k.code,
            K::Left | K::Right | K::Up | K::Down | K::Char('+' | '-' | ']' | 'e') | K::Enter
        ) {
            return Ok(false);
        }
    }
    match k.code {
        K::Char('q' | 'Q') => return Ok(true),
        K::Esc => {
            a.screen = Screen::Index;
            a.playing = false;
            a.message.clear()
        }
        K::Char('/' | ':') => {
            a.input = Some(String::new());
            a.searching = k.code == K::Char('/')
        }
        K::Char(c) if c == a.store.config.down => a.cycle(1)?,
        K::Char(c) if c == a.store.config.up => a.cycle(-1)?,
        K::Down | K::Tab => a.cycle(1)?,
        K::Up | K::BackTab => a.cycle(-1)?,
        K::Right | K::Left => {
            let d = if k.code == K::Right { 1 } else { -1 };
            if let Screen::Read(i) = a.screen {
                let chapters = [0, 1, 2, 117];
                if let Some(pos) = chapters.iter().position(|id| *id == a.store.entries[i].id) {
                    let id = chapters[(pos as i32 + d).rem_euclid(chapters.len() as i32) as usize];
                    if let Some(j) = a.store.entries.iter().position(|e| e.id == id) {
                        a.read(j)?;
                    }
                }
            } else if !matches!(a.screen, Screen::Read(_)) {
                a.cycle(d)?
            }
        }
        K::Char('g') if matches!(a.screen, Screen::Read(_) | Screen::Archive) => {
            research::command(a, "graph")?;
        }
        K::Char('i') if matches!(a.screen, Screen::Read(_)) => a.illustration = !a.illustration,
        K::Char('e') if matches!(a.screen, Screen::Read(_)) => research::experiment(a)?,
        K::Enter => match a.screen {
            Screen::Archive => research::division(a)?,
            Screen::Index => a.section(a.selected)?,
            Screen::Gallery => a.expanded = !a.expanded,
            Screen::Results => {
                if let Some(hit) = a
                    .discoveries
                    .as_ref()
                    .and_then(|h| h.get(a.hitsel))
                    .cloned()
                {
                    hit.open(a)?;
                } else if let Some(&i) = a.results.get(a.hitsel) {
                    a.read(i)?
                }
            }
            _ => (),
        },
        K::Char('[' | ']') if matches!(a.screen, Screen::Read(_)) => {
            a.read_width = if k.code == K::Char('[') {
                a.read_width.saturating_sub(4)
            } else {
                a.read_width + 4
            }
            .clamp(32, 100);
            a.scroll = 0
        }
        K::Char('b') => {
            if a.screen == Screen::Graph {
                crate::research::bookmark_node(a)?;
            }
            if let Screen::Read(i) = a.screen {
                a.message = if a.store.bookmark(i)? {
                    "Bookmark saved"
                } else {
                    "Bookmark removed"
                }
                .into()
            }
        }
        K::Char(' ') if a.screen == Screen::Math => {
            if !a.animation {
                bail!("Animation disabled for this session")
            }
            a.playing = !a.playing
        }
        K::Char('r') if a.screen == Screen::Math => {
            a.level = 0;
            a.playing = false
        }
        K::Char('u' | 'r') if a.screen == Screen::Cad => a.command(if k.code == K::Char('u') {
            "undo"
        } else {
            "redo"
        })?,
        _ => (),
    }
    Ok(false)
}
fn quantum_key(a: &mut App, key: K) -> Result<bool> {
    if a.quantum.view == "hardware" && quantum::control::key(a, key)? {
        return Ok(true);
    }
    let l = &mut a.quantum;
    match key {
        K::Char(c @ '1'..='9') if l.view == "crypto" => {
            let model = c >= '6';
            let output = if model {
                quantum::information::demonstrate(c, &a.sample_message, l.seed)
            } else {
                quantum::provider::crypto(c, &a.sample_message)?
            };
            l.observation = Some(serde_json::json!({
                "origin": if model { "LOCAL SIMULATION" } else { "LOCAL CRYPTOGRAPHIC OPERATION" },
                "engine": if model { "archimedes-information-v1" } else { "archimedes-crypto-adapter-v1" },
                "operation": c, "message": a.sample_message, "seed": model.then_some(l.seed), "result": output
            }));
            l.output = output;
        }
        K::Char('1' | '2' | '3') if l.view == "random" => l.random(match key {
            K::Char('1') => "prng",
            K::Char('2') => "os",
            _ => "measurement",
        })?,
        K::Left | K::Right if matches!(l.view.as_str(), "slits" | "tunnel") => {
            l.parameter = (l.parameter + if key == K::Left { -0.2 } else { 0.2 }).clamp(0.1, 12.)
        }
        K::Char('o') => {
            let id = match l.view.as_str() {
                "crypto" => 104,
                "slits" | "bloch" => 101,
                "hardware" => 103,
                "tunnel" => 107,
                _ if l.title == "GROVER" || l.title == "SHOR" || l.title == "QFT" => 102,
                _ => 100,
            };
            a.read(a.store.entries.iter().position(|e| e.id == id).unwrap())?
        }
        _ if !matches!(l.view.as_str(), "circuit" | "bloch") => return Ok(false),
        K::Left => l.move_step(-1)?,
        K::Right => l.move_step(1)?,
        K::Char('h' | 'x') => {
            if let K::Char(c) = key {
                l.insert(&format!("{c} {}", l.wire))?
            }
        }
        K::Char('s') => l.sample()?,
        K::Char('u') => l.command("undo")?,
        K::Char('r') => l.command("redo")?,
        K::Char('[') => l.rotation -= 0.16,
        K::Char(']') => l.rotation += 0.16,
        K::Delete | K::Backspace => l.command("delete")?,
        K::Char(' ') => {
            ensure!(a.animation, "Animation disabled");
            if l.step == l.circuit.ops.len() {
                l.step = 0;
                l.refresh()?
            }
            a.playing = !a.playing;
            return Ok(true);
        }
        _ => return Ok(false),
    }
    a.playing = false;
    Ok(true)
}
fn main() {
    if let Err(e) = run() {
        tracing::error!(error=%e,"Workstation stopped");
        eprintln!("archimedes: {}", clean(&format!("{e:#}")));
        std::process::exit(1)
    }
}

#[cfg(test)]
mod interaction_tests {
    use super::*;
    use crossterm::event::{KeyEvent, MouseEvent};
    use ratatui::backend::TestBackend;
    #[cfg(unix)]
    #[test]
    fn panic_cleanup() -> Result<()> {
        if std::env::var_os("ARCHIMEDES_PANIC_FIXTURE").is_some() {
            let _guard = enter_terminal()?;
            panic!("PTY cleanup fixture");
        }
        let status = std::process::Command::new("python3")
            .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/terminal.py"))
            .arg("TerminalTest.test_panic_path")
            .env("ARCHIMEDES_PANIC_BINARY", std::env::current_exe()?)
            .status()?;
        ensure!(status.success(), "Panic restoration PTY check failed");
        Ok(())
    }
    #[test]
    fn electrical_partial_netlist_and_small_viewports() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let mut a = App::new(
            Store::at(tmp.path(), tmp.path())?,
            vec![],
            "Halfblocks".into(),
        );
        a.command("electrical logic blank")?;
        for command in [
            "el gate P XOR A B",
            "el gate SUM XOR P C",
            "el gate CARRY AND A B",
            "el page circuit",
            "el page scope",
            "el page cpu",
        ] {
            a.command(command)?;
            for size in [(110, 34), (39, 15)] {
                let mut t = Terminal::new(TestBackend::new(size.0, size.1))?;
                t.draw(|f| ui::draw(f, &mut a))?;
            }
        }
        Ok(())
    }
    #[test]
    fn navigation_recovery_and_resizing() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let store = Store::at(tmp.path(), tmp.path())?;
        let proto = Picker::halfblocks();
        let pictures = storage::PHOTOS
            .iter()
            .map(|b| proto.new_resize_protocol(image::load_from_memory(b).unwrap()))
            .collect();
        let mut a = App::new(store, pictures, "Halfblocks".into());
        for (w, h) in [(116, 36), (72, 24), (50, 18), (1, 1)] {
            let mut t = Terminal::new(TestBackend::new(w, h))?;
            t.draw(|f| ui::draw(f, &mut a))?;
            if w > 1 {
                assert!(
                    t.backend()
                        .buffer()
                        .content
                        .iter()
                        .any(|c| c.symbol() == "A")
                );
            }
        }
        let area = Rect::new(0, 0, 116, 36);
        input(
            &mut a,
            Event::Key(KeyEvent::new(K::Down, KeyModifiers::NONE)),
            area,
        )?;
        assert_eq!(a.selected, 1);
        input(
            &mut a,
            Event::Key(KeyEvent::new(K::Enter, KeyModifiers::NONE)),
            area,
        )?;
        assert_eq!(a.screen, Screen::Math);
        let side = ui::areas(area).1;
        input(
            &mut a,
            Event::Mouse(MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: 3,
                row: ui::nav_y(side, 0),
                modifiers: KeyModifiers::NONE,
            }),
            area,
        )?;
        assert_eq!(a.screen, Screen::Cad);
        a.command("tutorial")?;
        a.command("line 0,0 80,0")?;
        a.command("circle 0,0 12")?;
        assert_eq!(a.studio.guide, 3);
        a.command("undo")?;
        assert_eq!(a.studio.tab().d.entities.len(), 1);
        a.command("redo")?;
        assert_eq!(a.studio.tab().d.entities.len(), 2);
        a.studio.tab_mut().d = cad::model::Drawing::default();
        a.command("recover")?;
        assert_eq!(a.studio.tab().d.entities.len(), 2);
        Ok(())
    }
}
