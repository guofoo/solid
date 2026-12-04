//! Review K, delete6: every saved part, every row: its state and volume (triangles), for main and the branch.
use solid_engine::{Engine, MeshEngine};
use solid_model::Document;
use std::collections::HashSet;
use std::io::Write;
#[test]
fn zzk_d6_every_row() {
    let list = std::fs::read_to_string(std::env::var("D6_LIST").unwrap()).unwrap();
    let mut out = std::fs::File::create(std::env::var("D6_OUT").unwrap()).unwrap();
    for path in list.lines().filter(|l| !l.is_empty()) {
        let text = match std::fs::read_to_string(path) { Ok(t) => t, Err(_) => continue };
        let doc = match Document::from_json(&text) { Ok(d) => d, Err(e) => { writeln!(out, "{path}\tOPEN\t{e}").unwrap(); continue } };
        for item in doc.items() {
            let Some(recipe) = doc.history_recipe(item.id, false, &HashSet::new()) else { continue };
            let got = MeshEngine::new().build_within(&recipe, std::time::Duration::from_secs(60));
            let state = match got { Ok(m) => format!("ok {:.3}{}", m.volume, if m.exact { "" } else { "~" }), Err(e) => format!("ERR {}", e.message.chars().take(140).collect::<String>()) };
            writeln!(out, "{path}\t{} {}\t{state}", item.id, item.name).unwrap();
        }
    }
}
