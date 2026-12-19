from drop import *
from stock import stock_doc
box=json.dumps(stock_doc('other')['items'][-1])
path=next((here/'w').glob('next0*revised/part.solid'))
more='''
#[test]
fn bs3_unchanged_stock() {
    let guide = GUIDE.replace(r#""next_id": 8"#,r#""next_id": 9"#);
    let (parts, end) = guide.rsplit_once(']').unwrap();
    let source = format!("{parts}, {}]{end}",r#"BOX"#);
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.doc = Document::from_json(&source).unwrap();
    app.s.worker = Some(display_worker());
    app.s.gate = Some(AnswerGate::holding_all());
    app.document_changed(&mut cx);
    settle(&mut app,&mut cx);
    row(&mut app,&mut cx,6,1);
    settle(&mut app,&mut cx);
    let before=app.s.nested_builds.revision;
    request(&mut app,&mut cx,Toolbar,6,7);
    settle(&mut app,&mut cx);
    assert_eq!(app.s.editor.as_ref().map(|e|e.id),Some(6));
    assert_eq!(app.s.nested_builds.revision-before,0,"extra nested jobs");
}
'''.replace('BOX',box)
words='''
#[test]
fn bs3_shown_end() {
    let (mut cx,mut app)=pending();
    transition::key(&mut app,&mut cx,KeyCode::Escape);
    app.receipt(&mut cx, "Saved PATH");
    let full=app.status_text();
    assert!(full.ends_with("Edit Sketch cancelled"));
    let shown=app.bar_shows(&mut cx,&full,None,461.);
    assert!(shown.contains("Edit Sketch cancelled"),"shown {shown}");
}
'''.replace("PATH",str(path))
for label,target in [('new',project),('old',here/'old')]:
    name='app/src/editor_entry/tests.rs'
    orig=(target/name).read_bytes()
    p=change(target,'probe-'+label,{name:lambda t: t+more+(words if label=='new' else '')})
    try:timed('probe-'+label,binary+['bs3_','--nocapture'],target)
    finally:apply(target,p,True)
    assert orig==(target/name).read_bytes()
