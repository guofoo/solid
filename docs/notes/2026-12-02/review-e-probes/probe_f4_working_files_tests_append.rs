
// Review E probe F4: the newest edits after a held Quit and a second Quit.
#[test]
fn probe_e_f4_a_second_quit_leaves_the_newest_edit_in_neither_file() {
    let root = Temp::new();
    // Another window reads an orphaned copy, so the worker's queue is slow (as on a slow disk).
    let mut orphaned = None;
    recovery::Record::snapshot(&mut orphaned, &root, None, None, None, Document::new()).unwrap();
    drop(orphaned);
    let offer = recovery::offers(&root, None).unwrap().offers.pop().unwrap();
    let owner = fs::read_dir(root.join("recovery")).unwrap().next().unwrap().unwrap().path().join("owner");
    let (mut cx, mut app) = start(&root);
    app.s.doc.add(ShapeKind::Box); // edit A
    tick(&mut cx, &mut app);
    let reading = fs::File::open(owner).unwrap();
    reading.lock_shared().unwrap();
    app.files.as_ref().unwrap().queue(Work::Discard(offer));
    app.s.doc.add(ShapeKind::Sphere); // edit B, newer than the last copy
    let (sender, receive) = channel();
    let path = root.join("part.solid");
    app.s.file = Some(PendingFile { path: path.clone(), receive, operation: FileOperation::Save });
    let quit = |cx: &mut Cx, app: &mut App| {
        let event = Event::QuitRequested(QuitRequestedEvent::new(QuitReason::Menu));
        app.handle_event(cx, &event);
    };
    quit(&mut cx, &mut app);
    quit(&mut cx, &mut app);
    app.handle_event(&mut cx, &Event::Shutdown);
    // This is the moment the process exits.
    let newest = app.s.doc.items().len();
    let saved = Document::open(&path).ok().map(|d| d.items().len());
    let copies_now: Vec<_> = copies(&root).iter().filter_map(|c| Document::open(c).ok()).map(|d| d.items().len()).collect();
    eprintln!("PROBE F4: newest has {newest} items; file: {saved:?}; recovery copies: {copies_now:?}");
    let lost = saved != Some(newest) && !copies_now.contains(&newest);
    drop(reading);
    drop(sender);
    settle_recent();
    assert!(!lost, "the newest edit is in neither the file nor a recovery copy at exit");
}
