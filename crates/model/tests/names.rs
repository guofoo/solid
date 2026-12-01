use solid_engine::{Engine, MeshEngine};
use solid_model::{Document, ShapeKind};

#[test]
fn a_saved_named_edge_reopens_and_its_duplicate_belongs_to_the_copy() {
    let mut d = Document::new();
    let plate = d.add(ShapeKind::Box);
    let mesh = MeshEngine::new().build(&d.tagged_solid_of(plate).unwrap()).unwrap();
    let name = mesh.edge_names[0].clone().unwrap();
    let edge = mesh.edge_info[0].middle;
    let finish = d.fillet(plate, 1., vec![edge]).unwrap();
    d.set_pick_names(finish, vec![Some(name)]);
    let file = d.to_json();
    assert!(file.contains("\"version\": 11") && file.contains("\"pick_names\""));
    let mut opened = Document::from_json(&file).unwrap();
    assert_eq!(opened.items(), d.items());
    let copy = opened.duplicate(&[finish])[0];
    let source = opened.inputs_of(copy)[0].id;
    let copy_name = opened.item(copy).unwrap().pick_names[0].as_ref().unwrap();
    assert!(copy_name.faces.iter().all(|f| f.item == source));
    assert!(MeshEngine::new().build(&opened.solid_of(copy).unwrap()).unwrap().exact);
}
