use super::*;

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

#[test]
fn a_refused_menu_selection_cannot_apply_the_command_to_a_different_row() {
    let mut s = State::default();
    let a = s.doc.add(solid_model::ShapeKind::Box);
    let b = s.doc.add(solid_model::ShapeKind::Cylinder);
    s.set_input_rows(vec![a]);
    assert!(!s.menu_target_selected(Target::Row(b, false)));
    assert!(s.menu_target_selected(Target::Row(a, false)));
    assert!(!s.menu_target_selected(Target::Row(a, true)));
    s.pick_input_row(Some(a), false, true);
    assert!(!s.menu_target_selected(Target::Row(a, false)));
    assert!(s.menu_target_selected(Target::Row(a, true)));
}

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

impl App {
    pub(crate) fn menu_labels(&self, target: Target) -> Vec<&'static str> {
        self.s.context_entries(target).into_iter().map(|e| e.0).collect()
    }

    pub(crate) fn choose_menu_entry(&mut self, cx: &mut Cx, target: Target, label: &str) {
        self.open_tree_menu(cx, dvec2(12., 12.), target);
        let menu = self.ui.widget(cx, ids!(tree_menu));
        let index = menu.borrow::<TreeMenu>().unwrap().entries.iter().position(|entry| entry.0 == label).unwrap();
        let actions = cx.capture_actions(|cx| cx.widget_action(menu.widget_uid(), MenuAction::Chosen(index)));
        self.handle_actions(cx, &actions);
    }
}
