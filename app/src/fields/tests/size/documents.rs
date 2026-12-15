//! Isolate individual holds in the original 216 cases. See tools.rs for the
//! drawing and copy commands, including both ends of whole-loop links.
use super::*;
use crate::part_sketch::Support;
use solid_engine::{Engine, MeshEngine, Plane, ProjectedCurve};
use solid_model::{DrawRelation as Draw, LooseCurve, SketchPoint::At};

impl Case {
    pub(super) fn open(self) -> (Cx, App, ItemId) {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let mut doc = Document::new();
        let (id, mut support) = if matches!(self.hold, Converted | On | Along) {
            let base = doc.add_sketch(Plane::Xz);
            doc.sketch_add(base, Outline::Rect { center: [50., 30.], size: [100., 60.] }).unwrap();
            let stock = doc.extrude(base, 20.).unwrap();
            let body = MeshEngine::new().build(&doc.tagged_solid_of(stock).unwrap()).unwrap();
            let face = body.face_at([50., 20., -30.], [0., 1., 0.]).unwrap() as usize;
            let (name, grid, plane) = body.sketch_support(face).unwrap();
            let frame = body.resolve_sketch_plane(&name, &grid, plane).unwrap();
            let support = Support::on_face(&body, &name, frame).unwrap();
            let id = doc.add_sketch(plane);
            doc.attach_sketch(id, stock, name, grid, plane, (frame.position, frame.rotation)).unwrap();
            (id, Some(support))
        } else {
            (doc.add_sketch(Plane::Xz), None)
        };
        if self.slot() {
            doc.sketch_slot_with(
                id,
                [0., 0.],
                [40., 0.],
                12.,
                true,
                &[Draw::Horizontal(0), Draw::Horizontal(2), Draw::Origin(0), Draw::Diameter(1, 12.)],
            )
            .unwrap();
        } else {
            self.seed(&mut doc, id, support.as_ref());
        }
        // One side deliberately isolates the two spacing controls from
        // closed-loop edits. It cannot exercise Corners on a copy.
        if self.row() {
            doc.create_sketch_pattern(
                id,
                &[self.side()],
                SketchPatternLayout::Row { direction: SketchRowDirection::X, count: [2, 2], spacing: [65., 55.] },
            )
            .unwrap();
        }
        app.s.doc = Document::from_json(&doc.to_json()).unwrap();
        if let Some(mut part) = support.take() {
            let sketch = features::sketch(&app.s.doc, id).unwrap();
            part.remember(sketch, &app.s.doc.item(id).unwrap().pick_names, Some(&sketch.geometry().into()), false);
            app.s.part_sketches.insert(id, part);
        }
        app.s.set_input_rows(vec![id]);
        // A sketch that follows the part's edges shows its sizes once those edges are checked
        // (editwait1, N-323 law 3): the display worker answers, before Edit Sketch and after it.
        let checked = self.part();
        if checked {
            app.s.worker = Some(crate::replies::display_worker());
            app.s.gate = Some(crate::answer_gate::AnswerGate::holding_all());
            app.document_changed(&mut cx);
            release_all(&mut app, &mut cx);
        }
        assert!(app.command(&mut cx, Command::Sketch(SketchCommand::Edit)));
        if checked {
            release_all(&mut app, &mut cx);
            assert!(app.s.unchecked_editor().is_none(), "{self:?}: the edges are checked");
        }
        let pick =
            if matches!(self.field, PointU | PointV) { Pick::Point(self.first()) } else { Pick::Curve(self.side()) };
        app.s.select_sketch(Some(pick), false);
        app.document_changed(&mut cx);
        (cx, app, id)
    }

    fn seed(self, doc: &mut Document, id: ItemId, support: Option<&Support>) {
        let [x, y] = self.start();
        let h = self.height();
        let rect = Outline::Rect { center: [x + 20., y + h / 2.], size: [40., h] };
        if let Point1 { corner, fixed } = self.hold {
            // Drag Point 1 across neither, one or both axes of Point 3.
            // All four end at the same bounds, with different corner IDs.
            let (center, target) = match corner {
                BottomLeft => ([30., 20.], [10., 10.]),
                BottomRight => ([-10., 20.], [50., 10.]),
                TopLeft => ([30., 0.], [10., 30.]),
                TopRight => ([-10., 0.], [50., 30.]),
            };
            doc.sketch_add(id, Outline::Rect { center, size: [40., 20.] }).unwrap();
            doc.sketch_move_point(id, 1, target).unwrap();
            // A real dimension to preserve, perpendicular to the field so
            // Width and Height still go through the outline editor.
            let length = if self.vertical() { Constraint::Length(1, 40.) } else { Constraint::Length(2, 20.) };
            doc.sketch_constrain(id, length).unwrap();
            if fixed {
                doc.sketch_constrain(id, Constraint::Fix(1)).unwrap();
            }
            return;
        }
        if self.hold == Drawn {
            doc.sketch_add_with(id, rect, &[Draw::Origin(0), Draw::Length(0, 40.), Draw::Length(1, 20.)]).unwrap();
            return;
        }
        if self.hold == Centre {
            doc.sketch_centre_rectangle(id, [0., 0.], [40., 20.], None, true, &[]).unwrap();
            return;
        }
        // Convert before drawing so its endpoint is distinct from the
        // rectangle corner. Converting afterwards shares an existing vertex.
        let part_line = support.map(|part| {
            let axis = usize::from(y == 0.);
            let edge = part
                .edges
                .iter()
                .find(|edge| {
                    edge.boundary
                        && matches!(edge.curve,
                Some(ProjectedCurve::Line {a,b}) if a[axis].abs()<1e-8 && b[axis].abs()<1e-8)
                })
                .unwrap();
            doc.convert_edges(id, std::slice::from_ref(edge), self.hold != Converted).unwrap()[0]
        });
        let inferred = match self.hold {
            Origin | LooseOrigin | Full => vec![Draw::Origin(0)],
            _ => vec![],
        };
        if self.circle() {
            doc.sketch_add_with(id, Outline::Circle { center: [x, y], radius: 10. }, &inferred).unwrap();
        } else {
            // Only straight sides here so directions can be removed one by
            // one. The tool grid also covers arc centres and fillet corners.
            if self.field == Corners {
                let path = Outline::Path {
                    start: [x, y],
                    segments: [[x + 40., y], [x + 40., y + h], [x, y + h]]
                        .map(|to| solid_engine::Segment::Line { to })
                        .to_vec(),
                };
                let mut relations = vec![];
                if self.hold != Free {
                    relations.extend([Draw::Horizontal(0), Draw::Vertical(1), Draw::Horizontal(2), Draw::Vertical(3)]);
                }
                relations.extend(inferred);
                doc.sketch_add_with(id, path, &relations).unwrap();
            } else {
                doc.sketch_add_with(id, rect, &inferred).unwrap();
            }
            if matches!(self.hold, Horizontal | Vertical | Loose | LooseOrigin) {
                for k in 1..=4 {
                    if (self.hold, k) != (Horizontal, 1) && (self.hold, k) != (Vertical, 2) {
                        assert!(doc.sketch_unconstrain(id, k));
                    }
                }
            }
        }
        let constraints = match self.hold {
            Held => {
                let p = doc.sketch_add_point(id, [x, y], &[Draw::Fix(0)]).unwrap();
                vec![Constraint::Coincident(1, p)]
            }
            Converted => {
                let s = features::sketch(doc, id).unwrap();
                let origin = [1, 2].into_iter().find(|&p| dimensions::lookup(&s.points, p) == Some([0., 0.])).unwrap();
                vec![Constraint::Coincident(3, origin)]
            }
            On | Along => vec![Constraint::PointOn(3, part_line.unwrap())],
            Own | Full if self.circle() => vec![Constraint::Diameter(1, 20.)],
            Full => vec![Constraint::Length(1, 40.), Constraint::Length(2, 20.)],
            Own | Opposite => vec![Constraint::Length(
                self.side() + if self.hold == Own { 0 } else { 2 },
                if self.vertical() { 20. } else { 40. },
            )],
            Span => {
                vec![if self.vertical() { Constraint::Distance(1, 4, 20.) } else { Constraint::Distance(1, 2, 40.) }]
            }
            Radius => vec![Constraint::Radius(1, 10.)],
            Rim => {
                let at = if self.vertical() { [10., 0.] } else { [0., 10.] };
                let p = doc.sketch_add_point(id, at, &[Draw::Fix(0)]).unwrap();
                vec![Constraint::PointOn(p, 1)]
            }
            Equal => {
                if self.circle() {
                    doc.sketch_add(id, Outline::Circle { center: [50., 10.], radius: 10. }).unwrap();
                }
                vec![Constraint::Equal(1, 2)]
            }
            // One Symmetric pair about a fixed line. Sketch Mirror instead
            // adds a second loop and links all its points (tools.rs).
            Mirror => {
                let v = self.vertical();
                if self.circle() {
                    doc.sketch_add(
                        id,
                        Outline::Circle { center: if v { [10., 50.] } else { [50., 10.] }, radius: 10. },
                    )
                    .unwrap();
                }
                let mid = if v && !self.circle() { 20. } else { 30. };
                let [a, b] = if v { [[10., mid], [50., mid]] } else { [[mid, 10.], [mid, 30.]] };
                let line = doc
                    .sketch_add_curve_with(id, LooseCurve::Line { a: At(a), b: At(b) }, &[Draw::Fix(0), Draw::Fix(1)])
                    .unwrap();
                vec![Constraint::Symmetric(1, if v && !self.circle() { 4 } else { 2 }, line)]
            }
            _ => vec![],
        };
        if !constraints.is_empty() {
            doc.sketch_constrain_many(id, &constraints).unwrap();
        }
    }
}
