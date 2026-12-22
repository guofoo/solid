//! The popup uses the same command dispatch and target as a toolbar or tree click.
use super::*;
use makepad_widgets::popup_menu::{PopupMenu, PopupMenuAction, PopupMenuPlace};
use solid_viewport::Part;

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    mod.widgets.TreeMenuBase = #(TreeMenu::register_widget(vm))
    mod.widgets.TreeMenu = set_type_default() do mod.widgets.TreeMenuBase{
        width: 0 height: 0
        popup: PopupMenuFlat{width: Fit}
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Target {
    Space,
    Choice(ItemId, LiveId),
    SectionPlane,
    CopyDirection,
    MirrorPlane,
    CircularAxis,
    RevolveAxis,
    Alternatives,
    ViewBody(ItemId),
    Row(ItemId, bool),
    Part(PickedPart),
}

mod operation;
use operation::{Entry, Operation};

impl Target {
    /// A list of choices for a command or a field, not a menu of commands on what was clicked.
    pub(super) fn chooses(self) -> bool {
        !matches!(self, Target::Space | Target::ViewBody(_) | Target::Row(..) | Target::Part(_))
    }
}

impl State {
    pub(super) fn menu_target_selected(&self, target: Target) -> bool {
        match target {
            Target::Choice(id, _) => self.props_item == Some(id),
            Target::Space | Target::Alternatives => true,
            Target::ViewBody(id) => self.inputs().rows() == [id] && !self.inputs().heading_ids().contains(&id),
            Target::SectionPlane => self.view_section().is_some(),
            Target::CopyDirection => self.editor.as_ref().and_then(|e| e.pending_copy) == Some(sketch_copies::CopyTool::Row),
            Target::MirrorPlane => self.mirror_waiting(),
            Target::CircularAxis => self.circular_waiting(),
            Target::RevolveAxis => self.revolve_waiting(),
            Target::Row(id, heading) => self.inputs().rows() == [id] && self.inputs().heading_ids().contains(&id) == heading,
            Target::Part(hit) => self.inputs().parts().iter().any(|p| (p.body, p.part) == (hit.body, hit.part)),
        }
    }

    fn context_entries(&self, target: Target) -> Vec<Entry> {
        use Operation::{OnRow, Run};
        let mut entries = Vec::new();
        match target {
            Target::ViewBody(id) => entries = self.context_entries(Target::Row(id,false)),
            Target::Choice(..) | Target::SectionPlane | Target::CopyDirection | Target::CircularAxis | Target::MirrorPlane | Target::RevolveAxis | Target::Alternatives => {}
            Target::Space => {
                entries.push(Entry("Fit", Run(Command::Fit)));
                for (name, view) in [
                    ("Front", StandardView::Front),
                    ("Back", StandardView::Back),
                    ("Top", StandardView::Top),
                    ("Bottom", StandardView::Bottom),
                    ("Right", StandardView::Right),
                    ("Left", StandardView::Left),
                    ("Iso", StandardView::Isometric),
                ] {
                    entries.push(Entry(name, Run(Command::View(view))));
                }
                entries.push(Entry("Perspective", Run(Command::Perspective)));
            }
            Target::Part(hit) => match hit.part {
                Part::Face(_) => {
                    entries.extend([
                        Entry("Sketch on Face", Run(Command::Finish(Finish::SketchOnFace))),
                        Entry("Hole", Run(Command::Finish(Finish::Hole))),
                        Entry("Shell", Run(Command::Finish(Finish::Shell))),
                        Entry("Plane", Run(Command::Plane)),
                        Entry("Measure", Operation::Measure(hit)),
                    ]);
                    if let Some(id) = self.picked_delete_row(&hit) {
                        entries.push(Entry("Roll Back to before this feature", OnRow(id, Command::RollBack)));
                    }
                    entries.push(Entry("Delete this feature", Run(Command::Delete)));
                    if let Some(root) = combine::root_of(&self.doc, hit.body) {
                        entries.push(Entry("Hide the part", Run(Command::Visibility(root.id, false))));
                    }
                }
                Part::Edge(_) => entries.extend([
                    Entry("Fillet", Run(Command::Finish(Finish::Fillet))),
                    Entry("Chamfer", Run(Command::Finish(Finish::Chamfer))),
                    Entry(
                        "Linear Pattern along this edge",
                        Run(Command::Pattern(patterns::PatternTool::Linear)),
                    ),
                    Entry("Measure", Operation::Measure(hit)),
                ]),
            },
            Target::Row(id, heading) => {
                let Some(item) = self.doc.item(id) else { return entries };
                if !heading {
                    let sketch = editor_entry::Entry::SketchMenu.target(&self.doc,id)
                        .or_else(|| editor_entry::Entry::FeatureMenu.target(&self.doc,id));
                    if let Some(sketch) = sketch {
                        entries.push(Entry(
                            "Edit Sketch",
                            OnRow(sketch, Command::Sketch(SketchCommand::Edit)),
                        ));
                    }
                    if self.doc.finish_edges(id).is_some() {
                        entries.push(Entry("Edit Edges", Run(Command::EditEdges)));
                    }
                    if item.kind.is_modifier() || item.suppressed || self.doc.repeated_by(id).is_some() {
                        entries.push(Entry(
                            if item.suppressed { "Unsuppress" } else { "Suppress" },
                            Run(Command::Suppress(!item.suppressed)),
                        ));
                    }
                    if self.doc.history_input(id).is_ok() {
                        entries.push(Entry("Roll Back", Run(Command::RollBack)));
                    }
                }
                entries.push(Entry(
                    "Delete",
                    Run(if heading { Command::DeletePart } else { Command::Delete }),
                ));
                entries.push(Entry("Rename", Operation::Rename));
                if let Some(root) =
                    combine::root_of(&self.doc, id).filter(|r| r.is_body() || r.reference_plane().is_some())
                {
                    entries.push(Entry(
                        if root.visible { "Hide" } else { "Show" },
                        Run(Command::Visibility(root.id, !root.visible)),
                    ));
                    // Every row of a part offers Rebuild (N-090), as Ctrl+B does where a
                    // designer comes from: the part is built afresh, this feature and what follows.
                    if root.is_body() { entries.push(Entry("Rebuild", Operation::Rebuild(root.id))); }
                }
            }
        }
        if matches!(target, Target::Part(_) | Target::ViewBody(_)) {
            entries.push(Entry("Select Other",Operation::Other));
        }
        entries
    }
}

#[derive(Script, ScriptHook, Widget)]
pub struct TreeMenu {
    #[deref]
    view: View,
    #[live]
    popup: PopupMenu,
    #[rust]
    at: Vec2d,
    #[rust]
    entries: Vec<(String, Operation)>,
    #[rust]
    target: Option<Target>,
    #[rust]
    revision: u64,
    #[rust]
    meshes: HashMap<ItemId, Arc<Mesh>>,
}

#[derive(Clone, Debug, Default)]
pub enum MenuAction {
    #[default]
    None,
    Chosen(usize),
}

impl Widget for TreeMenu {
    fn semantics_parts(&self, _: &Cx, out: &mut Vec<(u64, Option<u64>, a11y_tree::Node)>) {
        if self.target.is_none() {
            out.push((
                0,
                None,
                a11y_tree::Node {
                    id: a11y_tree::NodeId::widget(self.popup.widget_uid().0),
                    role: a11y_tree::Role::Menu,
                    states: a11y_tree::States::HIDDEN,
                    ..Default::default()
                },
            ));
        }
    }
    fn draw_walk(&mut self, cx: &mut Cx2d, _: &mut Scope, _: Walk) -> DrawStep {
        if self.target.is_some() {
            let anchor = Rect {
                pos: self.at,
                size: dvec2(0., 0.),
            };
            self.popup.tree_parent = self.widget_uid();
            self.popup.begin(cx, PopupMenuPlace::Below { anchor }, Rect::default());
            self.popup.fit_width_to_items(
                cx,
                self.entries
                    .iter()
                    .enumerate()
                    .map(|(i, e)| (LiveId(i as u64).into(), e.0.as_str(), None)),
            );
            for (i, entry) in self.entries.iter().enumerate() {
                self.popup.draw_item(cx, LiveId(i as u64).into(), &entry.0);
            }
            self.popup.end(cx, Area::Empty, self.at);
        }
        DrawStep::done()
    }
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _: &mut Scope) {
        if self.target.is_none() {
            return;
        }
        let uid = self.widget_uid();
        if let Event::A11yAction(request) = event {
            if request.action == a11y_tree::Actions::PRESS {
                if let Some((id, _)) = self.popup.item_refs().find(|(key, row)| {
                    (key.0 as usize) < self.entries.len()
                        && a11y_tree::NodeId::widget(row.widget_uid().0) == request.node
                }) {
                    cx.widget_action(uid, MenuAction::Chosen(id.0 as usize));
                    cx.a11y.record_action(request.req, a11y_tree::ActionResult::Handled);
                    return;
                }
            }
        }
        self.popup.handle_event_with(cx, event, Area::Empty, &mut |cx, action| {
            if let PopupMenuAction::WasSelected(id) = action {
                cx.widget_action(uid, MenuAction::Chosen(id.0 .0 as usize));
            }
        });
    }
}

impl App {
    pub(super) fn open_tree_menu(&mut self, cx: &mut Cx, at: Vec2d, target: Target) {
        if self.s.file.is_some() {
            return;
        }
        if self.inspector.take().is_some() {
            self.refresh_sketches(cx);
            self.refresh_panels(cx);
        }
        let entries = self.s.context_entries(target).into_iter().map(|entry| (entry.0.to_owned(),entry.1)).collect();
        self.show_popup(cx, at, target, entries, None);
    }

    pub(super) fn open_choices(&mut self, cx: &mut Cx, at: Vec2d, target: Target, labels: Vec<String>, shown: String) {
        let current = labels.iter().position(|l| *l == shown);
        let entries = labels.into_iter().map(|s|(s,Operation::Choose)).collect();
        self.show_popup(cx,at,target,entries,current);
    }

    pub(super) fn open_mirror_choices(&mut self, cx: &mut Cx, at: Vec2d, entries: Vec<(String, Option<ItemId>, solid_model::Plane3)>) {
        let entries = entries.into_iter().map(|(label, id, plane)| (label, Operation::MirrorOn(id, plane))).collect();
        self.show_popup(cx, at, Target::MirrorPlane, entries, None);
    }

    pub(super) fn open_revolve_choices(&mut self, cx: &mut Cx, at: Vec2d, entries: Vec<(String, solid_model::RevolveAxis)>) {
        let entries = entries.into_iter().map(|(label, axis)| (label, Operation::RevolveAbout(axis))).collect();
        self.show_popup(cx, at, Target::RevolveAxis, entries, None);
    }

    fn show_popup(&mut self, cx: &mut Cx, at: Vec2d, target: Target, entries: Vec<(String,Operation)>, current: Option<usize>) {
        let widget = self.ui.widget(cx, ids!(tree_menu));
        if let Some(mut menu) = widget.borrow_mut::<TreeMenu>() {
            menu.popup.init_select_item(LiveId(current.map_or(u64::MAX,|i|i as u64)).into());
            menu.revision = self.s.doc.revision();
            menu.meshes.clear();
            let front = match target { Target::Part(hit) => Some(hit.body), Target::ViewBody(id) => Some(id), _ => None };
            let candidates = entries.iter().filter_map(|(_,op)| match op {
                Operation::PickOther(hit) => Some(hit.body),
                _ => None,
            });
            for id in front.into_iter().chain(candidates) {
                if let Some(body) = self.s.bodies.get(&id) {
                    menu.meshes.entry(id).or_insert_with(||body.mesh.clone());
                }
            }
            menu.entries = entries;
            menu.at = at;
            menu.target = Some(target);
        }
        self.ui.redraw(cx);
    }

    pub(super) fn dismiss_tree_menu(&mut self, cx: &mut Cx, event: &Event) -> bool {
        let widget = self.ui.widget(cx, ids!(tree_menu));
        let Some(mut menu) = widget.borrow_mut::<TreeMenu>() else {
            return false;
        };
        if menu.target.is_none() {
            return false;
        }
        let escape = matches!(event, Event::KeyDown(k) if k.key_code == KeyCode::Escape);
        if escape || matches!(event, Event::MouseDown(m) if !menu.popup.menu_contains_pos(cx,m.abs)) {
            drop(menu);
            self.close_tree_menu(cx);
            // N-656 round 3 (review DC, item 3): a click on a text field closes the list and
            // goes on to the field, which takes the keys as a click gives them.
            return !matches!(event, Event::MouseDown(m) if self.text_field_at(cx, m.abs).is_some());
        }
        if matches!(
            event,
            Event::MouseDown(_) | Event::MouseUp(_) | Event::MouseMove(_) | Event::Scroll(_)
        ) {
            menu.handle_event(cx, event, &mut Scope::empty());
            return true;
        }
        false
    }

    /// Rebuild from a row: the part is built again afresh, as after an edit (N-088).
    pub(super) fn rebuild_part(&mut self, cx: &mut Cx, id: ItemId) {
        let message = self.s.rebuild_part(id);
        self.refresh_document(cx, true);
        self.status(cx, &message);
    }

    /// N-656, law B: a list of choices for a command or a field does not outlive it: when what
    /// it chooses for is gone (the command ended, the field's form closed), the list closes.
    pub(super) fn close_list_of_ended_command(&mut self, cx: &mut Cx) {
        if self.input_is_held() { return; }
        let open = self.ui.widget(cx, ids!(tree_menu)).borrow::<TreeMenu>().and_then(|menu| menu.target);
        if open.is_some_and(|target| target.chooses() && !self.s.menu_target_selected(target)) {
            self.close_tree_menu(cx);
        }
    }

    /// N-656, law B: Tab or Shift+Tab away from the field or the button whose list is open, or
    /// Return in the field, ends the field's turn, and its list closes; the key then does what it
    /// does. A key with the focus elsewhere does nothing (law A, `dispatch_window_event`).
    pub(super) fn end_list_turn(&mut self, cx: &mut Cx, key: &KeyEvent) {
        if !self.tree_menu_open(cx) { return; }
        let in_field = cx.key_focus_takes_text();
        let away = match key.key_code {
            KeyCode::Tab => in_field || self.keys_held_by_choice_button(cx),
            KeyCode::ReturnKey | KeyCode::NumpadEnter => in_field,
            _ => false,
        };
        if away { self.close_tree_menu(cx); }
    }

    pub(super) fn tree_menu_open(&self, cx: &Cx) -> bool {
        self.ui.widget(cx, ids!(tree_menu)).borrow::<TreeMenu>().is_some_and(|menu| menu.target.is_some())
    }

    /// What the open list was opened for, if one is open: for tests outside this module.
    #[cfg(test)]
    pub(crate) fn open_menu_target(&self, cx: &Cx) -> Option<Target> {
        self.ui.widget(cx, ids!(tree_menu)).borrow::<TreeMenu>().and_then(|menu| menu.target)
    }

    pub(super) fn close_tree_menu(&mut self, cx: &mut Cx) {
        if self.hold_input(deferred_input::After::DismissMenu) { return; }
        if let Some(mut menu) = self.ui.widget(cx, ids!(tree_menu)).borrow_mut::<TreeMenu>() {
            menu.target = None;
        }
        self.ui.redraw(cx);
    }

    pub(super) fn take_menu_command(&mut self, cx: &mut Cx, actions: &Actions) -> bool {
        self.take_menu_choice(cx, actions, |app, cx, at| {
            app.ui.solid_viewport(cx, ids!(viewport)).parts_under_pointer(at).into_iter()
                .map(|h| PickedPart { body: h.body, part: h.part, point: h.point, normal: h.normal }).collect()
        })
    }

    fn take_menu_choice(&mut self, cx: &mut Cx, actions: &Actions,
        intersections: impl FnOnce(&Self, &Cx, Vec2d) -> Vec<PickedPart>) -> bool {
        let widget = self.ui.widget(cx, ids!(tree_menu));
        let Some(MenuAction::Chosen(i)) = actions.find_widget_action(widget.widget_uid()).map(|a| a.cast()) else {
            return false;
        };
        let Some((target, entry, revision, meshes, at)) = widget.borrow_mut::<TreeMenu>().and_then(|mut menu| {
            Some((
                menu.target.take()?,
                menu.entries.get(i)?.clone(),
                menu.revision,
                std::mem::take(&mut menu.meshes),
                menu.at,
            ))
        }) else {
            if self.replaying_input() {
                self.status(cx, "The menu is no longer open. Open it again");
                return true;
            }
            return false;
        };
        if self.s.doc.revision() != revision
            || meshes.iter().any(|(id,mesh)| !self.s.bodies.get(id).is_some_and(|b| Arc::ptr_eq(&b.mesh,mesh)))
        {
            self.ui.redraw(cx);
            self.status(cx, "The body changed. Open its menu again");
            return true;
        }
        self.ui.redraw(cx);
        if entry.1.leaves_visit() { self.end_visit(cx); }
        if let Operation::Other = entry.1 {
            let hits = intersections(self, cx, at);
            self.show_other(cx, at, hits);
            return true;
        }
        match target {
            Target::ViewBody(id) => self.pick_tree_row(cx,id,false,false,false),
            Target::Row(id, heading) => self.pick_tree_row(cx, id, heading, false, false),
            Target::Part(hit) => {
                self.command(cx, Command::Part(Some(hit), false));
            }
            Target::Space | Target::Choice(..) | Target::SectionPlane | Target::CopyDirection | Target::CircularAxis | Target::MirrorPlane | Target::RevolveAxis | Target::Alternatives => {}
        }
        if !self.s.menu_target_selected(target) && !matches!(entry.1, Operation::Run(Command::Visibility(..))) {
            return true;
        }
        match entry.1 {
            Operation::PickOther(hit) => self.accept_pointer_part(cx,hit,false),
            Operation::Other => unreachable!(),
            Operation::Choose => {
                match target {
                    Target::CircularAxis => { if let Some(axis) = patterns::read_axis(&entry.0) { self.circular_chosen(cx, axis); } }
                    Target::Choice(id,key) => self.choose_field_value(cx,id,key,entry.0),
                    Target::SectionPlane => self.choose_section_plane(cx,&entry.0),
                    Target::CopyDirection => self.choose_copy_direction(cx,&entry.0),
                    _ => {}
                }
            }
            Operation::MirrorOn(reference, plane) => {
                if !reference.is_some_and(|id| self.mirror_reference(cx, id)) {
                    self.mirror_chosen(cx, reference.is_none().then_some(plane));
                }
            }
            Operation::RevolveAbout(axis) => self.revolve_axis_chosen(cx, axis),
            Operation::Run(cmd) => {
                self.command(cx, cmd);
            }
            Operation::Rebuild(root) => { self.command(cx, Command::Rebuild(root)); }
            Operation::OnRow(id, cmd) => {
                self.pick_row(cx, id, false, false);
                if self.s.menu_target_selected(Target::Row(id, false)) {
                    self.command(cx, cmd);
                }
            }
            Operation::Rename => {
                let row = match target { Target::Row(id,_) | Target::ViewBody(id) => Some(id), _ => None };
                if row.is_some() && row == self.s.props_item && self.s.menu_target_selected(target)
                {
                    self.give_field_keys(cx, live_id!(name), crate::field_keys::Caret::All);
                }
            }
            Operation::Measure(hit) => {
                self.command(cx, Command::Tool(Tool::Measure));
                self.measure_click(
                    cx,
                    measurement::Hit {
                        body: hit.body,
                        point: hit.point,
                        part: Some(hit.part),
                    },
                );
            }
        }
        true
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
impl TreeMenu {
    pub(crate) fn edit_index(&self) -> usize {
        self.entries.iter().position(|entry| entry.0 == "Edit Sketch").expect("Edit Sketch on this row")
    }

    pub(crate) fn entry_index(&self, name: &str) -> usize {
        self.entries.iter().position(|entry| entry.0 == name).unwrap_or_else(|| panic!("{name} on this menu"))
    }
}
