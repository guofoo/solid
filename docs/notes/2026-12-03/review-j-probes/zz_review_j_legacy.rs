//! Review J: an older point pick that gains a name on the next edit.
use solid_engine::{Engine, MeshEngine};
use solid_model::{Document, Shape, ShapeKind};
#[test]
fn review_j_legacy_picks() {
    let mut d = Document::new();
    let b = d.add(ShapeKind::Box);
    d.set_shape(b, Shape::Box { width: 40., height: 20., depth: 30. });
    d.set_position(b, [0.; 3]);
    // Edge interior, a vertex (three edges meet), and an edge interior near a vertex.
    let f = d.fillet(b, 2., vec![[0., 10., 15.], [20., 10., 15.], [19.9999999, 10., 15.]]).unwrap();
    let text = d.to_json();
    let i = text.find(&format!("\"id\": {f}")).unwrap();
    println!("LEGACY fillet item: {}", &text[i..].chars().take(500).collect::<String>());
    println!("LEGACY pick names now {:?}", d.item(f).unwrap().pick_names.iter().map(|n| n.as_ref().map(|n| n.description.clone())).collect::<Vec<_>>());
}

#[test]
fn review_j_legacy_adopt() {
    for points in [vec![[0., 10., 15.]], vec![[20., 10., 15.]], vec![[19.9999999, 10., 15.]], vec![[19.9999, 10., 15.]], vec![[0., 10., 15.], [19.9999999, 10., 15.]]] {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_shape(b, Shape::Box { width: 40., height: 20., depth: 30. });
        d.set_position(b, [0.; 3]);
        let f = d.fillet(b, 2., points.clone()).unwrap();
        let text = d.to_json();
        let mut doc = Document::from_json(&text).unwrap();
        let mut e = MeshEngine::new();
        let built = e.build(&doc.build_snapshot().tagged_solid_of(f).unwrap());
        let vol = built.as_ref().map(|m| format!("{:.6} exact {}", m.volume, m.exact)).map_err(|x| x.message.clone());
        let unchanged = doc.to_json() == text && !doc.is_modified();
        // An unrelated edit: the box grows taller.
        doc.set_shape(b, Shape::Box { width: 40., height: 24., depth: 30. });
        let names: Vec<_> = doc.item(f).unwrap().pick_names.iter().map(|n| n.as_ref().map(|n| n.description.clone())).collect();
        let after = e.build(&doc.tagged_solid_of(f).unwrap()).map(|m| format!("{:.6}", m.volume)).map_err(|x| x.message.clone());
        println!("LEGACY {points:?}: built {vol:?}; file unchanged by opening and building {unchanged}; after an edit names {names:?}; rebuilt {after:?}");
    }
}
