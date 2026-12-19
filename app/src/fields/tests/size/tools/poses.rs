//! N-371. Compare both partners by point ID, even when the typed one
//! overlaps the other one's old position.
use super::*;
mod construction;

#[derive(Clone, Copy, Debug)]
enum Change {
    Far,
    Narrow,
    Onto,
    Grow,
    Collapse,
}
use Change::*;
const CHANGES: [Change; 5] = [Far, Narrow, Onto, Grow, Collapse];

fn tuple(points: &[P2]) -> String {
    points.iter().map(|[x, y]| format!("{x},{y}")).collect::<Vec<_>>().join("; ")
}

impl Window {
    fn on_cylinder() -> Self {
        use solid_engine::{Engine, MeshEngine};
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let stock = app.s.doc.add(solid_model::ShapeKind::Cylinder);
        let mesh = MeshEngine::new().build(&app.s.doc.tagged_solid_of(stock).unwrap()).unwrap();
        let face = mesh.face_at([0., 20., 0.], [0., 1., 0.]).unwrap() as usize;
        let (name, grid, plane) = mesh.sketch_support(face).unwrap();
        let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
        let id = app.s.doc.add_sketch(plane);
        app.s.doc.attach_sketch(id, stock, name.clone(), grid, plane, (frame.position, frame.rotation)).unwrap();
        app.s.part_sketches.insert(id, crate::part_sketch::Support::on_face(&mesh, &name, frame).unwrap());
        app.s.set_input_rows(vec![id]);
        // The local mesh describes the face. Only the display worker
        // answers the entry request, at the end of a window dispatch.
        app.s.worker = Some(crate::replies::display_worker());
        app.s.gate = Some(crate::answer_gate::AnswerGate::holding_all());
        app.document_changed(&mut cx);
        assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Edit)));
        release_all(&mut app, &mut cx);
        app.handle_event(&mut cx, &Event::Signal);
        Self { cx, app, id }
    }

    fn edit(
        &mut self,
        name: &str,
        field: Entry,
        text: &str,
        refuse: Option<&str>,
        check: impl Fn(&solid_model::Sketch),
    ) {
        let case = Case::new(field, Free);
        let key = case.key();
        let original = self.app.s.doc.to_json();
        let prior = Document::from_json(&original).unwrap();
        let old = self.app.ui.text_input(&self.cx, &[key]).text();
        let mut saved = None;
        for attempt in 1..=3 {
            let revision = self.app.s.doc.revision();
            self.enter(key, text);
            let file = self.app.s.doc.to_json();
            let doc = Document::from_json(&file).unwrap();
            let s = features::sketch(&doc, self.id).unwrap();
            let bar = self.status();
            let panel = self.app.ui.text_input(&self.cx, &[key]).text();
            eprintln!("pose {name} {attempt} {old} -> {text} got {panel} {bar} {:?}", s.points);
            if let Some(reason) = refuse {
                assert!(file == original, "{name} changed the file");
                assert_eq!(revision, self.app.s.doc.revision());
                assert_eq!(panel, old);
                assert!(bar.contains("stay") && bar.contains(&old) && bar.contains(reason), "{bar}");
                continue;
            }
            assert_eq!(panel, text, "{bar}");
            assert!(!bar.contains("stay"), "{bar}");
            // Only the driver cases change an existing dimension.
            let holds = if name.starts_with("driver-") { case } else { Case::new(Corners, Free) };
            holds.check_holds(&prior, &doc, self.id);
            for &(edge, _) in &s.curves {
                assert_eq!(s.sketch_pattern(edge), features::sketch(&prior, self.id).unwrap().sketch_pattern(edge));
            }
            check(s);
            if let Some(first) = &saved {
                assert_eq!(&file, first);
                assert_eq!(revision, self.app.s.doc.revision());
            } else {
                assert_ne!(file, original);
                saved = Some(file);
            }
        }
        if refuse.is_none() {
            assert!(self.app.s.doc.undo());
            assert_eq!(self.app.s.doc.to_json(), original);
        }
    }
    fn offset(&mut self, shape: Shape, distance: i32, seed: bool) {
        self.prepare(shape, None, true);
        self.pick(&[[30., 10.], [50., 20.], [30., 30.], [10., 20.]]);
        self.size(&distance.to_string());
        self.command(SketchCommand::Copy(CopyTool::Offset));
        self.pick(&[[30., if seed { 10. } else { 10. - distance as f64 }]]);
        let s = features::sketch(&self.app.s.doc, self.id).unwrap();
        assert_eq!(s.outlines.len(), 2);
        assert_eq!(s.constraints.iter().filter(|(_, c)| matches!(c, Constraint::DistanceToLine(..))).count(), 4);
    }
}

fn group(cases: Cases) {
    let count = cases.len();
    let mut failed = vec![];
    for (name, run) in cases {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&name))).is_err() {
            failed.push(name);
        }
    }
    eprintln!("poses {count} cases, {} failed {failed:?}", failed.len());
    assert!(failed.is_empty(), "{failed:?}");
}

fn check_points(s: &solid_model::Sketch, expected: &[P2]) {
    assert_eq!(s.points.len(), expected.len());
    for (i, &p) in expected.iter().enumerate() {
        assert_eq!(s.points[i].0, i as u32 + 1);
        at(s.points[i].1, p);
    }
}

fn offset_case(name: &str, seed: bool, field: Entry, change: Change, extra: Witness) {
    // The selected loop is outer in both collapse cases.
    let inset = seed && matches!(change, Collapse);
    let d = if inset { -5. } else { 5. };
    let mut w = if matches!(extra, Witness::Rim) { Window::on_cylinder() } else { Window::new() };
    let shape = if field == Corners { Shape::Line } else { Shape::Rectangle };
    w.offset(shape, d as i32, seed);
    extra.attach(&mut w, field);
    w.pick(&[[38., if seed { 10. } else { 10. - d }]]);
    let mut bounds = [10., 10., 50., 30.];
    // These three requests would translate a separate centreline with the
    // bottom edge. The held fallback must leave that construction alone.
    let refused = match (extra, field, change) {
        (Witness::Axis, Corners, Onto) | (Witness::Axis, RectV, Far) => Some("The sketch cannot take that shape."),
        (_, _, Collapse) => Some("Offset"),
        _ => None,
    };
    let text = match field {
        Corners => {
            bounds = match (seed, change) {
                (_, Far) => [40., 10., 80., 30.],
                (true, Narrow) => [16., 10., 44., 30.],
                (false, Narrow) => [16., 10., 44., 30.],
                // With the top measured to the fixed rim, match just the two U limits.
                (true, Onto) if matches!(extra, Witness::Rim) => [5., 10., 55., 30.],
                (false, Onto) if matches!(extra, Witness::Rim) => [15., 10., 45., 30.],
                (true, Onto) => [5., 5., 55., 35.],
                (false, Onto) => [15., 15., 45., 25.],
                (true, Grow) => [0., 10., 60., 30.],
                (false, Grow) => [0., 10., 60., 30.],
                (true, Collapse) => [26., 10., 34., 30.],
                (false, Collapse) => [31., 10., 29., 30.],
            };
            let [l, b, r, t] = bounds;
            let gap = if seed { 0. } else { d };
            tuple(&corners(l - gap, b - gap, r + gap, t + gap))
        }
        Width | Height => {
            let a = usize::from(field == Height);
            let size = match change {
                Far => [80., 60.][a],
                Narrow => [24., 6.][a],
                Onto => [50., 30.][a],
                Grow => [60., 40.][a],
                Collapse => 8.,
            };
            bounds[a] = [30., 20.][a] - size / 2.;
            bounds[a + 2] = bounds[a] + size;
            size.to_string()
        }
        RectU | RectV => {
            let a = usize::from(field == RectV);
            bounds[a] += 30.;
            bounds[a + 2] += 30.;
            [60, 50][a].to_string()
        }
        PointU | PointV => {
            let a = usize::from(field == PointV);
            let gap = if seed { 0. } else { d };
            if matches!(change, Collapse) {
                // Without an anchored far corner the whole pair can translate.
                w.pick(&[[50. + gap, 30. + gap]]);
                w.command(SketchCommand::Constrain(dimensions::Command::Fix));
            }
            w.pick(&[[10. - gap, 10. - gap]]);
            let new = match change {
                Far => -20.,
                Narrow => [24., 18.][a],
                Onto => {
                    if seed {
                        5.
                    } else {
                        15.
                    }
                }
                Grow => 2.,
                Collapse => [42., 22.][a] + if seed { 0. } else { 10. },
            };
            bounds[a] = new;
            (new - gap).to_string()
        }
        _ => unreachable!(),
    };
    let [l, b, r, t] = bounds;
    let mut expected = corners(l, b, r, t);
    expected.extend(corners(l - d, b - d, r + d, t + d));
    w.edit(name, field, &text, refused, |s| {
        for (i, p) in expected.iter().enumerate() {
            at(s.points[i].1, *p);
        }
        extra.check(s, b);
    });
}

const WITNESSES: [Witness; 7] =
    [Witness::Sides, Witness::Angles, Witness::Round, Witness::Contact, Witness::Axis, Witness::Rim, Witness::Fillet];

type Cases = Vec<(String, Box<dyn Fn(&str)>)>;
#[test]
fn straight_offset_both_ways() {
    let mut cases: Cases = vec![];
    for seed in [true, false] {
        for field in [Corners, Width, Height, RectU, RectV, PointU, PointV] {
            // The straight copy exposes Corners, never Width or Height.
            if !seed && !matches!(field, Corners | PointU | PointV) {
                continue;
            }
            for change in CHANGES {
                if matches!(field, RectU | RectV) && !matches!(change, Far) {
                    continue;
                }
                for extra in WITNESSES {
                    cases.push((
                        format!("{extra:?}-{field:?}-{seed}-{change:?}"),
                        Box::new(move |name| offset_case(name, seed, field, change, extra)),
                    ));
                }
            }
        }
    }
    assert_eq!(cases.len(), 294);
    group(cases)
}

#[test]
fn offset_diameters() {
    let mut cases: Cases = vec![];
    for seed in [true, false] {
        for (change, d) in [(Far, 70), (Narrow, 16), (Onto, if seed { 30 } else { 20 }), (Grow, 40), (Collapse, 8)] {
            let inward = seed && matches!(change, Collapse);
            cases.push((
                format!("Diameter-{seed}-{change:?}"),
                Box::new(move |name| {
                    let mut w = Window::new();
                    if inward {
                        w.prepare(Shape::Circle, None, true);
                        w.size("-5");
                        w.command(SketchCommand::Copy(CopyTool::Offset));
                        w.pick(&[[40., 20.]]);
                    } else {
                        w.prepare(Shape::Circle, Some(CopyTool::Offset), seed);
                    }
                    let r = d as f64 / 2. - if seed { 0. } else { 5. };
                    w.edit(name, Diameter, &d.to_string(), matches!(change, Collapse).then_some("Offset"), |s| {
                        check_points(s, &[[30., 20.]]);
                        for ((_, c), wanted) in s.curves.iter().zip([r, r + 5.]) {
                            let Curve::Circle { radius, .. } = c else { panic!() };
                            close(*radius, wanted);
                        }
                    })
                }),
            ));
        }
    }
    group(cases)
}

#[test]
fn topology_keeps_the_recipe() {
    let mut cases: Cases = vec![];
    for tool in [CopyTool::Row, CopyTool::Ring, CopyTool::Mirror, CopyTool::Offset] {
        for seed in [true, false] {
            for add in [true, false] {
                cases.push((
                    format!("topology-{tool:?}-{seed}-{add}"),
                    Box::new(move |name| {
                        let mut w = Window::new();
                        w.prepare(Shape::Line, Some(tool), seed);
                        let mut path = if !seed && tool == CopyTool::Offset {
                            corners(5., 5., 55., 35.)
                        } else {
                            corners(10., 10., 50., 30.)
                        };
                        if add {
                            path.insert(3, [30., if tool == CopyTool::Offset { 40. } else { 35. }]);
                        } else {
                            path.remove(2);
                        }
                        if !seed {
                            for p in &mut path {
                                let [x, y] = *p;
                                *p = match tool {
                                    CopyTool::Mirror => [-x, y],
                                    CopyTool::Row => [x, y + 45.],
                                    CopyTool::Ring => [-x, -y],
                                    CopyTool::Offset => *p,
                                };
                            }
                        }
                        w.edit(name, Corners, &tuple(&path), Some("would remove or change a constraint"), |_| {});
                    }),
                ));
            }
        }
    }
    assert_eq!(cases.len(), 16);
    group(cases)
}

#[test]
fn rounded_corners_use_the_former_solve() {
    let mut cases: Cases = vec![];
    cases.push((
        "triangle".into(),
        Box::new(|name| {
            let mut w = Window::new();
            w.draw(SketchTool::Line, &[[0., 0.], [40., 0.], [20., 34.]]);
            let effect = w.app.s.editor.as_mut().unwrap().drawing.close();
            w.app.drawing_effect(&mut w.cx, effect);
            for pair in [[[20., 0.], [30., 17.]], [[29.725, 17.1588], [9.725, 17.1588]]] {
                w.pick(&pair);
                w.command(SketchCommand::Constrain(dimensions::Command::Equal));
            }
            w.pick(&[[20., 0.]]);
            w.edit(name, Corners, "0,0; 60,0; 30,51.961524", None, |s| {
                check_points(s, &[[0., 0.], [60., 0.], [30., 51.961524], [0., 0.]]);
                assert_eq!(s.constraints.iter().filter(|(_, c)| matches!(c, Constraint::Equal(..))).count(), 2);
            });
        }),
    ));
    cases.push(("slanted-slot".into(),Box::new(|name|{
        let mut w=Window::new();
        w.draw(SketchTool::Slot,&[[10.,10.],[45.,30.],[42.,35.]]);
        w.pick(&[[30.392308,14.938462]]);
        w.edit(name,Corners,"22.892308,4.938462; 57.892308,24.938462; 60.061538,32.892308 ~ 52.107692,35.061538; 17.107692,15.061538; 14.938462,7.107692 ~ 22.892308,4.938462",None,|s|{
            check_points(s,&[[22.892308,4.938462],[57.892308,24.938462],[52.107692,35.061538],[17.107692,15.061538],[55.,30.],[20.,10.]]);
        });
    })));
    group(cases)
}

#[derive(Clone, Copy, Debug)]
enum Witness {
    Sides,
    Angles,
    Round,
    Contact,
    Axis,
    Rim,
    Fillet,
}

impl Witness {
    fn attach(self, w: &mut Window, field: Entry) {
        use dimensions::Command::*;
        match self {
            Self::Sides => (),
            Self::Rim => {
                let pick = if matches!(field, Height | PointV | RectV) { [50., 20.] } else { [30., 30.] };
                w.pick(&[pick]);
                let rim = w.app.s.part_sketches[&w.id].edges.iter().find(|e| e.boundary).unwrap().clone();
                w.app.s.editor.as_mut().unwrap().source_picks = vec![rim];
                w.command(SketchCommand::Constrain(Dimension));
            }
            Self::Fillet => {
                // The top left of this second rectangle follows the extension of the first side.
                w.draw(SketchTool::Rectangle, &[[60., -10.], [100., 10.]]);
                w.pick(&[[60., 10.], [38., 10.]]);
                w.command(SketchCommand::Constrain(Coincident));
                w.pick(&[[100., 10.]]);
                w.size("5");
                w.command(SketchCommand::Fillet);
                for side in [[80., -10.], [60., 0.]] {
                    w.pick(&[side]);
                    w.command(SketchCommand::Constrain(Dimension));
                }
            }
            Self::Angles => {
                for edge in [2, 4] {
                    let s = features::sketch(&w.app.s.doc, w.id).unwrap();
                    let key = s.constraints.iter().find(|(_, c)| *c == Constraint::Vertical(edge)).unwrap().0;
                    w.app.s.select_sketch(Some(Pick::Label(key)), false);
                    w.app.drawing_effect(&mut w.cx, Effect::Delete);
                }
                w.pick(&[[30., 10.], [50., 20.]]);
                w.command(SketchCommand::Constrain(Perpendicular));
                w.pick(&[[30., 10.], [10., 20.]]);
                w.command(SketchCommand::Constrain(Dimension));
            }
            Self::Round | Self::Contact => {
                w.draw(SketchTool::Circle, &[[30., 7.], [33., 7.]]);
                w.pick(&[[33., 7.]]);
                w.command(SketchCommand::Constrain(Dimension));
                if matches!(self, Self::Contact) {
                    w.draw(SketchTool::Point, &[[30., 10.]]);
                    w.pick(&[[30., 10.], [33., 7.], [38., 10.]]);
                } else {
                    w.pick(&[[33., 7.], [38., 10.]]);
                }
                w.command(SketchCommand::Constrain(Tangent));
            }
            Self::Axis => {
                w.draw(SketchTool::Centreline, &[[4., 3.], [56., 3.]]);
                w.command(SketchCommand::Tool(SketchTool::Dimension));
                for pick in [Pick::Point(1), Pick::Curve(9)] {
                    w.app.s.dimension_click(Some(pick), None, None, false);
                }
                w.app.s.dimension_click(None, Some(([20., -4.], 0.1)), None, false);
            }
        }
        self.check(features::sketch(&w.app.s.doc, w.id).unwrap(), 10.);
    }
    fn check(self, s: &solid_model::Sketch, bottom: f64) {
        let has = |pred: fn(Constraint) -> bool| s.constraints.iter().any(|&(_, c)| pred(c));
        match self {
            Self::Sides => assert!(s.points.len() >= 8),
            Self::Rim => assert!(has(|c| matches!(c, Constraint::DistanceToRound(..))), "{:?}", s.constraints),
            Self::Fillet => {
                assert!(
                    has(|c| matches!(c, Constraint::FilletCorner(..))) && has(|c| matches!(c, Constraint::PointOn(..))),
                    "{:?}",
                    s.constraints
                );
                let x = s.points[8].1[0];
                at(s.points[10].1, [x + 40., bottom]);
                at(s.points[12].1, [x + 35., bottom - 5.]);
                at(s.points[13].1, [x + 40., bottom - 5.]);
                at(s.points[14].1, [x + 35., bottom]);
            }
            Self::Angles => {
                assert!(
                    has(|c| matches!(c, Constraint::Perpendicular(..))) && has(|c| matches!(c, Constraint::Angle(..))),
                    "{:?}",
                    s.constraints
                );
            }
            Self::Round | Self::Contact => {
                if matches!(self, Self::Round) {
                    assert!(has(|c| matches!(c, Constraint::Tangent(..))), "{:?}", s.constraints);
                } else {
                    assert!(has(|c| matches!(c, Constraint::TangentAt(..))), "{:?}", s.constraints);
                }
                close(s.points[8].1[1], bottom - 3.);
            }
            Self::Axis => {
                assert!(has(|c| matches!(c, Constraint::DiameterToLine(..))), "{:?}", s.constraints);
                for &(_, p) in &s.points[8..10] {
                    close(p[1], bottom - 7.);
                }
            }
        }
    }
}

// Distance to a fixed line has two mathematical sides but no follower.
// Moving the selected point to the opposite side is the user's choice.
#[test]
fn crossing_a_fixed_axis_is_allowed() {
    let mut w = Window::new();
    w.prepare(Shape::Line, None, true);
    w.draw(SketchTool::Centreline, &[[0., 5.], [0., 35.]]);
    for p in [[0., 5.], [0., 35.]] {
        w.pick(&[p]);
        w.command(SketchCommand::Constrain(dimensions::Command::Fix));
    }
    w.pick(&[[10., 10.], [0., 17.]]);
    w.command(SketchCommand::Constrain(dimensions::Command::Dimension));
    let s = features::sketch(&w.app.s.doc, w.id).unwrap();
    assert!(s.constraints.iter().any(|(_, c)| matches!(c, Constraint::DistanceToLine(..))), "{:?}", s.constraints);
    w.pick(&[[10., 20.]]);
    w.edit("fixed-axis", Corners, "-10,10; 30,10; 30,30; -10,30", None, |s| at(s.points[0].1, [-10., 10.]));
}

#[test]
fn size_with_a_length_driver_keeps_the_offset() {
    let mut cases: Cases = vec![];
    for (field, side, value) in [(Width, [30., 10.], "60"), (Height, [50., 20.], "40")] {
        cases.push((
            format!("driver-{field:?}"),
            Box::new(move |name| {
                let mut w = Window::new();
                w.offset(Shape::Rectangle, 5, true);
                w.pick(&[side]);
                w.command(SketchCommand::Constrain(dimensions::Command::Dimension));
                w.pick(&[side]);
                w.edit(name, field, value, None, |s| {
                    let (l, b, r, t) = if field == Width { (10., 10., 70., 30.) } else { (10., 10., 50., 50.) };
                    close(r - l, if field == Width { 60. } else { 40. });
                    close(t - b, if field == Height { 40. } else { 20. });
                    let mut expected = corners(l, b, r, t);
                    expected.extend(corners(l - 5., b - 5., r + 5., t + 5.));
                    check_points(s, &expected);
                });
            }),
        ));
    }
    group(cases)
}

#[test]
fn rounded_fillet_keeps_the_sharp_corner_on_extension() {
    let mut cases: Cases = vec![];
    for (label, l, r) in [("far", 40., 80.), ("grow", 0., 60.), ("narrow", 22., 38.), ("short", 28., 32.)] {
        cases.push((
            format!("fillet-{label}"),
            Box::new(move |name| {
                let mut w = Window::new();
                w.prepare(Shape::Fillet, None, true);
                let text = format!("{l},10; {r},10; {r},25; {:.6},28.535534 ~ {},30; {l},30", r - 1.464466, r - 5.);
                w.edit(name, Corners, &text, (label == "short").then_some(""), |s| {
                    let mut ps = corners(l, 10., r, 30.);
                    ps.extend([[r - 5., 25.], [r, 25.], [r - 5., 30.]]);
                    check_points(s, &ps);
                });
            }),
        ));
    }
    group(cases);
}

#[test]
fn tangent_round_follows_a_diameter_on_either_rim() {
    let mut cases: Cases = vec![];
    for seed in [true, false] {
        for touch in [false, true] {
            for (change, d) in [(Far, 70), (Narrow, 16), (Onto, if seed { 30 } else { 20 }), (Grow, 40), (Collapse, 8)]
            {
                let inward = seed && matches!(change, Collapse);
                cases.push((
                    format!("rim-{touch}-{seed}-{change:?}"),
                    Box::new(move |name| {
                        let mut w = Window::new();
                        w.prepare(Shape::Circle, None, true);
                        w.size(if inward { "-5" } else { "5" });
                        w.command(SketchCommand::Copy(CopyTool::Offset));
                        w.draw(SketchTool::Circle, &[[44., 20.], [44., 24.]]);
                        w.pick(&[[44., 24.]]);
                        w.command(SketchCommand::Constrain(dimensions::Command::Dimension));
                        if touch {
                            w.draw(SketchTool::Point, &[[40., 20.]]);
                            w.pick(&[[40., 20.], [30., 30.], [44., 24.]]);
                        } else {
                            w.pick(&[[30., 30.], [44., 24.]]);
                        }
                        w.command(SketchCommand::Constrain(dimensions::Command::Tangent));
                        let sk = features::sketch(&w.app.s.doc, w.id).unwrap();
                        assert!(
                            sk.constraints.iter().any(|(_, c)| if touch {
                                matches!(c, Constraint::TangentAt(..))
                            } else {
                                matches!(c, Constraint::Tangent(..))
                            }),
                            "{:?}",
                            sk.constraints
                        );
                        w.pick(&[[30., if seed { 30. } else { 35. }]]);
                        w.edit(name, Diameter, &d.to_string(), matches!(change, Collapse).then_some("Offset"), |s| {
                            let r = d as f64 / 2. - if seed { 0. } else { 5. };
                            at(s.points[0].1, [30., 20.]);
                            let [x, y] = s.points[1].1;
                            close((x - 30.).hypot(y - 20.), r + 4.);
                            for ((_, c), want) in s.curves.iter().zip([r, r + 5., 4.]) {
                                let Curve::Circle { radius, .. } = c else { panic!() };
                                close(*radius, want);
                            }
                        })
                    }),
                ));
            }
        }
    }
    group(cases)
}

// A diameter has no straight sides of its own. Let the bottom line of
// the same offset pair follow the circle by tangency. This exercises the
// same relation list when the driving field is on a round.
#[test]
fn a_straight_offset_follows_either_tangent_rim() {
    let mut cases: Cases = vec![];
    for seed in [true, false] {
        for (change, d) in [(Far, 70), (Narrow, 16), (Onto, if seed { 30 } else { 20 }), (Grow, 40), (Collapse, 8)] {
            for extra in WITNESSES {
                cases.push((format!("circle-{extra:?}-{seed}-{change:?}"),Box::new(move|name|{
                    let mut w=if matches!(extra,Witness::Rim){Window::on_cylinder()}else{Window::new()};
                    w.offset(Shape::Rectangle,5,true);
                    extra.attach(&mut w,Diameter);
                    let inward=seed && matches!(change,Collapse);
                    w.draw(SketchTool::Circle,&[[30.,20.],[40.,20.]]);
                    w.pick(&[[40.,20.]]);
                    w.size(if inward{"-5"}else{"5"});
                    w.command(SketchCommand::Copy(CopyTool::Offset));
                    if matches!(extra,Witness::Contact){
                        w.pick(&[[30.,10.],[40.,20.],[38.,10.]]);
                    }else{w.pick(&[[40.,20.],[38.,10.]]);}
                    w.command(SketchCommand::Constrain(dimensions::Command::Tangent));
                    let s=features::sketch(&w.app.s.doc,w.id).unwrap();
                    let circle=s.curves[s.curves.len()-2].0;
                    assert!(s.constraints.iter().any(|&(_,c)|matches!(c,Constraint::Tangent(a,b)|Constraint::TangentAt(a,b,_) if a==circle||b==circle)),"{:?}",s.constraints);
                    w.pick(&[[if seed{40.}else{45.},20.]]);
                    w.edit(name,Diameter,&d.to_string(),matches!(change,Collapse).then_some("Offset"),|s|{
                        let r=d as f64/2.-if seed{0.}else{5.};
                        let bottom=20.-r;
                        let mut expected=corners(10.,bottom,50.,30.);
                        expected.extend(corners(5.,bottom-5.,55.,35.));
                        for (i,p) in expected.iter().enumerate(){at(s.points[i].1,*p);}
                        for ((_,c),want) in s.curves.iter().rev().zip([r+5.,r]) {
                            let Curve::Circle{center,radius}=c else{panic!()};
                            close(*radius,want);
                            at(s.points.iter().find(|row|row.0==*center).unwrap().1,[30.,20.]);
                        }
                        extra.check(s,bottom);
                    });
                })));
            }
        }
    }
    assert_eq!(cases.len(), 70);
    group(cases);
}

#[test]
fn the_rim_window_is_editing_the_checked_cylinder_before_its_first_click() {
    let w = Window::on_cylinder();
    let s = &w.app.s;
    assert_eq!(s.editor.as_ref().map(|e| e.id), Some(w.id), "{}", w.app.status_text());
    assert!(s.entry.is_none() && s.nested_builds.finalized.contains(&w.id));
    assert!(s.part_sketches.contains_key(&w.id) && s.unchecked_editor().is_none());
    assert!(w.app.ui.view(&w.cx, ids!(sketch_bar)).visible());
}
