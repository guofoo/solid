//! Review BQ corpus probe (private archive only). Every saved document in the tree, every item's body.
use solid_engine::{Engine, MeshEngine};
use solid_model::Document;
fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if p.is_dir() { if name != "target" && !name.starts_with('.') { walk(&p, out); } }
        else if name.ends_with(".solid") || name.ends_with(".solid.unchecked") { out.push(p); }
    }
}
#[test]
fn review_bq_corpus() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = vec![]; walk(&root, &mut files); files.sort();
    let mut e = MeshEngine::new();
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        let rel = f.strip_prefix(&root).unwrap().display().to_string();
        if !text.contains("\"loft\"") { continue; }
        let d = match Document::from_json(&text) { Ok(d) => d, Err(why) => { println!("CORPUS {rel}: does not open: {why}"); continue; } };
        for item in d.items() {
            let Some(s) = d.tagged_solid_of(item.id) else { continue };
            match e.build(&s) {
                Ok(m) => println!("CORPUS {rel} #{} {}: exact={} volume={:.6} reason={:?}", item.id, item.name, m.exact, m.volume, m.approximation_reason()),
                Err(x) => println!("CORPUS {rel} #{} {}: refused: {}", item.id, item.name, x.message),
            }
        }
    }
}
