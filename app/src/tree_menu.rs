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
    RevolveAxis,
    Alternatives,
    ViewBody(ItemId),
    Row(ItemId, bool),
    Part(PickedPart),
}

#[derive(Clone, Copy, Debug)]
enum Operation {
    Run(Command),
    OnRow(ItemId, Command),
    Rename,
    Choose,
    /// A reference plane, or a standard plane when there is none, ends Mirror's wait.
    MirrorOn(Option<ItemId>, solid_model::Plane3),
    /// The part's build given up for time is started again (N-088).
    Rebuild(ItemId),
    /// The axis Revolve waits for (N-088).
    RevolveAbout(solid_model::RevolveAxis),
    Other,
    PickOther(PickedPart),
    Measure(PickedPart),
}

#[derive(Clone, Copy, Debug)]
struct Entry(&'static str, Operation);

impl State {
    pub(super) fn menu_target_selected(&self, target: Target) -> bool {
        match target {
            Target::Choice(id, _) => self.props_item == Some(id),
            Target::Space | Target::Alternatives => true,
            Target::ViewBody(id) => self.inputs().rows() == [id] && !self.inputs().heading_ids().contains(&id),
            Target::SectionPlane => self.view_section().is_some(),
            Target::CopyDirection => self.editor.as_ref().and_then(|e| e.pending_copy) == Some(sketch_copies::CopyTool::Row),
            Target::MirrorPlane => self.mirror_waiting(),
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
            Target::Choice(..) | Target::SectionPlane | Target::CopyDirection | Target::MirrorPlane | Target::RevolveAxis | Target::Alternatives => {}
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
                    let sketch = if features::sketch(&self.doc, id).is_some() {
                        Some(id)
                    } else {
                        let carrier = self.doc.extrusion_settings(id).map_or(id, |s| s.tool);
                        self.doc
                            .inputs_of(carrier)
                            .into_iter()
                            .find(|i| features::sketch(&self.doc, i.id).is_some())
                            .map(|i| i.id)
                    };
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
            return true;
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

    pub(super) fn close_tree_menu(&mut self, cx: &mut Cx) {
        if self.hold_input(deferred_input::After::DismissMenu) { return; }
        if let Some(mut menu) = self.ui.widget(cx, ids!(tree_menu)).borrow_mut::<TreeMenu>() {
            menu.target = None;
        }
        self.ui.redraw(cx);
    }

    pub(super) fn take_menu_command(&mut self, cx: &mut Cx, actions: &Actions) -> bool {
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
        if let Operation::Other = entry.1 {
            let viewport = self.ui.solid_viewport(cx, ids!(viewport));
            let hits = viewport.parts_under_pointer(at);
            let entries: Vec<_> = hits.into_iter().filter_map(|h| {
                let hit = PickedPart {body:h.body,part:h.part,point:h.point,normal:h.normal};
                let body = self.s.bodies.get(&hit.body)?;
                if viewport.drawn_mesh(hit.body).is_some_and(|drawn| !Arc::ptr_eq(&drawn, &body.view)) { return None; }
                let (mut label,_) = self.s.part_caption(&hit).ok()?;
                let mesh = &body.mesh;
                let name = match hit.part {
                    Part::Face(i) => mesh.face_description(i as usize),
                    Part::Edge(i) => mesh.edge_description(i as usize),
                };
                if let Some(name) = name { label.push_str(&format!(" ({name})")); }
                Some((label, Operation::PickOther(hit)))
            }).enumerate().map(|(i,(label,op))|(format!("{}. {label}",i+1),op)).collect();
            if entries.is_empty() { self.status(cx,"No faces or edges under the pointer"); }
            else { self.show_popup(cx,at,Target::Alternatives,entries,None); }
            return true;
        }
        match target {
            Target::ViewBody(id) => self.pick_tree_row(cx,id,false,false,false),
            Target::Row(id, heading) => self.pick_tree_row(cx, id, heading, false, false),
            Target::Part(hit) => {
                self.command(cx, Command::Part(Some(hit), false));
            }
            Target::Space | Target::Choice(..) | Target::SectionPlane | Target::CopyDirection | Target::MirrorPlane | Target::RevolveAxis | Target::Alternatives => {}
        }
        if !self.s.menu_target_selected(target) && !matches!(entry.1, Operation::Run(Command::Visibility(..))) {
            return true;
        }
        match entry.1 {
            Operation::PickOther(hit) => self.accept_pointer_part(cx,hit,false),
            Operation::Other => unreachable!(),
            Operation::Choose => {
                match target {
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
                    let field = self.ui.text_input(cx, ids!(name));
                    field.set_key_focus(cx);
                    if let Some(mut input) = field.borrow_mut() {
                        input.select_all(cx);
                    };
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
#[test]
fn a_face_an_edge_a_feature_and_empty_space_offer_their_own_commands() {
    let mut s = State::default();
    let b = s.doc.add(solid_model::ShapeKind::Box);
    let f = s.doc.fillet(b, 1., vec![]).unwrap();
    let labels = |target| s.context_entries(target).into_iter().map(|e| e.0).collect::<Vec<_>>();
    let hit = |part| {
        Target::Part(PickedPart {
            body: f,
            part,
            point: [0.; 3],
            normal: [0., 1., 0.],
        })
    };
    assert!(labels(hit(Part::Face(0))).contains(&"Hole"));
    assert!(!labels(hit(Part::Edge(0))).contains(&"Hole"));
    assert!(labels(hit(Part::Edge(0))).contains(&"Linear Pattern along this edge"));
    assert!(labels(Target::Row(f, false)).contains(&"Suppress"));
    assert!(!labels(Target::Row(f, true)).contains(&"Suppress"));
    assert!(labels(Target::Space).contains(&"Perspective"));
}

#[cfg(test)]
#[test]
fn a_refused_menu_selection_cannot_apply_the_command_to_a_different_row() {
    let mut s = State::default();
    let a = s.doc.add(solid_model::ShapeKind::Box);
    let b = s.doc.add(solid_model::ShapeKind::Cylinder);
    s.set_input_rows(vec![a]);
    assert!(!s.menu_target_selected(Target::Row(b, false)));
    assert!(s.menu_target_selected(Target::Row(a, false)));
    assert!(!s.menu_target_selected(Target::Row(a, true)));
    s.inputs_mut().heading_ids_mut().insert(a);
    assert!(!s.menu_target_selected(Target::Row(a, false)));
    assert!(s.menu_target_selected(Target::Row(a, true)));
}

#[cfg(test)]
#[test]
fn selecting_other_uses_the_chosen_body_and_rejects_a_list_if_its_displayed_mesh_changed() {
    use solid_engine::Engine;
    let (mut cx,mut app) = crate::tests::widget_tree_without_a_window();
    let body = app.s.doc.add(solid_model::ShapeKind::Box);
    let solid = app.s.doc.solid_of(body).unwrap();
    app.document_changed(&mut cx);
    app.s.accept_body(body,MeshEngine::new().build(&solid));
    app.document_changed(&mut cx);
    let hit = PickedPart {body,part:Part::Face(0),point:[0.,10.,0.],normal:[0.,1.,0.]};
    let menu = app.ui.widget(&cx,ids!(tree_menu)).widget_uid();
    for changed in [true,false] {
        app.show_popup(&mut cx, dvec2(12.,12.), Target::Alternatives,vec![("Back".into(),Operation::PickOther(hit))], None);
        // A body built again: another mesh (an engine may hand back the body it keeps, N-088).
        if changed { app.s.accept_body(body,MeshEngine::new().build(&solid).map(|m| Arc::new((*m).clone()))); }
        let actions = cx.capture_actions(|cx| cx.widget_action(menu,MenuAction::Chosen(0)));
        assert!(app.take_menu_command(&mut cx,&actions));
        if changed {
            assert!(app.s.inputs().parts().is_empty());
            assert_eq!(app.ui.label(&cx,ids!(status)).text(),"The body changed. Open its menu again");
        } else {
            assert_eq!(app.s.inputs().parts(),[hit]);
        }
    }
}

#[cfg(test)]
#[test]
fn a_part_whose_build_was_given_up_for_time_offers_rebuild_and_says_why_on_its_row() {
    let mut s = State::default();
    let b = s.doc.add(solid_model::ShapeKind::Box);
    let f = s.doc.fillet(b, 1., vec![]).unwrap();
    let labels = |s: &State, target| s.context_entries(target).into_iter().map(|e| e.0).collect::<Vec<_>>();
    // Rebuild is in every feature row's menu, not only where a build was given up (N-090).
    assert!(labels(&s, Target::Row(f, false)).contains(&"Rebuild"));
    assert!(labels(&s, Target::Row(b, true)).contains(&"Rebuild"), "the part's heading");
    s.failures.insert(f, solid_engine::BuildError::out_of_time());
    s.props_item = Some(f);
    assert!(s.context_entries(Target::Row(f, false)).iter().any(|entry| {
        matches!(entry.1, Operation::Rebuild(root) if Some(root) == s.panel_rebuild_target())
    }));
    assert!(labels(&s, Target::Row(f, false)).contains(&"Rebuild"));
    assert!(labels(&s, Target::Row(b, false)).contains(&"Rebuild"), "every row of the part");
    let row = s.tree_rows().into_iter().find(|r| !r.heading && r.id == f).unwrap();
    assert_eq!(row.name, "Fillet 1 (failed: out of CPU time)");
    assert_eq!(s.rebuild_part(b), "Rebuilding Part 1");
    assert!(s.root_builds.submitted.is_none() && !s.root_builds.finalized.contains(&f));
}

#[cfg(test)]
#[test]
fn ctrl_b_rebuilds_the_selected_rows_part_or_every_part() {
    use makepad_widgets::{KeyCode, KeyModifiers};
    let (mut cx, mut app) = crate::tests::widget_tree_without_a_window();
    let control = KeyModifiers { control: true, ..Default::default() };
    let logo = KeyModifiers { logo: true, ..Default::default() };
    for modifiers in [control, logo] {
        assert!(matches!(crate::commands::shortcut(KeyCode::KeyB, modifiers, false), Some(Command::RebuildSelected)));
    }
    assert!(crate::commands::shortcut(KeyCode::KeyB, Default::default(), false).is_none());
    assert!(crate::commands::shortcut(KeyCode::KeyB, control, true).is_none(), "a field keeps its keys");
    app.command(&mut cx, Command::RebuildSelected);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "There is no part to rebuild");
    let b = app.s.doc.add(solid_model::ShapeKind::Box);
    let f = app.s.doc.fillet(b, 1., vec![]).unwrap();
    app.s.doc.add(solid_model::ShapeKind::Box);
    app.document_changed(&mut cx);
    app.command(&mut cx, Command::RebuildSelected);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Rebuilding Part 1. Rebuilding Part 2");
    app.pick(&mut cx, Some(f), false);
    app.command(&mut cx, Command::RebuildSelected);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Rebuilding Part 1");
}
