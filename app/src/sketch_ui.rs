//! The window adapter for the sketch tools. A pointer move remeshes only the rubber band.
use super::*;
use features::{sketch, sketch_plane, world_matrix};
use solid_engine::{Outline, Profile};
use solid_viewport::{math::M34, SceneSketch, SketchLook};

fn scene_sketch(
    id: ItemId,
    plane: Plane,
    matrix: M34,
    profile: &Profile,
    look: SketchLook,
) -> Option<SceneSketch> {
    let mesh = solid_engine::sketch_mesh(profile, plane).ok()?;
    Some(SceneSketch {
        id,
        matrix,
        look,
        points: Arc::default(),
        lines: Arc::new(mesh.lines),
        fill_positions: Arc::new(mesh.fill_positions),
        fill_indices: Arc::new(mesh.fill_indices),
    })
}

impl App {
    pub(super) fn sketch_command(&mut self, cx: &mut Cx, command: SketchCommand) {
        let message = match command {
            SketchCommand::New(plane) => self.s.new_sketch(plane),
            SketchCommand::Edit => self.s.edit_sketch(),
            SketchCommand::Finish => self.s.finish_sketch(),
            SketchCommand::Tool(tool) => {
                let Some(e) = &mut self.s.editor else { return };
                e.drawing.choose(tool);
                e.picked = None;
                e.drawing.status()
            }
            SketchCommand::Feature(Feature::Revolve) => match self.s.revolve_job() {
                Ok(job) => {
                    self.revolve_worker.get_or_insert_with(build_worker).submit(job);
                    "Building revolve".into()
                }
                Err(reason) => reason,
            },
            SketchCommand::Feature(feature) => self.s.make_feature(feature),
        };
        self.ui.text_input(cx, ids!(sketch_size)).set_text(cx, "");
        self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        self.status(cx, &message);
        self.document_changed(cx);
    }

    pub(super) fn refresh_sketches(&mut self, cx: &mut Cx) {
        let s = &self.s;
        self.committed_sketches = s
            .doc
            .items()
            .iter()
            .filter_map(|item| {
                let look = s.sketch_look(item.id)?;
                let sketch = sketch(&s.doc, item.id)?;
                scene_sketch(
                    item.id,
                    sketch.plane,
                    world_matrix(&s.doc, item.id),
                    &s.doc.profile_of(item.id)?,
                    look,
                )
            })
            .collect();
        if let Some(e) = &s.editor {
            if let Some((plane, outline)) = e.picked.and_then(|id| {
                let sk = sketch(&s.doc, e.id)?;
                let (_, o) = sk.outlines.iter().find(|(key, _)| *key == id)?;
                Some((sk.plane, o))
            }) {
                self.committed_sketches.extend(scene_sketch(
                    e.id,
                    plane,
                    world_matrix(&s.doc, e.id),
                    &Profile {
                        outlines: vec![outline.clone()],
                    },
                    SketchLook::Preview,
                ));
            }
        }
        self.show_preview(cx);
        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        let frame = self.s.editor.as_ref().and_then(|e| {
            Some(sketch_plane(
                world_matrix(&self.s.doc, e.id),
                sketch(&self.s.doc, e.id)?.plane,
            ))
        });
        if frame != self.sketch_frame {
            if let Some(plane) = frame {
                viewport.enter_sketch(cx, plane)
            } else {
                viewport.leave_sketch(cx)
            }
            self.sketch_frame = frame;
        }
        self.update_snap_points(cx);
    }
    fn show_preview(&self, cx: &mut Cx) {
        let mut sketches = self.committed_sketches.clone();
        if let Some(e) = &self.s.editor {
            if let Some(sk) = sketch(&self.s.doc, e.id).filter(|_| e.drawing.in_progress()) {
                sketches.extend(scene_sketch(
                    e.id,
                    sk.plane,
                    world_matrix(&self.s.doc, e.id),
                    &e.drawing.preview(),
                    SketchLook::Preview,
                ));
            }
        }
        self.ui.solid_viewport(cx, ids!(viewport)).set_sketches(cx, sketches);
    }
    fn update_snap_points(&self, cx: &mut Cx) {
        if let Some(e) = &self.s.editor {
            if let Some(s) = sketch(&self.s.doc, e.id) {
                let mut points = e.drawing.snaps(s);
                points.extend_from_slice(&e.face_snaps);
                self.ui.solid_viewport(cx, ids!(viewport)).set_snap_points(cx, points);
            }
        }
    }
    pub(super) fn hover_sketch(&mut self, cx: &mut Cx, point: solid_engine::P2) {
        let Some(e) = self.s.editor.as_mut().filter(|e| e.drawing.in_progress()) else {
            return;
        };
        e.drawing.hover(point);
        let status = e.drawing.status();
        self.status(cx, &status);
        self.show_preview(cx);
    }
    pub(super) fn drawing_effect(&mut self, cx: &mut Cx, effect: Effect) {
        let Some(e) = &mut self.s.editor else { return };
        self.s.confirm_discard = None;
        let message = match effect {
            Effect::Finish => self.s.finish_sketch(),
            Effect::Add(outline) => {
                if self.s.doc.sketch_add(e.id, outline).is_some() {
                    "Added closed outline".into()
                } else {
                    features::REVOLVE_SIDE.into()
                }
            }
            Effect::Pick(p, reach) => {
                e.picked = sketch(&self.s.doc, e.id).and_then(|s| sketch_tools::nearest(s, p, reach));
                if e.picked.is_some() {
                    "Selected outline. Edit its values or press Delete".into()
                } else {
                    "No outline selected".into()
                }
            }
            Effect::Delete => {
                if e.picked.take().is_some_and(|id| self.s.doc.sketch_remove(e.id, id)) {
                    "Removed outline".into()
                } else {
                    "Pick an outline to delete".into()
                }
            }
            Effect::Preview => {
                let status = e.drawing.status();
                self.status(cx, &status);
                self.show_preview(cx);
                self.update_snap_points(cx);
                return;
            }
            Effect::Say(message) => {
                self.status(cx, &message);
                self.show_preview(cx);
                self.update_snap_points(cx);
                return;
            }
        };
        self.status(cx, &message);
        self.document_changed(cx);
    }
    pub(super) fn sketch_key(&mut self, cx: &mut Cx, key: KeyCode) -> bool {
        let Some(e) = &mut self.s.editor else { return false };
        let effect = match key {
            KeyCode::Escape => e.drawing.escape(),
            KeyCode::Backspace => e.drawing.backspace(),
            KeyCode::Delete => Effect::Delete,
            KeyCode::ReturnKey | KeyCode::NumpadEnter => e.drawing.close(),
            _ => return false,
        };
        self.drawing_effect(cx, effect);
        true
    }

    pub(super) fn size_action(&mut self, cx: &mut Cx, actions: &Actions) {
        let Some(e) = &mut self.s.editor else { return };
        let input = self.ui.text_input(cx, ids!(sketch_size));
        if let Some((text, _)) = input.returned(actions) {
            let effect = e.drawing.typed(&text);
            if matches!(effect, Effect::Add(_)) {
                input.set_text(cx, "");
                self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
            }
            self.drawing_effect(cx, effect);
        } else if input.escaped(actions) {
            input.set_text(cx, "");
            self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        }
    }
}

pub(super) fn params(item: &solid_model::Item, picked: Option<&Outline>) -> Vec<(&'static str, String)> {
    use solid_model::Kind;
    if let Some(o) = picked {
        return match o {
            Outline::Rect { center, size } => vec![
                ("Centre u", show_number(center[0])),
                ("Centre v", show_number(center[1])),
                ("Width", show_number(size[0])),
                ("Height", show_number(size[1])),
            ],
            Outline::Circle { center, radius } => vec![
                ("Centre u", show_number(center[0])),
                ("Centre v", show_number(center[1])),
                ("Radius", show_number(*radius)),
            ],
            Outline::Path { .. } => vec![("Corners", sketch_tools::path_text(o))],
        };
    }
    match &item.kind {
        Kind::Shape(shape) => shape
            .params()
            .into_iter()
            .map(|(caption, v)| (caption, show_number(v)))
            .collect(),
        Kind::Fillet { radius, .. } => vec![("Radius", show_number(*radius))],
        Kind::Chamfer { size, .. } => vec![("Size", show_number(*size))],
        Kind::Shell { thickness, .. } => vec![("Thickness", show_number(*thickness))],
        Kind::Hole { diameter, depth, .. } => vec![
            ("Diameter", show_number(*diameter)),
            ("Depth", depth.map(show_number).unwrap_or_else(|| "through".into())),
        ],
        Kind::Extrude { height, .. } => vec![("Height", show_number(*height))],
        Kind::Revolve { angle, .. } => vec![("Angle", show_number(*angle))],
        _ => Vec::new(),
    }
}
