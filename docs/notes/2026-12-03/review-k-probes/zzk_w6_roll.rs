//! Review K, words6: the count with the failed part rolled back.
use super::*;
fn said(status: &str) -> Option<usize> {
    status.split(". ").find_map(|part| {
        let w: Vec<_> = part.split_whitespace().collect();
        match w.as_slice() { [n, "features", "wait", ..] | [n, "feature", "waits", ..] => n.parse().ok(), _ => None }
    })
}
#[test]
fn zzk_w6_count_rolled_back() {
    for anchor_name in ["Hole 1", "Mirror 1", "Extrude 2"] {
        let (mut cx, mut app) = bracket_with_a_satellite(false);
        break_first_profile(&mut app, &mut cx);
        let seen = round(&mut app, &mut cx);
        let Some(anchor) = app.s.doc.items().iter().find(|i| i.name == anchor_name).map(|i| i.id) else { println!("W6R no {anchor_name}"); continue };
        app.s.selection = vec![anchor];
        let msg = app.s.roll_back();
        app.document_changed(&mut cx);
        app.show_status(&mut cx, &msg);
        let after = round(&mut app, &mut cx);
        let rows = |s: &(String, Vec<String>)| s.1.iter().filter(|r| r.contains(" (waiting for ")).count();
        for (i, s) in after.iter().enumerate() {
            println!("W6R {anchor_name} #{i}: says {:?}, tree waiting {}: {:?} | marked {:?}", said(&s.0), rows(s), s.0, s.1.iter().filter(|r| r.contains(" (")).collect::<Vec<_>>());
        }
        let _ = seen;
        let m2 = app.s.roll_forward(); app.document_changed(&mut cx); app.show_status(&mut cx, &m2);
        let fwd = round(&mut app, &mut cx);
        let l = fwd.last().unwrap();
        println!("W6R {anchor_name} rolled forward: says {:?}, tree waiting {}: {:?}", said(&l.0), rows(l), l.0);
    }
}
