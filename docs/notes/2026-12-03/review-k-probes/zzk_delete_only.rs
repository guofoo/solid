//! Review K: "Delete ... only" walked over parts other than the plate.
use solid_engine::MeshEngine;
use solid_model::{Document, ItemId};
use std::collections::HashSet;

fn walk(label: &str, text: &str) {
    let original = Document::from_json(text).unwrap();
    let mut offered = 0;
    for id in original.tree_order() {
        let plan = original.delete_plan(&[id], &HashSet::new()).unwrap();
        let Some(alone) = plan.alone_label().map(str::to_string) else { continue };
        offered += 1;
        let mut d = Document::from_json(text).unwrap();
        let before = d.to_json();
        let r = d.delete_rows(&[id], &HashSet::new());
        let mut problems = vec![];
        let mut summary = vec![];
        for root in d.roots().into_iter().filter(|r| r.is_body()).map(|r| r.id).collect::<Vec<ItemId>>() {
            let h = d.build_history(root, &mut MeshEngine::new(), &|| false).unwrap();
            let body = h.rows.get(&root).and_then(|r| r.mesh.as_ref()).map(|m| format!("{:.3}", m.volume));
            let failed: Vec<_> = h.rows.iter().filter(|(_, r)| r.failure.is_some() && r.waiting_for.is_none()).map(|(k, _)| d.item(*k).map(|i| i.name.clone()).unwrap_or_default()).collect();
            let waiting: Vec<_> = h.rows.iter().filter_map(|(k, r)| r.waiting_for.map(|c| (*k, c))).collect();
            for (k, c) in &waiting {
                let ok = h.rows.get(c).is_some_and(|r| r.failure.is_some() && r.waiting_for.is_none());
                if !ok { problems.push(format!("{} waits for {} which did not fail on its own", d.item(*k).unwrap().name, d.item(*c).map(|i| i.name.clone()).unwrap_or("?".into()))); }
            }
            let any_built = h.rows.values().any(|r| r.mesh.is_some());
            if body.is_none() && any_built { problems.push(format!("root {} has no body though rows of it build", d.item(root).unwrap().name)); }
            summary.push(format!("{}: body {:?} failed {:?} waiting {}", d.item(root).unwrap().name, body, failed, waiting.len()));
        }
        let saved = d.to_json();
        let reopened = Document::from_json(&saved).map(|x| x.to_json() == saved).unwrap_or(false);
        let undone = d.undo() && d.to_json() == before;
        println!("ONLY {label} [{alone}] {:?}: {}; reopen same {reopened}; undo same {undone}; PROBLEMS {:?}", r.map(|x| x.1), summary.join(" | "), problems);
    }
    println!("ONLY {label}: {offered} rows offered 'only'");
}

#[test]
fn zzk_delete_only_elsewhere() {
    walk("bracket", include_str!("../../../docs/notes/2026-12-03/by-hand-7/bracket.solid"));
    walk("clevis", include_str!("../../../docs/notes/2026-12-03/by-hand-6/clevis-v1.solid"));
    walk("tray", include_str!("../../../docs/notes/2026-12-03/by-hand-7/tray-v1.solid"));
    walk("hub", include_str!("../../../docs/notes/2026-12-03/by-hand-6/hub.solid"));
}
