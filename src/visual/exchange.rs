use super::{
    math::V,
    mesh::{BRASS, MAX_FACES, MAX_VERTS, Mesh, Scene},
};
use crate::geometry::atomic_write;
use anyhow::{Context, Result, bail, ensure};
use std::{collections::BTreeMap, fmt::Write, path::Path};

fn label(s: &str) -> Result<&str> {
    ensure!(crate::cad::model::clean_text(s), "Invalid mesh label");
    Ok(s)
}
pub fn import(path: &Path, bytes: &[u8]) -> Result<Scene> {
    let name = label(
        path.file_name()
            .and_then(|p| p.to_str())
            .context("Invalid mesh filename")?,
    )?;
    match ext(path).as_str() {
        "obj" => obj(std::str::from_utf8(bytes)?, name),
        "stl" => stl(bytes, name),
        _ => bail!("Expected triangle OBJ or binary STL"),
    }
}
fn ext(p: &Path) -> String {
    p.extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}
fn obj(s: &str, initial: &str) -> Result<Scene> {
    let mut scene = Scene::default();
    let mut vertices = Vec::new();
    let mut mesh = Mesh::default();
    let mut indices = BTreeMap::new();
    let mut name = initial;
    let mut total = [0usize; 3];
    for (row, line) in s.lines().enumerate() {
        ensure!(
            line.len() <= 4096 && !line.chars().any(|c| c.is_control() && c != '\t'),
            "Invalid OBJ text at line {}",
            row + 1
        );
        let mut words = line.split('#').next().unwrap_or("").split_whitespace();
        let Some(op) = words.next() else { continue };
        match op {
            "v" => {
                let mut xyz = [0.; 3];
                for x in &mut xyz {
                    *x = words.next().context("Incomplete OBJ vertex")?.parse()?;
                }
                let [x, y, z] = xyz;
                let v = V(x, y, z);
                ensure!(
                    words.next().is_none() && v.valid() && vertices.len() < MAX_VERTS,
                    "Invalid or excessive OBJ vertices"
                );
                vertices.push(v);
            }
            "o" | "g" => {
                if !mesh.vertices.is_empty() {
                    scene.add(name, std::mem::take(&mut mesh), BRASS);
                    indices.clear();
                }
                ensure!(scene.objects.len() < 256, "Too many OBJ groups");
                name = label(
                    line.split('#')
                        .next()
                        .unwrap()
                        .trim()
                        .strip_prefix(op)
                        .unwrap()
                        .trim(),
                )?;
            }
            "f" | "l" => {
                let mut ids = Vec::new();
                for w in words {
                    ensure!(ids.len() < 512, "Oversized OBJ element");
                    let k = w
                        .parse::<isize>()
                        .context("Only position indices are supported")?;
                    let idx = if k < 0 {
                        vertices.len() as isize + k
                    } else {
                        k - 1
                    };
                    let v = *vertices
                        .get(usize::try_from(idx)?)
                        .context("Invalid OBJ index")?;
                    if !indices.contains_key(&idx) {
                        total[0] += 1;
                        ensure!(total[0] <= MAX_VERTS, "OBJ vertex limit");
                    }
                    ids.push(*indices.entry(idx).or_insert_with(|| {
                        mesh.vertices.push(v);
                        mesh.vertices.len() - 1
                    }));
                }
                if op == "f" {
                    ensure!(ids.len() == 3, "OBJ requires triangulated faces");
                    total[1] += 1;
                    ensure!(total[1] <= MAX_FACES, "OBJ face limit");
                    mesh.faces.push([ids[0], ids[1], ids[2]]);
                } else {
                    ensure!(ids.len() >= 2, "Incomplete OBJ line");
                    total[2] += ids.len() - 1;
                    ensure!(total[2] <= MAX_VERTS, "OBJ edge limit");
                    mesh.lines.extend(ids.windows(2).map(|w| [w[0], w[1]]));
                }
            }
            _ => bail!("Unsupported OBJ directive at line {}", row + 1),
        }
    }
    if !mesh.vertices.is_empty() {
        scene.add(name, mesh, BRASS);
    }
    scene.validate()?;
    Ok(scene)
}
fn stl(b: &[u8], name: &str) -> Result<Scene> {
    ensure!(b.len() >= 84, "Expected binary STL header");
    let count = u32::from_le_bytes(b[80..84].try_into()?) as usize;
    ensure!(
        count > 0 && count <= MAX_VERTS / 3 && b.len() == 84 + 50 * count,
        "Invalid binary STL facet count or length"
    );
    let mut m = Mesh::default();
    for record in b[84..].as_chunks::<50>().0 {
        ensure!(record[48..50] == [0, 0], "Unsupported STL facet attributes");
        for t in record[..48].as_chunks::<4>().0 {
            ensure!(f32::from_le_bytes(*t).is_finite(), "Nonfinite STL field");
        }
        let i = m.vertices.len();
        for p in record[12..48].as_chunks::<12>().0 {
            let f = |k: usize| f32::from_le_bytes(p[k..k + 4].try_into().unwrap()) as f64;
            m.vertices.push(V(f(0), f(4), f(8)));
        }
        m.faces.push([i, i + 1, i + 2]);
    }
    let mut s = Scene::default();
    s.add(name, m, BRASS);
    s.validate()?;
    Ok(s)
}
pub fn export(path: &Path, scene: &Scene) -> Result<()> {
    let data = match ext(path).as_str() {
        "obj" => {
            let mut text = String::from("# ARCHIMEDES world coordinates\n");
            let mut base = 1;
            for (o, mat) in scene.objects.iter().zip(scene.transforms()) {
                writeln!(text, "o {}", o.name)?;
                for v in &o.mesh.vertices {
                    let V(x, y, z) = mat.point(*v);
                    writeln!(text, "v {x} {y} {z}")?;
                }
                for &[a, b, c] in &o.mesh.faces {
                    writeln!(text, "f {} {} {}", base + a, base + b, base + c)?;
                }
                for &[a, b] in &o.mesh.lines {
                    writeln!(text, "l {} {}", base + a, base + b)?;
                }
                base += o.mesh.vertices.len();
            }
            text.into_bytes()
        }
        "stl" => {
            ensure!(
                scene.objects.iter().all(|o| !o.mesh.faces.is_empty()),
                "STL cannot represent line-only objects"
            );
            ensure!(
                scene.stats().1 <= MAX_VERTS / 3,
                "STL exceeds the supported facet limit"
            );
            let mut b = vec![0u8; 80];
            b.extend((scene.stats().1 as u32).to_le_bytes());
            for (o, m) in scene.objects.iter().zip(scene.transforms()) {
                for f in &o.mesh.faces {
                    let [a, c, d] = f.map(|i| m.point(o.mesh.vertices[i]));
                    let round =
                        |V(x, y, z): V| V(x as f32 as f64, y as f32 as f64, z as f32 as f64);
                    let normal = (round(c) - round(a)).cross(round(d) - round(a));
                    ensure!(
                        normal.norm() > 0.,
                        "STL float precision collapses a triangle"
                    );
                    for V(x, y, z) in [normal.unit(), a, c, d] {
                        for v in [x, y, z] {
                            b.extend((v as f32).to_le_bytes());
                        }
                    }
                    b.extend([0, 0]);
                }
            }
            b
        }
        _ => bail!("Use OBJ or binary STL"),
    };
    ensure!(
        data.len() <= 4 * 1024 * 1024,
        "Output exceeds supported file limit"
    );
    atomic_write(path, &data, false)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_mesh_input() {
        let s = obj("v 0 0 0\nv 1 0 0\nv 0 1 0\nf -3 -2 -1", "Plate").unwrap();
        assert_eq!(s.stats(), (3, 1));
        for text in [
            "o evil\x1b[2J",
            "f 0 1 2",
            "usemtl skin",
            "v nan 0 0",
            "v 1 2 3\nf 1 1 1",
        ] {
            assert!(obj(text, "x").is_err());
        }
        let mut b = [0u8; 84];
        b[80..84].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(stl(&b, "x").is_err());
    }
}
