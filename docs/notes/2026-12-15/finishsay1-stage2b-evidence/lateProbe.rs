// Test-only measurements, in an archive. No production changes.
use crate::answer_gate::{Answer::*, AnswerGate};
fn late_wait(app: &mut App, cx: &mut Cx, what: &str, until: impl Fn(&mut App)->bool) {
    let deadline = std::time::Instant::now() + crate::worker_failures::GATE_WAIT;
    while !until(app) {
        assert!(std::time::Instant::now()<deadline,"{what}, pending roots {:?}, nested {:?}, histories {:?}: {}",app.s.root_builds.pending,app.s.nested_builds.pending,app.s.history.request,app.status_text());
        app.handle_signal(cx);
        std::thread::yield_now();
    }
}
fn late_read(app: &mut App,cx:&Cx, tag:&str) {
    let held=app.s.gate_histories();
    let panel=format!("{} | {}",app.ui.label(cx,ids!(selection_note)).text(),app.ui.label(cx,ids!(build_state)).text());
    let bar=app.ui.label(cx,ids!(status)).text();
    eprintln!("PROBE {tag}: held={held} installed={:?} nested={:?} BAR {bar} PANEL {panel}",app.s.history.parts.keys().collect::<Vec<_>>(),app.s.nested_builds.pending);
}
#[test]
fn late_probe_stack() {
    use makepad_widgets::ui_checks::UiCheckTarget;
    let mut branch = cases().into_iter().find(|c| c.name == "branch").unwrap();
    branch.text = include_str!("../../../docs/notes/2026-12-14/review-bj-evidence/stack.solid.unchecked");
    let mut w = Window::open(&branch, |_| {});
    crate::refresh::tests::round(&mut w.app, &mut w.cx);
    let mut target = UiCheckTarget::new(&mut w.cx);
    let bar = w.app.ui.widget(&w.cx, ids!(status_bar));
    target.draw(&mut w.cx, &bar, dvec2(760., 40.));
    w.app.s.gate = Some(AnswerGate::holding_all());
    w.app.s.gate_release(Display); w.app.s.gate_release(Nested);
    w.run(Command::Finish(Finish::Chamfer));
    w.size(Finish::Chamfer);
    w.click(branch.body, branch.points[0], false);
    assert!(w.app.feature_pick_key(&mut w.cx, KeyCode::ReturnKey));
    w.settle("Chamfer 1 and the build of the three failed parts");
    late_read(&mut w.app,&w.cx,"stack-settle");
    let mut n = 0;
    loop {
        for _ in 0..3 {
            target.draw(&mut w.cx,&bar,dvec2(760.,40.));
            w.app.refit_bar(&mut w.cx);
        }
        late_read(&mut w.app,&w.cx,&format!("stack-{n}"));
        if w.app.s.history.parts.len() >= 3 { break; }
        late_wait(&mut w.app,&mut w.cx,"next history in gate",|a| a.s.gate_histories()>0);
        w.app.s.gate_release_some(History,1);
        late_wait(&mut w.app,&mut w.cx,"a history delivered",|a| a.s.gate.as_ref().unwrap().held.contains(&History));
        n+=1;
    }
    w.app.s.gate_release(History);
    crate::refresh::tests::round(&mut w.app, &mut w.cx);
    late_read(&mut w.app,&w.cx,"stack-done");
    for n in 2..=4 { assert!(w.status().contains(&format!("Showing Box {n}"))); }
}

#[test]
fn late_probe_chamfer() {
    for first in [History,Nested] {
        let (mut cx,mut app) = crate::tests::widget_tree_without_a_window();
        app.s.doc = Document::from_json(include_str!("changed.solid")).unwrap();
        app.s.worker = Some(crate::replies::display_worker());
        app.s.gate=Some(AnswerGate::holding_all());
        app.document_changed(&mut cx);
        app.s.gate_release(Display);
        late_wait(&mut app,&mut cx,"failed Chamfer and its held history",|a|a.s.failures.contains_key(&5) && a.s.gate_histories()>0);
        late_read(&mut app,&cx,"before-click");
        let click=|app:&mut App,cx:&mut Cx| {
            let tree = app.ui.object_list(cx, ids!(object_list));
            let index = (0..app.s.tree_rows().len()).find(|&i| tree.target(i) == Some((5, false))).unwrap();
            let uid = tree.portal_list(cx, ids!(list)).widget_uid();
            let actions = cx.capture_actions(|cx| cx.widget_action(uid, PortalListAction::ItemClicked {
                item_id: Some(index), abs: Default::default(), taps:1, modifiers: Default::default(),
            }));
            app.handle_actions(cx, &actions);
        };
        click(&mut app,&mut cx);
        late_read(&mut app,&cx,"early-click");
        for kind in [first, if first==History { Nested } else { History }] {
            app.s.gate_release(kind);
            late_wait(&mut app,&mut cx,"history or nested inputs",|a| if kind==History {a.s.history.row(5).is_some()} else {a.s.nested_builds.pending.is_empty()});
            late_read(&mut app,&cx,&format!("after-{kind:?}"));
        }
        crate::refresh::tests::round(&mut app,&mut cx);
        for _ in 0..10 {app.handle_signal(&mut cx); app.refit_bar(&mut cx);}
        late_read(&mut app,&cx,"settled-plus-10");
        click(&mut app,&mut cx);
        late_read(&mut app,&cx,"reselected");
    }
}
