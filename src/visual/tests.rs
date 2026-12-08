use super::*;
use crate::{
    cad::model::{Drawing, Shape},
    geometry::Point,
};
use anyhow::Result;
use sha2::{Digest, Sha256};
use std::path::Path;

#[test]
fn catalogue_models_are_valid_at_two_times() -> Result<()> {
    for (_, names) in GROUPS {
        for &name in *names {
            let mut s = study(name)?;
            for tick in [0, 61] {
                s.ticks = tick;
                if let Source::Mechanical(r) = &mut s.source {
                    r.step = tick;
                }
                let (scene, _) = s.build().map_err(|e| anyhow::anyhow!("{name}: {e}"))?;
                assert!(!scene.objects.is_empty());
                scene.validate()?;
            }
        }
    }
    Ok(())
}
#[test]
fn profile_capacity_winding_and_revolution() -> Result<()> {
    let mut d = Drawing::default();
    let shape = Shape::Rectangle(Point(2., 0.), Point(4., 3.));
    let entity = d.add_shape(shape.clone())?;
    let mut p = profile::Profile {
        digest: format!("{:x}", Sha256::digest(serde_json::to_vec(&d)?)),
        document: Box::new(d),
        entity,
        shape,
        units: "mm".into(),
        drawing: "Test".into(),
        operation: "revolve-y".into(),
        value: 0.,
    };
    let volume = |m: mesh::Mesh| -> f64 {
        m.faces
            .iter()
            .map(|f| {
                let [a, b, c] = f.map(|i| m.vertices[i]);
                a.dot(b.cross(c)) / 6.
            })
            .sum()
    };
    let revolved = p.mesh(96)?;
    revolved.validate()?;
    assert!((volume(revolved) / (PI * (16. - 4.) * 3.) - 1.).abs() < 0.001);
    p.operation = "extrude".into();
    p.value = -5.;
    assert!((volume(p.mesh(24)?) - 30.).abs() < 1e-10);
    p.document.units = "ft".into();
    assert!(p.mesh(24).is_err());
    Ok(())
}
#[test]
fn simulator_joint_centres_match_scene() -> Result<()> {
    let mut s = study("fourbar")?;
    let Source::Mechanical(r) = &mut s.source else {
        unreachable!()
    };
    r.advance(79)?;
    let expected = r.fourbar(r.time()).1;
    let (scene, _) = s.build()?;
    let mut pins = scene.objects.iter().filter(|o| o.name == "Pivot");
    let p = pins.nth(2).unwrap().matrix.point(V::default());
    assert!((p.0 - expected.0).hypot(p.1 - expected.1) < 1e-12);
    Ok(())
}
#[test]
fn model_input_and_transform_limits() -> Result<()> {
    let mut s = study("torus")?;
    s.samples = 99999;
    assert!(s.build().is_err());
    s.samples = 48;
    s.transforms.insert(0, Matrix([[0.; 4]; 3]));
    assert!(s.build().is_err());
    let mut m = surface::sphere(16);
    m.faces[0][0] = usize::MAX;
    assert!(m.validate().is_err());
    let scene = Scene {
        plate: None,
        objects: vec![mesh::Object {
            name: "bad".into(),
            mesh: surface::sphere(16),
            matrix: Matrix::default(),
            parent: Some(0),
            color: BRASS,
            double_sided: false,
        }],
    };
    assert!(scene.validate().is_err());
    let root = tempfile::tempdir()?;
    let path = root.path().join("oversize.obj");
    std::fs::File::create(&path)?.set_len(4 * 1024 * 1024 + 1)?;
    assert!(operations::load(&path).is_err());
    Ok(())
}
#[test]
fn external_obj_and_binary_stl() -> Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/meshes/icosphere.obj");
    let (s, _) = operations::load(&path)?.build()?;
    assert_eq!(s.stats(), (42, 80));
    let root = tempfile::tempdir()?;
    let out = root.path().join("result.stl");
    exchange::export(&out, &s)?;
    let bytes = std::fs::read(&out)?;
    assert_eq!(bytes.len(), 84 + 80 * 50);
    assert_eq!(&bytes[80..84], &80u32.to_le_bytes());
    let again = exchange::import(&out, &bytes)?;
    assert_eq!(again.stats(), (240, 80));
    assert!(exchange::export(&out, &s).is_err());
    Ok(())
}
#[test]
fn notebook_camera_and_document_survive_reopening() -> Result<()> {
    let root = tempfile::tempdir()?;
    let store = crate::storage::Store::at(root.path(), root.path())?;
    let mut a = App::new(store, vec![], "Halfblocks".into());
    a.command("cad")?;
    a.command("rectangle 0,0 12,7")?;
    let before = a.studio.tab().d.clone();
    a.command("extrude 1 5")?;
    a.command("v move 1,2,3")?;
    key(&mut a, K::Right)?;
    a.command("v section 0.4")?;
    a.command("capture Extrusion | #model")?;
    let expected = serde_json::to_value(&a.visual.study)?;
    a.command("visualize orbit")?;
    a.command("model-note 1")?;
    assert_eq!(serde_json::to_value(&a.visual.study)?, expected);
    a.command("v cad")?;
    assert_eq!(a.studio.tab().d, before);
    Ok(())
}
