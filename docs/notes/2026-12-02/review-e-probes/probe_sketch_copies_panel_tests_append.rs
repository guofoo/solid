
// Review E probes: Sketch Row and Ring values.
#[test]
fn probe_e_row_and_ring_values() {
    let mut out = vec![];
    for (count, spacing) in [("1", "10"), ("0", "10"), ("1.5", "10"), ("-3", "10"), ("1e30", "10"), ("3", "0"), ("3", "-0"), ("3", "8 mm"), ("3", "1e-300"), ("3", "1e30"), ("201", "1")] {
        let (mut cx, mut app, _) = panel();
        let rev = app.s.doc.revision();
        click(&mut app, &mut cx, ids!(sketch_row));
        app.ui.text_input(&cx, ids!(copy_count)).set_text(&mut cx, count);
        app.ui.text_input(&cx, ids!(copy_spacing)).set_text(&mut cx, spacing);
        click(&mut app, &mut cx, ids!(copy_apply));
        let status = app.ui.label(&cx, ids!(status)).text();
        out.push(format!("row count={count} spacing={spacing}: changed={} status={status:?}", app.s.doc.revision() != rev));
    }
    for size in ["5,,8", "5,,8 X", "5 8mm X", "5 0.8cm, X", "3 1e-300 X", "3,8,x"] {
        let (mut cx, mut app, _) = panel();
        let rev = app.s.doc.revision();
        let status = app.s.copy_sketch_picks(CopyTool::Row, size);
        let _ = &mut cx;
        out.push(format!("compact {size:?}: changed={} status={status:?}", app.s.doc.revision() != rev));
    }
    for count in ["1", "0", "1.5", "-2", "3"] {
        let (mut cx, mut app, _) = panel();
        let rev = app.s.doc.revision();
        click(&mut app, &mut cx, ids!(sketch_ring));
        app.s.editor.as_mut().unwrap().picked = vec![Pick::Curve(1), Pick::Datum(SketchDatum::Origin)];
        app.ui.text_input(&cx, ids!(copy_count)).set_text(&mut cx, count);
        click(&mut app, &mut cx, ids!(copy_apply));
        let status = app.ui.label(&cx, ids!(status)).text();
        out.push(format!("ring count={count}: changed={} status={status:?}", app.s.doc.revision() != rev));
    }
    // Apply twice, Cancel after Apply, Undo.
    let (mut cx, mut app, id) = panel();
    let before = app.s.doc.sketch_geometry(id).unwrap().curves.len();
    click(&mut app, &mut cx, ids!(sketch_row));
    click(&mut app, &mut cx, ids!(copy_apply));
    let once = app.s.doc.sketch_geometry(id).unwrap().curves.len();
    click(&mut app, &mut cx, ids!(copy_apply));
    let twice = app.s.doc.sketch_geometry(id).unwrap().curves.len();
    click(&mut app, &mut cx, ids!(copy_cancel));
    let after_cancel = app.s.doc.sketch_geometry(id).unwrap().curves.len();
    app.s.doc.undo();
    let undone = app.s.doc.sketch_geometry(id).unwrap().curves.len();
    out.push(format!("apply twice: before={before} once={once} twice={twice} after cancel={after_cancel} undone={undone}"));
    for line in &out { eprintln!("PROBE {line}"); }
    assert_eq!((once, twice, after_cancel, undone), (before + 1, before + 1, before + 1, before));
}
