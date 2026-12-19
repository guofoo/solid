from run import *
import difflib
path='app/src/editor_entry/tests/transition.rs'
text=(root/path).read_text()
extra='''
#[test]
fn bs_escape_while_save_owns_status() {
    let (mut cx,mut app)=pending();
    let place=crate::tests::temp_place::TempPlace::new("bs-escape");
    let path=place.join("piece.solid");
    app.s.path=Some(path.clone());
    assert!(app.command(&mut cx, Command::Save));
    assert!(app.s.file.is_some() && app.s.entry.is_some());
    eprintln!("during save {:?}",app.status_text());
    let escape=KeyEvent {key_code:KeyCode::Escape,modifiers:Default::default(),is_repeat:false,time:1.};
    app.handle_event(&mut cx,&Event::KeyDown(escape));
    assert!(app.s.entry.is_none());
    let pressed=app.status_text();
    eprintln!("key down {pressed:?}");
    app.handle_event(&mut cx,&Event::KeyUp(escape));
    let released=app.status_text();
    eprintln!("key up {released:?}");
    crate::tests::wait_for_file(&mut cx,&mut app);
    let saved=app.status_text();
    eprintln!("saved {saved:?}");
    assert!(path.exists());
    settle(&mut app,&mut cx);
    let late=app.status_text();
    eprintln!("late {late:?}");
    assert!(app.s.entry.is_none() && part(&app,&cx));
    assert!([pressed,released,saved,late].iter().any(|s|s.contains("Edit Sketch cancelled")), "no cancellation shown");
}
'''
delta=here/'filecase.diff'
delta.write_text(''.join(difflib.unified_diff(text.splitlines(True),(text+extra).splitlines(True),'a/'+path,'b/'+path)))
apply(project,delta)
try:timed(sys.argv[1],binary+['bs_escape_while_save_owns_status','--nocapture'],project)
finally:apply(project,delta,True)
