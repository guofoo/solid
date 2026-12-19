from run import *
import difflib
path='app/src/editor_entry/tests.rs'
text=(root/path).read_text()
extra='''
#[test]
fn bs_reenter_after_cancelled_recovery() {
    let (doc, id, parent) = fixture(Toolbar, Solved, Recovery);
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.doc = doc;
    app.s.worker = Some(display_worker());
    app.s.gate = Some(AnswerGate::holding_all());
    app.document_changed(&mut cx);
    request(&mut app, &mut cx, Toolbar, id, parent);
    assert!(app.status_text().contains(WAIT));
    app.handle_event(&mut cx, &Event::KeyDown(KeyEvent {key_code: KeyCode::Escape, modifiers:Default::default(), is_repeat:false, time:1.}));
    app.handle_event(&mut cx, &Event::KeyUp(KeyEvent {key_code: KeyCode::Escape, modifiers:Default::default(), is_repeat:false, time:1.}));
    settle(&mut app, &mut cx);
    assert!(app.s.entry.is_none() && app.s.editor.is_none());
    assert!(app.s.history.omitted_items().contains(&8));
    eprintln!("prior projection {} pending {} final {} unchecked {}",app.s.plane_projection_requested(id),app.s.nested_builds.pending.contains(&id),app.s.nested_builds.finalized.contains(&id),app.s.support_unchecked(id));
    request(&mut app, &mut cx, Toolbar, id, parent);
    settle(&mut app, &mut cx);
    assert_eq!(app.s.editor.as_ref().map(|e|e.id),Some(id));
    let pose = app.s.display_geometry(id).unwrap();
    eprintln!("point {:?} {}",dimensions::lookup(&pose.points, 2),app.status_text());
    app.s.editor.as_mut().unwrap().picked=vec![dimensions::Pick::Curve(5)];
    button(&mut app, &mut cx, ids!(release_edge));
    let saved=app.s.doc.save_snapshot().into_document();
    assert!(!features::sketch(&saved,id).unwrap().is_part_curve(5));
    assert_eq!(dimensions::lookup(&saved.sketch_geometry(id).unwrap().points,2).unwrap()[0],22.5);
}
'''
delta=here/'again.diff'
delta.write_text(''.join(difflib.unified_diff(text.splitlines(True),(text+extra).splitlines(True),'a/'+path,'b/'+path)))
apply(project,delta)
try:timed(sys.argv[1],binary+['bs_reenter_after_cancelled_recovery','--nocapture'],project)
finally:apply(project,delta,True)
