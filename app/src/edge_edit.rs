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
