//! Construction plane commands and their scene representation.
use super::*;
use solid_engine::{PickName, SketchFrame};
use solid_model::{PlaneFace, PlaneSupport, ReferencePlane};
use solid_viewport::{
    math::{apply, dot, sub},
    LabelLook, Part, SceneLabel, SceneSketch, SketchLook,
};

struct Captured {
    support: PlaneFace,
    name: PickName,
    frame: SketchFrame,
}

pub(super) struct PendingPlane {
    revision: u64,
    intent: u64,
    replace: Option<ItemId>,
    ready: std::sync::mpsc::Receiver<Result<Vec<Captured>, String>>,
    /// What was selected before Plane's click: put back if the faces are refused.
    before: Option<crate::visit::PickState>,
}

fn plane_name(plane: Plane) -> &'static str {
    match plane {
        Plane::Xy => "Front",
        Plane::Xz => "Top",
        Plane::Yz => "Right",
    }
}

pub(super) fn params(plane: &ReferencePlane) -> Vec<(&'static str, String)> {
    let origin = match plane.support {
        PlaneSupport::Base(base) => plane_name(base),
        PlaneSupport::Face(_) => "Picked face",
        PlaneSupport::Midway(_) => "Midway between faces",
    };
    vec![
        ("From", origin.into()),
        ("Distance", show_number(plane.offset)),
    ]
}

pub(super) fn edit(doc: &mut Document, id: ItemId, index: usize, text: &str) -> String {
    let Some(plane) = doc.item(id).and_then(solid_model::Item::reference_plane) else {
        return "Select a plane".into();
    };
    if index == 0 {
        let PlaneSupport::Base(_) = plane.support else {
            return "Pick replacement faces and press Use Pick".into();
        };
        let base = match text.trim().to_ascii_lowercase().as_str() {
            "front" => Plane::Xy,
            "top" => Plane::Xz,
            "right" => Plane::Yz,
            _ => return "Plane must be Front, Top or Right".into(),
        };
        let offset = plane.offset;
        return match doc.set_reference_plane(
            id,
            ReferencePlane {
                support: PlaneSupport::Base(base),
                offset,
            },
            vec![],
        ) {
            Ok(()) => format!("Plane from {}", plane_name(base)),
            Err(error) => error,
        };
    }
    if matches!(plane.support, PlaneSupport::Midway(_)) {
        return "A midway plane stays halfway between its faces".into();
    }
    match read_value(text, Quantity::Length) {
        Ok(value) => {
            doc.set_plane_offset(id, value);
            format!("Plane distance {} mm", show_number(value))
        }
        Err(err) => err.explain(text, || "Plane distance must be a finite number".into()),
    }
}

impl State {
    pub(super) fn nested_plane_supports(&self, id: ItemId) -> Vec<ItemId> {
        let mut targets = Vec::new();
        if let Some(plane) = self
            .doc
            .item(id)
            .and_then(solid_model::Item::reference_plane)
        {
            for face in plane.support.faces() {
                if self.doc.parent_of(face.target).is_some() && !targets.contains(&face.target) {
                    targets.push(face.target);
                }
            }
        }
        targets
    }

    pub(super) fn selected_plane(&self) -> Option<ItemId> {
        let [id] = self.inputs().rows()[..] else {
            return None;
        };
        self.doc.item(id)?.reference_plane()?;
        Some(id)
    }

    pub(super) fn plane_frame(&self, id: ItemId) -> Option<SketchFrame> {
        self.doc.item(id)?.reference_plane()?;
        if self.failures.contains_key(&id) {
            return None;
        }
        self.doc
            .base_plane_frame(id)
            .or_else(|| self.sketch_frames.get(&id).copied())
    }

    fn plane_border(&self, id: ItemId) -> Option<([[f32; 3]; 4], SketchFrame)> {
        let frame = self.plane_frame(id)?;
        let (u, v, _) = frame.axes();
        let span = |axis| {
            let mut range: Option<(f64, f64)> = None;
            let plane = self.doc.item(id)?.reference_plane()?;
            for face in plane.support.faces() {
                let Some(root) = combine::root_of(&self.doc, face.target) else {
                    continue;
                };
                let (built_id, body) = if let Some(body) = self.bodies.get(&root.id) {
                    (root.id, body)
                } else if let Some(body) = self.bodies.get(&face.target) {
                    (face.target, body)
                } else {
                    continue;
                };
                let matrix = self.doc.world_matrix(built_id);
                let ranges = [body.mesh.min, body.mesh.max];
                for corner in 0..8 {
                    let point = apply(
                        &matrix,
                        std::array::from_fn(|i| f64::from(ranges[(corner >> i) & 1][i])),
                    );
                    let d = dot(sub(point, frame.position), axis);
                    range = Some(range.map_or((d, d), |(lo, hi)| (lo.min(d), hi.max(d))));
                }
            }
            Some(range.map_or([-45., 45.], |(lo, hi)| {
                let padding = ((hi - lo) * 0.12 + 6.).max(12.);
                [(lo - padding) as f32, (hi + padding) as f32]
            }))
        };
        let [l, r] = span(u)?;
        let [b, t] = span(v)?;
        Some(([[l, b, 0.], [r, b, 0.], [r, t, 0.], [l, t, 0.]], frame))
    }

    pub(super) fn reference_scene(&self) -> (Vec<SceneSketch>, Vec<SceneLabel>) {
        let mut pieces = Vec::new();
        let mut labels = Vec::new();
        for item in self.doc.items().iter().filter(|i| i.visible) {
            let Some((corners, frame)) = self.plane_border(item.id) else {
                continue;
            };
            let matrix = solid_engine::placement_matrix(frame.position, frame.rotation);
            let selected = self.inputs().rows().contains(&item.id);
            pieces.push(SceneSketch {
                id: item.id,
                matrix,
                look: if selected {
                    SketchLook::PickedPlane
                } else {
                    SketchLook::ReferencePlane
                },
                points: Arc::default(),
                lines: Arc::new((0..4).map(|i| [corners[i], corners[(i + 1) % 4]]).collect()),
                fill_positions: Arc::new(corners.to_vec()),
                fill_indices: Arc::new(vec![0, 1, 2, 0, 2, 3]),
            });
            labels.push(SceneLabel {
                id: item.id,
                at: apply(&matrix, corners[2].map(f64::from)),
                text: item.name.clone(),
                look: LabelLook::ReferencePlane,
                clear_of: None,
            });
        }
        (pieces, labels)
    }
}

/// Plane refuses a face that is not flat with its reason and what to do (by-hand session 8).
pub(super) const ROUND_FACE: &str = "A plane needs a flat face, or two parallel flat faces: this face is round. A plane through a round face's axis is not made yet: pick a flat face, or a base plane";
pub(super) const CHOOSE_PLANE: &str = "Plane: click a flat face, Shift-click two parallel faces for a plane midway between them, or choose Front, Top or Right plane. Escape cancels.";

impl State {
    pub(super) fn plane_waiting(&self) -> bool {
        self.plane_pick == Some(self.doc.revision()) && self.editor.is_none()
    }
}

impl App {
    pub(super) fn sync_plane_pick(&self, cx: &mut Cx) {
        self.ui.view(cx, ids!(plane_choice)).set_visible(cx, self.s.plane_waiting());
    }

    /// A face Plane refused selects nothing: the selection is put back and Plane waits again.
    fn refuse_plane_pick(&mut self, cx: &mut Cx, before: crate::visit::PickState, waiting: Option<u64>) {
        self.s.restore_pick_state(before);
        if waiting.is_some() {
            self.s.plane_pick = Some(self.s.doc.revision());
            self.sync_plane_pick(cx);
        }
        self.document_changed(cx);
    }

    /// Leaves the wait for a plane's reference; true when there was one.
    pub(super) fn cancel_plane_pick(&mut self, cx: &mut Cx) -> bool {
        let waiting = self.s.plane_pick.take().is_some();
        if waiting {
            self.sync_plane_pick(cx);
            self.sync_section(cx);
        }
        waiting
    }

    pub(super) fn plane_choice_actions(&mut self, cx: &mut Cx, actions: &Actions) -> bool {
        if !self.s.plane_waiting() { return false; }
        for (button, base) in [(ids!(plane_front), Plane::Xy), (ids!(plane_top), Plane::Xz), (ids!(plane_right), Plane::Yz)] {
            if self.ui.button(cx, button).clicked(actions) {
                self.cancel_plane_pick(cx);
                self.s.inputs_mut().parts_mut().clear();
                self.finish_plane(cx, None, ReferencePlane { support: PlaneSupport::Base(base), offset: 0. }, vec![]);
                return true;
            }
        }
        if self.ui.button(cx, ids!(cancel_plane)).clicked(actions) {
            self.cancel_plane(cx);
            return true;
        }
        false
    }

    /// Cancel Plane pressed.
    pub(crate) fn cancel_plane(&mut self, cx: &mut Cx) {
        if !self.end_visit(cx) { self.cancel_plane_pick(cx); }
        self.status(cx, "Plane cancelled");
    }

    /// Escape leaves the wait; Return makes the plane on the one face Shift-picked so far.
    pub(super) fn plane_pick_key(&mut self, cx: &mut Cx, key: KeyCode) -> bool {
        if !self.s.plane_waiting() { return false; }
        if key == KeyCode::Escape {
            // The visit ends: what Plane picked goes, and the selection is as it was before
            // (review I3, finding 1).
            if !self.end_visit(cx) { self.cancel_plane_pick(cx); }
            self.status(cx, "Plane cancelled");
            self.document_changed(cx);
        } else if self.s.inputs().parts().is_empty() {
            self.status(cx, CHOOSE_PLANE);
        } else {
            self.cancel_plane_pick(cx);
            self.start_plane(cx, None);
        }
        true
    }

    /// A face picked while Plane waits: a click makes the plane on it at once; Shift-clicks
    /// collect two parallel faces for a plane midway between them.
    pub(super) fn plane_face(&mut self, cx: &mut Cx, hit: PickedPart, additive: bool) {
        // A face that is not flat is refused at the click and selects nothing (review I2,
        // finding 1).
        if self.s.bodies.get(&hit.body).and_then(|b| b.mesh.flat_face_normal(hit.mesh_hit().part)).is_none() {
            // Why, and what to do (by-hand session 8): Plane still waits.
            let why = if matches!(hit.part, Part::Face(_)) { ROUND_FACE } else { "Pick one or two flat faces for a plane" };
            self.status(cx, &format!("{why}. {CHOOSE_PLANE}"));
            return;
        }
        let before = self.s.pick_state();
        if !additive { self.s.inputs_mut().parts_mut().clear(); }
        let picked = self.s.pick_part(Some(hit), additive);
        let faces = self.s.inputs().parts().iter().filter(|p| matches!(p.part, Part::Face(_))).count();
        if !additive || faces >= 2 {
            let waiting = self.s.plane_pick;
            self.cancel_plane_pick(cx);
            self.start_plane(cx, None);
            match self.pending_plane.as_mut() {
                Some(pending) => pending.before = Some(before),
                // Refused at once: the selection is as it was and Plane still waits.
                None => self.refuse_plane_pick(cx, before, waiting),
            }
        } else {
            let picked = self.s.held_words(picked);
            self.status(cx, &format!("{picked}. Shift-click a parallel face for a plane midway between them, or press Return for a plane on this face"));
            self.document_changed(cx);
        }
    }

    pub(super) fn start_plane(&mut self, cx: &mut Cx, replace: Option<ItemId>) {
        if self.s.inputs().parts().is_empty() {
            if let Some(id) = replace {
                self.begin_visit(true);
                self.s.sketch_pick_target = Some(id);
                if !self.s.nested_plane_supports(id).is_empty() {
                    self.s.repair_view = Some(id);
                    self.document_changed(cx);
                }
                self.status(
                    cx,
                    "Pick the replacement flat face or faces, then press Use Pick",
                );
            } else if self.cancel_plane_pick(cx) {
                // The command pressed again leaves it.
                self.status(cx, "Plane cancelled");
            } else {
                // With nothing picked, Plane asks for its reference and waits (N-087, N-090):
                // a visit, whose picks are not the next command's.
                self.begin_visit(false);
                self.s.plane_pick = Some(self.s.doc.revision());
                self.status(cx, CHOOSE_PLANE);
                self.sync_plane_pick(cx);
                self.sync_section(cx);
            }
            return;
        }
        let targets = self
            .s.inputs().parts()
            .iter()
            .map(|hit| {
                let (_, mesh) = self.s.pickable_body(hit.body).map_err(str::to_owned)?;
                let Part::Face(i) = hit.part else {
                    return Err("Pick one or two flat faces for a plane".into());
                };
                // A round face is refused with its reason and what to do (by-hand session 8).
                if mesh.flat_face_normal(solid_engine::MeshPart::Face(i)).is_none() {
                    return Err(ROUND_FACE.into());
                }
                let matrix = self.s.doc.world_matrix(hit.body);
                let (position, rotation) = solid_engine::placement_from_matrix(matrix);
                if !self.s.bodies[&hit.body].current {
                    return Err("Wait for the body to finish building, then try Plane again".into());
                }
                Ok((
                    hit.body,
                    i as usize,
                    self.s.bodies[&hit.body].mesh.clone(),
                    (position, rotation),
                    mesh.exact,
                ))
            })
            .collect::<Result<Vec<_>, String>>();
        let targets = match targets {
            Ok(targets) if targets.len() <= 2 => targets,
            Ok(_) => {
                self.status(cx, "Pick one or two flat faces for a plane");
                return;
            }
            Err(reason) => {
                self.status(cx, &reason);
                return;
            }
        };
        let (send, ready) = std::sync::mpsc::channel();
        self.pending_plane = Some(PendingPlane {
            revision: self.s.doc.revision(),
            intent: self.s.pick_intent,
            replace,
            ready,
            before: None,
        });
        self.status(cx, "Finding the plane faces");
        self.ui
            .solid_viewport(cx, ids!(viewport))
            .prepare_replacement(move || {
                let result = targets
                    .into_iter()
                    .map(|(target, face, mesh, world, exact)| {
                        if !exact {
                            return Err("A plane needs a named flat face on an exact body".into());
                        }
                        let (name, grid, plane) = mesh
                            .sketch_support(face)
                            .ok_or("A plane needs a named flat face on an exact body")?;
                        let frame = mesh
                            .resolve_sketch_plane(&name, &grid, plane)
                            .map_err(|why| why.message)?
                            .in_frame(world);
                        Ok(Captured {
                            support: PlaneFace {
                                target,
                                grid,
                                plane,
                            },
                            name,
                            frame,
                        })
                    })
                    .collect();
                if send.send(result).is_ok() {
                    SignalToUI::set_ui_signal();
                }
            });
    }

    pub(super) fn take_plane(&mut self, cx: &mut Cx) {
        let Some(pending) = self.pending_plane.as_ref() else {
            return;
        };
        let answer = match pending.ready.try_recv() {
            Ok(answer) => answer,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(std::sync::mpsc::TryRecvError::Disconnected) =>
                Err("The geometry worker stopped before finding the plane faces".into()),
        };
        let pending = self.pending_plane.take().unwrap();
        if pending.revision != self.s.doc.revision()
            || pending.intent != self.s.pick_intent
            || self.s.editor.is_some()
            || pending.replace.is_some_and(|id| self.s.inputs().rows() != [id])
        {
            return;
        }
        let captured = match answer {
            Ok(captured) => captured,
            Err(reason) => {
                if let Some(before) = pending.before {
                    self.refuse_plane_pick(cx, before, Some(self.s.doc.revision()));
                }
                self.status(cx, &reason);
                return;
            }
        };
        let prior = pending
            .replace
            .and_then(|id| self.s.doc.item(id)?.reference_plane());
        if prior.is_some_and(|p| matches!(p.support, PlaneSupport::Midway(_)))
            && captured.len() != 2
        {
            self.status(cx, "Pick both parallel faces to repair a midway plane");
            return;
        }
        let (support, offset) = match captured.as_slice() {
            [face] => (
                PlaneSupport::Face(face.support),
                prior.map_or(0., |p| p.offset),
            ),
            [a, b] => {
                if let Err(error) = a.frame.reference(0., Some(b.frame)) {
                    self.status(cx, &error.message);
                    return;
                }
                (PlaneSupport::Midway([a.support, b.support]), 0.)
            }
            _ => return,
        };
        let names = captured.into_iter().map(|face| face.name).collect();
        self.finish_plane(
            cx,
            pending.replace,
            ReferencePlane { support, offset },
            names,
        );
    }

    fn finish_plane(
        &mut self,
        cx: &mut Cx,
        replace: Option<ItemId>,
        plane: ReferencePlane,
        names: Vec<PickName>,
    ) {
        let source = match &plane.support {
            PlaneSupport::Base(base) => format!("from {}", plane_name(*base)),
            PlaneSupport::Face(_) => format!("from {}", names[0].description),
            PlaneSupport::Midway(_) => format!(
                "midway between {} and {}",
                names[0].description, names[1].description
            ),
        };
        let revision = self.s.doc.revision();
        let result = if let Some(id) = replace {
            self.s
                .doc
                .set_reference_plane(id, plane, names)
                .map(|()| id)
        } else {
            self.s.doc.add_reference_plane(plane, names)
        };
        match result {
            Ok(id) => {
                if self.s.doc.revision() != revision {
                    self.s.sketch_frames.remove(&id);
                    self.s.failures.remove(&id);
                }
                self.s.repair_view = None;
                self.s.inputs_mut().parts_mut().clear();
                self.s.inputs_mut().subpart_owners_mut().clear();
                self.s.set_input_rows(vec![id]);
                self.s.sketch_pick_target = Some(id);
                let verb = if replace.is_some() {
                    "Updated"
                } else {
                    "Created"
                };
                self.status(
                    cx,
                    &format!("{verb} {} {source}", self.s.doc.item(id).unwrap().name),
                );
                self.document_changed(cx);
            }
            Err(reason) => self.status(cx, &reason),
        }
    }

    pub(super) fn start_plane_sketch(&mut self, cx: &mut Cx, plane: ItemId) {
        let Some(frame) = self.s.plane_frame(plane) else {
            self.status(cx, "Wait for the plane, or repair its face with Use Pick");
            return;
        };
        let Some(id) = self.s.doc.add_sketch_on_plane(plane) else {
            return;
        };
        if self.s.rollback.is_some() { self.s.rollback_sketches.push(id); }
        self.s.sketch_frames.insert(id, frame);
        self.s.set_input_rows(vec![id]);
        self.s.inputs_mut().parts_mut().clear();
        let message = self.s.enter_editor(id, SketchTool::Line, Vec::new());
        self.publish_panel_text(cx, ids!(sketch_size), None, "");
        self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        self.status(cx, &message);
        self.document_changed(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(cx: &mut Cx, app: &mut App, path: &[LiveId]) {
        let button = app.ui.button(cx, path);
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default()));
        });
        app.handle_actions(cx, &actions);
    }

    #[test]
    fn plane_with_nothing_picked_waits_and_takes_a_base_plane_a_face_or_leaves() {
        use solid_engine::Engine;
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let body = app.s.doc.add(ShapeKind::Box);
        let mesh = solid_engine::MeshEngine::new().build(&app.s.doc.tagged_solid_of(body).unwrap()).unwrap();
        app.s.accept_body(body, Ok(mesh.clone()));
        app.document_changed(&mut cx);
        let planes = |app: &App| app.s.doc.items().iter().filter(|i| i.reference_plane().is_some()).count();
        // Pressed again, Escape, or another command: it leaves without a plane.
        app.command(&mut cx, Command::Plane);
        assert!(app.s.plane_waiting());
        app.command(&mut cx, Command::Plane);
        assert!(!app.s.plane_waiting());
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Plane cancelled");
        app.command(&mut cx, Command::Plane);
        assert!(app.plane_pick_key(&mut cx, KeyCode::Escape));
        assert!(!app.s.plane_waiting() && !app.ui.view(&cx, ids!(plane_choice)).visible());
        app.command(&mut cx, Command::Plane);
        app.command(&mut cx, Command::Add(ShapeKind::Box));
        assert!(!app.s.plane_waiting());
        assert_eq!(planes(&app), 0);
        // Return with nothing picked keeps waiting and says what to pick.
        app.command(&mut cx, Command::Plane);
        assert!(app.plane_pick_key(&mut cx, KeyCode::ReturnKey));
        assert!(app.s.plane_waiting());
        // Front and Right from the list.
        for (button, words) in [(ids!(plane_front), "from Front"), (ids!(plane_right), "from Right")] {
            if !app.s.plane_waiting() { app.command(&mut cx, Command::Plane); }
            press(&mut cx, &mut app, button);
            let status = app.ui.label(&cx, ids!(status)).text();
            assert!(status.starts_with("Created Plane") && status.ends_with(words), "{status}");
        }
        assert_eq!(planes(&app), 2);
        // A flat face clicked while it waits: the plane is made on that face.
        app.pick_item(&mut cx, None, false, false);
        app.command(&mut cx, Command::Plane);
        let face = (0..mesh.face_info.len()).find(|&i| mesh.face_info[i].normal == Some([0., 1., 0.])).unwrap();
        let hit = PickedPart { body, part: Part::Face(face as u32), point: mesh.face_info[face].middle, normal: [0., 1., 0.] };
        app.accept_pointer_part(&mut cx, hit, false);
        assert!(!app.s.plane_waiting());
        let end = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while planes(&app) < 3 {
            assert!(std::time::Instant::now() < end, "{}", app.ui.label(&cx, ids!(status)).text());
            app.take_plane(&mut cx);
            std::thread::yield_now();
        }
        let status = app.ui.label(&cx, ids!(status)).text();
        assert!(status.starts_with("Created Plane 3 from the top of Box 1"), "{status}");
        // Shift-clicks collect a face and wait for the second.
        app.pick_item(&mut cx, None, false, false);
        app.command(&mut cx, Command::Plane);
        app.accept_pointer_part(&mut cx, hit, true);
        assert!(app.s.plane_waiting() && app.pending_plane.is_none());
        assert!(app.ui.label(&cx, ids!(status)).text().ends_with("or press Return for a plane on this face"));
        assert!(app.plane_pick_key(&mut cx, KeyCode::ReturnKey));
        assert!(!app.s.plane_waiting());
        assert!(app.pending_plane.is_some());
    }

    #[test]
    fn the_plane_button_starts_on_top_and_the_distance_field_accepts_length_units() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let button = app.ui.button(&cx, ids!(add_plane));
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(
                button.widget_uid(),
                ButtonAction::Clicked(Default::default()),
            );
        });
        app.handle_actions(&mut cx, &actions);
        // With nothing picked, Plane asks for its reference and waits (N-090).
        assert!(app.s.selected_plane().is_none());
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), CHOOSE_PLANE);
        assert!(app.ui.view(&cx, ids!(plane_choice)).visible());
        press(&mut cx, &mut app, ids!(plane_top));
        assert!(!app.ui.view(&cx, ids!(plane_choice)).visible());
        let id = app.s.selected_plane().unwrap();
        assert_eq!(app.s.doc.item(id).unwrap().name, "Plane 1");
        assert_eq!(
            app.ui.label(&cx, ids!(status)).text(),
            "Created Plane 1 from Top"
        );
        assert_eq!(edit(&mut app.s.doc, id, 1, "2cm"), "Plane distance 20 mm");
        assert_eq!(app.s.plane_frame(id).unwrap().position, [0., 20., 0.]);
    }
    #[test]
    fn repairing_a_midway_plane_requests_both_earlier_supports() {
        use solid_engine::Engine;
        let mut state = State::default();
        let a = state.doc.add(ShapeKind::Box);
        let b = state.doc.add(ShapeKind::Box);
        let spare = state.doc.add(ShapeKind::Box);
        let mut engine = MeshEngine::new();
        let mut face = |id, normal| {
            let mesh = engine
                .build(&state.doc.tagged_solid_of(id).unwrap())
                .unwrap();
            let idx = mesh
                .face_info
                .iter()
                .position(|f| f.normal == Some(normal))
                .unwrap();
            let (name, grid, plane) = mesh.sketch_support(idx).unwrap();
            (
                PlaneFace {
                    target: id,
                    grid,
                    plane,
                },
                name,
            )
        };
        let (fa, na) = face(a, [1., 0., 0.]);
        let (fb, nb) = face(b, [-1., 0., 0.]);
        let plane = state
            .doc
            .add_reference_plane(
                ReferencePlane {
                    support: PlaneSupport::Midway([fa, fb]),
                    offset: 0.,
                },
                vec![na, nb],
            )
            .unwrap();
        let combined = state.doc.combine(CombineMode::Union, &[a, b]).unwrap();
        state.set_input_rows(vec![plane]);
        state.repair_view = Some(plane);
        let jobs = state.next_job().unwrap().bodies;
        let ids: Vec<_> = jobs.iter().map(|(id, _)| *id).collect();
        assert!(
            ids.contains(&a) && ids.contains(&b) && ids.contains(&spare),
            "{ids:?}"
        );
        for (id, recipe) in jobs {
            state.accept_body(id, engine.build(&recipe));
        }
        assert!(state.pickable_body(a).is_ok());
        assert!(state.pickable_body(b).is_ok());
        let shown: Vec<_> = state
            .scene_bodies()
            .into_iter()
            .map(|body| body.id)
            .collect();
        assert!(
            shown.contains(&a)
                && shown.contains(&b)
                && shown.contains(&spare)
                && !shown.contains(&combined),
            "{shown:?}"
        );
    }
    #[test]
    fn accepting_the_same_plane_pick_keeps_the_evaluated_frame() {
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        let definition = ReferencePlane {
            support: PlaneSupport::Base(Plane::Xz),
            offset: 20.,
        };
        let id = app
            .s
            .doc
            .add_reference_plane(definition.clone(), vec![])
            .unwrap();
        let frame = app.s.doc.base_plane_frame(id).unwrap();
        app.s.sketch_frames.insert(id, frame);
        let revision = app.s.doc.revision();
        app.finish_plane(&mut cx, Some(id), definition, vec![]);
        assert_eq!(app.s.doc.revision(), revision);
        assert_eq!(app.s.sketch_frames.get(&id), Some(&frame));
    }
}

#[cfg(test)]
#[test]
fn plane_says_why_it_refuses_a_round_face() {
    use solid_engine::Engine;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let body = app.s.doc.add(ShapeKind::Cylinder);
    let mesh = solid_engine::MeshEngine::new().build(&app.s.doc.tagged_solid_of(body).unwrap()).unwrap();
    app.s.accept_body(body, Ok(mesh.clone()));
    app.document_changed(&mut cx);
    let round = (0..mesh.face_info.len()).find(|&i| mesh.face_info[i].normal.is_none()).unwrap();
    app.command(&mut cx, Command::Plane);
    app.accept_pointer_part(&mut cx, PickedPart { body, part: Part::Face(round as u32), point: mesh.face_info[round].middle, normal: [1., 0., 0.] }, false);
    let status = app.ui.label(&cx, ids!(status)).text();
    assert!(status.contains("A plane needs a flat face, or two parallel flat faces: this face is round"), "{status}");
    assert!(app.s.doc.items().iter().all(|i| i.reference_plane().is_none()));
}
