use super::{edit, io, model::*, query, studio::Studio};
use crate::{geometry::Point, storage::Store};
use anyhow::Result;
use std::{collections::BTreeSet, fs};
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} versus {b}")
}
fn fixture() -> Result<(tempfile::TempDir, Store, Studio)> {
    let t = tempfile::tempdir()?;
    let s = Store::at(t.path(), t.path())?;
    Ok((t, s, Studio::default()))
}
#[test]
fn all_primitives_and_numeric_boundaries() -> Result<()> {
    let mut d = Drawing::default();
    for (name, params) in [
        ("point", "0,0"),
        ("line", "1,1 @2,0"),
        ("ray", "0,0 @5<90"),
        ("xline", "2,3 -4,8"),
        ("circle", "0,0 3"),
        ("arc", "0,0 4 345 45"),
        ("ellipse", "0,0 8 2 -30"),
        ("rectangle", "2,1 -4,-3"),
        ("polygon", "0,0 4,0 0,3"),
        ("polyline", "0,0 1,2 3,2"),
        ("text", "0,0 1.5 30 A&B <12>"),
        ("dimension", "0,0 5,0 -1"),
    ] {
        d.add_shape(edit::construction(name, params, Point(0., 0.))?)?;
    }
    assert_eq!(io::import_svg(io::svg(&d)?.as_bytes())?, d);
    for args in ["0,0 NaN", "0,0 -2", "0,0 1e-320", "1e12,0 5"] {
        assert!(edit::construction("circle", args, Point(0., 0.)).is_err())
    }
    let arc = edit::three_point_arc(Point(1., 0.), Point(0., 1.), Point(-1., 0.))?;
    close(arc.length().unwrap(), std::f64::consts::PI);
    assert!(edit::three_point_arc(Point(0., 0.), Point(1., 1.), Point(2., 2.)).is_err());
    Ok(())
}
#[test]
fn circular_and_linear_intersection_domains() {
    let c = Shape::Arc(Point(0., 0.), 5., -80., 160.);
    let l = Shape::Line(Point(-10., 0.), Point(10., 0.));
    assert_eq!(query::intersections(&l, &c), [Point(5., 0.)]);
    let el = Shape::Ellipse(Point(0., 0.), 10., 3., 90.);
    let v = query::intersections(&l, &el);
    close(v[0].0, -3.);
    close(v[1].0, 3.);
    assert!(query::intersections(&Shape::Ray(Point(8., 0.), Point(9., 0.)), &c).is_empty());
    let v = query::intersections(
        &Shape::Circle(Point(0., 0.), 5.),
        &Shape::Circle(Point(6., 0.), 5.),
    );
    assert_eq!(v, [Point(3., -4.), Point(3., 4.)]);
}
#[test]
fn offset_corner_and_endpoint_edits() -> Result<()> {
    for mode in ["fillet", "chamfer"] {
        let (_t, s, mut w) = fixture()?;
        w.command(&s, "line 10,0 0,0")?;
        w.command(&s, "line 0,0 0,10")?;
        w.command(&s, &format!("{mode} 1 2 2"))?;
        let e = &w.tab().d.entities;
        assert_eq!(e.len(), 3);
        let Shape::Line(_, p) = e[0].shape else {
            panic!()
        };
        close(p.0, 2.);
        let expected = if mode == "fillet" {
            std::f64::consts::PI
        } else {
            8f64.sqrt()
        };
        close(e[2].shape.length().unwrap(), expected);
        w.command(&s, "undo")?;
        assert_eq!(w.tab().d.entities.len(), 2);
        w.command(&s, "redo")?;
    }
    let (_t, s, mut w) = fixture()?;
    for cmd in [
        "line 0,0 4,0",
        "line 6,-2 6,2",
        "extend 1 2 4,0",
        "line 3,-2 3,2",
        "trim 1 3 6,0",
        "select 1",
        "offset 2",
    ] {
        w.command(&s, cmd)?;
    }
    assert_eq!(
        w.tab().d.entities.last().unwrap().shape,
        Shape::Line(Point(0., 2.), Point(3., 2.))
    );
    Ok(())
}
#[test]
fn transformation_and_transactional_failure() -> Result<()> {
    let (_t, s, mut w) = fixture()?;
    for cmd in [
        "rectangle 0,0 4,3",
        "line 1,1 3,1",
        "select all",
        "rotate 90 0,0",
        "mirror 0,0 0,1",
        "scale 2 0,0",
        "copy 7,2",
    ] {
        w.command(&s, cmd)?;
    }
    assert_eq!(w.tab().d.entities.len(), 4);
    close(w.tab().d.entities[2].shape.area().unwrap(), 48.);
    w.command(&s, "select all")?;
    let before = w.tab().d.clone();
    let journal = fs::read(
        s.root
            .join("drawings-recovery")
            .join(format!("{}.json", w.tab().key)),
    )?;
    assert!(w.command(&s, "explode").is_err());
    assert_eq!(w.tab().d, before);
    assert_eq!(
        fs::read(
            s.root
                .join("drawings-recovery")
                .join(format!("{}.json", w.tab().key))
        )?,
        journal
    );
    w.command(&s, "select 1")?;
    w.command(&s, "explode")?;
    assert_eq!(w.tab().selected.len(), 4);
    w.command(&s, "delete")?;
    assert_eq!(w.tab().d.entities.len(), 3);
    Ok(())
}
#[test]
fn recovery_ownership_and_tabs() -> Result<()> {
    let (t, s, mut w) = fixture()?;
    w.command(&s, "line 0,0 10,0")?;
    let key = w.tab().key.clone();
    w.command(&s, "new Second")?;
    w.command(&s, "circle 0,0 2")?;
    w.command(&s, "tab 1")?;
    assert_eq!(w.tab().d.entities.len(), 1);
    assert_eq!(w.tab().d.entities[0].shape.name(), "line");
    let mut second = Studio::default();
    assert!(second.command(&s, &format!("recover {key}")).is_err());
    drop(w);
    second.command(&s, &format!("recover {key}"))?;
    assert!(second.tab().dirty);
    let p = t.path().join("survey.arc");
    second.command(&s, &format!("save {}", p.display()))?;
    assert!(
        !s.root
            .join("drawings-recovery")
            .join(format!("{key}.json"))
            .exists()
    );
    let old = fs::read(&p)?;
    second.command(&s, "point 2,3")?;
    second.command(&s, "save")?;
    assert_eq!(fs::read(&p)?, old);
    second.command(&s, "confirm")?;
    assert_eq!(Drawing::load(&p)?.entities.len(), 2);
    second.command(&s, "point 1,1")?;
    second.command(&s, "close")?;
    assert_eq!(second.tab().d.entities.len(), 3);
    second.command(&s, "cancel")?;
    assert!(second.command(&s, "confirm").is_err());
    Ok(())
}
#[test]
fn layers_units_and_raw_measurement() -> Result<()> {
    let (_t, s, mut w) = fixture()?;
    for cmd in [
        "layer new Frame",
        "rectangle 0,0 3,4",
        "layer rename Frame Outline",
        "layer color Outline #7295a3",
        "layer style Outline dashed",
        "layer weight Outline 2",
        "measure area",
    ] {
        w.command(&s, cmd)?;
    }
    assert_eq!(w.tab().measurement.as_ref().unwrap()["values"][0], 12.);
    w.command(&s, "layer lock Outline")?;
    assert!(w.command(&s, "delete").is_err());
    w.command(&s, "layer hide Outline")?;
    assert!(query::pick(&w.tab().d, Point(0., 0.), 1.).is_none());
    w.command(&s, "units in")?;
    assert_eq!(w.tab().d.units, "mm");
    w.command(&s, "confirm")?;
    assert_eq!(w.tab().d.units, "in");
    assert_eq!(w.tab().d.entities[0].shape.area(), Some(12.));
    Ok(())
}
#[test]
fn cancel_snap_and_resize() -> Result<()> {
    let (_t, s, mut w) = fixture()?;
    w.canvas = ratatui::layout::Rect::new(5, 6, 80, 30);
    w.cell = (9, 20);
    w.command(&s, "line")?;
    w.place(Point(0., 0.), &s)?;
    w.command(&s, "cancel")?;
    assert!(w.tab().d.entities.is_empty());
    w.command(&s, "circle 0,0 10")?;
    let modes: BTreeSet<_> = ["quadrant", "nearest"].map(String::from).into();
    for zoom in [0.01, 0.1, 1., 5.] {
        let tol = zoom * 1.2;
        let (q, tag) = query::snap(&w.tab().d, Point(10. + tol / 2., 0.), tol, 5., &modes);
        assert_eq!(tag, "quadrant");
        close(q.0, 10.);
    }
    let v = w.tab().camera;
    w.canvas.width = 55;
    w.canvas.height = 15;
    assert_eq!(w.tab().camera, v);
    let q = w.world(32, 13);
    close(q.0, 0.);
    close(q.1, 0.);
    Ok(())
}
#[test]
fn strict_interchange_and_examples() -> Result<()> {
    for (_, b) in super::examples::PLATES {
        let d = Drawing::parse(b)?;
        assert!(
            d.entities
                .iter()
                .any(|e| matches!(e.shape, Shape::Dimension(..)))
        );
        let svg = io::svg(&d)?;
        assert_eq!(io::import_svg(svg.as_bytes())?, d);
        let changed = svg.replace("</svg>", "<image/></svg>");
        assert!(io::import_svg(changed.as_bytes()).is_err());
    }
    let simple=br##"<svg xmlns="http://www.w3.org/2000/svg" width="20mm" height="10mm" viewBox="0 0 20 10"><g id="Rim" stroke="#7295a3" fill="none"><circle cx="3" cy="4" r="2"/></g></svg>"##;
    let d = io::import_svg(simple)?;
    assert_eq!(d.entities[0].shape, Shape::Circle(Point(3., -4.), 2.));
    assert_eq!(d.entities[0].layer, "Rim");
    assert!(io::import_svg(b"<svg><use href='x'/></svg>").is_err());
    Ok(())
}

#[test]
fn overwrite_authority_and_external_svg_validation() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let dest = temp.path().join("sheet.svg");
    let d = Drawing::default();
    fs::write(&dest, "external")?;
    assert!(io::export(&d, "svg", &dest, false).is_err());
    assert_eq!(fs::read_to_string(&dest)?, "external");
    io::export(&d, "svg", &dest, true)?;
    assert_eq!(io::import(&dest)?, d);
    for bytes in [
        "<svg><rect width='-2' height='1'/></svg>",
        "<svg><g xmlns='urn:foreign'><circle r='4'/></g></svg>",
        "<svg><svg x='2'><circle r='4'/></svg></svg>",
        "<svg><g transform='rotate(22)'><rect width='2' height='1'/></g></svg>",
    ] {
        assert!(io::import_svg(bytes.as_bytes()).is_err());
    }
    Ok(())
}

#[test]
fn unbounded_measurements_and_annotation_picking() -> Result<()> {
    let mut d = Drawing::default();
    d.add_shape(Shape::Xline(Point(2., 3.), Point(4., 8.)))?;
    assert!(edit::measurement(&d, &[1].into(), "bounds").is_err());
    d.add_shape(Shape::Text(Point(30., 35.), 2., 90., "Gauge".into()))?;
    assert_eq!(query::pick(&d, Point(29., 40.), 0.1), Some(2));
    d.add_shape(Shape::Arc(Point(11., 12.), 4., 1., 15.))?;
    assert_eq!(
        query::snap(&d, Point(11., 12.), 0.1, 1., &["center".to_string()].into()).1,
        "center"
    );
    Ok(())
}

#[test]
#[ignore = "release profiling; run with --release --ignored --nocapture"]
fn profile_capacity() -> Result<()> {
    use std::{hint::black_box, time::Instant};
    fn timed<T>(name: &str, count: usize, mut task: impl FnMut() -> T) {
        let mut ms = Vec::new();
        for _ in 0..count {
            let start = Instant::now();
            black_box(task());
            ms.push(start.elapsed().as_secs_f64() * 1000.);
        }
        ms.sort_by(f64::total_cmp);
        println!("{name}: {:.3} ms median ({count} trials)", ms[count / 2]);
    }
    let (temp, store, mut st) = fixture()?;
    let mut d = Drawing::default();
    for i in 0..4096 {
        let x = (i % 64) as f64 * 10.;
        let y = (i / 64) as f64 * 10.;
        d.add_shape(Shape::Polyline(
            (0..8)
                .map(|k| Point(x + k as f64, y + (k % 2) as f64))
                .collect(),
        ))?;
    }
    let input = temp.path().join("limits.arc");
    d.save(&input, false)?;
    timed("load", 9, || Drawing::load(&input).unwrap());
    st.open(&store, &input)?;
    st.canvas = ratatui::layout::Rect::new(0, 0, 100, 36);
    st.fit(false)?;
    timed("raster 1200x720", 9, || {
        super::view::raster(&st, 1200, 720, crate::ui::palette("syracuse")).unwrap()
    });
    st.tab_mut().camera.scale = 0.1;
    timed("detail raster 1200x720", 9, || {
        super::view::raster(&st, 1200, 720, crate::ui::palette("syracuse")).unwrap()
    });
    let p = Point(315., 310.5);
    timed("pick", 25, || query::pick(&d, p, 2.));
    timed("snap", 25, || query::snap(&d, p, 2., 10., &st.snap));
    st.command(&store, "select all")?;
    timed("move all with journal", 9, || {
        st.command(&store, "move 0.01,0").unwrap()
    });
    let out = temp.path().join("capacity.svg");
    timed("SVG export", 9, || {
        io::export(&d, "svg", &out, true).unwrap()
    });
    Ok(())
}

#[test]
fn svg_import_checks_layer_limits_before_storing_entities() -> Result<()> {
    let group = |id: &str| format!(r#"<g id="{id}"><circle r="1"/></g>"#);
    let document = |groups: String| format!("<svg>{groups}</svg>");
    let valid = document(group(&"a".repeat(64)));
    assert_eq!(io::import_svg(valid.as_bytes())?.entities.len(), 1);
    let invalid = document(group(&"a".repeat(65)));
    assert_eq!(
        io::import_svg(invalid.as_bytes()).unwrap_err().to_string(),
        "Invalid SVG layer name"
    );
    let groups = (1..MAX_LAYERS)
        .map(|i| group(&i.to_string()))
        .collect::<String>();
    assert_eq!(
        io::import_svg(document(groups.clone()).as_bytes())?
            .layers
            .len(),
        MAX_LAYERS
    );
    let extra = document(groups + &group("extra"));
    assert_eq!(
        io::import_svg(extra.as_bytes()).unwrap_err().to_string(),
        "SVG layer limit"
    );
    Ok(())
}
