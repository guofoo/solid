//! N-325. Sketches transcribed at the engine boundary (the engine cannot load a document).
//! Expected point coordinates are the f64 bits from main 761fe5aa on Makepad 15cf31c3a.
use solid_engine::{Constraint::*, Curve::*, *};

// digits/knob.solid, Sketch 2. Widen the stock under the hole from radius 20 to 23.
fn follow() -> SketchGeometry {
    let stock = Solid::Cylinder { radius: 23., top_radius: 23., height: 24. }
        .tagged(NodeTag::new(6, "Stock"));
    let mesh = MeshEngine::new().build(&stock).unwrap();
    let face = mesh.face_info.iter().position(|f| f.normal == Some([0., 1., 0.])).unwrap();
    let (name, grid, plane) = mesh.sketch_support(face).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let edges = mesh.project_edges(&name, frame).unwrap();
    let rim = edges.iter().find(|e| e.boundary).unwrap();
    let sketch = ReferenceSketch {
        geometry: SketchGeometry {
            origin: None,
            points: vec![
                (1, [-3.552713678800501e-15, -3.5012019261751296e-15]),
                (2, [20., 4.498463817153793e-8]),
            ],
            curves: vec![
                (1, Circle { center: 1, radius: 20.000000000000004 }),
                (2, Circle { center: 2, radius: 3. }),
            ],
            constraints: vec![(1, PointOn(2, 1)), (3, Diameter(2, 6.))],
        },
        origin: None,
        curves: vec![(1, None, rim.name.clone())],
        sources: vec![],
        outlines: vec![vec![2]],
        dimensions: vec![],
        axis: None,
        path: None,
    };
    sketch.evaluate(&edges).unwrap()
}

// opens-as-main/cells/LineCircle_PointOn_plain_free_Ordinary.solid, drag the contact.
fn drag() -> SketchGeometry {
    let mut g = SketchGeometry {
        origin: None,
        points: vec![
            (1, [-0.0005674559761080594, -0.0009747442920212393]),
            (2, [5.030563913110545, 8.641230827608723]),
            (3, [-12.290508075688772, 18.64025403784439]),
        ],
        curves: vec![(1, Circle { center: 1, radius: 10. }), (2, Line { a: 2, b: 3 })],
        constraints: vec![(1, PointOn(2, 1))],
    };
    g.solve_in_place(Some((2, [7.25, 9.5]))).unwrap();
    g
}

// review-af-2-parts/angle-typed-45-cue-horizontal.solid, type 37 degrees instead of 45.
fn typed() -> SketchGeometry {
    let mut g = SketchGeometry {
        origin: Some(28),
        points: vec![
            (26, [0., 0.]), (27, [14.142135623730951, 14.14213562373095]),
            (28, [0., 0.]), (29, [-1., 0.]), (30, [1., 0.]),
        ],
        curves: vec![(12, Line { a: 26, b: 27 }), (13, Line { a: 29, b: 30 })],
        constraints: vec![
            (27, Fix(28)), (28, Coincident(26, 28)), (29, Length(12, 20.)),
            (30, Fix(29)), (31, Fix(30)), (32, Angle(13, 12, 37.)),
        ],
    };
    g.solve_typed_dimension(32, None).unwrap();
    g
}

#[test]
fn solved_points_keep_the_tags_bits() {
    let cases: [(&str, SketchGeometry, &[(PointId, [u64; 2])]); 3] = [
        ("follow", follow(), &[
            (1, [0, 0xbcee76d256af8fb0]),
            (2, [0x4037000000000001, 0x3e6bc609b3e52613]),
        ]),
        ("drag", drag(), &[
            (1, [0x3ffc053af6c8a6e5, 0x3fabf34f617020ee]),
            (2, [0x401cfffffffffc8b, 0x4022fffffffffdd7]),
            (3, [0xc02894bd79789d45, 0x4032a3e7b049ac71]),
        ]),
        ("typed", typed(), &[
            (26, [0x3d52370e80000000, 0xbd55ee3700000000]),
            (27, [0x402ff207125029db, 0x40281295f96f54f9]),
            (28, [0, 0]),
            (29, [0xbff0000000000000, 0]),
            (30, [0x3ff0000000000000, 0]),
        ]),
    ];
    for (name, g, expected) in cases {
        let bits: Vec<_> = g.points.iter().map(|&(id, p)| (id, p.map(f64::to_bits))).collect();
        assert_eq!(bits, expected, "{name}");
    }
}
