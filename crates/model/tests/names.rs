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

#[test]
fn removing_the_outline_that_owned_a_named_line_never_moves_the_fillet_to_the_remaining_plate() {
    use solid_engine::{Outline,Plane};
    let mut doc=Document::new();
    let sk=doc.add_sketch(Plane::Xz);
    let rect=|x| Outline::Rect{center:[x,0.],size:[60.,40.]};
    let first=doc.sketch_add(sk,rect(0.)).unwrap();
    doc.sketch_add(sk,rect(100.)).unwrap();
    let base=doc.extrude(sk,10.).unwrap();
    let mut engine=MeshEngine::new();
    let mesh=engine.build(&doc.tagged_solid_of(base).unwrap()).unwrap();
    let edge=mesh.edge_at([30.,10.,0.]).unwrap() as usize;
    let name=mesh.edge_names[edge].clone().expect("the sketch line has its own identity");
    assert!(name.description.contains("Line "));
    let f=doc.fillet(base,1.,vec![mesh.edge_info[edge].middle]).unwrap();
    doc.set_pick_names(f,vec![Some(name.clone())]);
    assert!(engine.build(&doc.solid_of(f).unwrap()).unwrap().exact);
    assert!(doc.sketch_remove(sk,first));
    let err=engine.build(&doc.solid_of(f).unwrap()).unwrap_err();
    assert!(err.message.contains(&name.description) && err.message.contains("is gone"),"{err}");
}
