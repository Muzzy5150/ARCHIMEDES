use super::{
    examples::PLATES,
    model::{Drawing, Shape},
};
use crate::{
    app::{App, Screen},
    geometry::Point,
};
use anyhow::{Context, Result, bail, ensure};
use std::f64::consts::TAU;
pub fn plate(key: &str) -> Result<(&'static str, Drawing)> {
    let (name, bytes) = PLATES
        .iter()
        .find(|(n, _)| *n == key || n.split_once('-').is_some_and(|(i, s)| i == key || s == key))
        .context("Unknown example; use :examples")?;
    Ok((name, Drawing::parse(bytes)?))
}
pub fn route(a: &mut App, cmd: &str) -> Result<bool> {
    let (name, arg) = cmd.split_once(' ').unwrap_or((cmd, ""));
    let (title, mut d) = match name {
        "examples" => {
            a.section(0)?;
            a.studio.cancel();
            a.studio.plates = true;
            a.message = PLATES.iter().map(|p| p.0).collect::<Vec<_>>().join("  ");
            return Ok(true);
        }
        "example" | "drawing" => {
            let key = if name == "drawing" {
                match a.screen {
                    Screen::Read(i) => match a.store.entries[i].id {
                        2 => "08",
                        109 | 112 => "04",
                        113 | 117 => "01",
                        115 => "09",
                        0 | 108 | 111 => "03",
                        _ => bail!("This dossier has no linked CAD plate"),
                    },
                    _ => bail!("Open a linked dossier or choose :examples"),
                }
            } else {
                arg
            };
            let (n, d) = plate(key)?;
            (n.to_string(), d)
        }
        "source" | "illustration" if a.screen == Screen::Cad => {
            let id = a.studio.tab().d.dossier.context("No linked dossier")?;
            let i = a
                .store
                .entries
                .iter()
                .position(|e| e.id == id)
                .context("Unknown linked dossier")?;
            a.read(i)?;
            a.illustration = name == "illustration" && a.store.entries[i].plate.is_some();
            return Ok(true);
        }
        "draft" => {
            let mut words = arg.split_whitespace();
            match words.next() {
                Some("spiral") => {
                    let args = words
                        .map(str::parse::<f64>)
                        .collect::<std::result::Result<Vec<_>, _>>()?;
                    let (a, b, turns) = match args.as_slice() {
                        [] => (2., 2., 3.),
                        [a, b, t] => (*a, *b, *t),
                        _ => bail!("draft spiral A B TURNS"),
                    };
                    ensure!(
                        a.is_finite() && b.is_finite() && turns > 0. && turns <= 32.,
                        "Invalid spiral parameters"
                    );
                    let n = (turns * 72.).ceil() as usize;
                    let mut d = Drawing::default();
                    d.add_shape(Shape::Polyline(
                        (0..=n)
                            .map(|i| {
                                let t = TAU * turns * i as f64 / n as f64;
                                Point::polar(a + b * t, t)
                            })
                            .collect(),
                    ))?;
                    d.dossier = Some(2);
                    d.source = format!(
                        "Mathematics · r=a+bθ; a={a}, b={b}, turns={turns}, {n} chords; θ in radians"
                    );
                    ("Spiral study".into(), d)
                }
                Some("polygon") => {
                    let n = 6usize << a.level;
                    let mut d = Drawing::default();
                    d.add_shape(Shape::Circle(Point(0., 0.), 1.))?;
                    for (r, phase) in [
                        (1., 0.),
                        (1. / (TAU / (2. * n as f64)).cos(), TAU / (2. * n as f64)),
                    ] {
                        d.add_shape(Shape::Polygon(
                            (0..n)
                                .map(|i| Point::polar(r, TAU * i as f64 / n as f64 + phase))
                                .collect(),
                        ))?;
                    }
                    d.dossier = Some(2);
                    d.source = format!(
                        "Mathematical laboratory · {n} sides; unit radius; bounds {:?}",
                        crate::math::bounds(n as u32)
                    );
                    ("Polygon bounds".into(), d)
                }
                Some("lever")
                    if a.screen == Screen::Mechanics
                        && !a.legacy_lever
                        && a.bench.run.kind == crate::workshop::model::Kind::Lever =>
                {
                    return crate::workshop::command(a, "assembly");
                }
                Some("lever") => {
                    let rec = a.lever.record();
                    let arms = rec["arms_m"].as_array().unwrap();
                    let (l, r) = (
                        arms[0].as_f64().unwrap() * 1000.,
                        arms[1].as_f64().unwrap() * 1000.,
                    );
                    let mut d = Drawing::default();
                    let h = (l + r) * 0.025;
                    d.add_shape(Shape::Rectangle(Point(-l, 0.), Point(r, h)))?;
                    d.add_shape(Shape::Polygon(vec![
                        Point(-h, -h * 2.),
                        Point(0., 0.),
                        Point(h, -h * 2.),
                    ]))?;
                    d.add_shape(Shape::Dimension(Point(-l, 0.), Point(0., 0.), -3. * h))?;
                    d.add_shape(Shape::Dimension(Point(0., 0.), Point(r, 0.), -3. * h))?;
                    d.dossier = Some(108);
                    d.source = rec.to_string();
                    ("Lever statics".into(), d)
                }
                _ => bail!("draft spiral|polygon|lever"),
            }
        }
        _ => return Ok(false),
    };
    d.validate()?;
    d.camera = None;
    a.section(0)?;
    a.studio.open_drawing(d, title, None)?;
    a.studio.journal_new(&a.store)?;
    a.message = "Editable study opened".into();
    Ok(true)
}
