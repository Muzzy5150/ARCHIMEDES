use super::{
    data,
    station::{Session, TOPICS},
};
use crate::{
    app::{App, Screen},
    visual::{
        Source, Study,
        math::{Q, V},
        raster::Mode,
    },
};
use anyhow::{Context, Result, bail};
use crossterm::event::KeyCode as K;
pub fn session(a: &App) -> Option<&Session> {
    if let Source::Astronomy(s) = &a.visual.study.source {
        Some(s)
    } else {
        None
    }
}
pub fn open(a: &mut App, name: &str) -> Result<()> {
    let mut words = name.split_whitespace();
    let topic = words.next().unwrap_or("solar");
    if topic == "archive" {
        let rows = a
            .store
            .entries
            .iter()
            .enumerate()
            .filter_map(|(i, e)| matches!(e.id, 106 | 125..=128).then_some(i))
            .collect();
        a.selected = 11;
        a.results(rows, "Space exploration archive");
        return Ok(());
    }
    if topic == "observations" {
        a.playing = false;
        crate::research::command(a, "observations")?;
        return Ok(());
    }
    let mut st = session(a).cloned().unwrap_or_default();
    st.topic = topic.to_owned();
    for arg in words {
        let (k, v) = arg.split_once('=').context("Use parameter=value")?;
        st.set(k, v)?;
    }
    let s = study(st);
    a.visual.replace(s, true)?;
    a.visual.catalogue = false;
    a.screen = Screen::Visual;
    a.selected = 11;
    a.playing = false;
    a.scroll = 0;
    a.message.clear();
    Ok(())
}
pub fn command(a: &mut App, input: &str) -> Result<bool> {
    let (cmd, rest) = input.split_once(' ').unwrap_or((input, ""));
    if super::photos::command(a, cmd, rest)? {
        return Ok(true);
    }
    if cmd == "compare-observations" {
        let ids = rest
            .split_whitespace()
            .map(str::parse::<i64>)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        anyhow::ensure!(ids.len() == 2, "compare-observations FIRST-ID SECOND-ID");
        let mut doc = String::from("OBSERVATION COMPARISON\n");
        for id in ids {
            let (title,raw,notes):(String,String,String)=a.store.db.query_row("SELECT title,json_extract(attachment,'$.astronomy'),markdown FROM research WHERE id=?1 AND json_type(attachment,'$.astronomy')='object' AND length(CAST(attachment AS BLOB))<=8388608",[id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?))).context("Astronomy entry unavailable")?;
            let record: serde_json::Value = serde_json::from_str(&raw)?;
            doc.push_str(&format!("\n{id}  {title}\n{notes}\n"));
            if let Some(rows) = record["readouts"].as_array() {
                for value in rows.iter().filter_map(|v| v.as_str()) {
                    doc.push_str(value);
                    doc.push('\n');
                }
            }
        }
        a.playing = false;
        a.research.doc = doc;
        a.research.scroll = 0;
        a.screen = Screen::Notes;
        return Ok(true);
    }
    if cmd == "astronomy" {
        open(a, rest)?;
        return Ok(true);
    }
    if cmd != "astro" || a.screen != Screen::Visual {
        return Ok(false);
    }
    let mut s = a.visual.study.clone();
    let Source::Astronomy(st) = &mut s.source else {
        bail!("Open the Astronomical Observatory first")
    };
    let (k, v) = rest.split_once(' ').unwrap_or((rest, ""));
    let fit = matches!(
        k,
        "central"
            | "maneuver"
            | "intermediate"
            | "turn"
            | "scale"
            | "body"
            | "preset"
            | "system-file"
            | "system"
            | "observer"
            | "equatorial"
            | "e"
            | "initial"
            | "destination"
            | "periapsis"
    );
    match k {
        "" | "help" => {
            a.help = true;
            return Ok(true);
        }
        "panel" => st.full = !st.full,
        "system" => st.system = !st.system,
        "equatorial" => st.site = None,
        "red" => st.red = !st.red,
        "track" => st.track = !st.track,
        "reverse" => st.reverse = !st.reverse,
        "reset" => {
            st.steps = 0;
            st.jd_tdb = Session::default().jd_tdb;
            st.elements.anomaly = 35.;
            a.playing = false;
        }
        "dossier" => {
            let id = if st.topic == "missions" { 106 } else { 125 };
            let i = a
                .store
                .entries
                .iter()
                .position(|e| e.id == id)
                .context("Dossier unavailable")?;
            a.read(i)?;
            return Ok(true);
        }
        _ => st.set(k, v)?,
    }
    a.visual.replace(s, fit)?;
    Ok(true)
}
pub fn key(a: &mut App, k: K) -> Result<bool> {
    let Some(st) = session(a).cloned() else {
        return Ok(false);
    };
    let i = TOPICS.iter().position(|&x| x == st.topic).unwrap_or(0);
    match k {
        K::Char('i') => {
            command(a, "astro panel")?;
        }
        K::Tab => open(a, TOPICS[(i + 1) % TOPICS.len()])?,
        K::BackTab => open(a, TOPICS[(i + TOPICS.len() - 1) % TOPICS.len()])?,
        K::Char('m') => {
            a.visual.catalogue = true;
            a.visual.category = i;
            a.playing = false;
        }
        K::Enter if st.topic == "solar" || st.topic == "surface" => open(
            a,
            if st.topic == "solar" {
                "surface"
            } else {
                "solar"
            },
        )?,
        K::Char('o') | K::Char(']') | K::Char('[') => {
            let d = if k == K::Char('[') { -1 } else { 1 };
            let arg = match st.topic.as_str() {
                "solar" | "surface" | "datasets" => format!(
                    "body {}",
                    data::NAMES[(st.body as i32 + d).rem_euclid(18) as usize]
                ),
                "planetarium" => format!(
                    "star {}",
                    data::STARS[(st.star as i32 + d).rem_euclid(data::STARS.len() as i32) as usize]
                        .0
                ),
                "orbits" => format!("e {}", (st.elements.e + 0.05 * d as f64).clamp(0., 3.)),
                "gravity" => format!("steps {}", (st.steps as i32 + 24 * d).clamp(0, 4096)),
                "missions" => format!(
                    "destination {}",
                    (st.r2 + 2000. * d as f64).clamp(6400., 1e7)
                ),
                "transit" => format!(
                    "phase {}",
                    (st.phenomena.phase + 0.1 * d as f64).clamp(-2., 2.)
                ),
                "redshift" => format!(
                    "radius-rs {}",
                    (st.phenomena.radial_ratio + 0.25 * d as f64).clamp(1.000001, 10000.)
                ),
                "relativity" => format!("beta {}", (st.beta + 0.025 * d as f64).clamp(0., 0.99999)),
                _ => format!(
                    "temperature {}",
                    (st.temperature + 250. * d as f64).clamp(1500., 30000.)
                ),
            };
            command(a, &format!("astro {arg}"))?;
        }
        K::Char('t') => {
            command(a, "astro reverse")?;
        }
        _ => return Ok(false),
    };
    Ok(true)
}

pub fn study(st: Session) -> Study {
    let topic = st.topic.clone();
    let mut s = Study {
        model: st.title().into(),
        source: Source::Astronomy(st),
        grid: false,
        mode: Mode::Shaded,
        ..Default::default()
    };
    s.camera.rotation = match topic.as_str() {
        "solar" => Q::axis(V(1., 0., 0.), -0.56),
        "surface" => Q::axis(V(1., 0., 0.), -1.18),
        "orbits" | "gravity" | "missions" => Q::axis(V(1., 0., 0.), -0.49),
        _ => Q::default(),
    };
    s
}
