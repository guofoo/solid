//! Review EA, item 5 (one step to the side): Position and turn of the repeat under a picked Hole.
//! The hole's place is the moment difference between the Hole's body and the same body with the
//! Hole suppressed (one frame for both). Args: <tag>
use solid_engine::{FacePick, HolePlacement, Mesh, MeshEngine, Outline, Plane, P3, LAST_ALLOWANCE};
use solid_model::{Axis, Document, ItemId, PatternKind};
use std::sync::Arc;

const UP: P3 = [0., 0., 1.];
fn build(d: &Document, root: ItemId) -> Result<Arc<Mesh>, String> {
    let s = d.tagged_solid_of(root).ok_or("no solid")?;
    MeshEngine::new().build_within(&s, LAST_ALLOWANCE).map_err(|e| e.message)
}
fn place(d: &mut Document, h: ItemId) -> String {
    let a = match build(d, h) { Ok(a) => a, Err(e) => return format!("FAIL {e}") };
    d.set_suppressed(h, true);
    let b = build(d, h);
    d.set_suppressed(h, false);
    let b = match b { Ok(b) => b, Err(e) => return format!("STOCK FAIL {e}") };
    let dv = a.volume - b.volume;
    if dv.abs() < 1e-9 { return format!("NOMAT a={} b={}", a.volume, b.volume); }
    let p = [0, 1, 2].map(|k| (a.volume * a.centre[k] - b.volume * b.centre[k]) / dv);
    format!("({:.9}, {:.9}, {:.9}) dv={:.6} exact={} stock_centre=({:.6}, {:.6}, {:.6})", p[0], p[1], p[2], dv, a.exact, b.centre[0], b.centre[1], b.centre[2])
}
fn boxes(d: &mut Document, n: u32, spacing: f64) -> ItemId {
    let k = d.add_sketch_placed(Plane::Xy, [0., 0., 0.], [0.; 3]).unwrap();
    d.try_sketch_add(k, Outline::Rect { center: [0., 0.], size: [10., 10.] }).unwrap();
    let b = d.extrude(k, 10.).unwrap();
    if n == 1 { b } else { d.pattern(b, PatternKind::Linear { axis: Axis::X, spacing, count: n }).unwrap() }
}
fn centre_hole(d: &mut Document, stock: ItemId, pt: P3) -> ItemId {
    let m = build(d, stock).unwrap();
    let fi = m.face_at(pt, UP).unwrap();
    let (at, name) = m.anchored_hole_entry(m.face_name(fi as usize).unwrap(), FacePick { point: pt, normal: UP }).unwrap();
    let h = d.hole(stock, 2., Some(2.), at).unwrap();
    let id = solid_engine::placement_matrix([0.; 3], [0.; 3]);
    let (at, c) = HolePlacement::new(&m, id, at, Some(&name)).unwrap().centred().unwrap();
    d.set_hole_pick(h, at);
    d.set_pick_names(h, vec![Some(c)]);
    h
}
fn main() {
    let tag = std::env::args().nth(1).unwrap();
    // (case, copies, spacing at pick, spacing after, pick x)
    for (case, n, sp0, sp1, x) in [("single", 1u32, 15., 15., 0.), ("apart", 2, 15., 15., 15.), ("joined", 2, 15., 10., 15.)] {
        for (what, pos, rot) in [("none", [0., 0., 0.], [0., 0., 0.]), ("move_y3", [0., 3., 0.], [0., 0., 0.]), ("turn_z17", [0., 0., 0.], [0., 0., 17.])] {
            for target in ["repeat", "hole"] {
                let mut d = Document::new();
                let r = boxes(&mut d, n, sp0);
                let h = centre_hole(&mut d, r, [x, 1., 10.]);
                if sp1 != sp0 { assert!(d.set_pattern(r, PatternKind::Linear { axis: Axis::X, spacing: sp1, count: n })); }
                let t = if target == "repeat" { r } else { h };
                if what == "move_y3" { d.set_position(t, pos); }
                if what == "turn_z17" { d.set_rotation(t, rot); }
                println!("{tag}\t{case}\t{what}\ton_{target}\t{}", place(&mut d, h));
            }
        }
    }
}
