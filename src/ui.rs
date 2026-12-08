use crate::{
    app::{ACTIVE, App, SECTIONS, Screen},
    geometry::Point,
    math,
};
use ratatui::{
    Frame,
    layout::{
        Constraint::{Length, Min, Percentage},
        Layout, Margin, Rect,
    },
    style::{Color, Modifier, Style},
    symbols::Marker,
    widgets::{
        Block, Borders, Paragraph, Wrap,
        canvas::{Canvas, Circle, Context, Line as Segment},
    },
};
use ratatui_image::{FilterType, Resize, StatefulImage};
#[derive(Clone, Copy)]
pub(crate) struct Ink {
    pub(crate) base: Color,
    pub(crate) panel: Color,
    pub(crate) text: Color,
    pub(crate) accent: Color,
    pub(crate) muted: Color,
    pub(crate) blue: Color,
}
pub(crate) fn palette(s: &str) -> Ink {
    let colors = match s {
        "alexandria" => [0xd6c7a5, 0xe7dfc9, 0x29281e, 0x734a23, 0x545345, 0x355461],
        "blueprint" => [0x10202d, 0x192e41, 0xe5edf0, 0xb9d8e2, 0x91adbd, 0x80c4e1],
        "archive" => [0x121914, 0x1b241e, 0xd9e2d4, 0xb0c599, 0x93a28d, 0x99beb1],
        "phosphor" => [0x081108, 0x101e12, 0xc4e7aa, 0xb3d98b, 0x91aa83, 0x9dd99a],
        _ => [0x101210, 0x191c19, 0xe7dfc9, 0xb39a68, 0x9ba692, 0x7295a3],
    };
    let [base, panel, text, accent, muted, blue] =
        colors.map(|v| Color::Rgb((v >> 16) as u8, (v >> 8) as u8, v as u8));
    Ink {
        base,
        panel,
        text,
        accent,
        muted,
        blue,
    }
}
fn inset(r: Rect, x: u16, y: u16) -> Rect {
    r.inner(Margin::new(x, y))
}
fn words(f: &mut Frame, r: Rect, s: impl Into<String>, c: Color) {
    f.render_widget(
        Paragraph::new(s.into())
            .style(Style::new().fg(c))
            .wrap(Wrap { trim: false }),
        r,
    )
}
fn row(r: Rect, y: u16) -> Rect {
    Rect::new(
        r.x,
        r.y.saturating_add(y),
        r.width,
        r.height.saturating_sub(y).min(1),
    )
}
fn fill(f: &mut Frame, r: Rect, c: Color) {
    f.render_widget(Block::new().style(Style::new().bg(c)), r)
}
pub fn areas(r: Rect) -> (Rect, Rect, Rect, Rect) {
    let [top, mid, foot] = Layout::vertical([Length(3), Min(1), Length(3)]).areas(r);
    let [side, main] = Layout::horizontal([
        Length(if r.width >= 98 {
            31
        } else if r.width >= 72 {
            23
        } else {
            0
        }),
        Min(1),
    ])
    .areas(mid);
    (top, side, main, foot)
}
pub fn nav_y(side: Rect, index: usize) -> u16 {
    side.y + 2 + index as u16 * if side.height >= 31 { 2 } else { 1 }
}
pub fn draw(f: &mut Frame, a: &mut App) {
    let r = f.area();
    let p = palette(&a.store.config.theme);
    fill(f, r, p.base);
    if r.width < 39 || r.height < 15 {
        words(
            f,
            r,
            "ARCHIMEDES\nEnlarge to 39 × 15 cells.\nQ  Quit",
            p.text,
        );
        return;
    }
    let (top, mut side, mut main, foot) = areas(r);
    if matches!(
        a.screen,
        Screen::Recording | Screen::Neuro | Screen::Matter | Screen::Visual | Screen::Electrical
    ) || a.screen == Screen::Quantum && a.quantum.view == "hardware"
        || a.screen == Screen::Cad && a.studio.full
        || a.screen == Screen::Mechanics && !a.legacy_lever
    {
        main = Rect::new(r.x, main.y, r.width, main.height);
        side.width = 0;
    }
    f.render_widget(
        Block::new()
            .borders(Borders::BOTTOM)
            .border_style(Style::new().fg(p.accent)),
        top,
    );
    words(f, row(inset(top, 2, 0), 1), "A R C H I M E D E S", p.text);
    let tag = format!(
        "{}    v{}",
        if crate::quantum::control::pending(a) {
            "PROVIDER TASK"
        } else {
            "LOCAL  /  OFFLINE"
        },
        env!("CARGO_PKG_VERSION")
    );
    if top.width > 55 {
        words(
            f,
            Rect::new(
                top.right() - tag.len() as u16 - 2,
                top.y + 1,
                tag.len() as u16,
                1,
            ),
            tag,
            p.muted,
        )
    }
    if side.width > 0
        || a.screen == Screen::Index && r.width < 72 && !a.intro && !a.help && a.input.is_none()
    {
        let nav = if side.width == 0 { main } else { side };
        fill(f, nav, p.panel);
        words(f, row(inset(nav, 2, 0), 0), "COLLECTION INDEX", p.accent);
        for (i, name) in SECTIONS.iter().enumerate() {
            let y = nav_y(nav, i);
            if y >= nav.bottom() {
                break;
            }
            let selected = i == a.selected;
            let rect = Rect::new(nav.x + 1, y, nav.width - 2, 1);
            if selected {
                fill(f, rect, p.accent)
            }
            let short = [
                "Drafting",
                "Mathematics",
                "Mechanics",
                "Library",
                "Gallery",
                "Intelligence",
                "Quantum Laboratory",
                "Project archives",
                "Discovery Atlas",
                "Settings",
                "Visualization",
                "Observatory",
                "Electrical",
                "Matter & Particles",
                "Neuroscience",
            ];
            let title = if nav.width < 30 || i == 6 {
                short[i]
            } else {
                name
            };
            let c = if selected {
                p.base
            } else if ACTIVE.contains(&i) {
                p.text
            } else {
                p.muted
            };
            words(
                f,
                rect,
                format!(
                    "{}{:02}  {}{}",
                    if selected { "›" } else { " " },
                    i + 1,
                    title,
                    if ACTIVE.contains(&i) { "" } else { " ·" }
                ),
                c,
            )
        }
        if nav.height >= 23 {
            words(
                f,
                row(inset(nav, 2, 0), nav.height - 2),
                "Esc  Laboratory directory",
                p.muted,
            )
        }
        if side.width == 0 {
            main.width = 0
        }
    }
    f.render_widget(
        Block::new()
            .borders(Borders::TOP)
            .border_style(Style::new().fg(p.muted)),
        foot,
    );
    let hint = if a.input.is_some() {
        "Enter  Apply    Esc  Cancel"
    } else if a.help {
        "F1 / Esc  Close help"
    } else {
        match a.screen {
            Screen::Recording => {
                "↑ ↓ Recorded pair   ← → Rotate sites   :capture Notebook   Esc Directory"
            }
            Screen::Neuro => {
                "← → Orbit   ↑ ↓ Neuron   Space Run   S Stimulate   X Silence   F1 Guide   :capture"
            }
            Screen::Matter if a.matter.particles => {
                "← → Inspect particle    M Laboratory    Esc Index"
            }
            Screen::Matter if a.matter.table => {
                "← → Element    C Pin comparison    T Color by χ    / Find    M Laboratory"
            }
            Screen::Matter => "↑ ↓ Select workspace    Enter Open    Esc Index",
            Screen::Visual if a.selected == 13 => {
                "M Laboratory   Tab Next   Drag Orbit   O Inspect   W Style   :capture Notebook"
            }
            Screen::Electrical => {
                "Tab Instrument   . Step / acquire   Space Run / freeze   [ ] Cursor   :el Command   F1 Guide   Esc Index"
            }
            Screen::Visual if a.selected == 11 => {
                "M Index   Tab Plate   [ ] Adjust   Enter Atlas   Space Play   . Step   :astro Controls   F1 Guide"
            }
            Screen::Visual => {
                "M Collections   Drag Orbit   W Style   P Lens   [ ] Adjust   Tab Model   F1 Guide   : Command"
            }
            Screen::Mechanics if !a.legacy_lever => {
                "Space Run   . Step   Tab Parameter   +/− Adjust   X Experiments   : Command   F1 Guide"
            }
            Screen::Mechanics => {
                ":lever Arms & forces   :draft lever CAD   :capture Notebook   Esc Index"
            }
            Screen::Archive => "↑↓ Division   Enter Open   G Graph   :notes Notebook   / Search",
            Screen::Quantum if a.quantum.view == "crypto" => {
                "1–9 Experiment   :message Input   :capture Notebook   O Dossier   Esc Index"
            }
            Screen::Quantum if a.quantum.view == "random" => {
                "1 PRNG   2 OS   3 Local measurement   :seed   :capture Notebook   Esc Index"
            }
            Screen::Quantum if a.quantum.view == "hardware" => {
                "1–6 Pages   E Circuit editor   :capture Notebook   Esc Index"
            }
            Screen::Quantum if matches!(a.quantum.view.as_str(), "slits" | "tunnel") => {
                "←→ Adjust parameter   :capture Notebook   O Dossier   Esc Index"
            }
            Screen::Quantum => {
                "←→ Step   ↑↓ Wire   H/X Gate   Space Play   S Sample   : Tools   F1 Help"
            }
            Screen::Graph => {
                "Tab Node   ] Relation   Arrows Pan   +/- Zoom   Enter Dossier   E Experiment"
            }
            Screen::ObservationPhoto(_) => ":read-note ID Journal   :observations Index   Esc Back",
            Screen::Notes => {
                "↑↓ Scroll   :notes Search   :read-note ID   :note Title | Text   Esc Index"
            }
            Screen::Read(i)
                if [111, 112, 113, 114, 115, 116, 117].contains(&a.store.entries[i].id) =>
            {
                "E Experiment   I Historical plate   ↑↓ Read   :related   B Bookmark   Esc Index"
            }
            Screen::Read(i) if [0, 2, 108, 109].contains(&a.store.entries[i].id) => {
                "↑↓ Scroll   :drawing CAD plate   E Experiment   I Illustration   B Bookmark"
            }
            Screen::Read(i) if a.store.entries[i].division.is_some() => {
                "↑↓ Scroll   E Experiment   G Graph   I Plate   B Bookmark   :note   Esc Index"
            }
            Screen::Index => "↑↓ Select   Enter Open   / Search   : Command   F1 Help   Q Quit",
            Screen::Read(_) => {
                "↑↓ Scroll   ←→ Chapter   [ ] Width   B Bookmark   / Search   Esc Index"
            }
            Screen::Cad => {
                ": Command   Enter Repeat / finish   U Undo   R Redo   F2 Panels   F3 Studio   Esc Cancel / index"
            }
            Screen::Math => "←→ Sides   Space Animate   R Reset   :draft polygon / spiral CAD",
            Screen::Gallery => "←→ Change plate   Enter Enlarge   V Interactive model   Esc Index",
            Screen::Settings => "←→ Change theme   Esc Index",
            Screen::Results => "↑↓ Select   Enter Read   Esc Index",
        }
    };
    words(f, row(inset(foot, 2, 0), 1), hint, p.accent);
    let msg = if let Some(s) = &a.input {
        format!("{}{}▏", if a.searching { "/ " } else { ": " }, s)
    } else {
        a.message.clone()
    };
    words(f, row(inset(foot, 2, 0), 2), msg, p.text);
    if main.width == 0 {
        return;
    }
    let body = inset(main, if main.width > 60 { 3 } else { 1 }, 1);
    if let Some(query) = &a.input
        && !a.searching
    {
        words(f, row(body, 0), "COMMAND REGISTER", p.accent);
        let names = suggestions(a.screen);
        for (j, name) in names
            .iter()
            .filter(|n| n.starts_with(query.trim()))
            .enumerate()
        {
            words(f, row(body, j as u16 + 2), *name, p.text);
        }
        return;
    }
    if a.help && a.screen == Screen::Neuro {
        words(
            f,
            body,
            "NEUROSCIENCE & CONNECTOME LABORATORY\n\nWitvliet Dataset 8. Measured branch paths are subsampled in micrometres. Brass marks the selected neuron and blue its outgoing partners. Click a neurite or select by name with :neuron ASHL. Arrows orbit or select. [ ] tilt. + / − zoom.\n\nSpace plays, . advances 1 ms, R resets time. F opens the optional embodied fly. D drives both trials. S toggles an extra drive in the modified trial. X toggles a virtual resting clamp. Each intervention reruns the paired trial from time zero. Blue is baseline voltage, brass is modified voltage. The raster shows simulated threshold events. The uniform excitatory LIF model is an educational surrogate. Most worm neurons use graded signalling.\n\n:capture Trial | notes    :neuro-note ID   Reproduce an editable copy",
            p.text,
        );
        return;
    }
    if a.help && a.screen == Screen::Electrical {
        crate::electrical::screen::backdrop(f, body, p);
        return;
    }
    if a.help && a.screen == Screen::Visual && a.selected == 11 {
        words(
            f,
            body,
            "ASTRONOMICAL OBSERVATORY   /   FIELD GUIDE\n\nM opens the instrument index. Tab changes plate. Drag or use arrows to orbit, wheel or +/− to zoom. [ ] selects a body, star, or adjusts the experiment. Enter switches between solar system and surface. W changes render style.\n\nSpace runs, . steps, T reverses. Dates use UTC or numeric JD TDB. Enter your own observer coordinates to open the horizon sky.\n\n:astro body Saturn      :astro date 2026-12-12T18:00:00Z\n:astro observer 34,-118      :astro star Sirius      :astro red\n:astro scale true      :astro system      :astro e 0.5\n:astro destination 42164      :astro beta 0.95\n:capture Sky chart | #sky      :model-note ID      :v export chart.png",
            p.text,
        );
        return;
    }
    if a.help && a.screen == Screen::Visual {
        words(
            f,
            body,
            "SCIENTIFIC VISUALIZATION   /   FIELD GUIDE\n\nDrag or arrow keys orbit the model. Right drag pans. Wheel or +/− zooms. Left click inspects a coordinate. O cycles parts.\n\nM opens collections. Tab / Shift-Tab browse models. W changes drawing style, P switches projection, G changes grid. F fits, R resets the view. 1–7 select front, rear, top, bottom, left, right and isometric.\n\n[ ] adjust the model. Space plays, . advances a single step. :v reset-time returns to the original time.\n\n:v set rpm=20    :v speed 2    :v style hidden    :v samples 64\n:v overlay    :v box    :v section 0.5    :v move 1,0,0\n:v 2d    :v cad    :v dossier    :v plate    :v export plate.png\n:capture Study | #mesh    :model-note ID    :visualize open model.obj",
            p.text,
        );
        return;
    }
    if a.help && a.screen == Screen::Cad {
        words(
            f,
            body,
            "DRAFTING STUDIO   /   FIELD GUIDE\n\nClick a toolbar tool, then place its points. Dimension uses two reference points and one offset point. Shift-click adds to selection. Drag right for a window or left for crossing. Wheel zooms around the pointer; right or middle drag pans.\n\n:tools   :example 04   :new TITLE   :tab 2   :zoom selection\n:select 1,2   :move 10,5   :rotate 45 0,0   :scale 2 0,0\n:layer new Guides   :layer lock Model   :snap endpoint,intersection\n:measure bounds   :capture Survey | #cad   :source\n:open FILE.arc   :save FILE.arc   :import FILE.dxf   :export svg FILE.svg\n:recoveries   :recover KEY   :confirm\n\nCoordinates: X,Y   @DX,DY   @DISTANCE<ANGLE. Use :at to enter the next tool point.",
            p.text,
        );
        return;
    }
    if a.help && a.screen == Screen::Mechanics && !a.legacy_lever {
        words(
            f,
            body,
            "MECHANICAL WORKSHOP    /    FIELD GUIDE\n\nX experiments · :mechanics linkage opens a bench. Click a parameter or press Tab; + and − adjust it. :set crank=30 rod=95 enters exact values and resets the run.\n\nSpace play/pause · . single step · R reset · :speed 1–8 · F2 inspector\nV assembly · P plot · E equations and limits · M next quantity · O overlays\nWheel zoom · right drag pan · :fit · :grid · :dossier\n\n:step 120   :data csv run.csv   :data svg plot.svg\n:capture Run | #mechanics   :compare ID   :run-note ID\nA opens the editable assembly in a new drafting tab.",
            p.text,
        );
        return;
    }
    if a.help && a.screen == Screen::Quantum {
        words(
            f,
            body,
            "QUANTUM LABORATORY   /   OPERATOR GUIDE\n\n← →  Execute a prefix of the circuit. Up/down select a qubit. Click a wire at a gate boundary to move the cursor. H/X append at the cursor; U/R undo and redo. Space animates gate execution. S samples the current state. [ ] rotate the Bloch view. O opens the linked dossier.\n\n:gate ry 0 1.57    :gate cx 0 1    :gate measure 1\n:new 3    :noise bit 0.02    :seed 7    :shots 256\n:load study.json    :export study.qasm    :import study.qasm\n:capture Trial | #bell    :notes bell\n\n:quantum bell / grover / deutsch / qft / teleport / shor / bloch / slits / tunnel / random / crypto / hardware / history",
            p.text,
        );
        return;
    }
    if a.help {
        words(
            f,
            body,
            "WORKSTATION   /   FIELD GUIDE\n\nNavigate the index with arrows, J/K or Tab. Open with Enter. Click a section to enter it. Esc returns to the index.\n\n/   Search the offline collection\n:   Enter a command by name\n\nSections   cad  math  mechanics  library  gallery  archive  quantum  legacy  settings\nResearch   graph  notes  bookmarks  recent\nDrafting   tutorial  undo  redo  recover\n           line 0,0 80,0\n           circle 40,0 12\n           rectangle 0,0 80,20\nFiles      save path.arc  open path.arc\n           export svg path.svg",
            p.text,
        );
        return;
    }
    if a.intro || a.screen == Screen::Index {
        plate(f, body, a, p, true);
        return;
    }
    match a.screen {
        Screen::Mechanics if !a.legacy_lever => {
            crate::workshop::view::draw(f, body, &mut a.bench, a.playing, p)
        }
        Screen::Mechanics => a.lever.draw(f, body, p),
        Screen::Quantum if a.quantum.view == "hardware" => {
            crate::quantum::control::draw(f, body, a, p)
        }
        Screen::Quantum => crate::quantum::view::draw(f, body, &a.quantum, p),
        Screen::Archive | Screen::Graph | Screen::Notes => crate::research::draw(f, body, a, p),
        Screen::ObservationPhoto(id) => {
            let [title, image, caption] =
                Layout::vertical([Length(2), Min(2), Length(2)]).areas(body);
            words(
                f,
                title,
                format!("PERSONAL OBSERVATIONS    /    PLATE {id}"),
                p.accent,
            );
            photo(f, image, a, a.images.len() - 1, p);
            words(
                f,
                caption,
                "Operator-supplied photograph · offline notebook copy",
                p.muted,
            );
        }
        Screen::Gallery => plate(f, body, a, p, false),
        Screen::Read(i) => {
            if a.illustration
                && let Some(idx) = a.store.entries[i].plate
            {
                let [img, cap] = Layout::vertical([Min(2), Length(3)]).areas(body);
                photo(f, img, a, idx, p);
                words(f, cap, &a.store.entries[i].plate_caption, p.muted);
                return;
            }
            let e = &a.store.entries[i];
            let [k, t, article] = Layout::vertical([Length(2), Length(2), Min(1)]).areas(body);
            words(f, k, &e.label, p.accent);
            words(f, t, &e.title, p.text);
            let article = Rect {
                width: article.width.min(a.read_width),
                ..article
            };
            let copy = format!(
                "{}\n\n{}\n\nSOURCE RECORD\n{}\n{}",
                e.confidence, e.body, e.source, e.url
            );
            let copy = if e.division.is_some() {
                let copy = format!(
                    "{}\n{}\n\n{copy}",
                    e.figure, ":related   ·   Cross-references"
                );
                format!(
                    "{copy}\n\nRESEARCH LINKS\n{}   ·   G Knowledge graph\nNotebook references   {}",
                    e.experiment
                        .as_ref()
                        .map_or("Explore related records".into(), |t| format!(
                            "E Launch {t}"
                        )),
                    crate::research::notes(&a.store, e.id).unwrap_or_else(|_| "Unavailable".into())
                )
            } else {
                copy
            };
            let widget = Paragraph::new(copy)
                .style(Style::new().fg(p.text))
                .wrap(Wrap { trim: true });
            let lines = widget.line_count(article.width);
            a.scroll = a.scroll.min(
                lines
                    .saturating_sub(article.height as usize)
                    .min(u16::MAX as usize) as u16,
            );
            f.render_widget(widget.scroll((a.scroll, 0)), article)
        }
        Screen::Math if a.math_plot => crate::plot::pi().draw(f, body, p, None, a.level as usize),
        Screen::Math => workbench(f, body, a, p),
        Screen::Recording => crate::neuro::recording::draw(f, body, a, p),
        Screen::Neuro => crate::neuro::draw(f, body, a, p),
        Screen::Matter => crate::matter::draw(f, body, a, p),
        Screen::Electrical => crate::electrical::screen::draw(f, body, a, p),
        Screen::Visual => crate::visual::draw(f, body, a, p),
        Screen::Cad => crate::cad::view::draw(f, body, &mut a.studio, &mut a.cad_renderer, p),
        Screen::Settings => words(
            f,
            body,
            format!(
                "WORKSTATION   /   PREFERENCES\n\nColour study\n\n     {}\n\n← →  Browse five palettes. Changes are saved locally.\n\nNavigation keys   {} / {}\nEdit up and down in the config file to rebind them.\n\nRenderer   {}\n\n{}",
                a.store.config.theme.to_uppercase(),
                a.store.config.up,
                a.store.config.down,
                a.protocol,
                a.store.config_file.display()
            ),
            p.text,
        ),
        Screen::Results => {
            if let Some(hits) = &a.discoveries {
                words(
                    f,
                    row(body, 0),
                    format!("DISCOVERY SEARCH    /    {} RESULTS", hits.len()),
                    p.accent,
                );
                let height = usize::from(body.height.saturating_sub(2));
                let start = a.hitsel.saturating_add(1).saturating_sub(height);
                for (j, hit) in hits.iter().enumerate().skip(start).take(height) {
                    words(
                        f,
                        row(body, (j - start + 2) as u16),
                        format!(
                            "{}  {:12}  {}",
                            if j == a.hitsel { "›" } else { " " },
                            hit.category,
                            hit.title
                        ),
                        if j == a.hitsel { p.accent } else { p.text },
                    );
                }
                return;
            }
            words(
                f,
                row(body, 0),
                format!("RESEARCH INDEX   /   {} RECORDS", a.results.len()),
                p.accent,
            );
            for (j, &i) in a.results.iter().enumerate() {
                words(
                    f,
                    row(body, 2 + j as u16),
                    format!(
                        "{}  {}",
                        if a.hitsel == j { "›" } else { " " },
                        a.store.entries[i].title
                    ),
                    p.text,
                )
            }
        }
        _ => (),
    }
}
fn plate(f: &mut Frame, r: Rect, a: &mut App, p: Ink, home: bool) {
    let idx = if home { 0 } else { [0, 1, 9, 10][a.photo] };
    let [k, title, space, caption] =
        Layout::vertical([Length(2), Length(2), Min(2), Length(2)]).areas(r);
    words(
        f,
        k,
        if home {
            "FROM ANCIENT GEOMETRY TO MODERN QUANTUM SCIENCE."
        } else {
            if idx < 2 {
                "HISTORICAL GALLERY    /    PORTRAIT STUDIES"
            } else {
                "HISTORICAL GALLERY    /    ENGINEERING ILLUSTRATIONS"
            }
        },
        p.accent,
    );
    f.render_widget(
        Paragraph::new(match idx {
            0 => "Portrait of a scholar",
            1 => "An imagined likeness",
            9 => "Table of Mechanicks",
            _ => "An Archimedean Screw",
        })
        .style(Style::new().fg(p.text).add_modifier(Modifier::BOLD)),
        title,
    );
    let [left, right] = Layout::horizontal([
        Percentage(if space.width >= 53 && (home || !a.expanded) {
            57
        } else {
            100
        }),
        Min(0),
    ])
    .areas(space);
    fill(f, left, p.panel);
    let img = inset(left, 1, 1);
    photo(f, img, a, idx, p);
    if right.width > 0 {
        let notes = inset(right, 2, 1);
        let [label, details, sketch] =
            Layout::vertical([Length(2), Length(9), Min(1)]).areas(notes);
        words(f, label, "OBJECT RECORD", p.accent);
        words(
            f,
            details,
            if idx == 0 {
                "Domenico Fetti\nc. 1620\nOil on canvas\n\nGemäldegalerie Alte Meister\nDresden"
            } else if idx == 9 {
                "Ephraim Chambers\nCyclopaedia, 1728\nEngraved plate\n\nV   Inspect a pulley"
            } else if idx == 10 {
                "Heinrich Stayner, printer\nAugsburg, 1529\nWoodcut\n\nV   Inspect the screw"
            } else {
                "Maker unknown\nDate undetermined\n\nIdeal portrait\nWikimedia Commons"
            },
            p.text,
        );
        if sketch.height > 3 && idx < 2 {
            draw_polygon(
                f,
                sketch,
                if a.intro {
                    if a.animation { 3 + a.step.min(6) } else { 6 }
                } else {
                    6
                },
                p,
            )
        }
    }
    let cap = if a.intro {
        format!(
            "{}  /  SQLite ready  /  {} plates verified  /  {}",
            std::env::consts::ARCH,
            crate::storage::PHOTOS.len(),
            a.protocol
        )
    } else if home {
        "Syracuse   ·   c. 287–212 BCE     /     Select a collection to enter".into()
    } else {
        format!(
            "PLATE {:02} / 04    ·    Public domain    ·    {}",
            a.photo + 1,
            if idx == 10 {
                "Science History Institute"
            } else {
                "Wikimedia Commons"
            }
        )
    };
    words(f, caption, cap, p.muted)
}
fn segment(c: &mut Context, x: Point, y: Point, color: Color) {
    c.draw(&Segment {
        x1: x.0,
        y1: x.1,
        x2: y.0,
        y2: y.1,
        color,
    })
}
fn spans(area: Rect, span: f64) -> (f64, f64) {
    let aspect = f64::from(area.width) / f64::from(area.height.max(1)) / 2.;
    (span * aspect.max(1.), span / aspect.clamp(0.01, 1.))
}
fn draw_polygon(f: &mut Frame, r: Rect, n: u32, p: Ink) {
    let (x, y) = spans(r, 1.28);
    let angle = std::f64::consts::TAU / f64::from(n);
    let canvas = Canvas::default()
        .background_color(p.panel)
        .marker(Marker::Braille)
        .x_bounds([-x, x])
        .y_bounds([-y, y])
        .paint(|c| {
            c.draw(&Circle {
                x: 0.,
                y: 0.,
                radius: 1.,
                color: p.muted,
            });
            segment(c, Point(0., 0.), Point(1., 0.), p.blue);
            segment(c, Point(0., 0.), Point(angle.cos(), angle.sin()), p.blue);
            for i in 0..n {
                for (rad, rot, col) in [
                    (1., 0., p.blue),
                    (1. / (angle / 2.).cos(), angle / 2., p.accent),
                ] {
                    let pt = |j: u32| {
                        let t = f64::from(j) * angle + rot;
                        Point(t.cos() * rad, t.sin() * rad)
                    };
                    segment(c, pt(i), pt(i + 1), col)
                }
            }
        });
    f.render_widget(canvas, r)
}
fn workbench(f: &mut Frame, r: Rect, a: &App, p: Ink) {
    let [k, title, diagram, info] =
        Layout::vertical([Length(2), Length(2), Min(2), Length(5)]).areas(r);

    let n = 6 << a.level;
    let (l, h) = math::bounds(n);
    words(
        f,
        k,
        "MATHEMATICAL LABORATORY   /   PROPOSITION III",
        p.accent,
    );
    words(f, title, "A circle between two polygons", p.text);
    draw_polygon(f, diagram, n, p);
    words(
        f,
        info,
        format!(
            "{n} sides     {l:.8}  <  π  <  {h:.8}\nInner  n sin(π/n)     Outer  n tan(π/n)\nDoubling sides narrows the perimeter bounds.\nAfter Archimedes, Measurement of a Circle. Modern trigonometric model."
        ),
        p.text,
    );
}
pub(crate) fn photo(f: &mut Frame, img: Rect, a: &mut App, idx: usize, p: Ink) {
    if let Some(gray) = a.monochrome.get(idx) {
        let scale = (f64::from(img.width) / f64::from(gray.width()))
            .min(2. * f64::from(img.height) / f64::from(gray.height()));
        let w = (f64::from(gray.width()) * scale) as u32;
        let h = (f64::from(gray.height()) * scale / 2.) as u32;
        if w > 0 && h > 0 {
            let thumb = image::imageops::resize(gray, w, h, image::imageops::FilterType::Triangle);
            let shades = [' ', '·', '░', '▒', '▓', '█'];
            for (y, line) in thumb.rows().enumerate() {
                let cells: String = line
                    .map(|pixel| shades[usize::from(pixel[0]) * 5 / 255])
                    .collect();
                words(f, row(img, y as u16), cells, p.text);
            }
        }
    } else if !img.is_empty() {
        f.render_stateful_widget(
            StatefulImage::default().resize(Resize::Fit(Some(FilterType::Triangle))),
            img,
            &mut a.images[idx],
        );
    }
}

pub fn suggestions(screen: Screen) -> Vec<&'static str> {
    let mut names = vec![
        "atlas",
        "directory",
        "search silicon",
        "datasets",
        "tours",
        "project Field notes",
        "neuro",
        "neuro fly",
        "neuro recording mouse",
        "neuro morphology male-dn",
        "guide",
        "cad",
        "math",
        "library",
        "gallery",
        "visualize",
        "astronomy",
        "electrical",
        "quantum bell",
        "quantum grover",
        "quantum history",
        "graph",
        "notes",
        "book Field notes",
        "equation Born rule | P(i) = |αᵢ|²",
        "dossier Title | Markdown #research",
        "capture Study | #experiment",
        "archive",
        "legacy",
        "settings",
        "bookmarks",
        "recent",
        "theme archive",
        "help",
    ];
    if screen == Screen::Visual {
        names.extend([
            "v models",
            "v box",
            "v section 0.5",
            "v style shaded",
            "v samples 64",
            "v set rpm=20",
            "v reset-time",
            "v 2d",
            "v cad",
            "v dossier",
            "v export study.png",
            "capture Study | #mesh",
            "model-notes",
        ]);
    }
    if screen == Screen::Quantum {
        names.extend([
            "new 2",
            "gate h 0",
            "gate cx 0 1",
            "delete",
            "undo",
            "redo",
            "reset",
            "run",
            "noise phase 0.05",
            "shots 256",
            "seed 7",
            "save study.json",
            "load study.json",
            "export study.qasm",
            "import study.qasm",
            "experiment teleport",
            "sphere",
            "wires",
        ])
    }
    if screen == Screen::Cad {
        names.extend([
            "tutorial",
            "line 0,0 80,0",
            "circle 0,0 12",
            "rectangle 0,0 80,20",
            "save lever.arc",
            "open lever.arc",
            "export svg lever.svg",
            "undo",
            "redo",
            "recover",
        ]);
    }
    names
}
