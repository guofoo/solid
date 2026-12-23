
// ---- review DX probe (removed after the run): the Rebuild button one step to the side ----
fn dx_press(cx: &mut Cx, app: &mut App, id: ItemId) {
    let button = app.ui.widget(cx, ids!(rebuild));
    let mut target = makepad_widgets::widget::WidgetActionData::default();
    target.set(Some(id));
    let actions = cx.capture_actions(|cx| {
        cx.widget_action_with_data(&target, button.widget_uid(), ButtonAction::Clicked(Default::default()))
    });
    app.apply_actions(cx, &actions);
}

fn dx_state(cx: &Cx, app: &App, id: ItemId, what: &str) -> String {
    let body = app.s.bodies.get(&id);
    format!(
        "{what}: rev={} modified={} can_undo={} items={} builds_rev={} pending={} visible={} target={:?} exact={:?} worker_failed={:?} given_up={:?} failure={:?} state={:?} status={:?}",
        app.s.doc.revision(),
        app.s.doc.is_modified(),
        app.s.doc.can_undo(),
        app.s.doc.items().len(),
        app.s.root_builds.revision,
        app.s.root_builds.pending.contains(&id),
        app.ui.widget(cx, ids!(rebuild)).visible(),
        app.s.panel_rebuild_target(),
        body.map(|b| (b.current, b.mesh.exact)),
        body.map(|b| b.mesh.exact_worker_failed()),
        app.s.exact_given_up(id),
        app.s.failures.get(&id).map(|e| e.message.clone()),
        app.ui.label(cx, ids!(build_state)).text(),
        app.ui.label(cx, ids!(status)).text(),
    )
}

#[test]
fn probe_dx_rebuild_button_steps() {
    let settled = |id: ItemId| move |app: &App| !app.s.root_builds.pending.contains(&id) && app.s.bodies.get(&id).is_some_and(|b| b.current);
    let mut log = Vec::new();
    let (mut cx, mut app) = widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Box);
    let id = app.s.doc.fillet(stock, 1., vec![]).unwrap();
    let worker = display_worker();
    worker.fail_next_exact_start();
    app.s.worker = Some(worker);
    app.s.set_input_rows(vec![id]);
    app.document_changed(&mut cx);
    until(&mut cx, &mut app, "first WorkerStart", settled(id));
    log.push(dx_state(&cx, &app, id, "a. first failure settled"));
    let rev0 = app.s.doc.revision();
    let mod0 = app.s.doc.is_modified();

    // b. a second failure after the press
    app.s.worker.as_ref().unwrap().fail_next_exact_start();
    dx_press(&mut cx, &mut app, id);
    log.push(dx_state(&cx, &app, id, "b. pressed, second failure armed"));
    until(&mut cx, &mut app, "second WorkerStart", settled(id));
    log.push(dx_state(&cx, &app, id, "b. second failure settled"));

    // c. pressed, then pressed again while the build is pending
    dx_press(&mut cx, &mut app, id);
    log.push(dx_state(&cx, &app, id, "c. first press"));
    dx_press(&mut cx, &mut app, id);
    log.push(dx_state(&cx, &app, id, "c. second press while pending"));
    until(&mut cx, &mut app, "exact after the presses", settled(id));
    log.push(dx_state(&cx, &app, id, "c. settled"));
    let same = app.s.doc.revision() == rev0 && app.s.doc.is_modified() == mod0;
    log.push(format!("c. revision and modified unchanged by three presses: {same}"));

    // d. Undo and Redo after the presses
    app.command(&mut cx, Command::Undo);
    log.push(dx_state(&cx, &app, id, "d. after Undo"));
    log.push(format!("d. fillet still in the document after Undo: {}", app.s.doc.item(id).is_some()));
    app.command(&mut cx, Command::Redo);
    log.push(dx_state(&cx, &app, id, "d. after Redo"));
    log.push(format!("d. fillet back after Redo: {}", app.s.doc.item(id).is_some()));
    if app.s.doc.item(id).is_some() {
        app.s.set_input_rows(vec![id]);
        until(&mut cx, &mut app, "exact after Redo", settled(id));
        app.refresh_panels(&mut cx);
        log.push(dx_state(&cx, &app, id, "d. settled after Redo"));
    }

    // e. a rolled-back document: the failure, then the bar above the Fillet
    app.s.worker.as_ref().unwrap().fail_next_exact_start();
    app.s.set_input_rows(vec![id]);
    app.command(&mut cx, Command::RebuildSelected);
    until(&mut cx, &mut app, "WorkerStart before the roll back", settled(id));
    log.push(dx_state(&cx, &app, id, "e. failure before the roll back"));
    app.s.rollback = Some(id);
    app.s.set_input_rows(vec![id]);
    app.refresh_panels(&mut cx);
    log.push(dx_state(&cx, &app, id, "e. rolled back above the Fillet, Fillet selected"));
    app.s.set_input_rows(vec![stock]);
    app.refresh_panels(&mut cx);
    log.push(dx_state(&cx, &app, stock, "e. rolled back, Box selected"));
    app.s.rollback = None;
    app.s.set_input_rows(vec![id]);
    app.document_changed(&mut cx);
    until(&mut cx, &mut app, "after roll forward", settled(id));
    app.refresh_panels(&mut cx);
    log.push(dx_state(&cx, &app, id, "e. rolled forward"));

    // f. the worker stopped with a preview, then a failure with no preview (as on_exit gives it)
    app.s.worker.as_ref().unwrap().panic_next_exact_stage();
    app.command(&mut cx, Command::RebuildSelected);
    until(&mut cx, &mut app, "WorkerStopped", settled(id));
    log.push(dx_state(&cx, &app, id, "f. WorkerStopped settled (worker stopped)"));
    log.push(format!("f. worker stopped(): {}", app.s.worker.as_ref().unwrap().stopped()));
    app.s.bodies.remove(&id);
    app.s.failures.insert(id, solid_engine::BuildError::new("The display refinement worker panicked"));
    app.refresh_panels(&mut cx);
    let row = app.s.tree_rows().into_iter().find(|r| r.id == id && !r.heading).map(|r| r.name);
    log.push(dx_state(&cx, &app, id, "f. no-preview failure"));
    log.push(format!("f. tree row: {row:?}"));
    app.command(&mut cx, Command::RebuildSelected);
    log.push(dx_state(&cx, &app, id, "f. Ctrl+B pressed"));
    log.push(format!("f. worker stopped() after Ctrl+B: {}", app.s.worker.as_ref().unwrap().stopped()));
    until(&mut cx, &mut app, "exact after Ctrl+B", settled(id));
    log.push(dx_state(&cx, &app, id, "f. settled after Ctrl+B"));

    std::fs::write(
        "/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dx/item3-button.txt",
        log.join("\n") + "\n",
    )
    .unwrap();
}
