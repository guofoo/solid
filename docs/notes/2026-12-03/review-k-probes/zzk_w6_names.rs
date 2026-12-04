//! Review K, words6: names one step to the side.
use solid_engine::Plane3;
use solid_model::{CombineMode, Document, ItemId, ShapeKind};
fn show(label: &str, d: &mut Document) {
    let rep = d.repeated_names();
    let notes = d.take_name_notes();
    let heads: Vec<_> = d.roots().into_iter().filter(|i| i.is_body()).map(|i| (i.name.clone(), d.part_name(i.id))).collect();
    println!("W6N {label}: repeated {rep:?} notes {notes:?} | roots {heads:?}");
}
#[test]
fn zzk_w6_names_to_the_side() {
    // Duplicate of a renamed part.
    let mut d = Document::new();
    let a = d.add(ShapeKind::Box);
    d.rename_part_row(a, "Bracket").unwrap();
    let copies = d.duplicate(&[a]);
    show("Duplicate of a part headed Bracket", &mut d);
    let _ = copies;
    // A Mirror copy kept as a separate body (keep = true) of a part headed "Peg".
    let mut d = Document::new();
    let a = d.add(ShapeKind::Box);
    d.rename_part_row(a, "Peg").unwrap();
    let m = d.mirror(a, Plane3::Yz, 30., true);
    show(&format!("Mirror keep of Peg ({m:?})"), &mut d);
    // Delete with what is built on it, then Undo.
    let mut d = Document::new();
    let a = d.add(ShapeKind::Box);
    let b = d.add(ShapeKind::Cylinder);
    d.rename_part_row(b, "Peg").unwrap();
    let u = d.combine(CombineMode::Union, &[a, b]).unwrap();
    d.rename_part_row(u, "Peg").unwrap_or_else(|e| println!("W6N rename union Peg refused: {e}"));
    show("Union of Box and Peg, headed Peg", &mut d);
    let before = d.to_json();
    let r = d.delete_rows(&[a], &Default::default());
    show(&format!("Delete Box 1 with what is built on it: {:?}", r.as_ref().map(|x| &x.1)), &mut d);
    d.undo();
    show(&format!("  Undo (same bytes {})", d.to_json() == before), &mut d);
    // "Delete ... only" on the Union: the operands come back.
    let r = d.delete_rows(&[u], &Default::default());
    show(&format!("Delete the Union only: {:?}", r.as_ref().map(|x| &x.1)), &mut d);
    d.undo();
    show(&format!("  Undo (same bytes {})", d.to_json() == before), &mut d);
    d.redo();
    show("  Redo", &mut d);
    let opened = Document::from_json(&d.to_json()).unwrap();
    println!("W6N   reopened repeated {:?}", opened.repeated_names());
    // Intersect with both named "Peg", one operand renamed by the person to "peg" (case) and "Peg " (space).
    for other in ["peg", "Peg ", " PEG"] {
        let mut d = Document::new();
        let a = d.add(ShapeKind::Box);
        let b = d.add(ShapeKind::Cylinder);
        let r1 = d.rename_part_row(a, "Peg");
        let r2 = d.rename_part_row(b, other);
        show(&format!("two parts headed Peg and {other:?} ({r1:?}, {r2:?})"), &mut d);
        let r3 = d.rename_row(b, other);
        show(&format!("  row Cylinder 1 renamed {other:?} beside heading Peg ({r3:?})"), &mut d);
        let both = d.combine(CombineMode::Intersect, &[a, b]).unwrap();
        let _ = d.rename_part_row(both, "Peg");
        let r = d.delete_rows(&[both], &Default::default());
        show(&format!("  Intersect removed: {:?}", r.map(|x| x.1)), &mut d);
    }
    // A row the person named, coming back beside another of its name: renamed, and told?
    let mut d = Document::new();
    let a = d.add(ShapeKind::Box);
    let b = d.add(ShapeKind::Box);
    d.rename_row(b, "Lug").unwrap();
    d.rename_row(a, "Lug").unwrap_or_else(|e| println!("W6N second Lug refused: {e}"));
    let both = d.combine(CombineMode::Union, &[a, b]).unwrap();
    show("two rows Lug in one Union", &mut d);
    let _ = d.delete_rows(&[both], &Default::default());
    show("  the Union removed", &mut d);
    let _: ItemId = a;
}
