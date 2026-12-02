use solid_engine::{Engine, MeshEngine};
use solid_model::{Document, ShapeKind};
use std::{fs, path::Path};

fn legacy(version: usize) -> Document {
    let json = format!(
        r#"{{"format":"solid-document","version":{version},"units":"mm","next_id":1,"items":[{{"id":0,"name":"Plate","shape":{{"type":"box","width":60,"height":10,"depth":40}},"position":[0,0,0],"rotation":[0,0,0],"color":[138,160,186],"visible":true}}]}}"#
    );
    Document::from_json(&json).unwrap()
}

fn name_edge(doc: &mut Document, id: u64) {
    let mesh = MeshEngine::new()
        .build(&doc.tagged_solid_of(id).unwrap())
        .unwrap();
    let p = mesh.edge_info[0].middle;
    let finish = doc.fillet(id, 1., vec![p]).unwrap();
    doc.set_pick_names(finish, vec![Some(mesh.edge_name(0).unwrap())]);
}

fn bodies(doc: &Document) -> String {
    let mut engine = MeshEngine::new();
    doc.roots()
        .iter()
        .filter_map(|item| {
            let solid = doc.solid_of(item.id)?;
            let mut mesh = engine.build(&solid).unwrap();
            for _ in 0..2 {
                if mesh.approximation_reason() != Some("the exact build timed out") {
                    break;
                }
                engine = MeshEngine::new();
                mesh = engine.build(&solid).unwrap();
            }
            assert_ne!(
                mesh.approximation_reason(),
                Some("the exact build timed out")
            );
            Some(format!(
                "{} {} {:.5} {:.5} {:.5?} {:?} {:?}",
                item.id, mesh.exact, mesh.volume, mesh.area, mesh.centre, mesh.min, mesh.max
            ))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn naming_and_saving_every_version_and_item_kind_reopens_the_same_bodies_in_a_fresh_process() {
    const CASE: &str = "SOLID_NAMED_FILE_CASES";
    if let Some(dir) = std::env::var_os(CASE) {
        for f in fs::read_dir(dir).unwrap() {
            let path = f.unwrap().path();
            if path.extension().is_some_and(|e| e == "solid") {
                let reopened = Document::open(&path).unwrap();
                assert!(reopened.open_notes().is_empty(), "{path:?}");
                assert_eq!(
                    bodies(&reopened),
                    fs::read_to_string(path.with_extension("expected")).unwrap()
                );
            }
        }
        return;
    }
    let dir = std::env::temp_dir().join(format!("solid-name-versions-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let save = |doc: &mut Document, file: &Path| {
        fs::write(file.with_extension("expected"), bodies(doc)).unwrap();
        doc.save(file).unwrap();
    };
    for version in 1..=13 {
        let mut doc = legacy(version);
        name_edge(&mut doc, 0);
        save(&mut doc, &dir.join(format!("v{version}.solid")));
    }
    for name in ["bracket", "flange", "handle-and-funnel", "plate"] {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../samples/{name}.solid"));
        let mut doc = Document::open(&path).unwrap();
        if name == "plate" {
            for kind in [ShapeKind::Sphere, ShapeKind::Cone, ShapeKind::Torus] {
                doc.add(kind);
            }
        }
        let box_id = doc.add(ShapeKind::Box);
        name_edge(&mut doc, box_id);
        let stock = doc.add(ShapeKind::Box);
        doc.shell(stock, 1., None).unwrap();
        save(&mut doc, &dir.join(format!("{name}.solid")));
    }
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact","naming_and_saving_every_version_and_item_kind_reopens_the_same_bodies_in_a_fresh_process"])
        .env(CASE,&dir).status().unwrap();
    fs::remove_dir_all(dir).unwrap();
    assert!(status.success());
}

#[test]
fn an_unreadable_optional_name_opens_at_its_saved_point_and_explains_the_repair() {
    let mut doc = legacy(1);
    name_edge(&mut doc, 0);
    let bad = doc
        .to_json()
        .replace("\"faces\":[", "\"unreadable_faces\":[");
    let reopened = Document::from_json(&bad).unwrap();
    assert_eq!(reopened.open_notes().len(), 1);
    assert!(reopened.open_notes()[0].contains("stored point"));
    assert_eq!(bodies(&doc), bodies(&reopened));
}

#[test]
fn old_loft_cap_and_side_roles_reopen_at_the_saved_point_with_a_notice() {
    use solid_engine::{FacePick,Outline,PickName,Plane,SurfaceName};
    let mut doc = Document::new();
    let sections=[0.,10.].map(|h|{
        let id=doc.add_sketch(Plane::Xz);
        doc.sketch_add(id,Outline::Rect{center:[0.;2],size:[40.,22.]}).unwrap();
        doc.set_position(id,[0.,h,0.]);
        id
    });
    let loft=doc.loft(&sections).unwrap();
    let at=FacePick {point:[6.,10.,2.],normal:[0.,1.,0.]};
    let h=doc.hole(loft,2.,Some(3.),at).unwrap();
    let expected=bodies(&doc);
    for role in ["top","end","side"] {
        let name=PickName::new(vec![SurfaceName{item:loft,role:role.into(),curve:None,parents:vec![]}],format!("the {role} of Loft 1"));
        doc.set_pick_names(h,vec![Some(name)]);
        let reopened=Document::from_json(&doc.to_json()).unwrap();
        assert!(reopened.item(h).unwrap().pick_names.is_empty());
        assert!(reopened.open_notes().iter().any(|n|n.contains("stored point")));
        assert_eq!(bodies(&reopened),expected);
    }
}
