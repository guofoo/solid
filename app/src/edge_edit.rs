//! A Fillet's or a Chamfer's edges changed after it is made (v0.34, decision N-091). Edges
//! shows the body as it was before the feature with the feature's edges lit; a click adds an
//! edge or takes a lit one away; Finish applies the new set as one edit, through the same
//! check and build as the feature's first pick; Escape keeps the feature as it was.
//! The document says what the edges are and the words; the engine finds them on the body.
use super::*;
use solid_viewport::Part;

/// Edges pressed on this feature; `original` once its edges are lit on the body before it.
pub(crate) struct EdgeEdit {
    pub(crate) id: ItemId,
    pub(crate) original: Option<Vec<Part>>,
    /// Finish was pressed and the new set is being checked.
    pub(crate) submitted: bool,
}

impl State {
    fn edited_edges(&self) -> Option<solid_model::FinishEdges> {
        self.doc.finish_edges(self.edge_edit.as_ref()?.id)
    }

    /// Edges: the body before the feature, with its edges lit.
    pub(crate) fn start_edge_edit(&mut self) -> String {
        let need = "Select one Fillet or Chamfer, then press Edges";
        let [id] = self.selection[..] else { return need.into() };
        let Some(edges) = self.doc.finish_edges(id) else { return need.into() };
        if self.rolled_rows().contains(&id) {
            return format!("{} is rolled back. Roll Forward past it to change its edges", edges.name);
        }
        if self.rollback.is_some() {
            return format!("Roll Forward to the end of the part to change the edges of {}", edges.name);
        }
        self.edge_edit = Some(EdgeEdit { id, original: None, submitted: false });
        self.repair_view = Some(id);
        self.tool = Tool::Select;
        self.picks.clear();
        self.seed_edge_edit();
        edges.status(edges.points.len())
    }

    /// Light the feature's edges once the body before it is built.
    pub(crate) fn seed_edge_edit(&mut self) -> bool {
        let Some(edges) = self.edited_edges() else { return false };
        if self.edge_edit.as_ref().is_some_and(|e| e.original.is_some()) { return false; }
        let Some(body) = self.bodies.get(&edges.input).filter(|b| b.current) else { return false };
        let found = body.mesh.stored_edges(&edges.points, &edges.names, edges.input_pose);
        let mut original = Vec::new();
        for (edge, point) in found.into_iter().flatten() {
            let part = Part::Edge(edge);
            if original.contains(&part) { continue; }
            original.push(part);
            self.picks.push(PickedPart { body: edges.input, part, point, normal: [0.; 3] });
        }
        if let Some(edit) = self.edge_edit.as_mut() {
            edit.original = Some(original);
            self.part_owners.insert(edit.id);
        }
        true
    }

    /// A click while the edges are being changed: add an edge, or take a lit one away.
    pub(crate) fn edge_edit_click(&mut self, hit: Option<PickedPart>) -> String {
        self.seed_edge_edit();
        let Some(edges) = self.edited_edges() else { return String::new() };
        let count = self.picks.len();
        let Some(hit) = hit else { return edges.status(count) };
        if hit.body != edges.input { return edges.other_part(); }
        if !matches!(hit.part, Part::Edge(_)) { return edges.not_an_edge(); }
        let what = self.part_words(&hit).unwrap_or_else(|_| "the edge".into());
        self.pick_intent += 1;
        if let Some(i) = self.picks.iter().position(|p| p.body == hit.body && p.part == hit.part) {
            if count == 1 { return edges.last_edge(); }
            self.picks.remove(i);
            return edges.removed(&what, count - 1);
        }
        self.picks.push(hit);
        edges.added(&what, count + 1)
    }

    /// Whether Finish would leave the set as it was.
    pub(crate) fn edges_unchanged(&self) -> bool {
        let Some(original) = self.edge_edit.as_ref().and_then(|e| e.original.as_ref()) else { return false };
        original.len() == self.picks.len() && self.picks.iter().all(|p| original.contains(&p.part))
    }

    /// Escape, Cancel or another command: the feature stays as it was.
    pub(crate) fn end_edge_edit(&mut self) -> Option<String> {
        let edges = self.edited_edges();
        self.edge_edit.take()?;
        self.repair_view = None;
        self.picks.clear();
        self.part_owners.clear();
        self.pick_intent += 1;
        Some(edges.map(|e| e.kept()).unwrap_or_default())
    }
}

impl App {
    pub(super) fn edge_edit_command(&mut self, cx: &mut Cx, command: Command) {
        let message = match command {
            Command::EditEdges => self.s.start_edge_edit(),
            Command::CancelEdges => self.s.end_edge_edit().unwrap_or_else(|| "Nothing is being changed".into()),
            Command::FinishEdges => self.finish_edges(),
            _ => unreachable!("not an edge command"),
        };
        self.status(cx, &message);
        self.document_changed(cx);
    }

    fn finish_edges(&mut self) -> String {
        let Some(edges) = self.s.edge_edit.as_ref().and_then(|e| self.s.doc.finish_edges(e.id)) else {
            return "Press Edges on a Fillet or a Chamfer first".into();
        };
        if self.s.edge_edit.as_ref().is_some_and(|e| e.original.is_none()) {
            return format!("Wait for the body before {} to be built", edges.name);
        }
        if self.s.edges_unchanged() {
            let count = self.s.picks.len();
            self.s.end_edge_edit();
            return edges.unchanged(count);
        }
        self.s.pending_pattern = None;
        match self.s.repick_job() {
            Ok(job) => match ensure_build_worker(&mut self.s.modifier_worker) {
                Ok(()) => {
                    finish::submit_finish(self.s.modifier_worker.as_ref().unwrap(), job);
                    if let Some(edit) = self.s.edge_edit.as_mut() { edit.submitted = true; }
                    format!("Building {} with {}", edges.name, solid_model::FinishEdges::count_words(self.s.picks.len()))
                }
                Err(reason) => { self.s.pending_modifier = None; reason }
            },
            Err(reason) => reason,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::widget_tree_without_a_window;
    use solid_engine::Engine;

    const TOP_FRONT: [f64; 3] = [0., 10., 15.];
    const TOP_RIGHT: [f64; 3] = [20., 10., 0.];

    /// A box with a Fillet on its top front edge, and the box before the Fillet built.
    fn filleted(app: &mut App) -> (ItemId, ItemId) {
        let b = app.s.doc.add(ShapeKind::Box);
        let f = app.s.doc.fillet(b, 2., vec![TOP_FRONT]).unwrap();
        built_input(app, b);
        app.s.selection = vec![f];
        (b, f)
    }

    fn built_input(app: &mut App, b: ItemId) {
        let mesh = MeshEngine::new().build(&app.s.doc.solid_of(b).unwrap()).unwrap();
        app.s.bodies.insert(b, BuiltBody { current: true, view: Arc::new(view_mesh(&mesh)), mesh });
    }

    fn edge(app: &App, body: ItemId, at: [f64; 3]) -> PickedPart {
        let id = app.s.bodies[&body].mesh.edge_at(at).unwrap();
        PickedPart { body, part: Part::Edge(id), point: at, normal: [0., 1., 0.] }
    }

    fn status(app: &App, cx: &Cx) -> String { app.ui.label(cx, ids!(status)).text() }

    #[test]
    fn edges_lights_the_fillets_edge_and_a_click_adds_or_takes_one_away_but_not_the_last() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let (b, f) = filleted(&mut app);
        let revision = app.s.doc.revision();
        app.command(&mut cx, Command::EditEdges);
        assert!(status(&app, &cx).starts_with("Fillet 1: 1 edge. Click an edge to add it"));
        assert_eq!(app.s.picks.len(), 1);
        assert_eq!(app.s.repair_input(), Some(b), "the view shows the box before the Fillet");
        assert_eq!(app.ui.label(&cx, ids!(edges_count)).text(), "1 edge");
        assert!(app.ui.widget(&cx, ids!(finish_edges)).visible());
        let right = edge(&app, b, TOP_RIGHT);
        app.command(&mut cx, Command::Part(Some(right), false));
        assert!(status(&app, &cx).starts_with("Added "), "{}", status(&app, &cx));
        assert_eq!(app.ui.label(&cx, ids!(edges_count)).text(), "2 edges");
        app.command(&mut cx, Command::Part(Some(right), false));
        assert!(status(&app, &cx).starts_with("Took away "));
        assert_eq!(app.s.picks.len(), 1);
        let front = edge(&app, b, TOP_FRONT);
        app.command(&mut cx, Command::Part(Some(front), false));
        assert_eq!(status(&app, &cx), "A Fillet needs an edge, so Fillet 1 keeps this one. Delete removes Fillet 1");
        assert_eq!(app.s.picks.len(), 1);
        // A face, or another part, is refused in words.
        let face = PickedPart { part: Part::Face(0), ..front };
        app.command(&mut cx, Command::Part(Some(face), false));
        assert_eq!(status(&app, &cx), "Click an edge: Fillet 1 rounds edges");
        app.command(&mut cx, Command::Part(Some(PickedPart { body: f + 100, ..right }), false));
        assert!(status(&app, &cx).starts_with("That edge is on another part"));
        // The same edge added and taken away: Finish makes no edit.
        app.command(&mut cx, Command::FinishEdges);
        assert_eq!(status(&app, &cx), "Fillet 1 keeps its 1 edge: nothing changed");
        assert!(app.s.edge_edit.is_none() && app.s.repair_view.is_none() && app.s.picks.is_empty());
        assert_eq!(app.s.doc.revision(), revision);
    }

    #[test]
    fn escape_cancel_or_another_command_keeps_the_feature_as_it_was() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let (b, _) = filleted(&mut app);
        let before = app.s.doc.items().to_vec();
        for way in 0..3 {
            built_input(&mut app, b);
            app.command(&mut cx, Command::EditEdges);
            let right = edge(&app, b, TOP_RIGHT);
            app.command(&mut cx, Command::Part(Some(right), false));
            match way {
                0 => app.handle_event(&mut cx, &Event::KeyDown(KeyEvent {
                    key_code: KeyCode::Escape, modifiers: Default::default(), is_repeat: false, time: 0.,
                })),
                1 => { app.command(&mut cx, Command::CancelEdges); }
                _ => { app.command(&mut cx, Command::Fit); assert!(app.s.edge_edit.is_some()); app.command(&mut cx, Command::Suppress(true)); }
            }
            assert!(app.s.edge_edit.is_none(), "way {way}");
            if way < 2 {
                assert_eq!(status(&app, &cx), "Fillet 1 kept its edges");
                assert_eq!(app.s.doc.items(), before.as_slice());
            }
        }
    }

    #[test]
    fn a_rolled_back_fillet_says_how_to_change_its_edges() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let (b, f) = filleted(&mut app);
        app.s.rollback = Some(f);
        app.s.selection = vec![f];
        let message = app.s.start_edge_edit();
        assert!(message.contains("Roll Forward"), "{message}");
        assert!(app.s.edge_edit.is_none());
        app.s.rollback = None;
        app.s.selection = vec![b];
        assert_eq!(app.s.start_edge_edit(), "Select one Fillet or Chamfer, then press Edges");
        let _ = &mut cx;
    }

    #[test]
    fn finish_applies_the_new_set_as_one_edit_that_one_undo_takes_back() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let (b, f) = filleted(&mut app);
        app.command(&mut cx, Command::EditEdges);
        let right = edge(&app, b, TOP_RIGHT);
        app.command(&mut cx, Command::Part(Some(right), false));
        app.command(&mut cx, Command::FinishEdges);
        assert!(status(&app, &cx).starts_with("Building Fillet 1 with 2 edges"), "{}", status(&app, &cx));
        let until = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
        while app.s.edge_edit.is_some() {
            assert!(std::time::Instant::now() < until, "waiting for the Fillet's new edges to be checked");
            app.take_built(&mut cx);
            std::thread::yield_now();
        }
        assert_eq!(status(&app, &cx), "Fillet 1 now has 2 edges");
        assert_eq!(app.s.doc.finish_edges(f).unwrap().points.len(), 2);
        assert_eq!(app.s.selection, [f]);
        app.command(&mut cx, Command::Undo);
        assert_eq!(app.s.doc.finish_edges(f).unwrap().points, [TOP_FRONT]);
    }
}
