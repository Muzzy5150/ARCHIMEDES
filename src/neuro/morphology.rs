use super::*;
use crate::visual::{
    Source, Study,
    math::V,
    mesh::{BLUE, Mesh, Scene},
};
use std::collections::HashMap;
#[derive(Serialize, Deserialize, Clone)]
struct Node {
    id: i64,
    kind: i32,
    xyz: V,
    radius: f64,
    parent: i64,
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(try_from = "SavedMorphology")]
pub struct Morphology {
    digest: String,
    nodes: Vec<Node>,
}

// The project stores a copy of the nodes along with its claimed SWC source hash.
#[derive(Deserialize)]
struct SavedMorphology {
    digest: String,
    nodes: Vec<Node>,
}
impl TryFrom<SavedMorphology> for Morphology {
    type Error = anyhow::Error;
    fn try_from(saved: SavedMorphology) -> Result<Self> {
        ensure!(
            (2..=24000).contains(&saved.nodes.len()),
            "Unsupported SWC sample count"
        );
        let m = Self {
            digest: saved.digest,
            nodes: saved.nodes,
        };
        let expected = m.meta()?;
        let mut hash = Sha256::new();
        for n in &m.nodes {
            hash.update(n.id.to_le_bytes());
            hash.update(n.kind.to_le_bytes());
            for x in [n.xyz.0, n.xyz.1, n.xyz.2, n.radius] {
                hash.update(x.to_le_bytes());
            }
            hash.update(n.parent.to_le_bytes());
        }
        ensure!(
            expected["node_sha256"] == format!("{:x}", hash.finalize()),
            "Saved morphology differs from the referenced reconstruction"
        );
        Ok(m)
    }
}

fn catalog() -> Result<Vec<Value>> {
    Ok(serde_json::from_str(include_str!(
        "../../content/neuro-morphology.json"
    ))?)
}
fn load(name: &str, dir: Option<&Path>) -> Result<Morphology> {
    let record = catalog()?
        .into_iter()
        .find(|r| r["key"] == name)
        .context("Unknown morphology specimen")?;
    let base = install_prefix()?.join("packs/morphology");
    let path = dir.unwrap_or(&base).join(format!("{name}.swc"));
    let raw = read_limited(&path, 2 * 1024 * 1024)
        .context("Install the local SWC specimen pack; see docs/NEUROSCIENCE.md")?;
    let digest = format!("{:x}", Sha256::digest(&raw));
    ensure!(
        record["sha256"] == digest,
        "Specimen edition or digest differs from the catalog"
    );
    let nodes = parse(std::str::from_utf8(&raw)?)?;
    let result = Morphology { digest, nodes };
    result.mesh()?;
    Ok(result)
}
fn parse(text: &str) -> Result<Vec<Node>> {
    let mut nodes = vec![];
    for line in text
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
    {
        ensure!(
            line.len() < 512 && nodes.len() < 24000,
            "SWC sampling limit exceeded"
        );
        let fields = line.split_whitespace().collect::<Vec<_>>();
        ensure!(fields.len() == 7, "Expected seven SWC columns");
        nodes.push(Node {
            id: fields[0].parse()?,
            kind: fields[1].parse()?,
            xyz: V(fields[2].parse()?, fields[3].parse()?, fields[4].parse()?),
            radius: fields[5].parse()?,
            parent: fields[6].parse()?,
        });
    }
    Ok(nodes)
}
impl Morphology {
    fn meta(&self) -> Result<Value> {
        catalog()?
            .into_iter()
            .find(|r| r["sha256"] == self.digest)
            .context("Unknown morphology edition")
    }
    fn mesh(&self) -> Result<Mesh> {
        ensure!(
            (2..=24000).contains(&self.nodes.len()),
            "SWC node count exceeds bounds"
        );
        let mut ids = HashMap::new();
        for (i, n) in self.nodes.iter().enumerate() {
            ensure!(
                n.id >= 0
                    && n.xyz.valid()
                    && n.radius.is_finite()
                    && (-1.0..=1e8).contains(&n.radius)
                    && ids.insert(n.id, i).is_none(),
                "Invalid SWC coordinate, radius or duplicate node ID"
            );
        }
        let parents = self
            .nodes
            .iter()
            .map(|node| {
                if node.parent == -1 {
                    Ok(None)
                } else {
                    ids.get(&node.parent)
                        .copied()
                        .context("Missing SWC parent")
                        .map(Some)
                }
            })
            .collect::<Result<Vec<_>>>()?;
        let mut state = vec![0u8; parents.len()];
        for start in 0..parents.len() {
            let mut next = Some(start);
            let mut path = vec![];
            while let Some(i) = next {
                if state[i] == 2 {
                    break;
                }
                ensure!(state[i] == 0, "Cycle in SWC parent graph");
                state[i] = 1;
                path.push(i);
                next = parents[i];
            }
            for i in path {
                state[i] = 2;
            }
        }
        let mesh = Mesh {
            vertices: self.nodes.iter().map(|n| n.xyz).collect(),
            lines: parents
                .into_iter()
                .enumerate()
                .filter_map(|(i, p)| p.map(|j| [j, i]))
                .collect(),
            faces: vec![],
        };
        mesh.validate()?;
        Ok(mesh)
    }
    pub fn draw(&self, scene: &mut Scene) -> Result<String> {
        let meta = self.meta()?;
        scene.add(meta["label"].as_str().unwrap(), self.mesh()?, BLUE);
        Ok(format!(
            "ANATOMICAL RECONSTRUCTION  ·  {}  ·  {} nodes  ·  {}",
            meta["label"].as_str().unwrap(),
            self.nodes.len(),
            meta["coordinates"].as_str().unwrap()
        ))
    }
}
pub fn open(a: &mut App, name: &str, dir: Option<&Path>) -> Result<()> {
    let m = load(name, dir)?;
    let label = m.meta()?["label"].as_str().unwrap().to_owned();
    a.visual.replace(
        Study {
            model: label,
            source: Source::Morphology(m),
            grid: false,
            ..Default::default()
        },
        true,
    )?;
    a.visual.catalogue = false;
    a.section(10)
}
pub fn info(name: &str, dir: Option<&Path>) -> Result<Value> {
    let m = load(name, dir)?;
    let mesh = m.mesh()?;
    Ok(
        json!({"classification":"anatomical reconstruction","specimen":m.meta()?,"nodes":m.nodes.len(),"branches_between_samples":mesh.lines.len(),"root_nodes":m.nodes.len()-mesh.lines.len()}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn saved_geometry_must_match_the_catalogued_morphology() {
        let saved = Morphology {
            digest: catalog().unwrap()[0]["sha256"].as_str().unwrap().into(),
            nodes: parse("1 0 0 0 0 1 -1\n2 0 1 1 1 0 1").unwrap(),
        };
        let json = serde_json::to_vec(&saved).unwrap();
        assert!(serde_json::from_slice::<Morphology>(&json).is_err());
    }

    #[test]
    #[ignore = "requires the six operator-installed SWC originals"]
    fn verified_projects_roundtrip_all_specimens() -> Result<()> {
        let path = PathBuf::from(std::env::var("ARCHIMEDES_TEST_MORPHOLOGY_DIR")?);
        for specimen in catalog()? {
            let original = load(specimen["key"].as_str().unwrap(), Some(&path))?;
            let projection = serde_json::to_vec(&original)?;
            let copy: Morphology = serde_json::from_slice(&projection)?;
            assert_eq!(serde_json::to_vec(&copy)?, projection);
        }
        Ok(())
    }

    #[test]
    fn swc_validation() {
        let m = |txt: &str| {
            Morphology {
                digest: String::new(),
                nodes: parse(txt).unwrap(),
            }
            .mesh()
        };
        assert!(m("2 0 1 0 0 0 1\n1 0 0 0 0 0 -1").is_ok());
        assert!(m("2 0 1 0 0 0 1\n1 0 0 0 0 0 2").is_err());
        assert!(m("1 0 NaN 0 0 0 -1\n2 0 1 1 1 0 1").is_err());
        assert!(m("1 0 0 0 0 1 -1\n2 0 1 1 1 0 4").is_err());
    }
}
