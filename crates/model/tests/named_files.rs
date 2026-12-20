#[path = "support/display_final.rs"]
mod display_final;
use display_final::FinalSession;
#[path = "support/temp_place.rs"]
mod temp_place;
#[path = "support/child.rs"]
mod support;
use solid_model::{Document, ShapeKind};
use std::{fs, path::Path};

fn legacy(version: usize) -> Document {
    let json = format!(
        r#"{{"format":"solid-document","version":{version},"units":"mm","next_id":1,"items":[{{"id":0,"name":"Plate","shape":{{"type":"box","width":60,"height":10,"depth":40}},"position":[0,0,0],"rotation":[0,0,0],"color":[138,160,186],"visible":true}}]}}"#
    );
    Document::from_json(&json).unwrap()
}

/// Each historical reader gets every geometry payload it accepted at the time.
/// Versions 3 and 4 stored literal contours; from version 5 they reference curves.
fn historical_kinds(version: usize) -> Document {
    let mut items = Vec::new();
    let mut item = |name: &str, geometry: String, pos: [i32; 3]| {
        let id = items.len();
        items.push(format!(r#"{{"id":{id},"name":"{name} {id}",{geometry},"position":{pos:?},"rotation":[0,0,0],"color":[138,160,186],"visible":true}}"#));
        id
    };
    let stock = r#""shape":{"type":"box","width":40,"height":10,"depth":30}"#;
    item("Plate", stock.into(), [0; 3]);
    for shape in [
        r#"{"type":"cylinder","radius":3,"height":10}"#,
        r#"{"type":"cone","radius":4,"top_radius":0,"height":8}"#,
        r#"{"type":"sphere","radius":3}"#,
        r#"{"type":"torus","radius":5,"tube":1}"#,
    ] {
        item("Primitive", format!(r#""shape":{shape}"#), [0; 3]);
    }
    if version >= 2 {
        let a = item("Stock", stock.into(), [0; 3]);
        let b = item("Tool", stock.into(), [8, 0, 0]);
        item(
            "Combine",
            format!(r#""combine":{{"mode":"cut","inputs":[{a},{b}]}}"#),
            [0; 3],
        );
    }
    let circle = |plane: &str, offset: i32, loop_id: usize| {
        if version < 5 {
            format!(
                r#""sketch":{{"plane":"{plane}","outlines":[{{"id":{loop_id},"type":"circle","center":[{offset},0],"radius":2}}]}}"#
            )
        } else {
            format!(
                r#""sketch":{{"plane":"{plane}","points":[{{"id":1,"at":[{offset},0]}}],"curves":[{{"id":1,"type":"circle","center":1,"radius":2}}],"constraints":[],"outlines":[{{"id":{loop_id},"curves":[1]}}]}}"#
            )
        }
    };
    if version >= 3 {
        let p = item("Sketch", circle("xz", 0, 1), [0; 3]);
        item(
            "Extrude",
            format!(r#""extrude":{{"sketch":{p},"height":10,"both":false,"draft":0}}"#),
            [0; 3],
        );
        let r = item("Sketch", circle("xy", 6, 2), [0; 3]);
        item(
            "Revolve",
            format!(r#""revolve":{{"sketch":{r},"angle":90}}"#),
            [0; 3],
        );
    }
    if version >= 4 {
        for (kind, args) in [
            ("fillet", r#""radius":1,"edges":[[20,5,0]]"#),
            ("chamfer", r#""size":1,"edges":[[20,5,0]]"#),
            (
                "shell",
                r#""thickness":1,"open":{"point":[0,5,0],"normal":[0,1,0]}"#,
            ),
            (
                "hole",
                r#""diameter":2,"depth":3,"at":{"point":[0,5,0],"normal":[0,1,0]}"#,
            ),
        ] {
            let b = item("Stock", stock.into(), [0; 3]);
            item(kind, format!(r#""{kind}":{{"source":{b},{args}}}"#), [0; 3]);
        }
    }
    if version >= 6 {
        let b = item("Stock", stock.into(), [0; 3]);
        item(
            "Row",
            format!(
                r#""pattern":{{"source":{b},"type":"linear","axis":"x","spacing":50,"count":2}}"#
            ),
            [0; 3],
        );
        let b = item("Stock", stock.into(), [0; 3]);
        item(
            "Mirror",
            format!(r#""mirror":{{"source":{b},"plane":"yz","offset":25,"keep":false}}"#),
            [0; 3],
        );
    }
    if version >= 9 {
        let a = item("Section", circle("xz", 0, 3), [0; 3]);
        let b = item("Section", circle("xz", 0, 4), [0, 5, 0]);
        item(
            "Loft",
            format!(r#""loft":{{"sections":[{a},{b}]}}"#),
            [0; 3],
        );
        let p = item("Profile", circle("yz", 0, 5), [0; 3]);
        let rail=item("Path",r#""sketch":{"plane":"xy","points":[{"id":1,"at":[0,0]},{"id":2,"at":[5,0]}],"curves":[{"id":1,"type":"line","a":1,"b":2}],"constraints":[],"outlines":[]}"#.into(),[0;3]);
        item(
            "Sweep",
            format!(r#""sweep":{{"profile":{p},"path":{rail}}}"#),
            [0; 3],
        );
    }
    let rows = items.join(",");
    let next = items.len();
    let json = format!(
        r#"{{"format":"solid-document","version":{version},"units":"mm","next_id":{next},"items":[{rows}]}}"#
    );
    Document::from_json(&json).unwrap()
}

fn name_edge(doc: &mut Document, id: u64) {
    let mesh = display_final::final_solid(
        doc.tagged_solid_of(id).unwrap(),
        &format!("name_edge item {id}"),
    )
    .unwrap();
    let p = mesh.edge_info[0].middle;
    let finish = doc.fillet(id, 1., vec![p]).unwrap();
    doc.set_pick_names(finish, vec![Some(mesh.edge_name(0).unwrap())]);
}

fn bodies(doc: &Document) -> String {
    let mut ids = Vec::new();
    let mut items = Vec::new();
    for item in doc.roots() {
        if let Some(solid) = doc.solid_of(item.id) {
            ids.push(item.id);
            items.push((format!("{} #{}", item.name, item.id), solid));
        }
    }
    let mut session = FinalSession::new();
    session
        .build_batch(items)
        .into_iter()
        .zip(ids)
        .map(|(result, id)| {
            let mesh = result.unwrap();
            assert!(
                mesh.exact_given_up().is_none(),
                "item {id}: {:?}",
                mesh.approximation_reason()
            );
            format!(
                "{} {} {:.5} {:.5} {:.5?} {:?} {:?}",
                id, mesh.exact, mesh.volume, mesh.area, mesh.centre, mesh.min, mesh.max
            )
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
    let dir = crate::temp_place::TempPlace::new("name-versions");
    let save = |doc: &mut Document, file: &Path| {
        fs::write(file.with_extension("expected"), bodies(doc)).unwrap();
        doc.save(file).unwrap();
    };
    for version in 1..=17 {
        let mut doc = historical_kinds(version);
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
    support::run_test_in_child("naming_and_saving_every_version_and_item_kind_reopens_the_same_bodies_in_a_fresh_process",
        std::process::Command::new(std::env::current_exe().unwrap()).env(CASE,&dir));
    fs::remove_dir_all(dir).unwrap();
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
    use solid_engine::{FacePick, Outline, PickName, Plane, SurfaceName};
    let mut doc = Document::new();
    let sections = [0., 10.].map(|h| {
        let id = doc.add_sketch(Plane::Xz);
        doc.sketch_add(
            id,
            Outline::Rect {
                center: [0.; 2],
                size: [40., 22.],
            },
        )
        .unwrap();
        doc.set_position(id, [0., h, 0.]);
        id
    });
    let loft = doc.loft(&sections).unwrap();
    let at = FacePick {
        point: [6., 10., 2.],
        normal: [0., 1., 0.],
    };
    let h = doc.hole(loft, 2., Some(3.), at).unwrap();
    let expected = bodies(&doc);
    for role in ["top", "end", "side"] {
        let name = PickName::new(
            vec![SurfaceName {
                item: loft,
                role: role.into(),
                curve: None,
                parents: vec![],
            }],
            format!("the {role} of Loft 1"),
        );
        doc.set_pick_names(h, vec![Some(name)]);
        let reopened = Document::from_json(&doc.to_json()).unwrap();
        assert!(reopened.item(h).unwrap().pick_names.is_empty());
        assert!(reopened
            .open_notes()
            .iter()
            .any(|n| n.contains("stored point")));
        assert_eq!(bodies(&reopened), expected);
    }
}

#[test]
fn an_unknown_surface_role_is_an_unreadable_name_and_only_that_pick_uses_its_point() {
    let mut doc = legacy(3);
    name_edge(&mut doc, 0);
    let saved = doc.to_json();
    let start = saved.find(r#""role":""#).unwrap() + 8;
    let end = start + saved[start..].find('"').unwrap();
    let mut damaged = saved.clone();
    damaged.replace_range(start..end, "future unsupported role");
    let opened = Document::from_json(&damaged).unwrap();
    assert!(opened
        .open_notes()
        .iter()
        .any(|s| s.contains("uses its stored point")));
    assert_eq!(bodies(&opened), bodies(&doc));
}
