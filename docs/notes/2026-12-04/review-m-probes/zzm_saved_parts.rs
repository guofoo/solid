//! Review M (hole3): every saved part with a pattern or a Mirror and a Hole, built: each root's exact
//! volume, each row's state, and (on the branch) the copies left out. Throw-away; kept in the scratch folder.
use solid_engine::{Engine, MeshEngine};
use solid_model::Document;
use std::time::Duration;
#[test]
fn zzm_saved_parts() {
    let root = std::env::var("ZZM_ROOT").unwrap();
    let list = std::fs::read_to_string(std::env::var("ZZM_LIST").unwrap()).unwrap();
    for rel in list.lines().filter(|l| !l.is_empty()) {
        let text = std::fs::read_to_string(format!("{root}/{rel}")).unwrap();
        let doc = match Document::from_json(&text) { Ok(d) => d, Err(e) => { println!("PART {rel}: does not open: {e}"); continue } };
        let mut engine = MeshEngine::new();
        for r in doc.roots() {
            if !r.visible { continue; }
            let exact = doc.tagged_solid_of(r.id).map(|s| engine.build_within(&s, Duration::from_secs(120)));
            let vol = match &exact {
                Some(Ok(m)) => format!("{:.3}{}", m.volume, if m.exact { "" } else { " (approx)" }),
                Some(Err(e)) => format!("error: {}", e.message), None => "no solid".into() };
            //LEFTOUT let left: Vec<String> = match &exact { Some(Ok(m)) => m.left_out.iter().map(|c| c.reason.clone()).collect(), _ => vec![] };
            //LEFTOUT println!("LEFT {rel} | {} | {:?}", r.name, left);
            println!("PART {rel} | {} | {vol}", r.name);
            if let Some(h) = doc.build_history(r.id, &mut engine, &|| false) {
                let mut rows: Vec<_> = h.rows.iter().collect();
                rows.sort_by_key(|(id, _)| **id);
                for (id, row) in rows {
                    let name = doc.item(*id).map(|i| i.name.clone()).unwrap_or_default();
                    let state = if let Some(w) = row.waiting_for { format!("waiting for {w}") } else if let Some(why) = row.reason() { format!("failed: {why}") } else { "built".into() };
                    if name.contains("Hole") || name.contains("Pattern") || name.contains("Mirror") || state != "built" {
                        println!("ROW {rel} | {name} | {state}");
                    }
                }
            }
        }
    }
}
