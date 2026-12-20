//! What `handle_actions` does: the widgets' actions (buttons, fields, the tree, the view, menus and dialogs).

use super::*;
use crate::commands::FieldCommit;
use crate::panel_text::{Answer, SIZE_FIELD};

pub(super) fn part_pick_body(action: &ViewportAction) -> Option<ItemId> {
    match action {
        ViewportAction::PickPart { body, .. } | ViewportAction::PickSurface { body, .. } => Some(*body),
        ViewportAction::Inspect(hit) => Some(hit.body),
        ViewportAction::Context { hit: Some(hit), .. } => Some(hit.body),
        _ => None,
    }
}

pub(super) enum TreeInput {
    Context(ItemId, bool, Vec2d),
    Pick(ItemId, bool, bool, bool),
    Name(ItemId, bool, bool, bool),
    Visibility(ItemId, bool),
}

/// The colours of the properties panel's swatches, in order.
pub(crate) const SWATCHES: [[u8; 3]; 8] = [
    [0xa8, 0xb2, 0xc0],
    [0xc4, 0xaa, 0x78],
    [0x8c, 0xb4, 0x96],
    [0xbe, 0x8c, 0x8c],
    [0x96, 0xa0, 0xc8],
    [0xd9, 0xc3, 0x6a],
    [0x6f, 0xa8, 0xc9],
    [0xd9, 0x8a, 0x5b],
];

impl App {
    /// What `handle_actions` does.
    pub(crate) fn apply_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        self.note_panel_changes(cx, actions);
        if self.hold_action_batch(cx, actions, false) { return; }
        self.apply_action_batch(cx, actions, false, None);
        // Direct activation can have no raw press. Finish the departure
        // after its button or row has had its chance to answer.
        if actions.iter().filter_map(|a| a.as_widget_action()).any(|a| {
            matches!(a.cast::<ButtonAction>(), ButtonAction::Clicked(_))
                || matches!(a.cast::<PortalListAction>(), PortalListAction::ItemClicked { .. })
        }) {
            self.end_field_departure(cx);
        }
    }

    pub(super) fn apply_action_batch(&mut self, cx: &mut Cx, actions: &Actions, fields_done: bool, tree: Option<Vec<TreeInput>>) {
        // A widget can be activated directly, without a raw press.
        if self.entry_end.is_some() && actions.iter().filter_map(|a| a.as_widget_action()).any(|a| {
            matches!(a.cast::<ButtonAction>(), ButtonAction::Clicked(_))
                || matches!(a.cast::<ViewportAction>(), ViewportAction::Pick { .. } | ViewportAction::PickSurface { .. }
                    | ViewportAction::PickPart { .. } | ViewportAction::Inspect(_) | ViewportAction::Context { .. })
                || matches!(a.cast::<PortalListAction>(), PortalListAction::ItemClicked { .. } | PortalListAction::ItemContextMenu { .. })
        }) {
            self.clear_entry_end(cx);
        }
        if self.close_prompt_actions(cx, actions) { return; }
        // N-348: a field's typed text in hand while the editor's gate is closed: its exit, and
        // every input here that would take it first, are refused whole, before anything else.
        if !fields_done && self.refuse_field_entry(cx, actions) { return; }
        // N-393, law B: a batch of the open ask's Size field is the ask's, replayed or not.
        let size_taken = !fields_done && self.ask_holds_size(cx, actions);
        if self.take_menu_command(cx, actions) || self.choice_clicked(cx, actions) { return; }
        if self.s.open_elsewhere.is_some() {
            if self.ui.button(cx, ids!(open_anyway)).clicked(actions) {
                self.answer_open_elsewhere(cx, true);
            } else if self.ui.button(cx, ids!(cancel_open)).clicked(actions) {
                self.answer_open_elsewhere(cx, false);
            }
            return;
        }
        if self.handle_save_choices(cx, actions) { return; }
        // A platform can deliver focus loss alongside the click. Save owns
        // that blur and its receipt. Let it see the original visit and text.
        if self.s.path.is_some() && self.ui.button(cx, ids!(save_doc)).clicked(actions) {
            self.command(cx, Command::Save);
            return;
        }
        // Fields first: a click elsewhere takes the focus from a field in the same batch, and
        // its value belongs to the item that was selected before the click.
        if self.s.file.is_none() && self.s.accepts_commands() {
            let revision = self.s.doc.revision();
            let commit = if fields_done { FieldCommit::Nothing } else { self.commit_fields(cx, Some(actions)) };
            match commit {
                // N-360: the batch that would take a refused field stops with it, whole.
                FieldCommit::Refused => return,
                FieldCommit::Taken => if let Some((command, original, selection)) = self.waiting_for_field.take() {
                    if original == revision && selection == self.s.inputs().rows() { self.execute_command(cx, command); }
                },
                FieldCommit::Nothing => {}
            }
            if self.input_is_held() {
                self.defer_action_batch(cx, actions, true, tree, size_taken);
                return;
            }
            if !size_taken { self.size_action(cx, actions); }
        }
        if self.delete_question_actions(cx, actions) { return; }
        if self.pattern_choice_actions(cx, actions) { return; }
        if self.plane_choice_actions(cx, actions) { return; }
        if self.working_actions(cx, actions) { return; }
        self.section_actions(cx, actions);
        self.display_actions(cx, actions);

        self.toolbar_actions(cx, actions);

        if self.s.file.is_some() {
            if actions.iter().any(|a| a.downcast_ref::<FileDialogAction>().is_some()) { self.s.asked = None; }
            return;
        }
        if self.s.accepts_commands() {
            let mut clicked = None;
            self.ui.widget(cx, ids!(constraint_rows)).children(&mut |id, row| {
                if let Some(keys) = row.as_button().clicked_modifiers(actions) {
                    clicked = Some((id.0, keys.shift));
                }
            });
            if let Some((id, shift)) = clicked {
                self.pick_label(cx, id, shift, None);
            }
        }

        self.viewport_actions(cx, actions);

        if !self.s.accepts_commands() {
            return;
        }

        for input in tree.unwrap_or_else(|| self.read_tree_actions(cx, actions)) {
            self.click_receipt(dimensions::ask::Click::TreeRow);
            self.apply_tree_input(cx, input);
        }
        self.property_actions(cx, actions);
        self.file_dialog_actions(cx, actions);
    }

    /// The sketch relation buttons, the command buttons beside them and Delete.
    fn toolbar_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let clicked = |ui: &WidgetRef, cx: &mut Cx, id: &[LiveId]| ui.button(cx, id).clicked(actions);
        use dimensions::Command as Relation;
        for (id, relation) in [
            (ids!(sketch_midpoint), Relation::Midpoint),
            (ids!(sketch_horizontal), Relation::Horizontal),
            (ids!(sketch_vertical), Relation::Vertical),
            (ids!(sketch_coincident), Relation::Coincident),
            (ids!(sketch_parallel), Relation::Parallel),
            (ids!(sketch_perpendicular), Relation::Perpendicular),
            (ids!(sketch_tangent), Relation::Tangent),
            (ids!(sketch_equal), Relation::Equal),
            (ids!(sketch_fix), Relation::Fix),
            (ids!(sketch_dimension), Relation::Dimension),
        ] {
            if clicked(&self.ui, cx, id) {
                self.command(cx, Command::Sketch(SketchCommand::Constrain(relation)));
            }
        }
        for &(id, command) in Self::TOOLBAR_COMMANDS {
            if clicked(&self.ui, cx, id) {
                self.click_receipt(dimensions::ask::Click::Button);
                self.command(cx, command);
            }
        }

        if let Some(keys) = self.ui.button(cx, ids!(delete)).clicked_modifiers(actions) {
            self.command(cx, if keys.shift { Command::DeletePart } else { Command::Delete });
        }
    }

    pub(super) const TOOLBAR_COMMANDS: &'static [(&'static [LiveId], Command)] =
        &[
            (ids!(convert), Command::Sketch(SketchCommand::Part(part_sketch::Action::Convert))),
            (ids!(replace_edge), Command::Sketch(SketchCommand::Part(part_sketch::Action::Replace))),
            (ids!(release_edge), Command::Sketch(SketchCommand::Part(part_sketch::Action::Release))),
            (ids!(sketch_front), Command::Sketch(SketchCommand::New(Plane::Xy))),
            (ids!(sketch_top), Command::Sketch(SketchCommand::New(Plane::Xz))),
            (ids!(sketch_right), Command::Sketch(SketchCommand::New(Plane::Yz))),
            (ids!(sketch_on_face), Command::Finish(Finish::SketchOnFace)),
            (ids!(fillet), Command::Finish(Finish::Fillet)),
            (ids!(chamfer), Command::Finish(Finish::Chamfer)),
            (ids!(shell), Command::Finish(Finish::Shell)),
            (ids!(hole), Command::Finish(Finish::Hole)),
            (ids!(linear_pattern), Command::Pattern(patterns::PatternTool::Linear)),
            (ids!(circular_pattern), Command::Pattern(patterns::PatternTool::Circular)),
            (ids!(mirror), Command::Pattern(patterns::PatternTool::Mirror)),
            (ids!(roll_back), Command::RollBack),
            (ids!(roll_forward), Command::RollForward),
            (ids!(add_plane), Command::Plane),
            (ids!(remove_feature), Command::RemoveFeature),
            (ids!(use_pick), Command::UsePick),
            (ids!(edit_edges), Command::EditEdges),
            (ids!(finish_edges), Command::FinishEdges),
            (ids!(cancel_edges), Command::CancelEdges),
            (ids!(take_away_lost), Command::TakeAwayLostEdge),
            (ids!(edit_sketch), Command::Sketch(SketchCommand::Edit)),
            (ids!(finish_sketch), Command::Sketch(SketchCommand::Finish)),
            (ids!(sketch_line), Command::Sketch(SketchCommand::Tool(SketchTool::Line))),
            (ids!(sketch_circle), Command::Sketch(SketchCommand::Tool(SketchTool::Circle))),
            (ids!(sketch_arc), Command::Sketch(SketchCommand::Arc)),
            (ids!(sketch_centreline), Command::Sketch(SketchCommand::Tool(SketchTool::Centreline))),
            (ids!(sketch_path), Command::Sketch(SketchCommand::Tool(SketchTool::Path))),
            (ids!(sketch_slot), Command::Sketch(SketchCommand::Tool(SketchTool::Slot))),
            (ids!(sketch_mirror), Command::Sketch(SketchCommand::Copy(sketch_copies::CopyTool::Mirror))),
            (ids!(sketch_row), Command::Sketch(SketchCommand::Copy(sketch_copies::CopyTool::Row))),
            (ids!(sketch_ring), Command::Sketch(SketchCommand::Copy(sketch_copies::CopyTool::Ring))),
            (ids!(sketch_offset), Command::Sketch(SketchCommand::Copy(sketch_copies::CopyTool::Offset))),
            (ids!(sketch_fillet), Command::Sketch(SketchCommand::Fillet)),
            (ids!(sketch_trim), Command::Sketch(SketchCommand::Tool(SketchTool::Trim))),
            (ids!(sketch_point), Command::Sketch(SketchCommand::Tool(SketchTool::Point))),
            (ids!(sketch_centre_rect), Command::Sketch(SketchCommand::Tool(SketchTool::CentreRectangle))),
            (ids!(sketch_rectangle), Command::Sketch(SketchCommand::Tool(SketchTool::Rectangle))),
            (ids!(sketch_pick), Command::Sketch(SketchCommand::Tool(SketchTool::Pick))),
            (ids!(extrude), Command::Sketch(SketchCommand::Feature(Feature::Extrude))),
            (ids!(extrude_cut), Command::Sketch(SketchCommand::Feature(Feature::Cut))),
            (ids!(sweep), Command::Sketch(SketchCommand::Sections(sections::Sections::Sweep))),
            (ids!(rib), Command::Sketch(SketchCommand::Sections(sections::Sections::Rib))),
            (ids!(loft), Command::Sketch(SketchCommand::Sections(sections::Sections::Loft))),
            (ids!(revolve), Command::Sketch(SketchCommand::Feature(Feature::Revolve))),
            (ids!(revolve_cut), Command::Sketch(SketchCommand::Feature(Feature::RevolveCut))),
            (ids!(sketch_extrude), Command::Sketch(SketchCommand::Feature(Feature::Extrude))),
            (ids!(sketch_extrude_cut), Command::Sketch(SketchCommand::Feature(Feature::Cut))),
            (ids!(sketch_revolve), Command::Sketch(SketchCommand::Feature(Feature::Revolve))),
            (ids!(sketch_revolve_cut), Command::Sketch(SketchCommand::Feature(Feature::RevolveCut))),
            (ids!(sketch_rib), Command::Sketch(SketchCommand::Sections(sections::Sections::Rib))),
            (ids!(sketch_hole), Command::Finish(Finish::Hole)),
            (ids!(sketch_sweep), Command::Sketch(SketchCommand::Sections(sections::Sections::Sweep))),
            (ids!(sketch_loft), Command::Sketch(SketchCommand::Sections(sections::Sections::Loft))),
            (ids!(new_doc), Command::Discard(Discard::New)),
            (ids!(open_doc), Command::Discard(Discard::Open)),
            (ids!(import_step), Command::Discard(Discard::Import)),
            (ids!(save_doc), Command::Save),
            (ids!(save_as), Command::SaveAs),
            (ids!(export_stl), Command::ExportStl),
            (ids!(export_step), Command::ExportStep),
            (ids!(undo), Command::Undo),
            (ids!(redo), Command::Redo),
            (ids!(duplicate), Command::Duplicate),

            (ids!(view_fit), Command::Fit),
            (ids!(add_box), Command::Add(ShapeKind::Box)),
            (ids!(add_cylinder), Command::Add(ShapeKind::Cylinder)),
            (ids!(add_sphere), Command::Add(ShapeKind::Sphere)),
            (ids!(add_cone), Command::Add(ShapeKind::Cone)),
            (ids!(add_torus), Command::Add(ShapeKind::Torus)),
            (ids!(combine_union), Command::Combine(CombineMode::Union)),
            (ids!(combine_cut), Command::Combine(CombineMode::Cut)),
            (ids!(combine_intersect), Command::Combine(CombineMode::Intersect)),
            (ids!(tool_select), Command::Tool(Tool::Select)),
            (ids!(tool_move), Command::Tool(Tool::Move)),
            (ids!(tool_rotate), Command::Tool(Tool::Rotate)),
            (ids!(tool_measure), Command::Tool(Tool::Measure)),
            (ids!(view_front), Command::View(StandardView::Front)),
            (ids!(view_back), Command::View(StandardView::Back)),
            (ids!(view_top), Command::View(StandardView::Top)),
            (ids!(view_bottom), Command::View(StandardView::Bottom)),
            (ids!(view_right), Command::View(StandardView::Right)),
            (ids!(view_left), Command::View(StandardView::Left)),
            (ids!(view_iso), Command::View(StandardView::Isometric)),
            (ids!(perspective), Command::Perspective),
            (ids!(section_toggle), Command::Section),
        ];

    /// A click can take Size into a draft long before a worker writes the sketch.
    /// typed_click consumes it on that transition and restores it on Say. A free
    /// click can change the document without taking Size at all (law U (h)).
    fn drawing_click(&mut self, cx: &mut Cx, point: [f64; 2], raw: [f64; 2], reach: f64,
        snap: solid_viewport::Snap, field: &str) -> Answer {
        let e = self.s.editor.as_mut().unwrap();
        let free = snap == solid_viewport::Snap::Free;
        // Alt as the click carries it: where no key told the cue of it, the cue is
        // made again with the click's own before it stores (N-161, G2).
        e.drawing.set_free(free);
        e.reported = Some((raw, point, snap, reach));
        // With a size in the field a click is its Return (N-147): read the field
        // as the click finds it; and whether the pointer has left the last click.
        e.drawing.set_field(field);
        self.place_the_cue(cx);
        let e = self.s.editor.as_mut().unwrap();
        // What the click lands on, decided by the document as the hover was
        // (N-095): the place and its ties, never worked out again below.
        let on = if e.drawing.tool == SketchTool::Trim { None } else { self.s.on_curve_at(raw, point, reach, snap) };
        let e = self.s.editor.as_mut().unwrap();
        let existing = match snap {
            solid_viewport::Snap::Point(i) => features::sketch(&self.s.doc, e.id)
                .and_then(|sk| sk.points.iter().filter(|(id, _)| !sk.is_datum_point(*id)).nth(i)).map(|(id, _)| *id),
            _ => None,
        };
        let point = if e.drawing.tool == SketchTool::Trim { raw } else { point };
        let existing = match &on { Some(on) => on.point(), None => existing };
        let point = on.as_ref().map_or(point, |on| on.at);
        // Where the pointer clicked, whichever corner the click stores.
        let clicked = point;
        // A click with the field blank lands where the cue said, on what it said
        // (`place_the_cue`, just now, by `land_click`): the one answer (N-160).
        let decided = e.drawing.blank_decided && !e.drawing.field_makes_next() && e.drawing.tool != SketchTool::Trim;
        let (on, point, existing) = if decided {
            let on = e.drawing.blank_on.clone();
            let existing = on.as_ref().and_then(|on| on.point());
            (on, e.drawing.blank_point(), existing)
        } else {
            (on, point, existing)
        };
        let at_origin = point == [0.; 2] && (matches!(snap, solid_viewport::Snap::Point(_))
            || on.as_ref().is_some_and(|on| on.ties.contains(&sketch_tools::on_curve::Tie::Origin)));
        if e.drawing.field_makes_next() {
            // Use the computed end, never the pointer's snap, for a typed join.
            e.drawing.hover(point);
            self.s.prepare_typed_join(None, free);
            let e = self.s.editor.as_mut().unwrap();
            let effect = e.drawing.place_landed(point, reach, sketch_tools::Placement { point: None, free }, Vec::new(), Vec::new());
            if matches!(effect, Effect::Preview | Effect::CheckJoin) { e.drawing.clicked_at(point); }
            let took = e.drawing.field_is_empty();
            if took { self.ui.text_input(cx, ids!(sketch_size)).set_text(cx, ""); }
            self.drawing_effect(cx, effect);
            return if took { Answer::Took } else { Answer::Refused };
        }
        if e.drawing.tool != SketchTool::Trim && !free && !at_origin && existing.is_none() && self.s.doc.sketch_attachment(e.id).is_some()
            && self.s.part_sketches.get(&e.id).is_none_or(|s|s.edges.is_empty())
            && self.s.nested_builds.pending.contains(&e.id) {
            self.status(cx, "Finding support edges. Click again when ready, or hold Alt to draw freely.");
            return Answer::Refused;
        }
        // The part's edges are candidates of the same answer (N-101): a tie to
        // one is a snap to the part, converted into the sketch with the drawing.
        let part = on.as_ref().map_or_else(Vec::new, |on| self.s.part_snaps(on));
        let e = self.s.editor.as_mut().unwrap();
        let placement=sketch_tools::Placement {point:existing,free};
        // A point on a sketch point is that point (Placement::point) and on the
        // origin is at the origin; every curve it lands on is a tie (N-093).
        let ties = on.map_or_else(Vec::new, |on| on.ties.into_iter()
            .filter(|t| matches!(t, sketch_tools::on_curve::Tie::Curve(_) | sketch_tools::on_curve::Tie::Axis(_))).collect());
        let straight = !e.drawing.arc_armed();
        // Something point-like where the last corner lies: the click puts the
        // corner on it and ends the line, as its cue said (N-157, 4; N-160, 3).
        if decided && e.drawing.blank_joins && !free {
            let effect = e.drawing.join_last(point, sketch_tools::Placement { point: existing, free: false }, part);
            self.drawing_effect(cx, effect);
            return Answer::Refused;
        }
        let effect=e.drawing.place_landed(point,reach,placement,ties,part);
        // The pointer's place is the click's, whichever corner it stored.
        if effect == Effect::Preview && straight { e.drawing.clicked_at(clicked); }
        self.drawing_effect(cx, effect);
        Answer::Refused
    }

    /// The 3D view's actions: picks, drags, sketch input and its menus.
    fn viewport_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        let mut events = viewport.actions(actions).into_iter().peekable();
        while let Some(action) = events.next() {
            if let ViewportAction::PickSurface { body, cap: Some(cap), .. } = &action {
                if self.replaying_input() && viewport.drawn_cap_section(*body) != Some(*cap) {
                    self.status(cx, "The section changed. Pick the section again");
                    continue;
                }
            }
            if let Some(id) = part_pick_body(&action) {
                if viewport.drawn_mesh(id).is_some_and(|mesh| {
                    self.s.bodies.get(&id).is_none_or(|body| !Arc::ptr_eq(&mesh, &body.view))
                }) {
                    self.status(cx, parts::UPDATING_PICK);
                    continue;
                }
            }
            match action {
                ViewportAction::Pick { id: Some(_), .. } | ViewportAction::PickSurface { .. }
                    if self.s.waiting_for_repair_input() => {
                        let reason = self.s.repair_inputs().into_iter().find_map(|id|self.s.missing_input_notice(id));
                        self.status(cx, reason.as_deref().unwrap_or("The repair input is still building. Pick it when it appears."));
                    }
                ViewportAction::PickPart {body,part,point,normal,additive} => {
                    self.accept_pointer_part(cx,PickedPart {body,part,point,normal},additive);
                }
                // A part pick, from the view or from Select Other, goes through accept_pointer_part.
                ViewportAction::Pick { id, additive } => {
                    let part_follows = matches!(events.peek(), Some(ViewportAction::PickPart { .. }));
                    self.view_pick(cx, id, additive, part_follows);
                }
                ViewportAction::Inspect(hit) => {
                    let hit = PickedPart { body: hit.body, part: hit.part, point: hit.point, normal: hit.normal };
                    if self.s.hole_picking() {
                        self.accept_pointer_part(cx, hit, false);
                    } else if let Some(owner) = self.s.picked_delete_row(&hit) {
                        if self.s.doc.item(owner).is_some_and(|i| matches!(i.kind, solid_model::Kind::Imported(_))) {
                            if let Some(root) = combine::root_of(&self.s.doc, owner) {
                                self.pick_tree_row(cx, root.id, true, false, false);
                            }
                            self.status(cx, "The imported stock's dimensions come from its STEP file");
                        } else {
                            self.pick_tree_row(cx, owner, false, false, true);
                        }
                    } else {
                        self.status(cx, "Select a feature in the tree to see its dimensions");
                    }
                }
                ViewportAction::Context { at, body, hit } => {
                    let target = match hit {
                        Some(p) => tree_menu::Target::Part(PickedPart { body:p.body, part:p.part, point:p.point, normal:p.normal }),
                        None => body.map_or(tree_menu::Target::Space, tree_menu::Target::ViewBody),
                    };
                    self.open_tree_menu(cx, at, target);
                }
                ViewportAction::SectionDragBegin => self.s.section.begin_drag(),
                ViewportAction::SectionMoved { by } => self.move_section(cx, by),
                ViewportAction::PickSurface { body, point, cap } if self.s.measuring() => {
                    self.measure_surface_click(cx, measurement::Hit { body, point, part: None }, cap);
                }
                ViewportAction::DragBegin => { self.s.drag_begin(); self.s.sync_build_drag(); }
                ViewportAction::MoveBy { delta } => self.drag_move(cx, delta),
                ViewportAction::RotateBy { axis, degrees } => self.drag_rotate(cx, axis, degrees),
                ViewportAction::DragEnd => self.drag_end(cx),
                ViewportAction::Navigated(message) => {
                    self.view_status(cx, message);
                }
                ViewportAction::SketchPick { at, label, additive, double, projection } => {
                    self.sketch_pick(cx, at, label, additive, double, &projection);
                }
                ViewportAction::SketchClick {
                    point, raw, reach, additive, snap, double,
                } => {
                    // N-348: asked as the click enters, before the selection or the drawing is
                    // touched; with Select in hand it is a pick (a waiting command's input).
                    if let Some(tool) = self.s.editor.as_ref().map(|e| e.drawing.tool) {
                        let input = if tool == SketchTool::Pick { edit_gate::Input::Pick } else { edit_gate::Input::Click(tool) };
                        if self.refuse_view_input(cx, input) { continue; }
                    }
                    if let Some(e) = &mut self.s.editor {
                        if e.drawing.tool == SketchTool::Pick {
                            let additive = additive || e.extends_pick_set();
                            let message = self.s.pick_sketch_at(raw, reach, additive);
                            self.complete_sketch_pick(cx, message, true);
                            continue;
                        }
                        if double {
                            if let Some(effect) = e.drawing.double_click_line() {
                                self.drawing_effect(cx, effect);
                                continue;
                            }
                        }
                        let field = self.ui.text_input(cx, ids!(sketch_size)).text();
                        let answer = self.drawing_click(cx, point, raw, reach, snap, &field);
                        self.answer_fields(cx, SIZE_FIELD, answer);
                    } else if self.replaying_input() {
                        self.status(cx, "The sketch has been closed. Edit it to use the sketch click");
                    }
                }
                ViewportAction::SketchHover { point,snap,reach } => {
                    self.sketch_hover_action(cx, point, snap, reach);
                },
                ViewportAction::LabelClick { id, additive, plane_hit } => self.pick_label(cx, id, additive, plane_hit),
                ViewportAction::SketchDragBegin { index } => {
                    if self.refuse_view_input(cx, edit_gate::Input::Drag) { continue; }
                    self.s.begin_point_drag(index);
                    self.s.sync_build_drag();
                }
                ViewportAction::SketchDrag { point, snap, reach } => {
                    // A point dragged onto a curve lands on it and is tied there when let go (N-093).
                    let raw = self.ui.solid_viewport(cx, ids!(viewport)).unsnapped_sketch_pointer().unwrap_or(point);
                    let on = self.s.on_curve_for_drag(raw, point, reach, snap);
                    let point = on.as_ref().map_or(point, |on| on.at);
                    if let Some(e) = self.s.editor.as_mut() { e.on_curve = on; }
                    if let Some(message) = self.s.preview_point_drag(point) {
                        let message = self.on_curve_status(message);
                        self.status(cx, &message);
                        self.refresh_edited_sketch(cx);
                        self.update_snap_points(cx);
                    }
                }
                ViewportAction::SketchDragEnd => {
                    // Over a curve, the document moves the point and ties it, or refuses and
                    // changes nothing; the answer is typed, not read from the status (N-095).
                    let on = self.s.editor.as_mut().and_then(|e| e.on_curve.take());
                    let message = match on {
                        Some(on) => self.s.drop_point_on(on),
                        None => self.s.end_point_drag(),
                    };
                    self.s.sync_build_drag();
                    if let Some(message) = message {
                        self.status(cx, &message);
                        self.document_changed(cx);
                    }
                }
                ViewportAction::PartHover(hit) => self.part_hover(cx, hit),
                ViewportAction::None | ViewportAction::PickSurface { .. } => {}
            }
        }
    }

    pub(super) fn sketch_hover_action(&mut self, cx: &mut Cx, point: [f64; 2], snap: solid_viewport::Snap, reach: f64) {
        let raw = self.ui.solid_viewport(cx, ids!(viewport)).unsnapped_sketch_pointer().unwrap_or(point);
        self.sketch_hover_at(cx, raw, point, snap, reach);
    }

    /// The hover with the pointer `raw` as the view reports it: what a click there would land
    /// on, asked with the click's own question (`on_curve_at`, N-101), lit and named.
    pub(super) fn sketch_hover_at(&mut self, cx: &mut Cx, raw: [f64; 2], point: [f64; 2], snap: solid_viewport::Snap, reach: f64) {
        let on = self.s.on_curve_at(raw, point, reach, snap);
        if let Some(e) = self.s.editor.as_mut() {
            e.drawing.set_reach(reach, snap == solid_viewport::Snap::Free);
            // As the view reported it, as `sketch_pointer_hit` gives it with a window: where the
            // click lands is `land_click`'s to say (N-160).
            e.reported = Some((raw, point, snap, reach));
        }
        let point = on.as_ref().map_or(point, |on| on.at);
        let shown = self.s.editor.as_mut().map(|e| std::mem::replace(&mut e.on_curve, on.clone()));
        let view = self.edit_status.as_mut().and_then(|edit| edit.view_answer.take())
            .filter(|&(_, pointer)| pointer == raw).map(|(index, _)| index);
        self.hover_sketch(cx, point, view);
        // Named on every hover that lands on something: another message (a click's, an Undo's)
        // may have taken the status since the same answer was last named.
        if let Some(shown) = shown.filter(|shown| *shown != on || on.is_some()) {
            self.show_on_curve(cx, shown.is_some(), view);
        }
    }

    /// The object list's rows: menus, picks and the visibility boxes.
    pub(super) fn read_tree_actions(&mut self, cx: &Cx, actions: &Actions) -> Vec<TreeInput> {
        // A name button or a tap on the rest of a row selects it. The checkbox only toggles visibility.
        let object_list = self.ui.object_list(cx, ids!(object_list));
        let list = object_list.portal_list(cx, ids!(list));
        let mut inputs = Vec::new();
        for action in list.item_actions(actions) {
            if let PortalListAction::ItemContextMenu { item_id, abs } = action {
                if let Some((id, heading)) = object_list.target(item_id) { inputs.push(TreeInput::Context(id, heading, abs)); }
            }
            if let PortalListAction::ItemClicked { item_id: Some(index), modifiers, taps, .. } = action {
                if let Some((id, heading)) = object_list.target(index) {
                    let twice = self.entry_press.second_on(editor_entry::Entry::Row, id, heading, taps);
                    inputs.push(TreeInput::Pick(id, heading, modifiers.shift, twice));
                }
            }
        }
        for (index, row) in list.items_with_actions(actions) {
            let Some((id, heading)) = object_list.target(index) else {
                continue;
            };
            if let Some(modifiers) = row.button(cx, ids!(name)).clicked_modifiers(actions) {
                let twice = self.entry_press.second_on(editor_entry::Entry::Name, id, heading, object_list.name_press_count(id));
                inputs.push(TreeInput::Name(id, heading, modifiers.shift, twice));
            }
            if let Some(visible) = row.check_box(cx, ids!(shown)).changed(actions) {
                inputs.push(TreeInput::Visibility(id, visible));
            }
        }
        inputs
    }

    fn apply_tree_input(&mut self, cx: &mut Cx, input: TreeInput) {
        let id = match input {
            TreeInput::Context(id, ..) | TreeInput::Pick(id, ..) | TreeInput::Name(id, ..) | TreeInput::Visibility(id, ..) => id,
        };
        if self.s.doc.item(id).is_none() {
            self.status(cx, "The object is no longer in the tree");
            return;
        }
        match input {
            TreeInput::Context(id, heading, at) => self.open_tree_menu(cx, at, tree_menu::Target::Row(id, heading)),
            TreeInput::Pick(id, heading, shift, double) => self.pick_tree_row(cx, id, heading, shift, double),
            TreeInput::Name(id, heading, shift, double) => {
                if !self.mirror_reference(cx, id) {
                    self.cancel_pattern_pick(cx);
                    self.cancel_plane_pick(cx);
                    self.pick_tree_input(cx, id, heading, shift, double, editor_entry::Entry::Name);
                }
            }
            TreeInput::Visibility(id, show) => { self.command(cx, Command::Visibility(id, show)); }
        }
    }

    /// The properties panel's boxes and buttons, and the colour swatches.
    fn property_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        let clicked = |ui: &WidgetRef, cx: &mut Cx, id: &[LiveId]| ui.button(cx, id).clicked(actions);
        let rebuild = self.ui.widget(cx, ids!(rebuild));
        if let Some(action) = actions.find_widget_action(rebuild.widget_uid()) {
            if matches!(action.cast::<ButtonAction>(), ButtonAction::Clicked(_)) {
                if let Some(id) = action.data.as_ref().and_then(|data| data.downcast_ref::<Option<ItemId>>()).copied().flatten() {
                    self.command(cx, Command::Rebuild(id));
                }
            }
        }
        if let Some(show) = self.ui.check_box(cx, ids!(sketch_marks)).changed(actions) {
            self.s.show_marks = show;
            self.ui.check_box(cx, ids!(sketch_marks)).set_active(cx, show, Animate::No);
            self.refresh_edited_sketch(cx);
        }
        if let Some(value) = self.ui.check_box(cx, ids!(suppressed)).changed(actions) {
            self.command(cx, Command::Suppress(value));
        }
        if let (Some(id),Some(separate))=(self.s.props_item,self.ui.check_box(cx,ids!(separate_body)).changed(actions)) {
            self.s.doc.set_separate_body(id,separate);
            self.status(cx, crate::features::separate_body_note(separate));
            self.document_changed(cx);
        }
        if let (Some(id), Some(enabled)) = (self.s.props_item, self.ui.check_box(cx, ids!(pattern_second)).changed(actions)) {
            if let Some(message) = patterns::set_second_direction(&mut self.s.doc, id, enabled) {
                self.status(cx, &message);
                self.document_changed(cx);
            }
        }
        if let Some(both) = self.ui.check_box(cx, ids!(both_sides)).changed(actions) {
            if let Some(item) = self.s.props_item.and_then(|id| self.s.doc.item(id)) {
                let tool = match item.kind {
                    solid_model::Kind::Extrude { height, .. } => Some((item.id, height)),
                    _ => self.s.doc.extrusion_settings(item.id).map(|s| (s.tool, s.height)),
                };
                if let Some((tool, height)) = tool {
                    let message = if self.s.doc.set_extrude(tool, height, both) {
                        if both { "Extrude on both sides" } else { "Extrude on one side" }
                    } else if both {
                        "Choose one side for Up to Face or Up to Next."
                    } else { "Extrude on one side" };
                    self.status(cx, message);
                    self.document_changed(cx);
                }
            }
        }
        if let Some(reverse) = self.ui.check_box(cx, ids!(reverse_direction)).changed(actions) {
            if self.s.props_item.is_some_and(|id| self.s.doc.set_extrusion_reversed(id, reverse)) {
                self.status(cx, if reverse { "Extrusion direction reversed" } else { "Extrusion direction restored" });
                self.document_changed(cx);
            } else if self.s.props_item.is_some_and(|id| self.s.doc.set_hole_reversed(id, reverse)) {
                self.status(cx, if reverse { "The hole drills from the other side" } else { "The hole drills from the side its sketch faces" });
                self.document_changed(cx);
            }
        }
        if clicked(&self.ui, cx, ids!(cylinder_other_end)) {
            if let Some(id) = self.s.props_item {
                self.pending_other_end = Some((id, self.s.doc.revision()));
                self.take_other_cylinder_end(cx);
            }
        }
        if clicked(&self.ui,cx,ids!(from_edges)){self.toggle_edge_hole(cx);}
        if clicked(&self.ui,cx,ids!(hole_points)) && self.commit_fields(cx, None) != FieldCommit::Refused {
            self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
            self.start_hole_points(cx);
        }
        if clicked(&self.ui, cx, ids!(centre_hole)) {
            if let Some(id) = self.s.props_item {
                self.s.hole_draft = None;
                let message = self.s.shown_hole_face.as_ref().map_or_else(
                    || "Press Use Pick, then click the new flat face on the input to place the hole".into(), |f| f.place(&mut self.s.doc, id, None));
                self.status(cx, &message);
                self.document_changed(cx);
            }
        }
        if let (Some(id), Some(value)) = (self.s.props_item, self.ui.check_box(cx, ids!(rib_flip)).changed(actions)) {
            if let Some(solid_model::Kind::Rib {thickness,..}) = self.s.doc.item(id).map(|i| &i.kind) {
                self.s.doc.set_rib(id,*thickness,value);
                self.document_changed(cx);
            }
        }
        if let (Some(id), Some(value)) = (self.s.props_item, self.ui.check_box(cx, ids!(whole_body)).changed(actions)) {
            if self.s.doc.set_whole_body(id, value) {
                self.status(cx, if value { "Copying the whole body" } else { "Repeating the feature on its body" });
                self.document_changed(cx);
            }
        }
        if let (Some(id), Some(keep)) = (self.s.props_item, self.ui.check_box(cx, ids!(keep_original)).changed(actions)) {
            if let Some(message) = patterns::set_keep_original(&mut self.s.doc, id, keep) {
                self.status(cx, &message);
                self.document_changed(cx);
            }
        }
        // Colour swatches.
        if let Some(id) = self.s.props_item {
            let swatches = [ids!(color0), ids!(color1), ids!(color2), ids!(color3), ids!(color4), ids!(color5), ids!(color6), ids!(color7)];
            for (i, swatch) in swatches.into_iter().enumerate() {
                if clicked(&self.ui, cx, swatch) {
                    self.command(cx, Command::Colour(id, SWATCHES[i]));
                }
            }
        }
    }

    /// Answers of the file dialogs.
    pub(super) fn file_dialog_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        // Answers of the file dialogs.
        for action in actions {
            let Some(answer) = action.downcast_ref::<FileDialogAction>() else {
                continue;
            };
            if !matches!((answer, &self.s.asked),
                (FileDialogAction::FileSelected { .. } | FileDialogAction::FileCancelled { .. }, Some(Asked::Open(_) | Asked::Import(_))) |
                (FileDialogAction::SaveFileSelected { .. } | FileDialogAction::SaveFileCancelled { .. }, Some(Asked::Save | Asked::Export(..)))) {
                if self.replaying_input() && !self.replaying_drawing() { self.status(cx, "The file dialog no longer applies"); }
                continue;
            }
            let field_waiting = matches!(answer, FileDialogAction::FileSelected { .. } | FileDialogAction::SaveFileSelected { .. })
                && self.commit_reply_field(cx) == Some(false);
            if self.hold_input(deferred_input::After::FileDialog(answer.clone())) { continue; }
            if self.s.begin_interaction(Interaction::Command) { self.sync_section(cx); }
            let asked = self.s.asked.take();
            let kind = if matches!(asked, Some(Asked::Import(_))) { Discard::Import } else { Discard::Open };
            match (answer, asked) {
                (FileDialogAction::FileSelected { paths, .. }, Some(Asked::Open(approved_revision) | Asked::Import(approved_revision))) => {
                    if let Some(path) = paths.first() {
                        let open = Command::Discard(kind);
                        if field_waiting {
                            self.waiting_for_field = Some((open, self.s.doc.revision(), self.s.inputs().rows().to_vec()));
                        } else {
                            // The chooser was opened for this revision. A newer edit needs
                            // its own confirmation, with the selected file kept for that click.
                            self.s.confirm_discard = (self.s.doc.revision() == approved_revision).then_some(kind);
                            self.s.asked = Some(Asked::OpenSelected(path.clone()));
                            self.execute_command(cx, open);
                        }
                    }
                }
                (FileDialogAction::FileCancelled { .. }, Some(Asked::Import(_))) => self.status(cx, "STEP import cancelled"),
                (FileDialogAction::FileCancelled { .. }, Some(Asked::Open(_))) => self.status(cx, "Open cancelled"),
                (FileDialogAction::SaveFileCancelled { .. }, Some(Asked::Save)) => {
                    self.close_prompt = None;
                    self.status(cx, "Save cancelled");
                }
                (FileDialogAction::SaveFileCancelled { .. }, Some(Asked::Export(_, file))) => self.status(cx, &format!("{} export cancelled",file.format.label())),
                (FileDialogAction::SaveFileSelected { path, .. }, Some(Asked::Export(revision, stl))) => {
                    if field_waiting { continue; }
                    if let Some(reason) = self.s.export_view_refusal() {
                        self.status(cx, reason);
                    } else if revision == self.s.doc.revision() {
                        self.export_to(cx, path.clone(), stl);
                    } else {
                        let document = self.s.path.clone();
                        let format = stl.format;
                        self.start_file(cx, path.clone(), FileOperation::Save, move |path| {
                            let checked = export::chosen_output(path.to_owned(), document.as_deref(), format)?;
                            Ok(FileResult::ExportDestination(checked, format))
                        });
                    }
                }
                (FileDialogAction::SaveFileSelected { path, .. }, Some(Asked::Save)) => {
                    if !field_waiting {
                        let (destination, mode) = dialog_destination(path.clone(), "solid");
                        self.write_document(cx, destination, mode, SaveRequest::SaveAs);
                    } else {
                        self.waiting_for_field = Some((Command::SaveAs, self.s.doc.revision(), self.s.inputs().rows().to_vec()));
                    }
                    if self.s.file.is_none() { self.close_prompt = None; }
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests;

impl App {
    /// A click in the sketch that picks (Select, a relation tool, Dimension), with the projection
    /// the click used. The window passes the viewport's; a test passes its own (sketch9).
    pub(crate) fn sketch_pick(&mut self, cx: &mut Cx, at: [f64; 2], label: Option<u64>, additive: bool, double: bool, projection: &impl dimensions::Projects) {
        self.sketch_pick_with(cx, at, label, additive, double, projection);
        self.ask_check(cx, dimensions::ask::AskEnd::Deleted);
    }

    fn sketch_pick_with(&mut self, cx: &mut Cx, at: [f64; 2], label: Option<u64>, additive: bool, double: bool, projection: &impl dimensions::Projects) {
        if !(double && label.is_some()) && self.s.editor.as_ref().is_some_and(|e| e.drawing.tool == SketchTool::Dimension) {
            if self.refuse_view_input(cx, edit_gate::Input::Click(SketchTool::Dimension)) { return; }
            self.dimension_at(cx, projection, at, label.is_some());
            return;
        }
        // N-348: a pick while a command gathers picks, or while a reference is being chosen, is
        // that command's input: refused as it enters, the selection and the picks untouched.
        if self.refuse_view_input(cx, edit_gate::Input::Pick) { return; }
        let gathering = self.s.editor.as_ref().is_some_and(|e| e.gathering_picks());
        let additive = additive || self.s.editor.as_ref().is_some_and(|e| e.extends_pick_set());
        let gathering_support = self.s.editor.as_ref().is_some_and(|e| e.gathering_support());
        if gathering_support {
            let message = projection.hit(at).and_then(|(p, r)| self.s.pick_source_at(p, r, false, false))
                .unwrap_or_else(|| "No support edge here.".into());
            self.complete_sketch_pick(cx, message, true);
            return;
        }
        let project = |p| projection.project(p);
        let datum = dimensions::hit_datum_projected(at, project);
        let replacement = self.s.editor.as_ref().is_some_and(|e| e.choosing_reference)
            .then(|| projection.hit(at).and_then(|(p,r)| self.s.choose_reference_at(p,r))).flatten();
        let mut picked = false;
        let open_label = double && !gathering && label.is_some() && replacement.is_none();
        let message = if let Some(message) = replacement { message } else if let Some(label) = label.filter(|_| open_label) {
            self.s.pick_sketch_label(label as u32, None, false).unwrap_or_else(str::to_owned)
        } else {
            let pick = self.s.editor.as_ref().and_then(|e| self.s.pick_geometry(e.id)).and_then(|g| {
                self.s.next_coincident_point(&g, at, None, project)
                    .or_else(|| dimensions::hit_projected(&g, at, project))
            });
            let source = !gathering && pick.is_none() && datum != Some(dimensions::Pick::Datum(solid_model::SketchDatum::Origin));
            source.then(|| projection.hit(at).and_then(|(p, r)| {
                self.s.pick_source_at(p, r, additive, datum.is_none())
            })).flatten().unwrap_or_else(|| {
                let hit = dimensions::prefer_point(pick, datum);
                if let Some(label) = label.filter(|_| !gathering && hit.is_none()) {
                    return self.s.pick_sketch_label(label as u32, None, additive).unwrap_or_else(str::to_owned);
                }
                if gathering && hit.is_none() { return "No sketch curve or point here.".into(); }
                picked = hit.is_some();
                self.s.select_sketch(hit, additive)
            })
        };
        use dimensions::ask::Click;
        let receipt = self.click_receipt(match (label, double) {
            (Some(_), true) => Click::LabelTwice,
            (Some(_), false) => Click::LabelOnce,
            (None, _) if picked => Click::Curve,
            (None, _) => Click::Empty,
        });
        self.complete_sketch_pick(cx, message, picked);
        if open_label && self.s.editor.as_ref().is_some_and(|e| {
            matches!(e.picked.as_slice(), [dimensions::Pick::Label(id)] if label == Some(u64::from(*id)))
        }) {
            self.open_ask(cx, receipt);
        }
    }
}
