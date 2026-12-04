//! Review K, delete6: the two faults by hand, and names read through the new fallback.
use solid_engine::{Engine, FacePick, MeshEngine};
use solid_model::{Document, Shape, ShapeKind, CombineMode};
use std::collections::HashSet;
use std::f64::consts::PI;
fn vol(d: &Document, id: u64) -> String {
    match MeshEngine::new().build_within(&d.solid_of(id).unwrap(), std::time::Duration::from_secs(120)) { Ok(m) => format!("{:.4}{} centre {:?}", m.volume, if m.exact { "" } else { "~" }, m.centre.map(|v| (v * 1000.).round() / 1000.)), Err(e) => format!("ERR {}", e.message) }
}
fn root(d: &Document) -> u64 { d.roots().into_iter().filter(|i| i.is_body()).map(|i| i.id).last().unwrap() }
#[test]
fn zzk_d6_fillet_hole() {
    let mut d = Document::new();
    let c = d.add(ShapeKind::Cylinder); d.set_shape(c, Shape::Cylinder { radius: 10., height: 20. });
    let m = MeshEngine::new().build(&d.solid_of(c).unwrap()).unwrap();
    println!("D6 cylinder centre {:?} volume {:.4}", m.centre, m.volume);
    let top = m.centre[1] + 10.;
    let f = d.fillet(c, 2., vec![[10., top, 0.]]).unwrap();
    let h = d.hole(f, 4., Some(5.), FacePick { point: [3., top, 0.], normal: [0., 1., 0.] }).unwrap();
    println!("D6 with fillet and hole: {}", vol(&d, root(&d)));
    let before = d.to_json();
    let plan = d.delete_plan(&[f], &HashSet::new()).unwrap();
    println!("D6 delete Fillet: asks {} question {:?}", plan.asks(), plan.question());
    let r = d.delete_unasked(&[f], &HashSet::new());
    println!("D6 delete Fillet: {:?}", r.as_ref().map(|x| &x.1));
    println!("D6 after: {} (hand: pi 100 20 - pi 4 5 = {:.4}, centre y = (pi100*20*10 - pi4*5*17.5)/that)", vol(&d, root(&d)), PI * 2000. - PI * 20.);
    let mut e = Document::new();
    let c2 = e.add(ShapeKind::Cylinder); e.set_shape(c2, Shape::Cylinder { radius: 10., height: 20. });
    e.hole(c2, 4., Some(5.), FacePick { point: [3., top, 0.], normal: [0., 1., 0.] }).unwrap();
    println!("D6 built without the fillet: {}", vol(&e, root(&e)));
    let _ = h;
    d.undo();
    println!("D6 Undo same bytes: {}", d.to_json() == before);
}
#[test]
fn zzk_d6_intersect() {
    for route in ["first feature of the other operand", "the Intersect itself"] {
        let mut d = Document::new();
        let a = d.add(ShapeKind::Box); d.set_shape(a, Shape::Box { width: 40., height: 20., depth: 30. });
        let b = d.add(ShapeKind::Cylinder); d.set_shape(b, Shape::Cylinder { radius: 12., height: 30. });
        d.set_position(b, [0., 0., 0.]);
        let fb = d.fillet(b, 1., vec![]).unwrap_or(b);
        let i = d.combine(CombineMode::Intersect, &[a, fb]).unwrap();
        // A sketch on the box's top face (the operand that stays).
        let m = MeshEngine::new().build(&d.tagged_solid_of(a).unwrap_or_else(|| d.solid_of(i).unwrap())).ok();
        let _ = m;
        let target = if route.starts_with("first") { fb } else { i };
        let r = d.delete_unasked(&[target], &HashSet::new());
        println!("D6I {route}: {:?}; rows left {:?}", r.as_ref().map(|x| &x.1), d.items().iter().map(|i| i.name.clone()).collect::<Vec<_>>());
    }
}

#[test]
fn zzk_d6_names_beside_blends() {
    // (a) A box's top face with two fillets on two of its edges, a Hole on the top; one fillet deleted.
    for which in [0, 1] {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box); d.set_shape(b, Shape::Box { width: 40., height: 20., depth: 30. });
        let f1 = d.fillet(b, 3., vec![[0., 10., 15.]]).unwrap();
        let f2 = d.fillet(f1, 3., vec![[0., 10., -15.]]).unwrap();
        let h = d.hole(f2, 5., Some(6.), FacePick { point: [8., 10., 2.], normal: [0., 1., 0.] }).unwrap();
        let gone = if which == 0 { f1 } else { f2 };
        let r = d.delete_unasked(&[gone], &HashSet::new());
        let mut e = Document::new();
        let b2 = e.add(ShapeKind::Box); e.set_shape(b2, Shape::Box { width: 40., height: 20., depth: 30. });
        let k = e.fillet(b2, 3., vec![[0., 10., if which == 0 { -15. } else { 15. }]]).unwrap();
        e.hole(k, 5., Some(6.), FacePick { point: [8., 10., 2.], normal: [0., 1., 0.] }).unwrap();
        println!("D6N two fillets on the top, Fillet {} deleted: {:?}; now {} | built without it {}", which + 1, r.as_ref().map(|x| &x.1), vol(&d, root(&d)), vol(&e, root(&e)));
        let _ = h;
    }
    // (b) A second fillet on the lower edge of the first fillet's round face (cylinder rim), then the first deleted.
    let mut d = Document::new();
    let c = d.add(ShapeKind::Cylinder); d.set_shape(c, Shape::Cylinder { radius: 10., height: 20. });
    let f1 = d.fillet(c, 2., vec![[10., 10., 0.]]).unwrap();
    let m = MeshEngine::new().build(&d.solid_of(f1).unwrap()).unwrap();
    // The edge where the round face meets the side wall: at radius 10, height 8.
    let f2 = d.fillet(f1, 0.5, vec![[10., 8., 0.]]);
    println!("D6N second fillet on the blend's lower edge: {:?}; volume {}", f2, vol(&d, root(&d)));
    let _ = m;
    if let Some(f2) = f2 {
        let r = d.delete_unasked(&[f1], &HashSet::new());
        println!("D6N first fillet deleted: {:?}; rows {:?}; now {}", r.as_ref().map(|x| &x.1), d.items().iter().map(|i| i.name.clone()).collect::<Vec<_>>(), vol(&d, root(&d)));
        let mut e = Document::new();
        let c2 = e.add(ShapeKind::Cylinder); e.set_shape(c2, Shape::Cylinder { radius: 10., height: 20. });
        e.fillet(c2, 0.5, vec![[10., 10., 0.]]).unwrap();
        println!("D6N   a cylinder with only a 0.5 fillet on the rim: {}; a plain cylinder {:.4}", vol(&e, root(&e)), PI * 2000.);
        let _ = f2;
    }
}

#[test]
fn zzk_d6_window_fixture() {
    let mut d = Document::new();
    let c = d.add(ShapeKind::Cylinder); d.set_shape(c, Shape::Cylinder { radius: 10., height: 20. });
    let f = d.fillet(c, 2., vec![[10., 10., 0.]]).unwrap();
    d.hole(f, 4., Some(5.), FacePick { point: [3., 10., 0.], normal: [0., 1., 0.] }).unwrap();
    std::fs::write("/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewJ/out/d6w/rim.solid", d.to_json()).unwrap();
}
