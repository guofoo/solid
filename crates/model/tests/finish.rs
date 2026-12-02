use solid_engine::{
    compose_placements, placement_matrix, Engine, FacePick, MeshEngine, Outline, Plane, Segment, Solid,
};
use solid_model::*;
use std::f64::consts::PI;

fn hit() -> FacePick {
    FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] }
}
fn roundtrip_step<T>(doc: &mut Document, edit: impl FnOnce(&mut Document) -> T) -> T {
    let before = doc.items().to_vec();
    let result = edit(doc);
    let after = doc.items().to_vec();
    assert_ne!(before, after);
    assert!(doc.undo());
    assert_eq!(doc.items(), before);
    assert!(doc.redo());
    assert_eq!(doc.items(), after);
    result
}
fn bounds(doc: &Document, id: ItemId) -> [[f32; 3]; 2] {
    let i = doc.item(id).unwrap();
    let m = MeshEngine::new()
        .build(&Solid::Placed {
            solid: Box::new(doc.solid_of(id).unwrap()),
            position: i.position,
            rotation: i.rotation,
        })
        .unwrap();
    [m.min, m.max]
}
fn volume(doc: &Document, id: ItemId) -> f64 {
    MeshEngine::new().build(&doc.solid_of(id).unwrap()).unwrap().volume
}
fn near(a: f64, b: f64, t: f64) {
    assert!((a - b).abs() <= t, "{a} vs {b} within {t}");
}

#[test]
fn each_modifier_edits_suppresses_saves_and_releases_in_one_step() {
    for op in 0..4 {
        let mut d = Document::new();
        let b = d.add(ShapeKind::Box);
        d.set_position(b, [20., -7., 15.]);
        d.set_rotation(b, [30., 70., 42.]);
        d.set_color(b, [1, 2, 3]);
        d.set_visible(b, false);
        let original = d.item(b).unwrap().clone();
        let before = bounds(&d, b);
        let f = roundtrip_step(&mut d, |d| {
            match op {
                0 => d.fillet(b, 2., vec![[0., 10., 15.]]),
                1 => d.chamfer(b, 2., vec![[0., 10., 15.]]),
                2 => d.shell(b, 2., Some(hit())),
                _ => d.hole(b, 6., Some(7.), hit()),
            }
            .unwrap()
        });
        let m = d.item(f).unwrap();
        assert_eq!(m.name, format!("{} 1", ["Fillet", "Chamfer", "Shell", "Hole"][op]));
        assert_eq!(
            (m.position, m.rotation, m.color, m.visible),
            (original.position, original.rotation, original.color, original.visible)
        );
        assert_eq!((d.item(b).unwrap().position, d.item(b).unwrap().rotation), ([0.; 3], [0.; 3]));
        assert_eq!(d.volume_of(f), None);
        let removed = [(1. - PI / 4.) * 4. * 40., 80., 36. * 18. * 26., PI * 9. * 7.][op];
        near(24000. - volume(&d, f), removed, 0.02 * removed);
        roundtrip_step(&mut d, |d| {
            assert!(match op {
                0 => d.set_fillet(f, 1.),
                1 => d.set_chamfer(f, 1.),
                2 => d.set_shell(f, 1.),
                _ => d.set_hole(f, 3., None),
            })
        });
        assert_eq!(Document::from_json(&d.to_json()).unwrap().items(), d.items());
        roundtrip_step(&mut d, |d| assert!(d.set_suppressed(f, true)));
        assert_eq!(bounds(&d, f), before);
        let json = d.to_json();
        assert!(json.contains(r#""version": 10"#));
        assert_eq!(Document::from_json(&json).unwrap().items(), d.items());
        roundtrip_step(&mut d, |d| assert!(d.release(f)));
        for (a, b) in bounds(&d, b).into_iter().flatten().zip(before.into_iter().flatten()) {
            near(a as f64, b as f64, 1e-5);
        }
        assert_eq!(d.item(b).unwrap().color, original.color);
    }
}

#[test]
fn nested_modifiers_copy_remove_and_release_inside_a_combination() {
    let mut d = Document::new();
    let b = d.add(ShapeKind::Box);
    let first = d.fillet(b, 2., vec![]).unwrap();
    let f = d.chamfer(first, 1., vec![]).unwrap();
    let other = d.add(ShapeKind::Cylinder);
    let union = d.combine(CombineMode::Union, &[f, other]).unwrap();
    assert!(d.remove(&[b, first, f]).is_empty());
    let copy = roundtrip_step(&mut d, |d| d.duplicate(&[union])[0]);
    let cf = d.inputs_of(copy)[0].id;
    assert_ne!(cf, f);
    assert_eq!(d.inputs_of(cf)[0].name, "Fillet 2");
    roundtrip_step(&mut d, |d| assert_eq!(d.remove(&[copy]), [copy]));
    for (id, p, r) in [(f, [8., 9., 10.], [80., 90., 10.]), (first, [3., -2., 7.], [-20., 35., 72.])] {
        d.set_position(id, p);
        d.set_rotation(id, r);
    }
    d.set_color(f, [30, 40, 50]);
    d.set_visible(f, false);
    let (p, r) = compose_placements(([8., 9., 10.], [80., 90., 10.]), ([3., -2., 7.], [-20., 35., 72.]));
    roundtrip_step(&mut d, |d| assert!(d.release(f)));
    assert_eq!(d.inputs_of(union)[0].id, first);
    let m = d.item(first).unwrap();
    assert_eq!((m.color, m.visible), ([30, 40, 50], false));
    for (a, b) in placement_matrix(m.position, m.rotation)
        .into_iter()
        .flatten()
        .zip(placement_matrix(p, r).into_iter().flatten())
    {
        near(a, b, 1e-9);
    }
    roundtrip_step(&mut d, |d| assert_eq!(d.remove(&[union]), [union]));
    assert!(d.items().is_empty());
}

fn outline(w: f64) -> Outline {
    Outline::Path {
        start: [0., 0.],
        segments: [[w, 0.], [w, 20.], [20., 20.], [20., 40.], [0., 40.]].map(|to| Segment::Line { to }).to_vec(),
    }
}
#[test]
fn finishing_the_bracket_uses_the_current_sketch_and_cut() {
    let mut d = Document::new();
    let sk = d.add_sketch(Plane::Xz);
    let l = d.sketch_add(sk, outline(80.)).unwrap();
    let plate = d.extrude(sk, 10.).unwrap();
    let s = d.add_sketch(Plane::Xz);
    d.sketch_add(s, Outline::Circle { center: [10., 10.], radius: 4. }).unwrap();
    let tool = d.extrude(s, 10.).unwrap();
    let b = d.combine(CombineMode::Cut, &[plate, tool]).unwrap();
    let v = volume(&d, b);
    let edge = vec![[40., 10., 0.]];
    let f = d.fillet(b, 2., edge.clone()).unwrap();
    let finished = MeshEngine::new().build(&d.solid_of(f).unwrap()).unwrap();
    let top = finished
        .face_info
        .iter()
        .find(|f| f.normal == Some([0., 1., 0.]) && (f.middle[1] - 10.).abs() < 1e-6)
        .expect("the finished bracket still has a flat top");
    let (plane, p, r) =
        solid_engine::sketch_placement_on_face(FacePick { point: top.middle, normal: top.normal.unwrap() });
    assert_eq!((plane, p, r), (Plane::Xz, [0., 10., 0.], [0.; 3]));
    near(v - volume(&d, f), (1. - PI / 4.) * 4. * 80., 1.4);
    assert!(d.sketch_set(sk, l, outline(90.)));
    near(volume(&d, f) - v, 2000. - (1. - PI / 4.) * 4. * 90., 1.6);
    d.undo();
    d.release(f);
    let c = d.chamfer(b, 2., edge).unwrap();
    near(v - volume(&d, c), 160., 0.1);
    d.release(c);
    let h = d.hole(b, 4., None, FacePick { point: [50., 10., -10.], normal: [0., 1., 0.] }).unwrap();
    near(v - volume(&d, h), 40. * PI, 0.5);
    d.release(h);
    let shell = d.shell(b, 2., None).unwrap();
    let cavity = ((76. * 16. + 16. * 20.) + (1. - PI / 4.) * 4. - PI * 36.) * 6.;
    near(volume(&d, shell), v - cavity, (v - cavity) * 0.02);
}
#[test]
fn invalid_modifier_edits_leave_history_and_geometry_alone() {
    let mut d = Document::new();
    let b = d.add(ShapeKind::Box);
    let s = d.add_sketch(Plane::Xz);
    let f = d.fillet(b, 2000., vec![]).unwrap();
    let rev = d.revision();
    for x in [0., -2., f64::INFINITY, f64::NAN] {
        assert!(
            d.fillet(f, x, vec![]).is_none() && d.chamfer(f, x, vec![]).is_none() && d.shell(f, x, None).is_none()
        );
        assert!(d.hole(f, x, None, hit()).is_none() && d.hole(f, 1., Some(x), hit()).is_none());
        assert!(!d.set_fillet(f, x));
    }
    for id in [b, s, 999] {
        assert!(d.fillet(id, 2., vec![]).is_none());
    }
    for bad in [FacePick { normal: [0.; 3], ..hit() }, FacePick { point: [f64::NAN; 3], ..hit() }] {
        assert!(d.shell(f, 1., Some(bad)).is_none() && d.hole(f, 1., None, bad).is_none());
    }
    assert!(d.chamfer(f, 1., vec![[f64::INFINITY; 3]]).is_none());
    assert!(!d.set_suppressed(s, true) && !d.release(b) && !d.set_shell(f, 1.));
    assert!(d.add_sketch_placed(Plane::Xy, [f64::NAN; 3], [0.; 3]).is_none());
    assert_eq!(d.revision(), rev);
    assert!(d.undo());
    assert!(d.item(f).is_none());
}
#[test]
fn a_placed_sketch_is_a_single_undo_step() {
    let mut d = Document::new();
    let s = roundtrip_step(&mut d, |d| d.add_sketch_placed(Plane::Yz, [1., 2., 3.], [15., 20., 25.]).unwrap());
    let i = d.item(s).unwrap();
    assert_eq!((i.position, i.rotation), ([1., 2., 3.], [15., 20., 25.]));
}
#[test]
fn opening_a_modifier_requires_one_existing_unshared_body() {
    let mut d = Document::new();
    let b = d.add(ShapeKind::Box);
    let sketch = d.add_sketch(Plane::Xy);
    let c = d.add(ShapeKind::Cylinder);
    d.chamfer(c, 1., vec![]).unwrap();
    d.fillet(b, 1., vec![]).unwrap();
    for (id, msg) in [(999, "does not exist"), (sketch, "body"), (c, "more than one")] {
        let bad = d.to_json().replace(&format!(r#""source": {b},"#), &format!(r#""source": {id},"#));
        let reason = Document::from_json(&bad).err().unwrap();
        assert!(reason.contains(msg), "{reason}");
    }
}
#[test]
fn a_literal_version_three_placed_sketch_still_opens() {
    let text = r#"{"format":"solid-document","version":3,"items":[{"id":18,"name":"Top","sketch":{"plane":"xz","outlines":[]},"position":[0,7,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true}]}"#;
    let d = Document::from_json(text).unwrap();
    let i = d.item(18).unwrap();
    assert_eq!(i.position, [0., 7., 0.]);
    assert!(matches!(&i.kind,Kind::Sketch(s) if s.plane==Plane::Xz));
}

#[test]
fn releasing_a_root_keeps_its_order_among_the_other_roots() {
    let mut d = Document::new();
    let b = d.add(ShapeKind::Box);
    let c = d.add(ShapeKind::Cylinder);
    let f = d.hole(b, 3., None, hit()).unwrap();
    let more = d.add(ShapeKind::Torus);
    let before: Vec<_> = d.roots().into_iter().map(|i| if i.id == f { b } else { i.id }).collect();
    assert!(d.release(f));
    assert_eq!(d.roots().into_iter().map(|i| i.id).collect::<Vec<_>>(), before);
    assert!(d.item(c).is_some() && d.item(more).is_some());
}

#[test]
fn multiple_shell_openings_round_trip_and_require_their_file_version() {
    let mut doc = Document::new();
    let b = doc.add(ShapeKind::Box);
    let openings = vec![hit(), FacePick { point: [20., 0., 0.], normal: [1., 0., 0.] }];
    let shell = roundtrip_step(&mut doc, |d| d.shell_faces(b, 2., openings.clone()).unwrap());
    let json = doc.to_json();
    assert!(json.contains(r#""version": 20"#));
    let read = Document::from_json(&json).unwrap();
    assert_eq!(read.item(shell).unwrap().kind, doc.item(shell).unwrap().kind);
    let old = json.replace(r#""version": 20"#, r#""version": 19"#);
    assert!(Document::from_json(&old).err().unwrap().contains("multiple shell openings"));
    doc.undo();
    doc.shell(b, 2., Some(hit())).unwrap();
    assert!(doc.to_json().contains(r#""version": 10"#));
    doc.add_reference_plane(ReferencePlane { support: PlaneSupport::Base(Plane::Xz), offset: 0. }, vec![]).unwrap();
    let single_with_plane = doc.to_json();
    assert!(single_with_plane.contains(r#""version": 19"#));
    assert_eq!(Document::from_json(&single_with_plane).unwrap().to_json(), single_with_plane);
}

#[test]
fn density_stays_with_the_stock_at_every_history_position() {
    for delete in [false, true] {
        let mut doc = Document::new();
        let stock = doc.add(ShapeKind::Box);
        let hole = doc.hole(stock, 2., None, hit()).unwrap();
        assert!(doc.set_density(hole, 7.85));
        // Older files recorded the choice on the finished Hole alone.
        let legacy = doc.to_json().replacen(r#""density": 7.85"#, r#""density": 1.0"#, 1);
        let mut doc = Document::from_json(&legacy).unwrap();
        assert!(!doc.is_modified());
        roundtrip_step(&mut doc, |doc| {
            if delete { doc.delete_features(&[hole]).unwrap(); }
            else { assert!(doc.release(hole)); }
        });
        let grams = doc.volume_of(stock).unwrap() * doc.item(stock).unwrap().density / 1000.;
        near(grams, 188.4, 0.0001);
        assert!(doc.undo());
        let tool = doc.add(ShapeKind::Cylinder);
        doc.set_density(tool, 3.);
        let cut = doc.combine(CombineMode::Cut, &[hole, tool]).unwrap();
        let finish = doc.fillet(cut, 1., vec![]).unwrap();
        let rolled = doc.history_input(hole).unwrap();
        for id in [rolled, hole, cut, finish] { assert_eq!(doc.item(id).unwrap().density, 7.85); }
        roundtrip_step(&mut doc, |doc| assert!(doc.set_density(rolled, 2.5)));
        for id in [stock, hole, cut, finish] { assert_eq!(doc.item(id).unwrap().density, 2.5); }
        assert_eq!(doc.item(tool).unwrap().density, 3.);
    }
}
