//! Review K, delete6: names that pointed at a Fillet's round face itself, after the Fillet goes.
use solid_engine::{Engine, MeshEngine, MeshHit, MeshPart, FacePick};
use solid_model::{Document, Shape, ShapeKind};
use std::collections::HashSet;
fn report(d: &Document, what: &str) {
    for root in d.roots().into_iter().filter(|r| r.is_body()) {
        let h = d.build_history(root.id, &mut MeshEngine::new(), &|| false).unwrap();
        let rows: Vec<String> = h.rows.iter().map(|(id, r)| format!("{} {}", d.item(*id).unwrap().name, r.reason().map_or("ok".to_string(), |s| s.chars().take(110).collect()))).collect();
        let v = MeshEngine::new().build(&d.solid_of(root.id).unwrap()).map(|m| format!("{:.4} centre {:?}", m.volume, m.centre.map(|c| (c * 1000.).round() / 1000.)));
        println!("D6B {what}: {rows:?}; part {v:?}");
    }
}
#[test]
fn zzk_d6_blend_refs() {
    // A radial Hole on the round face of a Fillet on a box's top-front edge; the Fillet deleted.
    let mut d = Document::new();
    let b = d.add(ShapeKind::Box); d.set_shape(b, Shape::Box { width: 40., height: 20., depth: 30. });
    let f = d.fillet(b, 6., vec![[0., 10., 15.]]).unwrap();
    let stock = MeshEngine::new().build(&d.tagged_solid_of(f).unwrap()).unwrap();
    let s = 0.5f64.sqrt();
    let (point, normal) = ([5., 4. + 6. * s, 9. + 6. * s], [0., s, s]);
    let found = stock.face_at(point, normal);
    println!("D6B blend face {found:?}");
    let Some(found) = found else { return };
    let pick = stock.cylinder_hole_pick(MeshHit { part: MeshPart::Face(found), point, normal });
    println!("D6B cylinder pick ok {:?}", pick.as_ref().map(|p| p.is_some()));
    if let Ok(Some(pick)) = pick {
        let h = d.hole_on_cylinder(f, pick, 2.).unwrap();
        println!("D6B hole's name: {:?}", d.cylinder_hole_name(h).map(|n| n.description.clone()));
        report(&d, "radial hole on the fillet, before");
        let plan = d.delete_plan(&[f], &HashSet::new()).unwrap();
        println!("D6B delete Fillet: asks {} built_on {:?} question {:?} alone {:?}", plan.asks(), plan.built_on, plan.question(), plan.alone_label());
        let r = d.delete_unasked(&[f], &HashSet::new());
        println!("D6B delete_unasked: {:?}", r.as_ref().map(|x| &x.1));
        report(&d, "after the Fillet deleted");
    }
    // A sketch on Front plane projecting the fillet's tangent edge with the top; then the Fillet deleted.
    let mut d = Document::new();
    let b = d.add(ShapeKind::Box); d.set_shape(b, Shape::Box { width: 40., height: 20., depth: 30. });
    let f = d.fillet(b, 6., vec![[0., 10., 15.]]).unwrap();
    let h = d.hole(f, 4., Some(5.), FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }).unwrap();
    report(&d, "plain hole on the top beside the fillet, before");
    let r = d.delete_unasked(&[f], &HashSet::new());
    println!("D6B delete: {:?}", r.as_ref().map(|x| &x.1));
    report(&d, "after");
    let _ = h;
}
