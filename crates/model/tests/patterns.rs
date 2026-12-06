use solid_engine::{
    placement_matrix, BoolMode, Engine, Mesh, MeshEngine, Outline, Plane, Segment, Solid,
};
use solid_model::{
    Axis, CombineMode, Document, ItemId, Kind, PatternKind, Plane3, Shape, ShapeKind,
};
use std::sync::Arc;

fn linear(axis: Axis, spacing: f64, count: u32) -> PatternKind {
    PatternKind::Linear {
        axis,
        spacing,
        count,
    }
}

fn build(solid: &Solid) -> Arc<Mesh> {
    MeshEngine::new().build(solid).unwrap()
}

fn mesh(doc: &Document, id: ItemId) -> Arc<Mesh> {
    build(&doc.solid_of(id).unwrap())
}

fn placed(solid: Solid, position: [f64; 3], rotation: [f64; 3]) -> Solid {
    Solid::Placed {
        solid: Box::new(solid),
        position,
        rotation,
    }
}

fn cylinder(radius: f64, height: f64) -> Solid {
    Solid::Cylinder {
        radius,
        top_radius: radius,
        height,
    }
}

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} vs {expected} within {tolerance}"
    );
}

fn step<T>(doc: &mut Document, edit: impl FnOnce(&mut Document) -> T) -> T {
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

fn add_box(doc: &mut Document, size: [f64; 3], position: [f64; 3]) -> ItemId {
    let id = doc.add(ShapeKind::Box);
    let [width, height, depth] = size;
    doc.set_shape(
        id,
        Shape::Box {
            width,
            height,
            depth,
        },
    );
    doc.set_position(id, position);
    id
}

#[test]
fn changing_the_count_rebuilds_the_row_of_holes_in_the_plate() {
    let mut doc = Document::new();
    let plate = add_box(&mut doc, [110., 8., 30.], [0.; 3]);
    let tool = doc.add(ShapeKind::Cylinder);
    doc.set_shape(
        tool,
        Shape::Cylinder {
            radius: 3.,
            height: 20.,
        },
    );
    doc.set_position(tool, [-40., 0., 0.]);
    let row = step(&mut doc, |d| {
        d.pattern(tool, linear(Axis::X, 20., 4)).unwrap()
    });
    let cut = doc.combine(CombineMode::Cut, &[plate, row]).unwrap();
    assert_eq!(doc.parent_of(row), Some(cut));
    let base = mesh(&doc, plate).volume;
    let hole = build(&cylinder(3., 8.)).volume;
    near(base - mesh(&doc, cut).volume, 4. * hole, 1e-4);
    step(&mut doc, |d| {
        assert!(d.set_pattern(row, linear(Axis::X, 20., 5)))
    });
    near(base - mesh(&doc, cut).volume, 5. * hole, 1e-4);
    doc.set_shape(
        tool,
        Shape::Cylinder {
            radius: 4.,
            height: 20.,
        },
    );
    near(
        base - mesh(&doc, cut).volume,
        5. * build(&cylinder(4., 8.)).volume,
        1e-4,
    );
}

#[test]
fn a_bolt_circle_uses_the_offset_axis_and_cuts_six_holes_from_a_flange() {
    let mut doc = Document::new();
    let center = [31., 5., -17.];
    let flange = doc.add(ShapeKind::Cylinder);
    doc.set_shape(
        flange,
        Shape::Cylinder {
            radius: 30.,
            height: 8.,
        },
    );
    doc.set_position(flange, center);
    let tool = doc.add(ShapeKind::Cylinder);
    doc.set_shape(
        tool,
        Shape::Cylinder {
            radius: 2.,
            height: 16.,
        },
    );
    // The coordinate along the axis is independent of the axis point's height.
    doc.set_position(tool, [51., 6., -17.]);
    let circle = doc
        .pattern(
            tool,
            PatternKind::Circular {
                axis: Axis::Y,
                center,
                angle: 360.,
                count: 6,
            },
        )
        .unwrap();
    let m = mesh(&doc, circle);
    let rz = 10. * 3_f64.sqrt() + 2.;
    for (actual, expected) in
        m.min
            .into_iter()
            .chain(m.max)
            .zip([9., -2., -17. - rz, 53., 14., -17. + rz])
    {
        near(f64::from(actual), expected, 1e-5);
    }

    let ring = Solid::Boolean {
        mode: BoolMode::Difference,
        a: Box::new(placed(cylinder(23., 20.), center, [0.; 3])),
        tools: vec![placed(cylinder(17., 25.), center, [0.; 3])],
    };
    let pattern = doc.solid_of(circle).unwrap();
    let probe = |solid| {
        build(&Solid::Boolean {
            mode: BoolMode::Intersection,
            a: Box::new(pattern.clone()),
            tools: vec![solid],
        })
        .volume
    };
    near(probe(ring), m.volume, 1e-4);
    for i in 0..6 {
        let turn = (60. * f64::from(i)).to_radians();
        let position = [31. + 20. * turn.cos(), 6., -17. - 20. * turn.sin()];
        near(
            probe(placed(cylinder(1., 4.), position, [0.; 3])),
            build(&cylinder(1., 4.)).volume,
            1e-5,
        );
    }
    let cut = doc.combine(CombineMode::Cut, &[flange, circle]).unwrap();
    near(
        mesh(&doc, flange).volume - mesh(&doc, cut).volume,
        6. * build(&cylinder(2., 8.)).volume,
        1e-4,
    );
}

#[test]
fn a_quarter_circle_includes_both_ends_and_rotates_the_source() {
    let mut doc = Document::new();
    let source = add_box(&mut doc, [6., 2., 2.], [31., 3., 5.]);
    let quarter = doc
        .pattern(
            source,
            PatternKind::Circular {
                axis: Axis::Z,
                center: [11., 3., 5.],
                angle: 90.,
                count: 3,
            },
        )
        .unwrap();
    let m = mesh(&doc, quarter);
    assert_eq!((m.min, m.max), ([10., 2., 4.], [34., 26., 6.]));
    near(m.volume, 72., 1e-6);
    let diagonal = 20. / 2_f64.sqrt();
    for point in [
        [31., 3., 5.],
        [11. + diagonal, 3. + diagonal, 5.],
        [11., 23., 5.],
    ] {
        let probe = Solid::Boolean {
            mode: BoolMode::Intersection,
            a: Box::new(doc.solid_of(quarter).unwrap()),
            tools: vec![placed(Solid::Box { size: [0.5; 3] }, point, [0.; 3])],
        };
        near(build(&probe).volume, 0.125, 1e-6);
    }
}

#[test]
fn a_rotated_source_stays_put_and_its_copies_move_along_world_x() {
    let mut doc = Document::new();
    let source = add_box(&mut doc, [8., 4., 2.], [4., 7., 3.]);
    doc.set_rotation(source, [0., 90., 0.]);
    doc.set_color(source, [1, 2, 3]);
    doc.set_visible(source, false);
    let original = doc.item(source).unwrap().clone();
    let row = step(&mut doc, |d| {
        d.pattern(source, linear(Axis::X, -10., 3)).unwrap()
    });
    assert_eq!(doc.item(source), Some(&original));
    assert_eq!(doc.inputs_of(row), vec![&original]);
    assert_eq!(doc.roots()[0].id, row);
    let item = doc.item(row).unwrap();
    assert_eq!(item.name, "Linear Pattern 1");
    assert_eq!((item.position, item.rotation), ([0.; 3], [0.; 3]));
    assert_eq!((item.color, item.visible), ([1, 2, 3], false));
    assert_eq!(doc.volume_of(row), None);
    let m = mesh(&doc, row);
    assert_eq!((m.min, m.max), ([-17., 5., -1.], [5., 9., 7.]));
    assert!(doc.set_suppressed(row, true));
    let m = mesh(&doc, row);
    assert_eq!((m.min, m.max), ([3., 5., -1.], [5., 9., 7.]));
}

#[test]
fn mirroring_half_an_l_doubles_its_volume_and_can_feed_a_fillet() {
    let mut doc = Document::new();
    let sketch = doc.add_sketch(Plane::Xz);
    doc.sketch_add(
        sketch,
        Outline::Path {
            start: [0., 0.],
            segments: [[20., 0.], [20., 8.], [8., 8.], [8., 16.], [0., 16.]]
                .map(|to| Segment::Line { to })
                .to_vec(),
        },
    )
    .unwrap();
    let half = doc.extrude(sketch, 6.).unwrap();
    doc.set_position(half, [10., 2., 0.]);
    doc.set_color(half, [5, 6, 7]);
    let original = doc.item(half).unwrap().clone();
    let both = step(&mut doc, |d| d.mirror(half, Plane3::Yz, 10., true).unwrap());
    let item = doc.item(both).unwrap();
    assert_eq!(item.name, "Mirror 1");
    assert_eq!(
        (item.position, item.rotation, item.color, item.visible),
        ([0.; 3], [0.; 3], original.color, original.visible)
    );
    assert_eq!(doc.item(half), Some(&original));
    assert_eq!(doc.volume_of(both), None);
    let v = mesh(&doc, half).volume;
    near(mesh(&doc, both).volume, 2. * v, 1e-6);
    let fillet = doc.fillet(both, 1., vec![[10., 8., 0.]]).unwrap();
    let rounded = mesh(&doc, fillet).volume;
    assert!(rounded < 2. * v && rounded > 1.9 * v, "{rounded}");
    assert!(doc.set_extrude(half, 8., false));
    near(mesh(&doc, both).volume, 2. * v * 8. / 6., 1e-6);
}

#[test]
fn a_nested_pattern_feeds_a_fillet_and_keeps_new_items_clear_of_its_bounds() {
    let mut doc = Document::new();
    let source = add_box(&mut doc, [8., 6., 4.], [0.; 3]);
    let row = doc.pattern(source, linear(Axis::X, 15., 3)).unwrap();
    let grid = doc.pattern(row, linear(Axis::Z, 10., 2)).unwrap();
    let m = mesh(&doc, grid);
    assert_eq!((m.min, m.max), ([-4., -3., -2.], [34., 3., 12.]));
    near(m.volume, 6. * 8. * 6. * 4., 1e-6);
    let fillet = doc.fillet(grid, 1., vec![[0., 3., 2.]]).unwrap();
    let v = mesh(&doc, fillet).volume;
    assert!(v < m.volume && v > m.volume - 4., "{v}");
    let new = doc.add(ShapeKind::Box);
    assert_eq!(doc.item(new).unwrap().position[0], 74.);
}

#[test]
fn suppressing_and_releasing_either_feature_preserves_the_placed_source() {
    for mirror in [false, true] {
        let mut doc = Document::new();
        let source = add_box(&mut doc, [8., 6., 4.], [2., 3., 4.]);
        doc.set_rotation(source, [10., 20., 30.]);
        let feature = step(&mut doc, |d| {
            if mirror {
                d.mirror(source, Plane3::Xy, 0., false).unwrap()
            } else {
                d.pattern(source, linear(Axis::Y, 20., 3)).unwrap()
            }
        });
        doc.set_position(feature, [12., 13., 14.]);
        doc.set_rotation(feature, [40., 50., 60.]);
        doc.set_color(feature, [6, 7, 8]);
        doc.set_visible(feature, false);
        let other = add_box(&mut doc, [1.; 3], [100., 100., 100.]);
        let parent = doc.combine(CombineMode::Union, &[feature, other]).unwrap();
        step(&mut doc, |d| assert!(d.set_suppressed(feature, true)));
        assert!(doc.item(feature).unwrap().kind.is_modifier());
        let before = mesh(&doc, parent);
        let original = doc.item(source).unwrap();
        let expected = placed(
            doc.solid_of(source).unwrap(),
            original.position,
            original.rotation,
        );
        assert_eq!(doc.solid_of(feature), Some(expected));
        step(&mut doc, |d| assert!(d.release(feature)));
        assert!(doc.item(feature).is_none());
        assert_eq!(doc.parent_of(source), Some(parent));
        assert_eq!(
            doc.inputs_of(parent)
                .iter()
                .map(|i| i.id)
                .collect::<Vec<_>>(),
            [source, other]
        );
        let released = doc.item(source).unwrap();
        assert_eq!((released.color, released.visible), ([6, 7, 8], false));
        let after = mesh(&doc, parent);
        assert_eq!((after.min, after.max), (before.min, before.max));
        near(after.volume, before.volume, 1e-6);
        let actual = placement_matrix(released.position, released.rotation);
        doc.undo();
        let outer = doc.item(feature).unwrap();
        let inner = doc.item(source).unwrap();
        let a = placement_matrix(outer.position, outer.rotation);
        let b = placement_matrix(inner.position, inner.rotation);
        for i in 0..3 {
            for j in 0..4 {
                let expected = (0..3).map(|k| a[i][k] * b[k][j]).sum::<f64>()
                    + if j == 3 { a[i][3] } else { 0. };
                near(actual[i][j], expected, 1e-10);
            }
        }
    }
}

#[test]
fn removing_and_duplicating_patterns_and_mirrors_operates_on_the_whole_tree() {
    let mut doc = Document::new();
    let source = add_box(&mut doc, [4.; 3], [0.; 3]);
    let row = doc.pattern(source, linear(Axis::X, 10., 2)).unwrap();
    let mirror = doc.mirror(row, Plane3::Xz, 10., true).unwrap();
    assert!(doc.remove(&[source, row]).is_empty());
    assert!(doc.duplicate(&[source, row]).is_empty());
    let copy = step(&mut doc, |d| d.duplicate(&[mirror])[0]);
    let copied_row = doc.inputs_of(copy)[0];
    let copied_source = doc.inputs_of(copied_row.id)[0];
    assert_eq!(doc.item(copy).unwrap().name, "Mirror 1 copy");
    assert_eq!(doc.item(copy).unwrap().position, [20., 0., 20.]);
    assert_eq!(copied_row.name, "Linear Pattern 2");
    assert_ne!(copied_source.id, source);
    assert_eq!(copied_source.kind, doc.item(source).unwrap().kind);
    near(mesh(&doc, copy).volume, mesh(&doc, mirror).volume, 1e-6);
    step(&mut doc, |d| assert_eq!(d.remove(&[mirror]), [mirror]));
    assert!(doc.item(mirror).is_none() && doc.item(row).is_none() && doc.item(source).is_none());
    assert_eq!(doc.roots()[0].id, copy);
}

#[test]
fn invalid_arguments_and_unchanged_properties_leave_geometry_and_history_alone() {
    let mut doc = Document::new();
    let source = add_box(&mut doc, [6.; 3], [0.; 3]);
    let row = doc.pattern(source, linear(Axis::X, 12., 2)).unwrap();
    let other = add_box(&mut doc, [4.; 3], [0.; 3]);
    let mirror = doc.mirror(other, Plane3::Xy, 2., true).unwrap();
    let free = add_box(&mut doc, [4.; 3], [0.; 3]);
    let sketch = doc.add_sketch(Plane::Xz);
    let unknown = 999;
    let mut doc = Document::from_json(&doc.to_json()).unwrap();
    doc.rename(free, "Changed");
    assert!(doc.undo());
    let revision = doc.revision();
    let before = doc.to_json();
    for pattern in [
        linear(Axis::X, 1., 0),
        linear(Axis::X, 1., 1),
        linear(Axis::X, 1., 201),
        linear(Axis::X, 0., 2),
        linear(Axis::X, f64::NAN, 2),
        linear(Axis::X, f64::NEG_INFINITY, 2),
    ]
    .into_iter()
    .chain(
        [0., -1., 360.1, f64::INFINITY, f64::NAN].map(|angle| PatternKind::Circular {
            axis: Axis::Z,
            center: [0.; 3],
            angle,
            count: 3,
        }),
    )
    .chain([PatternKind::Circular {
        axis: Axis::Y,
        center: [0., f64::INFINITY, 0.],
        angle: 45.,
        count: 3,
    }]) {
        assert_eq!(doc.pattern(free, pattern), None);
        assert!(!doc.set_pattern(row, pattern));
    }
    for id in [source, other, sketch, unknown] {
        assert_eq!(doc.pattern(id, linear(Axis::Y, 20., 200)), None);
        assert_eq!(doc.mirror(id, Plane3::Yz, 0., true), None);
    }
    for id in [source, mirror, unknown] {
        assert!(!doc.set_pattern(id, linear(Axis::X, 15., 2)));
    }
    for id in [other, row, unknown] {
        assert!(!doc.set_mirror(id, Plane3::Xy, 3., false));
    }
    for offset in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(doc.mirror(free, Plane3::Xy, offset, true), None);
        assert!(!doc.set_mirror(mirror, Plane3::Xy, offset, true));
    }
    assert!(!doc.set_pattern(row, linear(Axis::X, 12., 2)));
    assert!(!doc.set_mirror(mirror, Plane3::Xy, 2., true));
    assert_eq!(doc.to_json(), before);
    assert_eq!(doc.revision(), revision);
    assert!(!doc.can_undo() && doc.can_redo());
    assert!(doc.pattern(free, linear(Axis::Y, 20., 200)).is_some());
}

#[test]
fn patterns_and_mirrors_can_use_the_last_file_id_only_once() {
    let mut doc = Document::new();
    let source = doc.add(ShapeKind::Box);
    let file = doc.to_json().replace(r#""next_id": 2"#, r#""next_id": 9223372036854775805"#);
    for mirror_first in [false, true] {
        let mut doc = Document::from_json(&file).unwrap();
        assert_eq!(doc.remaining_item_ids(), 1);
        let feature = if mirror_first {
            doc.mirror(source, Plane3::Yz, 0., false)
        } else {
            doc.pattern(source, linear(Axis::X, 6., 2))
        }.unwrap();
        let saved = doc.to_json();
        let mut reopened = Document::from_json(&saved).unwrap();
        assert_eq!(reopened.to_json(), saved);
        assert_eq!(reopened.remaining_item_ids(), 0);
        let revision = reopened.revision();
        assert_eq!(reopened.pattern(feature, linear(Axis::Z, 7., 2)), None);
        assert_eq!(reopened.mirror(feature, Plane3::Xy, 1., true), None);
        assert_eq!(reopened.revision(), revision);
        assert_eq!(reopened.to_json(), saved);
        let too_large = saved.replace(&format!(r#""id": {feature}"#), r#""id": 9223372036854775807"#);
        assert!(Document::from_json(&too_large).err().unwrap().contains("id is too large"));
    }
}

#[test]
fn both_pattern_kinds_and_mirror_round_trip_with_their_properties() {
    let mut doc = Document::new();
    let source = add_box(&mut doc, [4.; 3], [0.; 3]);
    let row = doc.pattern(source, linear(Axis::Z, -12., 2)).unwrap();
    let circle = doc
        .pattern(
            row,
            PatternKind::Circular {
                axis: Axis::Y,
                center: [10., 20., 30.],
                angle: 360.,
                count: 6,
            },
        )
        .unwrap();
    let mirror = doc.mirror(circle, Plane3::Xz, -2., false).unwrap();
    step(&mut doc, |d| {
        assert!(d.set_mirror(mirror, Plane3::Yz, 6.5, true))
    });
    step(&mut doc, |d| {
        assert!(d.set_pattern(row, linear(Axis::X, -5., 3)))
    });
    doc.set_suppressed(row, true);
    doc.set_suppressed(mirror, true);
    let json = doc.to_json();
    assert!(json.contains(r#""version": 10"#));
    let opened = Document::from_json(&json).unwrap();
    assert_eq!(opened.items(), doc.items());
    assert_eq!(opened.to_json(), json);
    assert!(!opened.is_modified() && !opened.can_undo());
    assert_eq!(opened.solid_of(mirror), doc.solid_of(mirror));
    assert_eq!(
        opened.item(row).unwrap().kind,
        Kind::Pattern {
            whole_body: true,
            source,
            pattern: linear(Axis::X, -5., 3)
        }
    );
}

#[test]
fn a_literal_version_five_solved_sketch_keeps_its_points_constraints_and_parent() {
    let text = r#"{"format":"solid-document","version":5,"units":"mm","next_id":7,"items":[
      {"id":2,"name":"Disk","sketch":{"plane":"xz","next_ids":[2,2,2],"points":[{"id":1,"at":[1,2]}],"curves":[{"id":1,"type":"circle","center":1,"radius":4}],"constraints":[{"id":1,"type":"radius","curve":1,"value":4}],"outlines":[{"id":3,"curves":[1]}]},"position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true},
      {"id":6,"name":"Extrude 1","extrude":{"sketch":2,"height":5,"both":false},"position":[3,2,1],"rotation":[0,0,0],"color":[1,2,3],"visible":true}]}"#;
    let mut doc = Document::from_json(text).unwrap();
    assert_eq!(
        doc.sketch_outline(2, 3),
        Some(Outline::Circle {
            center: [1., 2.],
            radius: 4.
        })
    );
    assert_eq!(
        doc.sketch_geometry(2).unwrap().constraints,
        [(1, solid_engine::Constraint::Radius(1, 4.))]
    );
    assert_eq!(doc.parent_of(2), Some(6));
    near(mesh(&doc, 6).volume, 5. * 16. * std::f64::consts::PI, 1.);
    assert_eq!(doc.add(ShapeKind::Box), 7);
}

#[test]
fn opening_each_feature_requires_one_existing_unshared_body() {
    let item = |id, fields| {
        format!(
            r#"{{"id":{id},"name":"Item {id}",{fields},"position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true}}"#
        )
    };
    let file = |items: &[String]| {
        format!(
            r#"{{"format":"solid-document","version":6,"items":[{}]}}"#,
            items.join(",")
        )
    };
    let problem = |items: &[String]| Document::from_json(&file(items)).err().unwrap();
    let body = r#""shape":{"type":"box","width":4,"height":4,"depth":4}"#;
    let sketch =
        r#""sketch":{"plane":"xz","points":[],"curves":[],"constraints":[],"outlines":[]}"#;
    for (label, payload) in [
        (
            "pattern",
            r#""pattern":{"source":1,"type":"linear","axis":"x","spacing":5,"count":2}"#,
        ),
        (
            "mirror",
            r#""mirror":{"source":1,"plane":"xz","offset":1,"keep":true}"#,
        ),
    ] {
        let feature = item(2, payload);
        let valid = [item(1, body), feature.clone()];
        assert!(Document::from_json(&file(&valid)).is_ok());
        let missing = problem(&[feature.clone()]);
        assert!(
            missing.contains(&format!("{label} 2")) && missing.contains("source 1 does not exist"),
            "{missing}"
        );
        let wrong = problem(&[item(1, sketch), feature.clone()]);
        assert!(
            wrong.contains(&format!("{label} 2")) && wrong.contains("1 is a sketch"),
            "{wrong}"
        );
        let repeated = problem(&[item(1, body), feature, item(3, payload)]);
        assert!(
            repeated.contains("body 1 is used by more than one feature")
                && repeated.contains("(2 and 3)"),
            "{repeated}"
        );
    }
}

#[test]
fn opening_rejects_invalid_pattern_and_mirror_properties() {
    let file = |payload| {
        format!(
            r#"{{"format":"solid-document","version":6,"items":[
      {{"id":1,"name":"Box","shape":{{"type":"box","width":4,"height":4,"depth":4}},"position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true}},
      {{"id":2,"name":"Feature",{payload},"position":[0,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true}}]}}"#
        )
    };
    for (payload, reason) in [
        (
            r#""pattern":{"source":1,"type":"linear","axis":"x","spacing":1,"count":201}"#,
            "count",
        ),
        (
            r#""pattern":{"source":1,"type":"circular","axis":"y","center":[0,0,0],"angle":0,"count":3}"#,
            "angle",
        ),
        (
            r#""pattern":{"source":1,"type":"linear","axis":"z","spacing":0,"count":2}"#,
            "spacing",
        ),
        (
            r#""pattern":{"source":1,"type":"linear","axis":"q","spacing":3,"count":2}"#,
            "axis",
        ),
        (
            r#""mirror":{"source":1,"plane":"q","offset":0,"keep":true}"#,
            "plane",
        ),
        (
            r#""mirror":{"source":1,"plane":"xz","offset":"high","keep":true}"#,
            "offset",
        ),
        (
            r#""mirror":{"source":1,"plane":"xz","offset":0,"keep":"yes"}"#,
            "keep",
        ),
    ] {
        let message = Document::from_json(&file(payload)).err().unwrap();
        assert!(message.contains(reason), "{message}");
    }
}

#[test]
fn document_copy_budget_checks_creation_inner_edits_duplicates_and_open() {
    let mut d = Document::new();
    let base = d.add(ShapeKind::Box);
    let inner = d.pattern(base, linear(Axis::X, 10., 32)).unwrap();
    let outer = d.pattern(inner, linear(Axis::Y, 10., 128)).unwrap();
    let valid = d.to_json();
    let rev = d.revision();
    assert!(d.pattern(outer, linear(Axis::Z, 10., 2)).is_none());
    assert!(!d.set_pattern(inner, linear(Axis::X, 10., 33)));
    assert!(d.duplicate(&[outer]).is_empty());
    assert_eq!(d.revision(), rev);
    assert!(Document::from_json(&valid.replace(r#""count": 32"#, r#""count": 33"#)).err().unwrap().contains("4096"));
    let opened = Document::from_json(&valid).unwrap();
    // Building a UI job and comparing it on selection must traverse only feature history.
    let tree = opened.solid_of(outer).unwrap();
    assert!(format!("{tree:?}").len() < 1000);
    let other = d.add(ShapeKind::Box);
    assert!(d.pattern(other, linear(Axis::Z, 10., 2)).is_none());
    assert!(d.set_suppressed(outer, true));
    assert!(d.set_pattern(outer, linear(Axis::Y, 10., 200)));
    let mut opened = Document::from_json(&d.to_json()).unwrap();
    assert!(!opened.set_suppressed(outer, false));
    assert!(opened.check_enable_copies(outer).unwrap_err().contains("4096"));
}

#[test]
fn each_pattern_kind_numbers_its_own_names_and_open_keeps_an_older_name() {
    let mut doc = Document::new();
    let a = doc.add(ShapeKind::Box);
    let b = doc.add(ShapeKind::Cylinder);
    let row = doc.pattern(a, linear(Axis::X, 12., 2)).unwrap();
    let ring = doc.pattern(b, PatternKind::Circular { axis: Axis::Y, center: [0.; 3], angle: 360., count: 3 }).unwrap();
    assert_eq!(doc.item(row).unwrap().name, "Linear Pattern 1");
    assert_eq!(doc.item(ring).unwrap().name, "Circular Pattern 1");
    let old = doc.to_json().replace("Linear Pattern 1", "Pattern 7");
    assert_eq!(Document::from_json(&old).unwrap().item(row).unwrap().name, "Pattern 7");
}

#[test]
fn patterning_a_drilled_hole_removes_four_holes_from_one_plate() {
    let mut doc = Document::new();
    let plate = add_box(&mut doc, [100., 8., 30.], [0.; 3]);
    let at = solid_engine::FacePick { point: [-30., 4., 0.], normal: [0., 1., 0.] };
    let hole = doc.hole(plate, 4., None, at).unwrap();
    let row = doc.pattern(hole, linear(Axis::X, 20., 4)).unwrap();
    let original = mesh(&doc, plate);
    let removed = original.volume - mesh(&doc, hole).volume;
    near(mesh(&doc, row).volume, original.volume - 4. * removed, 1e-4);
}

#[test]
fn switching_a_boolean_repeat_keeps_placement_history_and_all_tools() {
    for mode in [CombineMode::Cut, CombineMode::Union] {
        for mirror in [false, true] {
            let mut d = Document::new();
            let base = add_box(&mut d, [60., 10., 20.], [0.; 3]);
            let y = if mode == CombineMode::Cut { 5. } else { 7. };
            let a = add_box(&mut d, [2., 6., 2.], [-10., y, -4.]);
            let b = add_box(&mut d, [2., 6., 2.], [-10., y, 4.]);
            let seed = d.combine(mode, &[base, a, b]).unwrap();
            d.set_position(seed, [5., 1., 2.]);
            let id = if mirror { d.mirror(seed, Plane3::Yz, 5., true) }
                else { d.pattern(seed, linear(Axis::X, 20., 2)) }.unwrap();
            let whole = mirror || mode == CombineMode::Union;
            assert_eq!(d.item(id).unwrap().kind.whole_body(), Some(whole));
            d.set_position(id, [8., 5., 2.]);
            d.set_rotation(id, [20., 30., 40.]);
            step(&mut d, |d| d.set_whole_body(id, !whole));
            d.set_whole_body(id, false);
            let v = mesh(&d, base).volume;
            let delta = mesh(&d, seed).volume - v;
            near(mesh(&d, id).volume, v + 2. * delta, 1e-5);
            if mirror {
                d.set_mirror(id, Plane3::Yz, 5., false);
                near(mesh(&d, id).volume, v + delta, 1e-5);
            }
            let file = d.to_json();
            assert_eq!(Document::from_json(&file).unwrap().items(), d.items());
            let old = file.replace(r#""version": 10"#, r#""version": 9"#).replace(r#""whole_body": false, "#, "");
            let opened = Document::from_json(&old).unwrap();
            assert_eq!(opened.item(id).unwrap().kind.whole_body(), Some(true));
            d.set_whole_body(id, true);
            assert_eq!(opened.solid_of(id), d.solid_of(id));
        }
    }
}

#[test]
fn a_hole_copy_outside_the_plate_names_its_instance_and_uses_the_copy_budget() {
    let mut d = Document::new();
    let base = add_box(&mut d, [40., 8., 20.], [3., 8., 6.]);
    let hole = d.hole(base, 3., None, solid_engine::FacePick { point: [-12., 4., 0.], normal: [0., 1., 0.] }).unwrap();
    let row = d.pattern(hole, linear(Axis::X, 14., 4)).unwrap();
    // Point-only and attributed recipes build the same three holes.
    for recipe in [d.solid_of(row), d.tagged_solid_of(row)] {
        let body = MeshEngine::new().build(&recipe.unwrap()).unwrap();
        let count = body.hole_counts.last().unwrap();
        assert_eq!((count.cut, count.of), (3, 4));
        assert_eq!((body.left_out[0].slot, body.left_out[0].kind), (3, solid_engine::LeftOutKind::OffPart));
        near(body.volume, 40.*8.*20. - 3.*std::f64::consts::PI*1.5_f64.powi(2)*8., 1e-5);
    }
    d.set_pattern(row, linear(Axis::X, 1., 200));
    assert!(d.pattern(row, linear(Axis::Z, 1., 21)).is_none());
}

#[test]
fn a_hole_copy_over_its_seeds_face_is_on_that_face() {
    let mut doc = Document::new();
    let base = add_box(&mut doc, [30., 8., 30.], [0.; 3]);
    let hole = doc.hole(base, 3., Some(2.), solid_engine::FacePick {
        point: [-5., 4., 0.], normal: [0., 1., 0.],
    }).unwrap();
    // The copy 20 above the seed is over the seed's own face, and so on it (the ruling on
    // hole3's third review): it begins where its axis meets the face and drills the seed's
    // hole again, so it removes nothing more (review K of hole3, finding 2), and the pattern,
    // none of whose copies cuts, has made nothing and says so.
    let row = doc.pattern(hole, linear(Axis::Y, 20., 2)).unwrap();
    let body = mesh(&doc, row);
    let missed = body.left_out.iter().find(|miss| miss.owner == row).unwrap();
    assert_eq!(missed.slot, 1);
    assert_eq!(missed.reason, "lands where Hole 1 has already cut, and its drill fits entirely within that cut");
    // A change to the input can move the seed face. Both lateral entries follow it.
    doc.set_pattern(row, linear(Axis::X, 10., 2));
    doc.set_shape(base, Shape::Box { width: 30., height: 12., depth: 30. });
    let volume = mesh(&doc, base).volume;
    near(volume - mesh(&doc, row).volume, 2. * (volume - mesh(&doc, hole).volume), 1e-5);
}

#[test]
fn mirroring_a_placed_blind_hole_reflects_its_entry_and_its_normal() {
    let mut d = Document::new();
    let base = add_box(&mut d, [30., 8., 20.], [5., 10., 12.]);
    d.set_rotation(base, [0., 90., 0.]);
    let hole = d.hole(base, 4., Some(3.), solid_engine::FacePick {
        point: [15., 0., 0.], normal: [1., 0., 0.],
    }).unwrap();
    let mirror = d.mirror(hole, Plane3::Xy, 12., true).unwrap();
    assert_eq!(d.item(mirror).unwrap().kind.whole_body(), Some(true));
    d.set_whole_body(mirror, false);
    let original = mesh(&d, base).volume;
    let removed = original - mesh(&d, hole).volume;
    near(original - mesh(&d, mirror).volume, 2. * removed, 1e-5);
    d.set_mirror(mirror, Plane3::Xy, 12., false);
    near(original - mesh(&d, mirror).volume, removed, 1e-5);
    // The reflected cut is at positive Z, 3 mm in from the 27 mm end.
    let probe = |z| build(&Solid::Boolean {
        mode: BoolMode::Intersection, a: Box::new(d.solid_of(mirror).unwrap()),
        tools: vec![placed(Solid::Box { size: [6., 6., 2.] }, [5., 10., z], [0.; 3])],
    }).volume;
    near(probe(-2.), 72., 1e-5);
    near(probe(26.), 72. - 2. / 3. * removed, 1e-5);
}

#[test]
fn a_circular_hole_pattern_turns_the_pick_about_the_offset_axis_of_one_flange() {
    let mut d = Document::new();
    let flange = d.add(ShapeKind::Cylinder);
    d.set_shape(flange, Shape::Cylinder { radius: 30., height: 8. });
    d.set_position(flange, [15., 4., -21.]);
    let hole = d.hole(flange, 4., Some(3.), solid_engine::FacePick {
        point: [18., 4., 0.], normal: [0., 1., 0.],
    }).unwrap();
    let ring = d.pattern(hole, PatternKind::Circular {
        axis: Axis::Y, center: [15., 0., -21.], angle: 360., count: 6,
    }).unwrap();
    let original = mesh(&d, flange).volume;
    near(original - mesh(&d, ring).volume, 6. * (original - mesh(&d, hole).volume), 1e-5);
}

#[test]
fn identical_blind_bore_bottom_rims_refuse_the_same_limiting_fillet() {
    let mut doc = Document::new();
    let stock = doc.add(ShapeKind::Box);
    doc.set_position(stock, [0.; 3]);
    let at = solid_engine::FacePick { point: [-10., 10., 0.], normal: [0., 1., 0.] };
    let hole = doc.hole(stock, 6., Some(5.), at).unwrap();
    let row = doc.pattern(hole, linear(Axis::X, 10., 3)).unwrap();
    let recipe = doc.solid_of(row).unwrap();
    for mut engine in [MeshEngine::mesh_only(), MeshEngine::new()] {
        check_bore_rims(&mut doc, row, &mut engine, &recipe);
    }
}

fn check_bore_rims(doc: &mut Document, row: ItemId, engine: &mut MeshEngine, recipe: &Solid) {
    let body = engine.build(recipe).unwrap();
    let rims: Vec<_> = body.edge_info.iter().filter(|e| e.closed && (e.middle[1] - 5.).abs() < 1e-7).collect();
    assert_eq!(rims.len(), 3);
    for rim in rims {
        for size in [2., 3.] {
            let fillet = doc.fillet(row, size, vec![rim.middle]).unwrap();
            let result = engine.build(&doc.solid_of(fillet).unwrap());
            assert_eq!(result.is_ok(), size < 3., "rim at {:?}, radius {size}", rim.middle);
            assert!(doc.undo());
        }
    }
}

#[test]
fn suppression_of_a_boolean_seed_requires_a_reader_that_understands_it() {
    for mode in [CombineMode::Cut, CombineMode::Union] {
        let mut doc = Document::new();
        let base = doc.add(ShapeKind::Box);
        let tool = doc.add(ShapeKind::Cylinder);
        let cut = doc.combine(mode, &[base, tool]).unwrap();
        doc.pattern(cut, linear(Axis::X, 5., 2)).unwrap();
        assert!(doc.to_json().contains(r#""version": 10"#));
        assert!(doc.set_suppressed(cut, true));
        let saved = doc.to_json();
        assert!(saved.contains(r#""version": 11"#), "a version 10 reader silently enables this feature");
        assert!(Document::from_json(&saved).unwrap().item(cut).unwrap().suppressed);
        let legacy = saved.replace(r#""version": 11"#, r#""version": 10"#);
        assert!(!Document::from_json(&legacy).unwrap().item(cut).unwrap().suppressed);
    }
}

#[test]
fn a_new_body_clears_every_tool_in_a_nested_feature_union() {
    let mut doc = Document::new();
    let base = add_box(&mut doc, [10.; 3], [0.; 3]);
    let boss = add_box(&mut doc, [2.; 3], [4., 5., 0.]);
    let seed = doc.combine(CombineMode::Union, &[base, boss]).unwrap();
    let row = doc.pattern(seed, linear(Axis::X, 12., 2)).unwrap();
    assert!(doc.set_whole_body(row, false));
    let grid = doc.pattern(row, linear(Axis::X, 24., 2)).unwrap();
    let right = f64::from(mesh(&doc, grid).max[0]);
    assert_eq!(right, 41.);
    let next = doc.add(ShapeKind::Box);
    assert_eq!(doc.item(next).unwrap().position[0], right + 40.);
}

#[test]
fn linear_and_circular_patterns_repeat_both_bores_of_a_feature_mirror_after_reopen() {
    for pattern in [linear(Axis::Z, 6., 2), PatternKind::Circular {
        axis: Axis::Y, center: [0.; 3], angle: 90., count: 2,
    }] {
        let mut d = Document::new();
        let stock = add_box(&mut d, [40., 8., 40.], [0.; 3]);
        let hole = d.hole(stock, 2., Some(3.), solid_engine::FacePick {
            point: [-8., 4., 2.], normal: [0., 1., 0.],
        }).unwrap();
        let mirror = d.mirror_with_mode(hole, Plane3::Yz, 0., true, false).unwrap();
        let row = d.pattern(mirror, pattern).unwrap();
        assert_eq!(d.item(row).unwrap().kind.whole_body(), Some(false));
        let file = d.to_json();
        assert!(file.contains(r#""version": 12"#));
        let mut opened = Document::from_json(&file).unwrap();
        // An opened file owns its legacy pick observations. Undo must restore
        // this same recipe, including those observations, and the saved bytes.
        let before = opened.solid_of(row);
        let volume = mesh(&opened, stock).volume;
        let bore = volume - mesh(&opened, hole).volume;
        near(volume - mesh(&opened, row).volume, 4. * bore, 1e-6);
        assert!(opened.set_whole_body(mirror, true));
        assert!(MeshEngine::new().build(&opened.solid_of(row).unwrap()).is_err());
        assert!(opened.undo());
        assert_eq!(opened.solid_of(row), before);
        assert_eq!(opened.to_json(), file);
        near(mesh(&opened, row).volume, mesh(&d, row).volume, 1e-6);
    }
}

// The neighbours of S3 on a plain block: cut and boss copies that lie in air against a
// face, wholly inside the part, flush against a face or the first copy, or meet the part
// along an edge only. Each stays exact; one that changes nothing says so.
#[test]
fn copies_touching_a_block_keep_it_exact_and_say_when_they_change_nothing() {
    #[derive(Clone, Copy)]
    enum R { Mirror(Plane3, f64), Row(Axis, f64) }
    let cut = CombineMode::Cut;
    let boss = CombineMode::Union;
    // A 40 x 10 x 40 block centred on the origin, so its faces are at y = -5 and 5.
    for (label, mode, size, at, repeat, volume) in [
        ("cut, mirrored about the underside", cut, [6., 10., 6.], [8., 0., 0.], R::Mirror(Plane3::Xz, -5.), 15640.),
        ("cut, mirrored about the top face", cut, [6., 10., 6.], [8., 0., 0.], R::Mirror(Plane3::Xz, 5.), 15640.),
        ("cut, repeated up out of the top face", cut, [6., 10., 6.], [8., 0., 0.], R::Row(Axis::Y, 10.), 15640.),
        ("cut, mirrored against its own side", cut, [6., 10., 6.], [8., 0., 0.], R::Mirror(Plane3::Yz, 11.), 15280.),
        ("notch, mirrored about the end face", cut, [6., 10., 6.], [17., 0., 0.], R::Mirror(Plane3::Yz, 20.), 15640.),
        ("corner notch, mirrored to meet the part along an edge", cut, [6., 10., 6.], [17., 0., 17.], R::Mirror(Plane3::Yz, 20.), 15640.),
        ("boss, mirrored wholly into the part", boss, [6., 4., 6.], [8., 7., 0.], R::Mirror(Plane3::Xz, 5.), 16144.),
        ("boss, mirrored flush onto itself", boss, [6., 4., 6.], [8., 7., 0.], R::Mirror(Plane3::Xz, 9.), 16288.),
    ] {
        let mut d = Document::new();
        let stock = add_box(&mut d, [40., 10., 40.], [0.; 3]);
        let tool = add_box(&mut d, size, at);
        let feature = d.combine(mode, &[stock, tool]).unwrap();
        let row = match repeat {
            R::Mirror(plane, offset) => d.mirror_with_mode(feature, plane, offset, true, false),
            R::Row(axis, spacing) => d.pattern(feature, linear(axis, spacing, 2)),
        }.unwrap();
        assert_eq!(d.item(row).unwrap().kind.whole_body(), Some(false), "{label}");
        let built = MeshEngine::new().build(&d.tagged_solid_of(row).unwrap()).unwrap();
        assert!(built.exact, "{label}: {:?}", built.approximation_reason());
        near(built.volume, volume, 1e-6);
        let before = mesh(&d, feature).volume;
        assert_eq!(built.combination.unwrap().ineffective_copy, (built.volume - before).abs() < 1e-6, "{label}");
    }
}

fn bracket() -> (Document, ItemId, Arc<Mesh>) {
    let doc = Document::from_json(include_str!("fixtures/bracket-slots.solid")).unwrap();
    let cut = doc.items().iter().find(|i| i.name == "Cut 1").unwrap().id;
    let part = MeshEngine::new().build(&doc.tagged_solid_of(cut).unwrap()).unwrap();
    assert!(part.exact);
    (doc, cut, part)
}

// Review E, S3. Mirror about the face a cut passes through is the common case: the copy
// lies in air against that face. The kernel could not fuse the two cutters, so the whole
// bracket became approximate ("about 94204 mm3") and was left out of a STEP export.
#[test]
fn a_cut_copy_that_only_touches_the_bracket_leaves_it_exact_as_it_was() {
    let (doc, cut, part) = bracket();
    let underside = part.face_at([30., 0., 0.], [0., -1., 0.]).unwrap() as usize;
    let underside = part.face_name(underside).unwrap().clone();
    let top = part.face_at([50., 6., 50.], [0., 1., 0.]).unwrap() as usize;
    let top = part.face_name(top).unwrap().clone();
    let repeats: [(&str, &dyn Fn(&mut Document) -> Option<ItemId>); 6] = [
        ("Mirror about the underside's plane", &|d| d.mirror_with_mode(cut, Plane3::Xz, 0., true, false)),
        ("Mirror about the picked underside", &|d| d.mirror_on_face(cut, underside.clone())),
        ("Mirror about the picked top face", &|d| d.mirror_on_face(cut, top.clone())),
        ("Mirror about a plane 1 mm below", &|d| d.mirror_with_mode(cut, Plane3::Xz, -1., true, false)),
        ("Pattern down through the underside", &|d| d.pattern(cut, linear(Axis::Y, -6., 2))),
        ("Pattern up out of the top face", &|d| d.pattern(cut, linear(Axis::Y, 6., 3))),
    ];
    for (label, repeat) in repeats {
        let mut d = Document::from_json(&doc.to_json()).unwrap();
        let row = repeat(&mut d).unwrap();
        assert_eq!(d.item(row).unwrap().kind.whole_body(), Some(false), "{label}");
        let built = MeshEngine::new().build(&d.tagged_solid_of(row).unwrap()).unwrap();
        assert!(built.exact, "{label}: {:?}", built.approximation_reason());
        near(built.volume, part.volume, 1e-6);
        assert!(built.combination.unwrap().ineffective_copy, "{label}");
        // The part's faces keep their names: a later feature can still be placed on them.
        let face = built.face_at([30., 0., 0.], [0., -1., 0.]).unwrap() as usize;
        assert_eq!(built.face_name(face), Some(&underside), "{label}");
    }
}

// One step to the side: a copy that does change the part. Apart from the first cutter it
// is exact at its volume; meeting the first slot's end along a line, the kernel cannot
// verify it, and the body says it is approximate.
#[test]
fn a_cut_copy_that_changes_the_bracket_is_exact_or_says_why_not() {
    let (doc, cut, part) = bracket();
    // Slots 20 long with 4.5 mm round ends, x 18.5 to 47.5; a copy runs off the base at
    // x = 60, through its 6 mm.
    for (spacing, exact) in [(30., true), (29., false)] {
        let mut d = Document::from_json(&doc.to_json()).unwrap();
        let row = d.pattern(cut, linear(Axis::X, spacing, 2)).unwrap();
        let built = MeshEngine::new().build(&d.tagged_solid_of(row).unwrap()).unwrap();
        let straight = 60. - (18.5 + spacing + 4.5);
        let removed = 2. * 6. * (std::f64::consts::PI * 4.5 * 4.5 / 2. + straight * 9.);
        assert_eq!(built.exact, exact, "{spacing}: {:?}", built.approximation_reason());
        if exact {
            near(built.volume, part.volume - removed, 1e-6);
        } else {
            assert!(built.approximation_reason().is_some());
            near(built.volume, part.volume - removed, 1e-4 * part.volume);
        }
        assert!(!built.combination.unwrap().ineffective_copy);
    }
}

// Review E, S5, a feature's neighbours: a Linear Pattern's spacing and a Circular Pattern's
// step below the modelling tolerance stack the copies on the source. Creation and an edit are
// refused; the reason is in words.
#[test]
fn a_pattern_step_too_small_to_tell_the_copies_apart_is_refused() {
    let mut d = Document::new();
    let stock = add_box(&mut d, [10.; 3], [0.; 3]);
    let circular = |angle, count| PatternKind::Circular { axis: Axis::Y, center: [0., 0., 30.], angle, count };
    for (pattern, refused) in [
        (linear(Axis::X, 1e-300, 3), true),
        (linear(Axis::X, -5e-7, 3), true),
        (linear(Axis::X, 1e-6, 3), false),
        (PatternKind::LinearEdge { spacing: 1e-300, count: 3 }, true),
        (circular(1e-300, 3), true),
        (circular(1e-4, 200), true),
        (circular(360., 200), false),
        (circular(2e-4, 201 - 2), false),
        (PatternKind::CircularPick { angle: 1e-300, count: 3 }, true),
    ] {
        let words = pattern.too_close();
        assert_eq!(words.is_some(), refused, "{pattern:?}");
        if let Some(words) = words { assert!(words.contains("0.000001"), "{words}"); }
        if matches!(pattern, PatternKind::LinearEdge { .. } | PatternKind::CircularPick { .. }) { continue; }
        let before = d.items().to_vec();
        assert_eq!(d.pattern(stock, pattern).is_none(), refused, "{pattern:?}");
        if refused { assert_eq!(d.items(), before); } else { assert!(d.undo()); }
    }
    let row = d.pattern(stock, linear(Axis::X, 20., 3)).unwrap();
    assert!(!d.set_pattern(row, linear(Axis::X, 1e-300, 3)));
    assert!(d.set_pattern(row, linear(Axis::X, 1e-6, 3)));
}
