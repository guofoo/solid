//! Selected subparts refer to one build of a root body's local mesh.
use super::*;
use solid_engine::{MeshHit, MeshPart, PartGeometry, P3};
use solid_viewport::Part;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PickedPart {
    pub body: ItemId,
    pub part: Part,
    pub point: P3,
    pub normal: P3,
}

pub(super) fn mesh_part(part: Part) -> MeshPart {
    match part {
        Part::Face(i) => MeshPart::Face(i),
        Part::Edge(i) => MeshPart::Edge(i),
    }
}

impl PickedPart {
    pub(super) fn mesh_hit(self) -> MeshHit {
        MeshHit { part: mesh_part(self.part), point: self.point, normal: self.normal }
    }

    pub(super) fn from_mesh_hit(body: ItemId, hit: MeshHit) -> Self {
        let part = match hit.part {
            MeshPart::Face(i) => Part::Face(i),
            MeshPart::Edge(i) => Part::Edge(i),
        };
        Self { body, part, point: hit.point, normal: hit.normal }
    }
}

pub(super) const UPDATING_PICK: &str = "Picked on the displayed body. Updating the pick when the body rebuilds";

pub(super) struct ReboundPicks {
    pub before: Vec<PickedPart>,
    pub after: Vec<Option<PickedPart>>,
}

pub(super) fn rebind(hit: PickedPart, previous: &Mesh, mesh: &Mesh) -> Option<PickedPart> {
    Some(PickedPart::from_mesh_hit(hit.body, mesh.rebind_pick(previous, hit.mesh_hit())?))
}

impl ReboundPicks {
    pub fn new(before: Vec<PickedPart>, previous: &Mesh, mesh: &Mesh) -> Self {
        let after = before.iter().map(|&hit| rebind(hit, previous, mesh)).collect();
        Self { before, after }
    }

    pub fn apply(self, state: &mut State, id: ItemId) -> Option<String> {
        let lost = self.after.iter().any(Option::is_none);
        let mut seen = std::collections::HashSet::new();
        let mut parts = self.after.into_iter();
        state.picks.retain_mut(|p| {
            if p.body != id { return true }
            if let Some(hit) = parts.next().flatten() {
                *p = hit;
                seen.insert(hit.part)
            } else { false }
        });
        if lost {
            state.part_owners.insert(id);
            return Some("The updated body no longer contains a picked part. Pick it again".into());
        }
        None
    }
}

impl State {
    pub(super) fn part_picking(&self) -> bool {
        matches!(self.tool, Tool::Select | Tool::Measure) && self.editor.is_none()
    }

    pub(super) fn pick_part(&mut self, hit: Option<PickedPart>, additive: bool) -> String {
        self.hole_draft = None;
        self.pick_intent += 1;
        self.lit_feature = None;
        if self.repair_view.is_some_and(|id| self.selection == [id] && self.doc.item(id).is_some_and(|i| i.is_fixed_face_sketch()))
            && !hit.is_some_and(|h| matches!(h.part, Part::Face(_))) {
            self.picks.clear();
            return "Pick a named flat face, then press Replace Reference".into();
        }
        if !additive { self.headings.clear(); } else if let Some(p)=hit { self.headings.remove(&p.body); }
        let Some(hit) = hit else {
            self.picks.clear();
            if !additive {
                self.selection.clear();
            }
            return self.selection_status();
        };
        let status = match self.part_status(&hit) {
            Ok(status) => status,
            Err(reason) => return reason.into(),
        };
        let sketch = self.sketch_pick_target.filter(|&id| self.selection == [id] && matches!(hit.part,Part::Face(_))
            && (!additive || self.doc.item(id).is_some_and(|i| i.reference_plane().is_some())));
        let owner = sketch.or(self.repair_view.filter(|_| self.repair_input() == Some(hit.body))).unwrap_or(hit.body);
        if !additive {
            self.selection.clear();
            self.part_owners.clear();
            self.unmapped_view_rows.clear();
            self.picks.clear();
        } else if let Some(i) = self.picks.iter().position(|p| (p.body, p.part) == (hit.body, hit.part)) {
            // The same part clicked again leaves the picks. A part that came into the selection
            // only with its picks leaves with the last of them, so the selection never falls to
            // the part's last row (review H, finding 7).
            let words = self.part_words(&hit).unwrap_or_else(|_| "the pick".into());
            self.picks.remove(i);
            if self.part_owners.contains(&owner) && !self.picks.iter().any(|p| p.body == hit.body) {
                self.part_owners.remove(&owner);
                self.selection.retain(|&id| id != owner);
            }
            let removed = format!("Removed {words} from the picks");
            return if self.selection.is_empty() { removed } else { format!("{removed}. {}", self.picked_status()) };
        }
        if !self.selection.contains(&owner) {
            self.part_owners.insert(owner);
            self.selection.push(owner);
        }
        self.picks.push(hit);
        if !self.bodies[&hit.body].current && !self.failures.contains_key(&hit.body) {
            return UPDATING_PICK.into();
        }
        status
    }

    pub(super) fn picked_status(&self) -> String {
        self.picks.last().map_or_else(|| self.selection_status(), |hit| {
            self.part_status(hit).unwrap_or_else(str::to_owned)
        })
    }

    /// What a click on this part would pick, in the document's words.
    pub(crate) fn part_words(&self, hit: &PickedPart) -> Result<String, &'static str> {
        let (item, mesh) = self.pickable_body(hit.body)?;
        let pick = self.doc.picked_surface(item, mesh, hit.mesh_hit())?;
        let kind = match pick.details.geometry {
            PartGeometry::Face(face) if face.normal.is_some() => "flat face",
            PartGeometry::Face(_) => "curved face",
            PartGeometry::Edge(_) => "edge",
        };
        Ok(match pick.details.description {
            Some(name) => name.to_owned(),
            None => format!("{kind} {}", pick.origin),
        })
    }

    /// A tool that waits for a pick in the view: a feature command pressed first, Mirror
    /// waiting for its plane, a hole from two edges, a section's face.
    pub(super) fn pick_tool_active(&self) -> bool {
        self.part_picking() && self.editor.is_none()
            && (self.feature_pick.is_some() || self.mirror_waiting() || self.plane_waiting() || self.edge_hole.is_some()
                || self.section_face_pending())
    }

    fn part_status(&self, hit: &PickedPart) -> Result<String, &'static str> {
        let mut status = format!("Selected {}", self.part_words(hit)?);
        if let Some(note) = self.failure_text(hit.body).or_else(|| self.change_notice(hit.body)) {
            status.push_str(". ");
            status.push_str(&note);
        }
        Ok(status)
    }

    pub(super) fn picked_delete_row(&self, hit: &PickedPart) -> Option<ItemId> {
        if self.doc.plain_delete_body(hit.body) { return Some(hit.body); }
        let built = self.bodies.get(&hit.body)?;
        let item = self.doc.item(hit.body)?;
        self.doc.picked_surface(item, &built.mesh, hit.mesh_hit()).ok()?.delete_row(built.current)
    }

    pub(super) fn delete_targets(&self) -> Result<Vec<ItemId>, &'static str> {
        const AMBIGUOUS: &str = "For this pick, select the feature in the tree, or use Shift+Delete for the whole part";
        let mut targets = Vec::new();
        let mut picked = None;
        for &row in &self.selection {
            let body = if self.repair_view == Some(row) { self.repair_input().unwrap_or(row) } else { row };
            if self.unmapped_view_rows.contains(&row) && !self.doc.plain_delete_body(row) { return Err(AMBIGUOUS); }
            let mut hits = self.picks.iter().filter(|hit| hit.body == body).peekable();
            if hits.peek().is_none() {
                if self.part_owners.contains(&row) || self.unmapped_view_rows.contains(&row) {
                    if !self.doc.plain_delete_body(row) { return Err(AMBIGUOUS); }
                    if picked.is_some_and(|id| id != row) { return Err(AMBIGUOUS); }
                    picked = Some(row);
                    continue;
                }
                targets.push(row);
            } else {
                for hit in hits {
                    let owner = self.picked_delete_row(hit).ok_or(AMBIGUOUS)?;
                    if picked.is_some_and(|id| id != owner) { return Err(AMBIGUOUS); }
                    picked = Some(owner);
                }
            }
        }
        if let Some(owner) = picked { targets.push(owner); }
        Ok(targets)
    }

    pub(super) fn picked_hint(&self) -> Option<String> {
        self.describe_part(self.picks.last()?).ok()
    }

    pub(super) fn pickable_body(&self, id: ItemId) -> Result<(&solid_model::Item, &Mesh), &'static str> {
        let Some(body) = self.bodies.get(&id) else {
            return Err("Wait for the body to rebuild before picking a part");
        };
        let Some(item) = self.displayed_items().into_iter().find(|i| i.id == id && (i.visible || self.repair_inputs().contains(&id))) else {
            return Err("Pick a visible part of its own");
        };
        Ok((item, &body.mesh))
    }

    fn describe_part(&self, hit: &PickedPart) -> Result<String, &'static str> {
        let (caption, hint) = self.part_caption(hit)?;
        Ok(format!("{caption}. {hint}"))
    }

    pub(super) fn part_caption(&self, hit: &PickedPart) -> Result<(String, &'static str), &'static str> {
        let (item, mesh) = self.pickable_body(hit.body)?;
        let pick = self.doc.picked_surface(item, mesh, hit.mesh_hit())?;
        let origin = pick.origin;
        let qualifier = if pick.details.approximate { "about " } else { "" };
        let message = match pick.details.geometry {
            PartGeometry::Edge(edge) => {
                (format!("Edge {origin}, {qualifier}{} mm", show_number(edge.length)), "Fillet rounds it, Chamfer bevels it")
            }
            PartGeometry::Face(face) => {
                // Written as the panel writes a body's numbers (N-088): to what the body bears.
                let area = match hit.mesh_hit().part {
                    solid_engine::MeshPart::Face(i) => mesh.shown_face_area(i, self.doc.sketch_miss(item.id))
                        .map_or_else(|| show_number(face.area), |a| crate::show_within(a.value, Some(a.error))),
                    _ => show_number(face.area),
                };
                if face.normal.is_some() {
                    (format!("Flat face {origin}, {qualifier}{area} mm2"), "Shell, Hole or Sketch on Face")
                } else {
                    (format!("Curved face {origin}, {qualifier}{area} mm2"), "Hole can drill on a cylinder. Shell and Sketch on Face need flat faces")
                }
            }
        };
        Ok(message)
    }

    pub(super) fn picked_note(&self) -> Option<String> {
        let (mut count, mut area, mut length) = (0, 0., 0.);
        let mut area_error = 0.;
        let mut approximate_edges = false;
        let mut approximate_faces = false;
        for hit in &self.picks {
            let mesh = &self.bodies.get(&hit.body)?.mesh;
            let details = mesh.picked_part(hit.mesh_hit()).ok()?;
            match details.geometry {
                PartGeometry::Face(face) => {
                    let shown = match hit.mesh_hit().part {
                        solid_engine::MeshPart::Face(i) => mesh.shown_face_area(i, self.doc.sketch_miss(hit.body)),
                        _ => None,
                    };
                    area += shown.map_or(face.area, |a| a.value);
                    area_error += shown.map_or(0., |a| a.error);
                    approximate_faces |= details.approximate;
                }
                PartGeometry::Edge(edge) => {
                    length += edge.length;
                    count += 1;
                    approximate_edges |= details.approximate;
                }
            }
        }
        let mut parts = Vec::new();
        for (n, noun, total, error, unit, approximate) in [(count, "edge", length, None, "mm", approximate_edges), (self.picks.len() - count, "face", area, Some(area_error), "mm2", approximate_faces)] {
            if n > 0 {
                let suffix = if n == 1 { "" } else { "s" };
                let qualifier = if approximate { "about " } else { "" };
                parts.push(format!("{n} {noun}{suffix}, {qualifier}{} {unit} in all", crate::show_within(total, error)));
            }
        }
        (!parts.is_empty()).then(|| format!("Picked: {}", parts.join(". ")))
    }
}

/// The status of a pick tool while the pointer rests on a part (N-090): the part a click
/// would pick is named before the tool's own words, and they come back when it leaves.
#[derive(Default)]
pub(super) struct PickHover {
    /// The status before the pointer came to rest on a part.
    base: Option<String>,
    /// The status this hover wrote, to tell it from one written since.
    shown: Option<String>,
    /// The right button's Select Other is said once a session.
    told_select_other: bool,
}

pub(super) const SELECT_OTHER_TIP: &str = "The right button offers Select Other, for a face or an edge behind it.";

impl App {
    pub(super) fn part_hover(&mut self, cx: &mut Cx, hit: Option<solid_viewport::view::PartHit>) {
        if !self.s.pick_tool_active() {
            self.pick_hover.base = None;
            self.pick_hover.shown = None;
            return;
        }
        let current = self.ui.label(cx, ids!(status)).text();
        let base = match (&self.pick_hover.shown, &self.pick_hover.base) {
            (Some(shown), Some(base)) if *shown == current => base.clone(),
            _ => current,
        };
        // Words only for the body the view drew: a build since then is named at the next move.
        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        let hit = hit.map(|h| PickedPart { body: h.body, part: h.part, point: h.point, normal: h.normal })
            .filter(|h| !viewport.drawn_mesh(h.body).is_some_and(|mesh|
                self.s.bodies.get(&h.body).is_none_or(|body| !Arc::ptr_eq(&mesh, &body.view))));
        let words = hit.and_then(|h| Some((self.s.part_words(&h).ok()?, h.part)));
        let text = match words {
            Some((words, part)) => {
                // Fillet and Chamfer take edges: a face under the pointer is named as one.
                let edges_only = self.s.feature_pick.is_some_and(|p| matches!(p.tool,
                    commands::picking::FeaturePicker::Finish(Finish::Fillet | Finish::Chamfer)));
                let words = if edges_only && matches!(part, Part::Face(_)) {
                    format!("{words}, a face; this tool picks edges")
                } else { words };
                let mut text = format!("Under the pointer: {words}. {base}");
                if !std::mem::replace(&mut self.pick_hover.told_select_other, true) {
                    text = format!("{} {SELECT_OTHER_TIP}", text.trim_end());
                }
                text
            }
            None => base.clone(),
        };
        self.show_status(cx, &text);
        self.pick_hover.shown = Some(text);
        self.pick_hover.base = Some(base);
    }

    /// A pick from Select Other has the same recipient as a pick in the view.
    pub(super) fn accept_pointer_part(&mut self, cx: &mut Cx, hit: PickedPart, additive: bool) {
        if self.s.waiting_for_repair_input() {
            let reason = self.s.repair_inputs().into_iter().find_map(|id| self.s.missing_input_notice(id));
            self.status(cx, reason.as_deref().unwrap_or("The repair input is still building. Pick it when it appears."));
        } else if self.s.edge_hole.is_some() {
            self.pick_edge_hole(cx,hit);
        } else if self.s.section_face_pending() {
            self.choose_section_face(cx, Some((hit.body,hit.part)));
        } else if self.s.mirror_waiting() {
            self.mirror_face(cx, hit);
        } else if self.s.plane_waiting() {
            self.plane_face(cx, hit, additive);
        } else if self.s.measuring() {
            self.measure_click(cx,measurement::Hit {body:hit.body,point:hit.point,part:Some(hit.part)});
        } else {
            self.command(cx,Command::Part(Some(hit),additive));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solid_engine::Engine;

    fn box_with_parts(s: &mut State) -> ItemId {
        let id = s.doc.add(ShapeKind::Box);
        s.accept_body(id, MeshEngine::new().build(&s.doc.solid_of(id).unwrap()));
        id
    }

    #[test]
    fn a_face_and_rim_picked_on_the_preview_survive_the_swap_to_true_topology() {
        let mut s = State::default();
        let id = s.doc.add(ShapeKind::Cylinder);
        s.doc.set_shape(id, Shape::Cylinder { radius: 3., height: 20. });
        let solid = s.doc.solid_of(id).unwrap();
        let preview = MeshEngine::mesh_only().build(&solid).unwrap();
        let top = [0., 10., 0.];
        let normal = [0., 1., 0.];
        let rim = [3., 10., 0.];
        let face = Part::Face(preview.face_at(top, normal).unwrap());
        let edge = Part::Edge(preview.edge_at(rim).unwrap());
        s.accept_body(id, Ok(preview));
        s.pick_part(Some(PickedPart { body: id, part: face, point: top, normal }), false);
        s.pick_part(Some(PickedPart { body: id, part: edge, point: rim, normal }), true);
        s.accept_body(id, MeshEngine::new().build(&solid));
        assert_eq!(s.picks.len(), 2);
        assert_eq!(s.picks[0].point, top);
        assert_eq!(s.picks[1].point, rim);
        let mesh = &s.bodies[&id].mesh;
        assert!(mesh.exact);
        let Part::Face(f) = s.picks[0].part else { panic!("lost face") };
        let Part::Edge(e) = s.picks[1].part else { panic!("lost rim") };
        assert_eq!(mesh.face_info[f as usize].normal, Some(normal));
        assert!((mesh.edge_info[e as usize].length - 6. * std::f64::consts::PI).abs() < 1e-5);
    }

    #[test]
    fn selection_status_gains_the_exact_face_name_only_while_that_pick_is_still_shown() {
        for interrupted in [false, true] {
            let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
            let id = app.s.doc.add(ShapeKind::Box);
            let solid = app.s.doc.tagged_solid_of(id).unwrap();
            let preview = MeshEngine::mesh_only().build(&solid).unwrap();
            let exact = MeshEngine::new().build(&solid).unwrap();
            let point = [0.,10.,0.];
            let normal = [0.,1.,0.];
            let part = Part::Face(preview.face_at(point,normal).unwrap());
            app.s.accept_body(id, Ok(preview));
            let first = app.s.pick_part(Some(PickedPart { body:id, part, point, normal }), false);
            assert_eq!(first, "Selected flat face of Box 1");
            app.status(&mut cx, if interrupted { "Front view" } else { &first });
            app.queue_replacement(&cx,id,exact,true);
            let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
            while !app.s.bodies[&id].mesh.exact {
                assert!(std::time::Instant::now() < deadline);
                app.take_built(&mut cx);
                std::thread::yield_now();
            }
            let expected = if interrupted { "Front view" } else { "Selected the top of Box 1" };
            assert_eq!(app.ui.label(&cx,ids!(status)).text(), expected);
        }
    }

    #[test]
    fn select_enables_part_picking_only_outside_the_editor_and_passes_the_engine_maps() {
        let mut s = State::default();
        let b = box_with_parts(&mut s);
        let built = &s.bodies[&b];
        assert_eq!(built.view.face_of, built.mesh.face_of);
        assert_eq!(built.view.edge_of, built.mesh.edge_of);
        for tool in [Tool::Move, Tool::Rotate, Tool::Select] {
            s.tool = tool;
            assert_eq!(s.part_picking(), tool == Tool::Select);
        }
        s.new_sketch(Plane::Xy);
        assert!(!s.part_picking());
    }

    fn edge(body: ItemId, i: u32) -> PickedPart {
        PickedPart { body, part: Part::Edge(i), point: [1., 2., 3.], normal: [0.; 3] }
    }

    #[test]
    fn clicks_replace_shift_toggles_individual_parts_and_empty_space_clears_them() {
        let mut s = State::default();
        s.tool = Tool::Select;
        let a = box_with_parts(&mut s);
        let b = box_with_parts(&mut s);
        s.pick_part(Some(edge(a, 0)), false);
        s.pick_part(Some(edge(a, 1)), true);
        s.pick_part(Some(edge(b, 0)), true);
        assert_eq!(s.picks, [edge(a, 0), edge(a, 1), edge(b, 0)]);
        assert_eq!(s.selection, [a, b]);
        s.pick_part(Some(PickedPart { point: [2.; 3], ..edge(a, 0) }), true);
        assert_eq!(s.picks, [edge(a, 1), edge(b, 0)]);
        s.pick_part(Some(edge(b, 1)), false);
        assert_eq!(s.picks, [edge(b, 1)]);
        assert_eq!(s.selection, [b]);
        for additive in [true, false] {
            s.pick_part(Some(edge(b, 0)), false);
            s.pick_part(None, additive);
            assert!(s.picks.is_empty());
        }
    }

    #[test]
    fn selection_changes_and_rebuilds_prune_only_the_affected_bodys_parts() {
        let mut s = State::default();
        s.tool = Tool::Select;
        let a = box_with_parts(&mut s);
        let b = box_with_parts(&mut s);
        s.next_job();
        s.pick_part(Some(edge(a, 0)), false);
        s.pick_part(Some(edge(b, 0)), true);
        s.select_all();
        assert_eq!(s.picks.len(), 2);
        s.selection = vec![a];
        s.retain_visible_selection();
        assert_eq!(s.picks, [edge(a, 0)]);
        s.pick_part(Some(edge(b, 0)), true);
        s.doc.set_shape(b, Shape::Box { width: 10., height: 8., depth: 6. });
        s.next_job();
        assert_eq!(s.picks, [edge(a, 0)]);
        s.doc.undo();
        s.next_job();
        s.set_visible(a, false);
        assert!(s.picks.is_empty());
    }

    #[test]
    fn the_status_explains_a_picked_part_and_the_note_sums_its_measurements() {
        let mut s = State::default();
        s.tool = Tool::Select;
        let b = box_with_parts(&mut s);
        let mesh = s.bodies[&b].mesh.clone();
        let mut edges = mesh.edge_info.iter().enumerate().filter(|(_, e)| e.length == 40.);
        let a = edge(b, edges.next().unwrap().0 as u32);
        s.pick_part(Some(a), false);
        assert_eq!(s.picked_hint().unwrap(), "Edge of Box 1, 40 mm. Fillet rounds it, Chamfer bevels it");
        s.pick_part(Some(edge(b, edges.next().unwrap().0 as u32)), true);
        assert_eq!(s.picked_note().unwrap(), "Picked: 2 edges, 80 mm in all");
        let (i, face) = mesh.face_info.iter().enumerate().find(|(_, f)| f.area == 1200.).unwrap();
        let hit = PickedPart { body: b, part: Part::Face(i as u32), point: face.middle, normal: face.normal.unwrap() };
        s.pick_part(Some(hit), false);
        assert_eq!(s.picked_hint().unwrap(), "Flat face of Box 1, 1200 mm2. Shell, Hole or Sketch on Face");
        assert_eq!(s.picked_note().unwrap(), "Picked: 1 face, 1200 mm2 in all");
    }
}

#[cfg(test)]
mod replacements {
    use super::*;
    use solid_engine::Engine;

    fn bracket() -> (State, ItemId, Arc<Mesh>, Arc<Mesh>) {
        let mut s = State::default();
        s.doc = Document::open(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../samples/bracket.solid")).unwrap();
        let id = s.doc.roots()[0].id;
        let solid = s.doc.solid_of(id).unwrap();
        (s, id, MeshEngine::mesh_only().build(&solid).unwrap(), MeshEngine::new().build(&solid).unwrap())
    }

    #[test]
    fn a_lost_bracket_pick_cannot_round_the_whole_body() {
        let (mut s, id, preview, exact) = bracket();
        let (i, edge) = preview.edge_info.iter().enumerate().find(|(_, e)| exact.edge_at(e.middle).is_none()).unwrap();
        let hit = PickedPart { body: id, part: Part::Edge(i as u32), point: edge.middle, normal: [0.; 3] };
        s.accept_body(id, Ok(preview));
        s.pick_part(Some(hit), false);
        let notice = s.accept_body(id, Ok(exact));
        assert!(s.modifier_job(Finish::Fillet).is_err(), "lost pick widened the fillet");
        assert!(notice.unwrap().contains("pick"));
    }

    #[test]
    fn adjoining_preview_parts_that_become_one_are_counted_and_toggled_once() {
        let solid = solid_engine::Solid::Fillet {
            solid: Box::new(solid_engine::Solid::Box { size: [20., 12., 16.] }),
            radius: 2., edges: vec![[0., 6., 8.], [10., 0., 8.]],
        };
        let preview = MeshEngine::mesh_only().build(&solid).unwrap();
        let exact = MeshEngine::new().build(&solid).unwrap();
        for faces in [false, true] {
            let mut s = State::default();
            let id = s.doc.add(ShapeKind::Box);
            s.accept_body(id, Ok(preview.clone()));
            for i in if faces { [2, 3] } else { [7, 8] } {
                let (part, point, normal) = if faces {
                    let f = &preview.face_info[i];
                    (Part::Face(i as u32), f.middle, f.normal.unwrap())
                } else { (Part::Edge(i as u32), preview.edge_info[i].middle, [0.; 3]) };
                s.pick_part(Some(PickedPart { body: id, part, point, normal }), true);
            }
            s.accept_body(id, Ok(exact.clone()));
            // The faces merge. The two tangent edges remain distinct members.
            let count = if faces { 1 } else { 2 };
            assert_eq!(s.picks.len(), count);
            assert!(s.picked_note().unwrap().starts_with(&format!("Picked: {count} ")));
            s.pick_part(Some(s.picks[0]), true);
            assert_eq!(s.picks.len(), count - 1);
        }
    }

    #[test]
    #[ignore = "manual release timing"]
    fn time_bracket_replacement_with_a_picked_face_and_edge_and_section() {
        let (s, id, preview, exact) = bracket();
        let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
        app.s = s;
        let face = preview.face_info.iter().enumerate().find(|(_, f)| f.normal.is_some_and(|n| exact.face_at(f.middle, n).is_some())).unwrap();
        let edge = preview.edge_info.iter().enumerate().find(|(_, e)| exact.edge_at(e.middle).is_some()).unwrap();
        let picks = [
            PickedPart { body: id, part: Part::Face(face.0 as u32), point: face.1.middle, normal: face.1.normal.unwrap() },
            PickedPart { body: id, part: Part::Edge(edge.0 as u32), point: edge.1.middle, normal: [0.; 3] },
        ];
        let mut times = Vec::new();
        let mut elapsed = Vec::new();
        for _ in 0..15 {
            app.s.picks.clear();
            app.s.accept_body(id, Ok(preview.clone()));
            for p in picks { app.s.pick_part(Some(p), true); }
            if app.s.view_section().is_none() { app.s.toggle_section(); }
            app.show_scene(&mut cx);
            let start = std::time::Instant::now();
            app.queue_replacement(&cx, id, exact.clone(), true);
            let submit = start.elapsed();
            let ready = app.replacements.as_ref().unwrap().ready.recv_timeout(crate::worker_failures::GATE_WAIT).unwrap();
            let commit = std::time::Instant::now();
            assert!(app.publish_replacement(&mut cx, ready, &mut Vec::new()));
            app.show_scene(&mut cx);
            app.refresh_measure(&mut cx);
            app.refresh_pick_labels(&mut cx);
            times.push((submit + commit.elapsed()).as_micros());
            elapsed.push(start.elapsed().as_micros());
            assert_eq!(app.s.picks.len(), 2);
        }
        times.sort_unstable();
        elapsed.sort_unstable();
        eprintln!("including worker wait: {} us median", elapsed[7]);
        eprintln!("bracket: {} triangles, median {} us, samples {:?}", exact.indices.len()/3, times[7], times);
    }
}

#[cfg(test)]
#[test]
fn a_completed_refinement_waits_for_release_before_changing_the_drag_pivot_or_mesh() {
    use std::time::Instant;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let id = app.s.doc.add(ShapeKind::Cylinder);
    let (send, wake) = std::sync::mpsc::channel();
    app.s.worker = Some(DisplayWorker::new(move || { let _ = send.send(()); }));
    app.document_changed(&mut cx);
    wake.recv_timeout(crate::worker_failures::GATE_WAIT).unwrap();
    app.take_built(&mut cx);
    let preview = app.s.bodies[&id].mesh.clone();
    assert!(!preview.exact);
    wake.recv_timeout(crate::worker_failures::GATE_WAIT).unwrap();
    app.s.selection = vec![id];
    let ui_builds = VIEW_MESH_BUILDS.with(|n| n.get());
    app.s.drag_begin();
    app.take_built(&mut cx);
    assert!(Arc::ptr_eq(&preview, &app.s.bodies[&id].mesh));
    app.drag_end(&mut cx);
    let deadline = Instant::now() + crate::worker_failures::GATE_WAIT;
    while !app.s.bodies[&id].mesh.exact {
        assert!(Instant::now() < deadline);
        app.take_built(&mut cx);
        std::thread::yield_now();
    }
    assert_eq!(VIEW_MESH_BUILDS.with(|n| n.get()), ui_builds, "replacement mesh prepared on the UI thread");
}

#[cfg(test)]
#[test]
fn a_face_that_disappears_does_not_rebind_to_a_distant_surface() {
    use solid_engine::Engine;
    let mut s = State::default();
    let id = s.doc.add(ShapeKind::Box);
    let make = |z| MeshEngine::mesh_only().build(&solid_engine::Solid::Box { size: [10., 10., z] }).unwrap();
    let before = make(20.);
    let point = [0., 0., 10.];
    let normal = [0., 0., 1.];
    let part = Part::Face(before.face_at(point, normal).unwrap());
    s.accept_body(id, Ok(before));
    s.pick_part(Some(PickedPart { body: id, part, point, normal }), false);
    let notice = s.accept_body(id, Ok(make(4.)));
    assert!(s.picks.is_empty(), "picked face jumped to another surface");
    assert!(notice.is_some());
}

#[cfg(test)]
#[test]
fn clearing_the_last_part_only_allows_all_edges_after_an_explicit_body_pick() {
    use solid_engine::Engine;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let id = app.s.doc.add(ShapeKind::Box);
    app.s.accept_body(id, MeshEngine::new().build(&app.s.doc.solid_of(id).unwrap()));
    let hit = PickedPart { body: id, part: Part::Edge(0), point: [0.; 3], normal: [0.; 3] };
    for toggle in [true, false] {
        app.s.pick_part(Some(hit), false);
        if toggle { app.s.pick_part(Some(hit), true); } else { app.s.choose_tool(Tool::Move); }
        assert!(app.s.modifier_job(Finish::Fillet).is_err(), "cleared part widened the recipe");
        app.pick(&mut cx, Some(id), false);
        assert!(app.s.modifier_job(Finish::Fillet).is_ok());
    }
}

#[cfg(test)]
#[test]
fn a_point_pick_on_two_indistinguishable_copies_survives_a_replacement() {
    use solid_engine::{Engine, NodeTag, PatternStep, Solid};
    let row = Solid::Pattern {
        solid: Solid::Box { size: [10.;3] }.tagged(NodeTag::new(1,"Box")).into(),
        step: PatternStep::Linear([20.,0.,0.]), count: 2,
    }.tagged(NodeTag::new(2,"Pattern"));
    let mesh = MeshEngine::new().build(&row).unwrap();
    let p = PickedPart { body: 2, part: Part::Edge(0), point: mesh.edge_info[0].middle, normal: [0.;3] };
    assert_eq!(rebind(p, &mesh, &mesh), Some(p));
}

#[cfg(test)]
#[test]
fn trimming_one_end_of_a_unique_edge_preserves_the_pick_on_what_is_left() {
    use solid_engine::{BoolMode, Engine, NodeTag, Solid};
    let plate = Solid::Box { size: [60.,10.,40.] }.tagged(NodeTag::new(1,"Plate"));
    let trim = Solid::Placed { solid: Solid::Box { size:[20.,20.,20.] }.tagged(NodeTag::new(2,"Tool")).into(),
        position:[30.,0.,20.], rotation:[0.;3] };
    let mut engine = MeshEngine::new();
    let before = engine.build(&plate).unwrap();
    let after = engine.build(&Solid::Boolean { mode:BoolMode::Difference, a:plate.into(),
        tools:vec![trim] }.tagged(NodeTag::new(3,"Cut"))).unwrap();
    let point = [30.,5.,18.];
    let pick = PickedPart { body:3, part:Part::Edge(before.edge_at(point).unwrap()), point, normal:[0.;3] };
    let hit = rebind(pick, &before, &after).expect("the original faces still share exactly one edge");
    assert_eq!(hit.part, Part::Edge(after.edge_at([30.,5.,0.]).unwrap()));
    assert!((hit.point[2] - 10.).abs() < 1e-5);
}

#[cfg(test)]
#[test]
fn triangle_picks_label_each_approximate_length_area_and_mixed_total() {
    use solid_engine::Engine;
    let mut s = State::default();
    for exact in [true,false] {
        let id=s.doc.add(ShapeKind::Cylinder);
        let mut engine=if exact {MeshEngine::new()} else {MeshEngine::mesh_only()};
        let mesh=engine.build(&s.doc.solid_of(id).unwrap()).unwrap();
        let face=mesh.face_info.iter().position(|f| f.normal.is_some()).unwrap();
        s.accept_body(id,Ok(mesh));
        for part in [Part::Face(face as u32),Part::Edge(0)] {
            let hit=PickedPart{body:id,part,point:[0.;3],normal:[0.,1.,0.]};
            assert_eq!(s.describe_part(&hit).unwrap().contains("about "),!exact);
            s.picks.push(hit);
        }
    }
    let note=s.picked_note().unwrap();
    assert!(note.contains("2 edges, about ") && note.contains("2 faces, about "),"{note}");
}

#[cfg(test)]
#[test]
fn a_click_on_the_displayed_body_survives_the_edit_rebuild_and_hole_explains_the_wait() {
    use solid_engine::Engine;
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let id = app.s.doc.add(ShapeKind::Box);
    let job = app.s.next_job().unwrap();
    let old = MeshEngine::new().build(&job.bodies[0].1).unwrap();
    app.s.accept_body(id, Ok(old.clone()));
    app.s.doc.set_shape(id, Shape::Box { width: 42., height: 24., depth: 30. });
    let job = app.s.next_job().unwrap();
    let point = [0., 10., 0.];
    let normal = [0., 1., 0.];
    let part = Part::Face(old.face_at(point, normal).unwrap());
    let hit = PickedPart { body: id, point, part, normal };
    app.s.pick_part(Some(hit), false);
    assert_eq!(app.s.picks, [hit], "a click on the still-displayed mesh was refused");
    assert!(app.s.modifier_job(Finish::Hole).err().unwrap().contains("rebuild"));
    let exact = MeshEngine::new().build(&job.bodies[0].1).unwrap();
    app.queue_replacement(&cx, id, exact.clone(), true);
    let ready = app.replacements.as_ref().unwrap().ready.recv_timeout(crate::worker_failures::GATE_WAIT).unwrap();
    assert!(app.publish_replacement(&mut cx, ready, &mut Vec::new()));
    assert_eq!(app.s.picks[0].point, [0., 12., 0.]);
    assert_eq!(app.s.picks[0].part, Part::Face(exact.face_at([0.,12.,0.], normal).unwrap()));
    assert!(app.s.modifier_job(Finish::Hole).is_ok());
}

#[cfg(test)]
mod delete_picks {
    use super::*;
    use solid_engine::Engine;

    fn boss() -> (State, ItemId, ItemId, ItemId) {
        let mut s = State::default();
        let plate = s.doc.add(ShapeKind::Box);
        let tool = s.doc.add(ShapeKind::Cylinder);
        s.doc.set_position(plate, [0.; 3]);
        s.doc.set_position(tool, [0., 10., 0.]);
        let union = s.doc.combine(CombineMode::Union, &[plate, tool]).unwrap();
        let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(union).unwrap()).unwrap();
        assert!(mesh.exact);
        s.accept_body(union, Ok(mesh));
        (s, plate, tool, union)
    }

    fn face(s: &State, body: ItemId, owner: ItemId) -> PickedPart {
        let mesh = &s.bodies[&body].mesh;
        let index = (0..mesh.face_info.len()).find(|&i|
            mesh.face_name(i).is_some_and(|n| n.faces[0].item == owner)).unwrap();
        PickedPart { body, part: Part::Face(index as u32), point: mesh.face_info[index].middle,
            normal: mesh.face_info[index].normal.unwrap_or([0.; 3]) }
    }

    #[test]
    fn selecting_a_ribs_row_lights_the_rib_and_not_the_base() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../tools/gate/parts/f1.solid");
        let mut s = State::default();
        s.doc = solid_model::Document::from_json(&std::fs::read_to_string(path).unwrap()).unwrap();
        let rib = s.doc.items().iter().find(|i| i.name == "Rib 1").unwrap().id;
        let root = combine::root_of(&s.doc, rib).unwrap().id;
        let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(root).unwrap()).unwrap();
        assert!(mesh.exact);
        s.accept_body(root, Ok(mesh.clone()));
        s.selection = vec![rib];
        s.lit_feature = Some(rib);
        let lit: Vec<_> = s.highlighted_parts().into_iter().map(|(_, part)| {
            let Part::Face(i) = part else { panic!("{part:?}") };
            mesh.face_description(i as usize).unwrap().to_owned()
        }).collect();
        assert_eq!(lit, ["the side of Rib 1 along Line 1", "the start of Rib 1", "the end of Rib 1"]);
    }

    #[test]
    fn stock_and_added_faces_light_their_rows_in_both_directions_without_becoming_command_picks() {
        let (mut s,plate,tool,union)=boss();
        let stock=face(&s,union,plate);
        let added=face(&s,union,tool);
        s.pick_part(Some(added),false);
        s.pick_part(Some(stock),true);
        let lit: Vec<_>=s.tree_rows().into_iter().filter(|r|r.selected).map(|r|r.id).collect();
        assert_eq!(lit,[plate,union]);
        s.picks.clear();
        for (row,expected,excluded) in [(plate,stock,added),(tool,added,stock),(union,added,stock)] {
            s.selection=vec![row];
            s.lit_feature=Some(row);
            let highlight=s.highlighted_parts();
            assert!(highlight.contains(&(union,expected.part)));
            assert!(!highlight.contains(&(union,excluded.part)));
            assert!(s.picks.is_empty());
        }
    }

    #[test]
    fn deleting_a_picked_plate_face_keeps_the_boss_and_deleting_the_boss_face_removes_the_union() {
        let (mut s, plate, tool, union) = boss();
        s.pick_part(Some(face(&s, union, plate)), false);
        let revision = s.doc.revision();
        assert!(s.delete_selection().starts_with("Nothing is deleted yet"));
        assert!(s.delete_question.take().unwrap().question().starts_with("Delete Box 1 and what is built on it: Union 1?"));
        assert_eq!(revision, s.doc.revision());
        s.pick_part(Some(face(&s, union, tool)), false);
        assert!(s.delete_selection().contains("Removed Union 1 with its tool Cylinder 1"));
        assert_eq!(s.doc.roots()[0].id, plate);
    }

    #[test]
    fn ambiguous_view_picks_leave_the_document_and_selection_untouched() {
        let (mut s, plate, tool, union) = boss();
        s.pick_part(Some(face(&s, union, plate)), false);
        s.pick_part(Some(face(&s, union, tool)), true);
        let rev = s.doc.revision();
        assert!(s.delete_selection().contains("select the feature in the tree"));
        assert_eq!(s.picks.len(), 2);
        s.bodies.get_mut(&union).unwrap().current = false;
        s.picks.pop();
        assert!(s.delete_selection().contains("select the feature in the tree"));
        let mesh = MeshEngine::mesh_only().build(&s.doc.solid_of(union).unwrap()).unwrap();
        s.accept_body(union, Ok(mesh));
        s.pick_part(Some(PickedPart {body: union, part: Part::Face(0), point: [0.;3], normal: [0.;3]}), false);
        assert!(s.delete_selection().contains("select the feature in the tree"));
        let unnamed = MeshEngine::new().build(&s.doc.solid_of(union).unwrap()).unwrap();
        assert!(unnamed.exact && unnamed.face_name(0).is_none());
        s.accept_body(union, Ok(unnamed));
        s.pick_part(Some(PickedPart {body: union, part: Part::Face(0), point: [0.;3], normal: [0.;3]}), false);
        assert!(s.delete_selection().contains("select the feature in the tree"));
        assert_eq!(rev, s.doc.revision());
        assert_eq!(s.selection, [union]);
    }
    #[test]
    fn the_rim_and_wall_of_a_named_hole_delete_one_hole_and_a_plain_mesh_box_still_deletes() {
        let mut s = State::default();
        let stock = s.doc.add(ShapeKind::Box);
        let hole = s.doc.hole(stock, 4., Some(3.), solid_engine::FacePick {
            point: [0.,10.,0.], normal: [0.,1.,0.] }).unwrap();
        let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(hole).unwrap()).unwrap();
        let rim = (0..mesh.edge_info.len()).find(|&i| mesh.edge_name(i)
            .is_some_and(|n| n.faces.iter().any(|f| f.item == stock) && n.faces.iter().any(|f| f.item == hole))).unwrap();
        s.accept_body(hole, Ok(mesh));
        let wall = face(&s, hole, hole);
        s.pick_part(Some(PickedPart {part: Part::Edge(rim as u32), ..wall}), false);
        s.pick_part(Some(wall), true);
        assert!(s.delete_selection().contains("Removed Hole 1"));
        assert_eq!(s.doc.roots()[0].id, stock);
        s.accept_body(stock, MeshEngine::mesh_only().build(&s.doc.solid_of(stock).unwrap()));
        s.pick_part(Some(PickedPart {body: stock, part: Part::Face(0), ..wall}), false);
        assert_eq!(s.delete_selection(), "Deleted Box 1");
    }

    #[test]
    fn deleting_a_blend_under_a_hole_keeps_the_hole_on_the_original_stock() {
        let mut s = State::default();
        let stock = s.doc.add(ShapeKind::Box);
        let blend = s.doc.fillet(stock, 1., vec![]).unwrap();
        let hole = s.doc.hole(blend, 3., None, solid_engine::FacePick {
            point: [0.,10.,0.], normal: [0.,1.,0.] }).unwrap();
        let mesh = MeshEngine::new().build(&s.doc.tagged_solid_of(hole).unwrap()).unwrap();
        s.accept_body(hole, Ok(mesh));
        s.pick_part(Some(face(&s, hole, blend)), false);
        assert!(s.delete_selection().starts_with("Removed Fillet 1"));
        assert_eq!(s.doc.inputs_of(hole)[0].id, stock);
    }

}

#[cfg(test)]
#[test]
fn a_flange_names_the_bore_bolt_walls_rims_and_top_by_what_made_them() {
    use solid_engine::{Engine,FacePick};
    use solid_model::{Axis,PatternKind};
    let (mut cx,mut app) = crate::tests::widget_tree_without_a_window();
    let s = &mut app.s;
    let disc = s.doc.add(ShapeKind::Cylinder);
    s.doc.set_shape(disc,Shape::Cylinder { radius:60., height:12. });
    s.doc.set_position(disc,[0.;3]);
    let hub = s.doc.add(ShapeKind::Cylinder);
    s.doc.set_shape(hub,Shape::Cylinder { radius:30., height:30. });
    s.doc.set_position(hub,[0.,20.,0.]);
    let stock = s.doc.combine(CombineMode::Union,&[disc,hub]).unwrap();
    let top = |p| FacePick { point:p,normal:[0.,1.,0.] };
    let bore = s.doc.hole(stock,12.,None,top([0.,35.,0.])).unwrap();
    let bolt = s.doc.hole(bore,6.,None,top([40.,6.,0.])).unwrap();
    let mut engine = MeshEngine::new();
    for patterned in [false,true] {
        let s = &mut app.s;
        let id = if patterned {
            s.doc.pattern(bolt,PatternKind::Circular { axis:Axis::Y, center:[0.;3], angle:360., count:4 }).unwrap()
        } else { bolt };
        let mesh = engine.build(&s.doc.tagged_solid_of(id).unwrap()).unwrap();
        assert!(mesh.exact);
        s.accept_body(id,Ok(mesh.clone()));
        for (p,normal,want) in [
            ([6.,0.,0.],[-1.,0.,0.],"Curved face of Hole 1"),
            ([43.,0.,0.],[-1.,0.,0.],"Curved face of Hole 2"),
            ([20.,35.,0.],[0.,1.,0.],"Flat face of Cylinder 2")
        ] {
            let part = Part::Face(mesh.face_at(p,normal).unwrap());
            let hit = PickedPart { body:id,part,point:p,normal };
            let text = s.describe_part(&hit).unwrap();
            assert!(text.starts_with(want), "patterned={patterned}: {text}");
            let Part::Face(index) = part else { unreachable!() };
            let name = mesh.face_description(index as usize).unwrap();
            let expected = format!("Selected {name}");
            assert_eq!(s.pick_part(Some(hit), false), expected, "patterned={patterned}");
            assert_eq!(s.selection, [id], "the command still operates on the displayed body");
        }
        let p = [6.,35.,0.];
        let part = Part::Edge(mesh.edge_at(p).unwrap());
        let hit = PickedPart { body:id,part,point:p,normal:[0.;3] };
        let text = s.describe_part(&hit).unwrap();
        assert!(text.contains("Cylinder 2") && text.contains("Hole 1"),"{text}");
        let Part::Edge(index) = part else { unreachable!() };
        let name = mesh.edge_description(index as usize).unwrap();
        assert!(name.contains("Cylinder 2") && name.contains("Hole 1"), "{name}");
        assert_eq!(s.pick_part(Some(hit), true), format!("Selected {name}"));
        let remaining = s.picks[0];
        let Part::Face(index) = remaining.part else { unreachable!() };
        assert_eq!(s.pick_part(Some(hit), true),
            format!("Removed {name} from the picks. Selected {}", mesh.face_description(index as usize).unwrap()));
        assert_eq!(s.pick_part(None, false), "Nothing selected");
        s.picks.clear();
        s.clear_measurement();
        s.choose_tool(measurement::Tool::Measure);
        let face = Part::Face(mesh.face_at([6.,0.,0.],[-1.,0.,0.]).unwrap());
        // The selection hint and the axis readout use the same generating feature.
        app.measure_click(&mut cx,measurement::Hit { body:id,part:Some(face),point:[6.,0.,0.] });
        assert!(app.s.measurement.status().starts_with("Axis of Hole 1:"));
    }
}

impl State {
    /// Tree highlighting is visual only. It must never supply edges to Fillet or faces to Hole.
    pub(super) fn highlighted_parts(&self) -> Vec<(ItemId, Part)> {
        let mut parts: Vec<_> = self.picks.iter().map(|p|(p.body,p.part)).collect();
        let Some(row) = self.lit_feature.filter(|r|self.selection==[*r]) else { return parts };
        let Some(root) = combine::root_of(&self.doc,row) else { return parts };
        let body = self.rollback_body().filter(|&id| combine::root_of(&self.doc,id).is_some_and(|r|r.id==root.id)).unwrap_or(root.id);
        if let Some(built) = self.bodies.get(&body).filter(|b| b.current && b.mesh.exact) {
            parts.extend(self.doc.feature_faces(body, row, &built.mesh).map(|face| (body, Part::Face(face))));
        }
        parts
    }
}
