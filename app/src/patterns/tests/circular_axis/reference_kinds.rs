//! Pick the actual topology, save the feature and measure its rebuilt solid.
use super::*;
use solid_engine::Segment;

const BUSH: &str = include_str!("../../../../../docs/notes/2026-12-04/by-hand-9/parts/bushing-cp-axisY.solid");

#[derive(Clone, Copy, Debug)]
enum Geometry { Cylinder, Cone, Torus, Fillet, Ball, Rim, Arc, SlantedRim, Spline }

impl Geometry {
    fn fixture(self) -> (Document, ItemId, Option<f64>) {
        let mut d = Document::new();
        let (row, volume) = match self {
            Self::Cylinder | Self::Fillet | Self::Rim | Self::SlantedRim => {
                d = Document::from_json(BUSH).unwrap();
                d.delete_features(&[8]).unwrap();
                if matches!(self, Self::SlantedRim) { d.set_rotation(7, [29., 17., 0.]); }
                (7, Some(42229.9156))
            }
            Self::Cone => {
                let stock = d.add(ShapeKind::Cone);
                d.set_shape(stock, Shape::Cone { radius: 20., top_radius: 15., height: 10. });
                d.set_position(stock, [0.; 3]);
                let hole = d.hole(stock, 2., Some(2.), FacePick { point: [8., 5., 0.], normal: [0., 1., 0.] }).unwrap();
                (hole, Some(PI*(10./3.*(400.+300.+225.) - 12.)))
            }
            Self::Torus => {
                // A toroidal band on a turned flange: outside radius 20 + sqrt(4-y²),
                // bore radius 4, from y=-2 to +2. The six through drills are radius 1.
                let sk = d.add_sketch(Plane::Xy);
                d.sketch_add(sk, Outline::Path { start: [4., -2.], segments: vec![
                    Segment::Line { to: [20., -2.] }, Segment::Arc { through: [22., 0.], to: [20., 2.] },
                    Segment::Line { to: [4., 2.] }, Segment::Line { to: [4., -2.] },
                ] }).unwrap();
                let stock = d.revolve(sk, 360.).unwrap();
                let hole = d.hole(stock, 2., None, FacePick { point: [8., 2., 0.], normal: [0., 1., 0.] }).unwrap();
                (hole, Some(PI*(4.*(400.-16.) + 32./3. - 24.) + 80.*PI*PI))
            }
            Self::Ball => (d.add(ShapeKind::Sphere), None),
            Self::Arc => {
                let sk = d.add_sketch(Plane::Xy);
                d.sketch_add(sk, Outline::Path { start: [-20., 0.], segments: vec![
                    Segment::Line { to: [20., 0.] }, Segment::Arc { through: [0., 20.], to: [-20., 0.] }
                ] }).unwrap();
                (d.extrude(sk, 4.).unwrap(), Some(1600.*PI))
            }
            Self::Spline => {
                // Extrude an ellipse with rational quadratic B-spline boundaries.
                let mut step = include_str!("../../../../../crates/engine/tests/step_fixtures/cylinder-seam.step").to_owned();
                for (curve, frame, z, first) in [(14, 4, 0, 400), (9, 7, 3, 410)] {
                    let poles = [(2,0),(2,1),(0,1),(-2,1),(-2,0),(-2,-1),(0,-1),(2,-1)];
                    let mut ids = Vec::new();
                    let mut records = String::new();
                    for (i, (x,y)) in poles.into_iter().enumerate() {
                        ids.push(format!("#{}", first+i));
                        records.push_str(&format!("#{}=CARTESIAN_POINT('',({x}.,{y}.,{z}.));\n", first+i));
                    }
                    ids.push(ids[0].clone());
                    let w = 0.5_f64.sqrt();
                    let spline = format!("(BOUNDED_CURVE() B_SPLINE_CURVE(2,({}),.UNSPECIFIED.,.T.,.F.) B_SPLINE_CURVE_WITH_KNOTS((3,2,2,2,3),(0.,1.,2.,3.,4.),.UNSPECIFIED.) CURVE() GEOMETRIC_REPRESENTATION_ITEM() RATIONAL_B_SPLINE_CURVE((1.,{w},1.,{w},1.,{w},1.,{w},1.)) REPRESENTATION_ITEM(''))", ids.join(","));
                    step = step.replace(&format!("#{curve}=CIRCLE('',#{frame},2.);"), &format!("{records}#{curve}={spline};"));
                }
                step = step.replace("CYLINDRICAL_SURFACE('',#4,2.)", "SURFACE_OF_LINEAR_EXTRUSION('',#14,#17)");
                d = Document::from_step(&step).unwrap().0;
                (d.roots()[0].id, None)
            }
        };
        (d, row, volume)
    }
}

fn pick_kind(kind: Geometry, mesh: &Mesh, row: ItemId) -> PickedPart {
    match kind {
        Geometry::Cylinder | Geometry::Rim | Geometry::SlantedRim | Geometry::Arc => {
            round(mesh, row, !matches!(kind, Geometry::Cylinder), if matches!(kind, Geometry::Arc) { 40. } else { 24. })
        }
        Geometry::Spline => {
            let i = (0..mesh.edge_info.len()).find(|&i| mesh.straight_edge(i).is_none() && mesh.round_edge(i).is_none()).expect("noncircular spline edge");
            PickedPart { body: row, part: Part::Edge(i as u32), point: mesh.edge_info[i].middle, normal: [0.; 3] }
        }
        Geometry::Cone | Geometry::Torus | Geometry::Ball | Geometry::Fillet => {
            let owner = match kind { Geometry::Fillet => 3, Geometry::Torus => 2, _ => 1 };
            let i = (0..mesh.face_info.len()).find(|&i| mesh.face_owner(i) == Some(owner)
                && mesh.face_info[i].normal.is_none() && mesh.round_face(i).is_none()).expect("named curved face");
            PickedPart { body: row, part: Part::Face(i as u32), point: mesh.face_info[i].middle, normal: [0.; 3] }
        }
    }
}

#[test]
fn round_surfaces_and_trim_edges_only_supply_the_axis_they_have() {
    use self::Geometry::*;
    let mut bad = Vec::new();
    for kind in [Cylinder, Cone, Torus, Fillet, Ball, Rim, Arc, SlantedRim, Spline] {
        let result = std::panic::catch_unwind(|| {
            let (doc, row, expected) = kind.fixture();
            let mesh = exact(&doc, row);
            let hit = pick_kind(kind, &mesh, row);
            let (mut cx, mut app) = widget_tree_without_a_window();
            let bytes = doc.to_json();
            app.s.doc = doc;
            app.s.accept_body(row, Ok(mesh));
            app.pick_tree_row(&mut cx, row, false, false, false);
            app.command(&mut cx, Command::Pattern(PatternTool::Circular));
            assert!(app.s.circular_waiting());
            app.accept_pointer_part(&mut cx, hit, false);
            drain(&mut cx, &mut app);
            let message = app.ui.label(&cx, ids!(status)).text();
            if let Some(hand) = expected {
                let reopened = Document::from_json(&app.s.doc.to_json()).unwrap();
                let pattern = reopened.roots()[0];
                assert!(matches!(pattern.kind, Kind::Pattern { pattern: PatternKind::CircularPick { .. }, .. }), "{message}");
                let built = exact(&reopened, pattern.id);
                assert!((built.volume - hand).abs() < 0.001, "{kind:?}: {} vs {hand}", built.volume);
            } else {
                assert!(app.s.circular_waiting() && message.contains("straight edge"), "{message}");
                assert_eq!(app.s.doc.to_json(), bytes);
            }
        });
        if result.is_err() { bad.push(kind); }
    }
    assert!(bad.is_empty(), "failed geometry cells: {bad:?}");
}

#[test]
fn a_second_pattern_of_the_turned_bushing_keeps_both_first_drills() {
    let (mut doc, hole, _) = Geometry::SlantedRim.fixture();
    let seed = exact(&doc, hole);
    let bore = round(&seed, hole, false, 24.);
    let name = seed.pattern_axis_name(bore.mesh_hit()).unwrap();
    // Two drills 60° apart, then three pairs 120° apart, give the same bolt circle.
    let pair = doc.pattern_about_pick(hole, 60., 2, name.clone()).unwrap();
    let ring = doc.pattern_about_pick(pair, 360., 3, name).unwrap();
    let mesh = exact(&Document::from_json(&doc.to_json()).unwrap(), ring);
    assert!(mesh.left_out.is_empty(), "{:?}", mesh.left_out);
    assert!((mesh.volume - 42229.9156).abs() < 0.001, "{}", mesh.volume);
}

/// seedoff, condition 2: a Mirror or a Linear Pattern over a picked-axis pair on the turned
/// bushing gets its input placed (the pair is landed in the seed's frame and moved once). The
/// engine repeats it because the first tag under the placement is the chain's seed, Hole 7, as
/// the document names it; with the arm passing every placed input through, the outer row would
/// repeat nothing. Figures are `main`'s (bc746045), not by hand: the images of a slanted pair
/// do not all meet the bushing whole. The plain recipe of such a part is tagged (condition 3).
#[test]
fn a_repeat_of_a_picked_pair_on_the_turned_bushing_repeats_the_pair() {
    for (outer, figure) in [(0, 42255.8075), (1, 43232.6090)] {
        let (mut doc, hole, _) = Geometry::SlantedRim.fixture();
        let seed = exact(&doc, hole);
        let bore = round(&seed, hole, false, 24.);
        let name = seed.pattern_axis_name(bore.mesh_hit()).unwrap();
        let pair = doc.pattern_about_pick(hole, 60., 2, name).unwrap();
        let top = match outer {
            0 => doc.mirror_with_mode(pair, solid_model::Plane3::Yz, 0., true, false).unwrap(),
            _ => doc.pattern(pair, solid_model::PatternKind::Linear { axis: solid_model::Axis::Y, spacing: 1., count: 2 }).unwrap(),
        };
        assert_eq!(doc.feature_seed(pair), hole);
        assert!(matches!(doc.solid_of(top), Some(solid_engine::Solid::Tagged { .. })), "the plain recipe of a picked pattern has no tags");
        let mesh = exact(&Document::from_json(&doc.to_json()).unwrap(), top);
        let counts: Vec<_> = mesh.hole_counts.iter().map(|c| (c.owner, c.cut, c.of)).collect();
        assert!(counts.contains(&(pair, 2, 2)) && counts.contains(&(top, 4, 4)), "outer {outer}: {counts:?}");
        assert!((mesh.volume - figure).abs() < 1e-3, "outer {outer}: {} for {figure}", mesh.volume);
    }
}
