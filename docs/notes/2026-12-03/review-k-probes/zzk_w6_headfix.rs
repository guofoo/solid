use solid_model::{CombineMode, Document, ShapeKind};
#[test]
fn zzk_w6_head_fixtures() {
    let mut d = Document::new();
    d.add(ShapeKind::Box);
    std::fs::write("/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewJ/out/w6/onebox.solid", d.to_json()).unwrap();
    let mut d = Document::new();
    let a = d.add(ShapeKind::Box);
    let b = d.add(ShapeKind::Cylinder);
    d.rename_part_row(b, "Peg").unwrap();
    let i = d.combine(CombineMode::Intersect, &[a, b]).unwrap();
    d.rename_part_row(i, "Peg").unwrap();
    println!("W6H headings {:?}", d.part_headings());
    std::fs::write("/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewJ/out/w6/peg.solid", d.to_json()).unwrap();
}
