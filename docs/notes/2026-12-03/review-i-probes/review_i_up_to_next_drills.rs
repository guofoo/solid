//! Cross-drills through the first wall, measured independently along the circular tool.
use solid_engine::{MeshEngine, Outline, Plane};
use solid_model::{CombineMode, Document, ExtrusionEnd, HoleSpec, ItemId, Shape, ShapeKind};
use std::f64::consts::PI;

// The same exact CPU allowance as the display worker.
const CPU: std::time::Duration = std::time::Duration::from_secs(120);

fn volume(engine: &mut MeshEngine, doc: &Document, id: ItemId) -> f64 {
    let mesh = engine
        .build_within(&doc.tagged_solid_of(id).unwrap(), CPU)
        .unwrap();
    assert!(mesh.exact, "{:?}", mesh.approximation_reason());
    mesh.volume
}

fn near(measured: f64, expected: f64) {
    assert!(
        (measured - expected).abs() < 0.0005,
        "{measured:.9} versus {expected:.9}"
    );
}

// Integrate the axial material length over the actual drill disk. Substituting
// z = offset + a sin(t) removes the square-root singularity in the disk width.
fn removed(a: f64, offset: f64, length: impl Fn(f64) -> f64) -> f64 {
    let n = 16384;
    let step = PI / n as f64;
    (0..=n)
        .map(|i| {
            let t = i as f64 * step - PI / 2.;
            let weight = if i == 0 || i == n {
                1.
            } else if i % 2 == 0 {
                2.
            } else {
                4.
            };
            weight * 2. * (a * t.cos()).powi(2) * length(offset + a * t.sin()) * step / 3.
        })
        .sum()
}

const KNOB: &str = include_str!("fixtures/by-hand-5/knob-hole-timeout.solid");
const PILLOW: &str = include_str!("../../../docs/notes/2026-12-02/by-hand-4/pillow-v1.solid");
const STOCK: f64 = 22036.265483;

fn chord(radius: f64, z: f64) -> f64 {
    (radius * radius - z * z).sqrt()
}

fn neck_wall(bore: f64, offset: f64, flat_side: bool) -> f64 {
    removed(1.65, offset, |z| {
        let inner = chord(bore, z);
        chord(12.5, z) - if flat_side { inner.min(2.5) } else { inner }
    })
}

#[test]
fn the_reversed_knob_drill_clears_the_round_side_of_the_d_bore() {
    let doc = Document::from_json(KNOB).unwrap();
    near(
        volume(&mut MeshEngine::new(), &doc, 13),
        STOCK - neck_wall(3., 0., false),
    );
}

#[test]
fn the_same_round_side_of_the_knob_bore_can_be_opened_by_an_extrude_cut() {
    let mut doc = Document::from_json(KNOB).unwrap();
    doc.delete_features(&[13]).unwrap();
    let sketch = doc
        .add_sketch_placed(Plane::Yz, [-20., 0., 0.], [0.; 3])
        .unwrap();
    doc.try_sketch_add(
        sketch,
        Outline::Circle {
            center: [0., 3.],
            radius: 1.65,
        },
    )
    .unwrap();
    let (cut, _) = doc
        .extrude_on_body(CombineMode::Cut, 10, sketch, 10.)
        .unwrap();
    doc.set_extrusion_end(cut, ExtrusionEnd::UpToNext, None)
        .unwrap();
    let mut engine = MeshEngine::new();
    near(
        volume(&mut engine, &doc, cut),
        STOCK - neck_wall(3., 0., false),
    );
    // Moving the same sketch to +20 makes a +X sweep point away from the
    // stock. A cut starts on its plane; only a Hole chooses an outer entry.
    doc.set_position(sketch, [19.99, 0., 0.]);
    let reason = engine
        .build_within(&doc.tagged_solid_of(cut).unwrap(), CPU)
        .unwrap_err()
        .message;
    assert!(reason.contains("no material boundary"), "{reason}");
}

#[test]
fn the_knob_drill_follows_the_resized_d_bore() {
    let mut doc = Document::from_json(KNOB).unwrap();
    doc.sketch_set_dimension(4, 6, 4.).unwrap();
    let d_area = |r: f64| r * r * (PI - (2.5 / r).acos()) + 2.5 * chord(r, 2.5);
    let stock = STOCK - 14. * (d_area(4.) - d_area(3.));
    near(
        volume(&mut MeshEngine::new(), &doc, 13),
        stock - neck_wall(4., 0., false),
    );
}

#[test]
fn a_drill_off_axis_can_leave_through_the_round_or_across_the_flat_to_round_corner() {
    let mut doc = Document::from_json(KNOB).unwrap();
    doc.sketch_set_dimension(12, 6, 0.61).unwrap();
    let mut engine = MeshEngine::new();
    near(
        volume(&mut engine, &doc, 13),
        STOCK - neck_wall(3., 0.61, false),
    );
    assert!(doc.set_hole_reversed(13, false));
    // The flat ends at z=sqrt(9-2.5²), inside the drill disk [-1.05,2.25].
    near(
        volume(&mut engine, &doc, 13),
        STOCK - neck_wall(3., 0.61, true),
    );
}

#[test]
fn the_same_drill_from_an_oppositely_facing_plane_needs_no_reverse() {
    let mut doc = Document::from_json(KNOB).unwrap();
    doc.delete_features(&[13]).unwrap();
    let sketch = doc
        .add_sketch_placed(Plane::Yz, [-20., 0., 0.], [0., 180., 0.])
        .unwrap();
    doc.sketch_add_point(sketch, [0., 3.], &[]).unwrap();
    let hole = doc
        .hole_at_sketch_points(10, sketch, HoleSpec::default(), 3.3, None)
        .unwrap();
    assert!(doc.set_hole_to_next(hole, true));
    assert_eq!(doc.hole_reversed(hole), Some(false));
    near(
        volume(&mut MeshEngine::new(), &doc, hole),
        STOCK - neck_wall(3., 0., false),
    );
}

#[test]
fn the_reversed_pillow_block_oil_drill_leaves_the_base_into_the_bore() {
    let mut doc = Document::from_json(PILLOW).unwrap();
    assert!(doc.set_plane_offset(11, -5.));
    assert!(doc.set_extrusion_reversed(14, true));
    doc.set_extrusion_end(14, ExtrusionEnd::UpToNext, None)
        .unwrap();
    let mut engine = MeshEngine::new();
    let stock = volume(&mut engine, &doc, 10);
    near(
        stock - volume(&mut engine, &doc, 14),
        removed(3., 0., |z| 45. - chord(17.5, z)),
    );
}

fn tube(keyway: bool) -> (Document, ItemId) {
    let mut doc = Document::new();
    let section = doc.add_sketch(Plane::Xy);
    for radius in [12.5, 3.] {
        doc.try_sketch_add(
            section,
            Outline::Circle {
                center: [0.; 2],
                radius,
            },
        )
        .unwrap();
    }
    let mut stock = doc.extrude(section, 20.).unwrap();
    if keyway {
        let slot = doc.add(ShapeKind::Box);
        doc.set_shape(
            slot,
            Shape::Box {
                width: 5.,
                height: 2.,
                depth: 24.,
            },
        );
        doc.set_position(slot, [-2.5, 0., 10.]);
        stock = doc.combine(CombineMode::Cut, &[stock, slot]).unwrap();
    }
    (doc, stock)
}

fn cross_cut(doc: &mut Document, stock: ItemId, start_x: f64) -> ItemId {
    let drill = doc
        .add_sketch_placed(Plane::Yz, [start_x, 0., 10.], [0.; 3])
        .unwrap();
    doc.try_sketch_add(
        drill,
        Outline::Circle {
            center: [0.; 2],
            radius: 1.65,
        },
    )
    .unwrap();
    let (cut, _) = doc
        .extrude_on_body(CombineMode::Cut, stock, drill, 10.)
        .unwrap();
    doc.set_extrusion_end(cut, ExtrusionEnd::UpToNext, None)
        .unwrap();
    cut
}

#[test]
fn a_tube_can_be_cut_from_outside_inside_the_wall_or_inside_the_void() {
    let mut engine = MeshEngine::new();
    for start in [-20., -8., 0.] {
        let (mut doc, stock) = tube(false);
        let cut = cross_cut(&mut doc, stock, start);
        let removed = removed(1.65, 0., |z| {
            let entry = if start == -8. { 8. } else { chord(12.5, z) };
            entry - chord(3., z)
        });
        near(
            volume(&mut engine, &doc, cut),
            20. * PI * (12.5_f64.powi(2) - 9.) - removed,
        );
    }
}

#[test]
fn a_drill_straddling_a_keyway_clears_the_flat_and_round_parts_of_the_first_wall() {
    let (mut doc, stock) = tube(true);
    let cut = cross_cut(&mut doc, stock, -20.);
    let mut engine = MeshEngine::new();
    // Split the disk integral at both shoulders, so the jump in wall thickness
    // is integrated exactly at its location.
    let basic = neck_wall(3., 0., false);
    let h = 2. / 16384.;
    let less: f64 = (0..=16384)
        .map(|i| {
            let y = -1. + i as f64 * h;
            let weight = if i == 0 || i == 16384 {
                1.
            } else if i % 2 == 0 {
                2.
            } else {
                4.
            };
            weight * 2. * chord(1.65, y) * (5. - chord(3., y)) * h / 3.
        })
        .sum();
    near(
        volume(&mut engine, &doc, stock) - volume(&mut engine, &doc, cut),
        basic - less,
    );
}

#[test]
fn moving_the_plane_across_the_knob_drills_from_its_new_side_while_old_files_keep_theirs() {
    let plane_side = KNOB
        .replace(r#""version": 32"#, r#""version": 33"#)
        .replace(
            r#""sketch": 12, "reversed": true"#,
            r#""sketch": 12, "from": "plane", "reversed": true"#,
        );
    let mut engine = MeshEngine::new();
    for (file, flat_side) in [(KNOB, true), (plane_side.as_str(), false)] {
        let mut doc = Document::from_json(file).unwrap();
        assert!(doc.set_plane_offset(11, -20.));
        assert!(doc.set_hole_reversed(13, false));
        let mesh = engine
            .build_within(&doc.tagged_solid_of(13).unwrap(), CPU)
            .unwrap();
        assert!(mesh.exact);
        // The measured drill wall must lie entirely on the chosen side.
        let mut shaft = mesh
            .face_triangles()
            .filter(|(face, _)| {
                mesh.round_face(*face as usize)
                    .is_some_and(|r| (r.diameter - 3.3).abs() < 1e-8)
            })
            .flat_map(|(_, vertices)| vertices.map(|p| p[0]));
        let x = shaft.next().expect("a 3.3 mm drill wall");
        assert_eq!(x > 0., flat_side);
        assert!(x.abs() >= 2.49 && shaft.all(|v| v * x.signum() >= 2.49));
        near(mesh.volume, STOCK - neck_wall(3., 0., flat_side));
    }
}

#[test]
fn six_slot_edge_grazes() {
    let r=0.65;
    let expected_stock=20.*(std::f64::consts::PI*(12.5f64.powi(2)-9.)-
        (10.-8f64.sqrt()-9.*(1f64/3.).asin()));
    let mut mismatches=Vec::new();
    for delta in [-0.03_f64,-0.01,-0.001,0.001,0.01,0.03] {
        let y0=1.+r+delta;
        let (mut doc,stock)=tube(true);
        let sk=doc.add_sketch_placed(Plane::Yz,[-20.,y0,10.],[0.;3]).unwrap();
        doc.try_sketch_add(sk,Outline::Circle {center:[0.;2],radius:r}).unwrap();
        let (cut,_)=doc.extrude_on_body(CombineMode::Cut,stock,sk,10.).unwrap();
        doc.set_extrusion_end(cut,ExtrusionEnd::UpToNext,None).unwrap();
        // Split at y=1. Analytic bounds and integrand, Simpson in angle.
        let mid=((1.-y0)/r).clamp(-1.,1.).asin();
        let mut removed=0.;
        for (a,b,slot) in [(-PI/2.,mid,true),(mid,PI/2.,false)] {
            let n=10000;
            let step=(b-a)/(n as f64);
            for j in 0..=n {
                let t=a+(j as f64)*step;
                let y=y0+r*t.sin();
                let wall=chord(12.5,y)-if slot {5.} else {chord(3.,y)};
                let weight=if j==0 || j==n {1.} else if j%2==0 {2.} else {4.};
                removed+=weight*step/3.*2.*(r*t.cos()).powi(2)*wall;
            }
        }
        let expected=expected_stock-removed;
        let built=MeshEngine::new().build_within(&doc.tagged_solid_of(cut).unwrap(),CPU);
        let got=built.map(|m|(m.exact,m.volume)).map_err(|e|e.message);
        println!("slot {delta}: expected {expected:.9}, got {got:?}");
        if !matches!(got,Ok((true,v)) if (v-expected).abs()<0.0005) {mismatches.push(delta);}
    }
    assert!(mismatches.is_empty(), "{mismatches:?}");
}
