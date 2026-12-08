use super::{model::*, query::lines};
use crate::geometry::{Point, atomic_write, read_limited};
use anyhow::{Context, Result, bail, ensure};
use std::{fmt::Write, path::Path};
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
pub fn mm(unit: &str) -> f64 {
    match unit {
        "cm" => 10.,
        "m" => 1000.,
        "in" => 25.4,
        "ft" => 304.8,
        _ => 1.,
    }
}
pub fn svg(d: &Drawing) -> Result<String> {
    d.validate()?;
    let (lo, hi) = Drawing::bounds(d.entities.iter().map(|e| &e.shape))
        .unwrap_or((Point(-10., -10.), Point(10., 10.)));
    let pad = ((hi.0 - lo.0).max(hi.1 - lo.1) * 0.065).max(0.001);
    let lo = lo.minus(Point(pad, pad));
    let hi = hi.plus(Point(pad, pad));
    let (w, h) = (hi.0 - lo.0, hi.1 - lo.1);
    let mut s = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{}mm" height="{}mm" viewBox="{} {} {w} {h}"><metadata id="archimedes-v2">{}</metadata><rect x="{}" y="{}" width="{w}" height="{h}" fill="#101210"/><g transform="scale(1 -1)" fill="none">"##,
        w * mm(&d.units),
        h * mm(&d.units),
        lo.0,
        -hi.1,
        escape(&serde_json::to_string(d)?),
        lo.0,
        -hi.1
    );
    for layer in &d.layers {
        let [r, g, b] = layer.color;
        let color = format!("#{r:02x}{g:02x}{b:02x}");
        let weight = layer.weight * 0.22 / mm(&d.units);
        write!(
            s,
            r#"<g data-layer="{}" stroke="{color}" stroke-width="{weight}"{}{}>"#,
            escape(&layer.name),
            if layer.visible {
                ""
            } else {
                r#" display="none""#
            },
            if layer.dashed {
                format!(r#" stroke-dasharray="{} {}""#, 6. * weight, 3. * weight)
            } else {
                String::new()
            }
        )?;
        for e in d.entities.iter().filter(|e| e.layer == layer.name) {
            write!(s, "<g id=\"e{}\">", e.id)?;
            let line = |s: &mut String, a: Point, b: Point| {
                write!(
                    s,
                    r#"<line x1="{}" y1="{}" x2="{}" y2="{}"/>"#,
                    a.0, a.1, b.0, b.1
                )
            };
            let label = |s: &mut String, a: Point, size: f64, angle: f64, t: &str| {
                write!(
                    s,
                    r#"<text transform="translate({} {}) rotate({angle}) scale(1 -1)" font-size="{size}" font-family="monospace" fill="{color}" stroke="none">{}</text>"#,
                    a.0,
                    a.1,
                    escape(t)
                )
            };
            match &e.shape {
                Shape::Point(p) => write!(
                    s,
                    r#"<circle cx="{}" cy="{}" r="{weight}" fill="{color}"/>"#,
                    p.0, p.1
                )?,
                Shape::Line(a, b) => line(&mut s, *a, *b)?,
                Shape::Xline(..) | Shape::Ray(..) => {
                    if let Some((a, b)) = lines(&e.shape)[0].clip(lo, hi) {
                        line(&mut s, a, b)?
                    }
                }
                Shape::Circle(c, r) => write!(s, r#"<circle cx="{}" cy="{}" r="{r}"/>"#, c.0, c.1)?,
                Shape::Arc(_, r, _, sweep) => {
                    let (a, b) = (e.shape.curve(0.), e.shape.curve(1.));
                    write!(
                        s,
                        r#"<path d="M {} {} A {r} {r} 0 {} {} {} {}"/>"#,
                        a.0,
                        a.1,
                        u8::from(sweep.abs() > 180.),
                        u8::from(*sweep > 0.),
                        b.0,
                        b.1
                    )?
                }
                Shape::Ellipse(c, a, b, t) => write!(
                    s,
                    r#"<ellipse cx="{}" cy="{}" rx="{a}" ry="{b}" transform="rotate({t} {} {})"/>"#,
                    c.0, c.1, c.0, c.1
                )?,
                Shape::Rectangle(..) => {
                    let (a, b) = e.shape.bounds();
                    write!(
                        s,
                        r#"<rect x="{}" y="{}" width="{}" height="{}"/>"#,
                        a.0,
                        a.1,
                        b.0 - a.0,
                        b.1 - a.1
                    )?
                }
                Shape::Polygon(v) | Shape::Polyline(v) => {
                    write!(s, "<{} points=\"", e.shape.name())?;
                    for p in v {
                        write!(s, "{},{} ", p.0, p.1)?
                    }
                    s.push_str("\"/>");
                }
                Shape::Text(p, h, t, v) => label(&mut s, *p, *h, *t, v)?,
                Shape::Dimension(a, b, off) => {
                    for l in lines(&e.shape) {
                        line(&mut s, l.a, l.b)?
                    }
                    let (x, y) = dim_points(*a, *b, *off);
                    let size = a.dist(*b) * 0.055;
                    label(
                        &mut s,
                        x.plus(y).times(0.5),
                        size,
                        b.minus(*a).angle().to_degrees(),
                        &format!("{:.*} {}", d.precision, a.dist(*b), d.units),
                    )?
                }
            };
            s.push_str("</g>")
        }
        s.push_str("</g>")
    }
    Ok(s + "</g></svg>")
}
fn translation(s: &str) -> Result<Point> {
    let v = s
        .trim()
        .strip_prefix("translate(")
        .and_then(|v| v.strip_suffix(')'))
        .context("Unsupported SVG transform; use one translate per group")?;
    let coords = v
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|n| !n.is_empty())
        .map(str::parse::<f64>)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let p = match coords.as_slice() {
        [x] => Point(*x, 0.),
        [x, y] => Point(*x, *y),
        _ => bail!("Invalid SVG translation"),
    };
    ensure!(p.valid(), "Invalid SVG translation");
    Ok(p)
}
pub fn import_svg(bytes: &[u8]) -> Result<Drawing> {
    ensure!(bytes.len() <= MAX_BYTES, "SVG too large");
    let text = std::str::from_utf8(bytes)?;
    let xml = roxmltree::Document::parse_with_options(
        text,
        roxmltree::ParsingOptions {
            nodes_limit: 100000,
            ..Default::default()
        },
    )?;
    let root = xml.root_element();
    ensure!(root.has_tag_name("svg"), "Expected SVG");
    if let Some(meta) = root
        .children()
        .find(|n| n.has_tag_name("metadata") && n.attribute("id") == Some("archimedes-v2"))
    {
        let d = Drawing::parse(meta.text().context("Empty CAD metadata")?.as_bytes())?;
        ensure!(
            text.trim() == svg(&d)?,
            "SVG vectors or metadata changed; import a supported plain SVG without the ARCHIMEDES wrapper"
        );
        return Ok(d);
    }
    let mut d = Drawing {
        source: "Imported plain SVG · CSS pixels mapped explicitly to millimeters (96 dpi)".into(),
        ..Default::default()
    };
    let view = root
        .attribute("viewBox")
        .map(|v| {
            v.split_whitespace()
                .map(str::parse::<f64>)
                .collect::<std::result::Result<Vec<_>, _>>()
        })
        .transpose()?;
    let mut scale = 25.4 / 96.;
    if let Some(v) = view.as_ref() {
        ensure!(v.len() == 4 && v[2] > 0. && v[3] > 0., "Invalid viewBox");
        let length = |s: &str| -> Result<f64> {
            for (unit, k) in [("mm", 1.), ("cm", 10.), ("in", 25.4), ("px", 25.4 / 96.)] {
                if let Some(n) = s.strip_suffix(unit) {
                    return Ok(n.parse::<f64>()? * k);
                }
            }
            Ok(s.parse::<f64>()? * 25.4 / 96.)
        };
        let w = length(
            root.attribute("width")
                .context("SVG viewBox needs explicit width and height")?,
        )?;
        let h = length(
            root.attribute("height")
                .context("SVG viewBox needs height")?,
        )?;
        scale = w / v[2];
        ensure!(
            (scale - h / v[3]).abs() < 1e-9 * scale && scale > 0.,
            "Unsupported nonuniform SVG viewport"
        );
    }
    d.source = format!("Imported plain SVG · {scale} millimeters per user unit; Cartesian Y up");
    for n in root.descendants().filter(|n| n.is_element()) {
        ensure!(
            matches!(
                n.tag_name().namespace(),
                None | Some("http://www.w3.org/2000/svg")
            ),
            "Unsupported SVG element namespace"
        );
        let tag = n.tag_name().name();
        ensure!(
            tag != "svg" || n == root,
            "Nested SVG viewports unsupported"
        );
        for attr in n.attributes() {
            ensure!(
                attr.namespace().is_none(),
                "Unsupported SVG attribute namespace"
            );
            let k = attr.name();
            let allowed = match tag {
                "svg" => ["width", "height", "viewBox", "version"].contains(&k),
                "g" => k == "id" || k == "transform",
                "line" => ["x1", "y1", "x2", "y2"].contains(&k),
                "circle" => ["cx", "cy", "r"].contains(&k),
                "rect" => ["x", "y", "width", "height"].contains(&k),
                "ellipse" => ["cx", "cy", "rx", "ry"].contains(&k),
                "polygon" | "polyline" => k == "points",
                _ => false,
            };
            ensure!(
                allowed || k == "id" || k == "stroke" || k == "stroke-width" || k == "fill",
                "Unsupported SVG attribute {tag}.{k}"
            );
        }
        let inherited = |key: &str| n.ancestors().find_map(|a| a.attribute(key));
        if let Some(t) = n.attribute("transform") {
            translation(t)?;
        }
        if tag == "svg" || tag == "g" {
            continue;
        }
        let val =
            |k: &str| -> Result<f64> { Ok(n.attribute(k).unwrap_or("0").parse::<f64>()? * scale) };
        let mut offset = Point(0., 0.);
        for transform in n.ancestors().filter_map(|a| a.attribute("transform")) {
            let t = translation(transform)?;
            offset = offset.plus(Point(t.0 * scale, -t.1 * scale));
        }
        let point = |x, y| -> Result<Point> { Ok(offset.plus(Point(val(x)?, -val(y)?))) };
        let shape = match tag {
            "line" => Shape::Line(point("x1", "y1")?, point("x2", "y2")?),
            "circle" => Shape::Circle(point("cx", "cy")?, val("r")?),
            "ellipse" => Shape::Ellipse(point("cx", "cy")?, val("rx")?, val("ry")?, 0.),
            "rect" => {
                let a = point("x", "y")?;
                let (w, h) = (val("width")?, val("height")?);
                ensure!(w > 0. && h > 0., "SVG rectangle needs positive dimensions");
                Shape::Rectangle(a, a.plus(Point(w, -h)))
            }
            "polyline" | "polygon" => {
                let coords = n
                    .attribute("points")
                    .context("Missing points")?
                    .split(|c: char| c == ',' || c.is_whitespace())
                    .filter(|v| !v.is_empty())
                    .map(str::parse::<f64>)
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                ensure!(coords.len().is_multiple_of(2), "Odd point coordinates");
                let v = coords
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|v| offset.plus(Point(v[0] * scale, -v[1] * scale)))
                    .collect();
                if tag == "polygon" {
                    Shape::Polygon(v)
                } else {
                    Shape::Polyline(v)
                }
            }
            _ => bail!("Unsupported SVG element <{tag}>"),
        };
        ensure!(
            inherited("fill").is_none_or(|v| v == "none") || tag == "line",
            "Filled SVG surfaces are unsupported"
        );
        let col = match inherited("stroke") {
            Some("black") => [0, 0, 0],
            Some("white") => [255, 255, 255],
            Some(v) => parse_color(v)?,
            None => [231, 223, 201],
        };
        let weight = inherited("stroke-width")
            .map(str::parse::<f64>)
            .transpose()?
            .map_or(1., |w| w * scale / 0.22);
        ensure!(
            (0.25..=8.).contains(&weight),
            "SVG stroke weight outside supported range"
        );
        let name = n
            .ancestors()
            .find(|a| a.has_tag_name("g") && a.attribute("id").is_some())
            .and_then(|a| a.attribute("id"))
            .unwrap_or("Model");
        ensure!(valid_layer_name(name), "Invalid SVG layer name");
        if !d.layers.iter().any(|l| l.name == name) {
            ensure!(d.layers.len() < MAX_LAYERS, "SVG layer limit");
            d.layers.push(Layer::new(name))
        }
        let used = d.entities.iter().any(|e| e.layer == name);
        let l = d.layers.iter_mut().find(|l| l.name == name).unwrap();
        ensure!(
            !used || (l.color == col && l.weight == weight),
            "Mixed stroke attributes in one SVG layer"
        );
        l.color = col;
        l.weight = weight;
        d.active = name.into();
        d.add_shape(shape)?;
    }
    d.validate()?;
    Ok(d)
}
pub fn parse_color(s: &str) -> Result<[u8; 3]> {
    let s = s.strip_prefix('#').context("Use #RRGGBB")?;
    ensure!(s.len() == 6 && s.is_ascii(), "Use #RRGGBB");
    Ok([
        u8::from_str_radix(&s[..2], 16)?,
        u8::from_str_radix(&s[2..4], 16)?,
        u8::from_str_radix(&s[4..], 16)?,
    ])
}
pub fn import(path: &Path) -> Result<Drawing> {
    let bytes = read_limited(path, MAX_BYTES)?;
    match path.extension().and_then(|s| s.to_str()) {
        Some("svg") => import_svg(&bytes),
        Some("dxf") => Drawing::parse(
            python(
                include_str!("../../tools/cad_formats.py"),
                &["read-dxf"],
                &bytes,
            )?
            .as_bytes(),
        ),
        _ => Drawing::parse(&bytes),
    }
}
pub fn export(d: &Drawing, kind: &str, path: &Path, replace: bool) -> Result<()> {
    let data = match kind {
        "arc" | "json" => return d.save(path, replace),
        "svg" => svg(d)?.into_bytes(),
        "dxf" => python(
            include_str!("../../tools/cad_formats.py"),
            &["write-dxf"],
            &serde_json::to_vec(d)?,
        )?
        .into_bytes(),
        "png" | "pdf" => {
            let raw = python(
                include_str!("../../tools/cad_formats.py"),
                &[kind],
                svg(d)?.as_bytes(),
            )?;
            use base64::Engine;
            base64::engine::general_purpose::STANDARD.decode(raw.trim())?
        }
        _ => bail!("Use arc, svg, dxf, pdf or png"),
    };
    atomic_write(path, &data, replace)
}

fn python(script: &str, args: &[&str], input: &[u8]) -> Result<String> {
    crate::adapter::python(script, args, input, "docs/PRECISION.md")
}
