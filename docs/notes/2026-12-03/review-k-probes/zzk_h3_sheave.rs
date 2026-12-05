use solid_engine::{Engine, MeshEngine};
use solid_model::Document;
#[test]
fn zzk_h3_sheave() {
    let mut d = Document::from_json(include_str!("../../../docs/notes/2026-12-03/by-hand-8/parts/sheave-built.solid")).unwrap();
    let axis = d.cylinder_hole_name(14).cloned().unwrap();
    let r0 = d.roots().into_iter().filter(|r| r.is_body()).map(|r| r.id).next().unwrap();
    let before = MeshEngine::new().build_within(&d.solid_of(r0).unwrap(), std::time::Duration::from_secs(300)).unwrap();
    let p = d.pattern_about_pick(14, 360., 4, axis).unwrap();
    let last = d.items().iter().map(|i| i.id).max().unwrap();
    println!("SH pattern id {p}, last row {last}, rows {:?}", d.items().iter().map(|i| (i.id, i.name.clone())).collect::<Vec<_>>());
    let root = d.roots().into_iter().filter(|r| r.is_body()).map(|r| r.id).next().unwrap();
    match MeshEngine::new().build_within(&d.solid_of(root).unwrap(), std::time::Duration::from_secs(300)) {
        Ok(m) => println!("SH before the pattern {:.4}; with it {:.4} (exact {}); removed {:.4}; left out {:?}", before.volume, m.volume, m.exact, before.volume - m.volume, m.left_out.iter().map(|c| format!("{} of {}: {}", c.slot, c.of, c.reason)).collect::<Vec<_>>()),
        Err(e) => println!("SH fails {}", e.message),
    }
    std::fs::write("/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/reviewJ/out/h3w/sheave-pattern.solid", d.to_json()).unwrap();
}
