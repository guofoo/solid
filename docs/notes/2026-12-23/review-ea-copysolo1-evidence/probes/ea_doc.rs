//! Review EA, item 7 and 12: the documents the windows open.
//! Args: <out-dir>
use solid_engine::{FacePick, HolePlacement, MeshEngine, MeshHit, MeshPart, Outline, Plane, P3, LAST_ALLOWANCE};
use solid_model::{Axis, Document, ItemId, PatternKind};

fn build(d: &Document, id: ItemId) -> std::sync::Arc<solid_engine::Mesh> {
    MeshEngine::new().build_within(&d.tagged_solid_of(id).unwrap(), LAST_ALLOWANCE).unwrap()
}
fn sketch(d: &mut Document, o: Outline) -> ItemId {
    let s = d.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
    d.try_sketch_add(s, o).unwrap();
    s
}
fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    // Two 10 mm bosses 15 apart, a centred Hole (2 mm, 2 deep) on copy 2's top.
    for (name, spacing, hole) in [("bosses15_hole", 15., true), ("bosses15", 15., false), ("bosses10", 10., false)] {
        let mut d = Document::new();
        let s = sketch(&mut d, Outline::Rect { center: [0., 0.], size: [10., 10.] });
        let b = d.extrude(s, 10.).unwrap();
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing, count: 2 }).unwrap();
        if hole {
            let m = build(&d, r);
            let pt: P3 = [15., 1., 10.];
            let fi = m.face_at(pt, [0., 0., 1.]).unwrap();
            let (at, n) = m.anchored_hole_entry(m.face_name(fi as usize).unwrap(), FacePick { point: pt, normal: [0., 0., 1.] }).unwrap();
            let h = d.hole(r, 2., Some(2.), at).unwrap();
            let id = solid_engine::placement_matrix([0.; 3], [0.; 3]);
            let (at, c) = HolePlacement::new(&m, id, at, Some(&n)).unwrap().centred().unwrap();
            d.set_hole_pick(h, at);
            d.set_pick_names(h, vec![Some(c)]);
        }
        d.save(&dir.join(format!("{name}.solid.unchecked"))).unwrap();
    }
    // Two cylinders (5 mm radius, 10 tall) 15 apart along Z; a Radial Hole on copy 2 at From end 5.
    for (name, hole) in [("cyl15_radial", true), ("cyl15", false)] {
        let mut d = Document::new();
        let s = sketch(&mut d, Outline::Circle { center: [0., 0.], radius: 5. });
        let c = d.extrude(s, 10.).unwrap();
        let r = d.pattern(c, PatternKind::Linear { axis: Axis::Z, spacing: 15., count: 2 }).unwrap();
        if hole {
            let m = build(&d, r);
            let pt: P3 = [5., 0., 20.];
            let fi = m.face_at(pt, [1., 0., 0.]).unwrap();
            let mut pick = m.cylinder_hole_pick(MeshHit { part: MeshPart::Face(fi), point: pt, normal: [1., 0., 0.] }).unwrap().unwrap();
            pick.location.from_end = 5.;
            pick.location.upper = false;
            let h = d.hole_on_cylinder(r, pick, 2.).unwrap();
            d.set_hole(h, 2., Some(3.));
        }
        d.save(&dir.join(format!("{name}.solid.unchecked"))).unwrap();
    }
    // Stage 1's 4.5c: boxes turned 45 deg, spacing 10 (crossing); a Hole clicked on copy 1's +X+Y side.
    {
        let mut d = Document::new();
        let s = sketch(&mut d, Outline::Rect { center: [0., 0.], size: [10., 10.] });
        let b = d.extrude(s, 10.).unwrap();
        d.set_rotation(b, [0., 0., 45.]);
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 10., count: 2 }).unwrap();
        let m = build(&d, r);
        let n = [std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2, 0.];
        let click: P3 = [2.5, 4.5710678118654755, 5.];
        let fi = m.face_at(click, n).unwrap();
        let name = m.face_name(fi as usize).unwrap().clone();
        let h = d.hole(r, 2., Some(2.), FacePick { point: click, normal: n }).unwrap();
        d.set_pick_names(h, vec![Some(name)]);
        d.save(&dir.join("turned45_hole.solid.unchecked")).unwrap();
    }
    // Two bosses 15 apart, a Hole on copy 2's top placed from two edges (+X and +Y of copy 2's top), the click at (17, 2).
    {
        let mut d = Document::new();
        let s = sketch(&mut d, Outline::Rect { center: [0., 0.], size: [10., 10.] });
        let b = d.extrude(s, 10.).unwrap();
        let r = d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing: 15., count: 2 }).unwrap();
        let m = build(&d, r);
        let up = [0., 0., 1.];
        let pt: P3 = [17., 2., 10.];
        let fi = m.face_at(pt, up).unwrap();
        let (at, name) = m.anchored_hole_entry(m.face_name(fi as usize).unwrap(), FacePick { point: pt, normal: up }).unwrap();
        let id = solid_engine::placement_matrix([0.; 3], [0.; 3]);
        let g = HolePlacement::new(&m, id, at, Some(&name)).unwrap();
        let (e1, e2): (P3, P3) = ([20., 0., 10.], [15., 5., 10.]);
        let n1 = g.edge_at(m.edge_at(e1).unwrap() as usize, e1).unwrap();
        let n2 = g.edge_at(m.edge_at(e2).unwrap() as usize, e2).unwrap();
        let (at, names) = g.from_edges(&[n1, n2]).unwrap();
        let h = d.hole(r, 2., Some(2.), at).unwrap();
        d.set_pick_names(h, names);
        d.save(&dir.join("bosses15_edges.solid.unchecked")).unwrap();
    }
}
