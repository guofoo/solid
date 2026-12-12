#[test]
fn audit_one_remaining_face() {
    let dir=std::path::PathBuf::from(std::env::var("R").unwrap()).join("parts");
    let before=built(&Document::open(&dir.join("diamond-redraw.solid")).unwrap());
    assert!(before.failing.is_empty() && before.says.is_empty(),"{before:?}");
    let moved=built(&Document::open(&dir.join("diamond-shift.solid")).unwrap());
    assert!(moved.failing.is_empty() && moved.says.len()==1 && moved.says[0].contains("no longer ends at")
        && moved.says[0].contains("Line 4") && !moved.says[0].contains("face is gone"),"{moved:?}");
    assert!((moved.volumes[0]-78535.786438).abs()<1e-5);
}
