use solid_engine::MeshEngine;
use solid_model::{Document, Kind};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

fn main() {
    let root = Path::new("/Users/edwardtan/git/solid-new/.worktrees/new/meshS");
    let out_dir = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1";
    let tsv = fs::read_to_string(format!("{out_dir}/tracked_chamfer_scan.tsv")).unwrap();
    let failed_files: Vec<(String, u64)> = tsv.lines().skip(1)
        .filter_map(|l| {
            let cols: Vec<&str> = l.split('\t').collect();
            if cols.get(4) == Some(&"failed") {
                Some((cols[0].to_string(), cols[1].parse().unwrap()))
            } else { None }
        }).collect();

    let mut eng = MeshEngine::new();
    let mut cache: HashMap<String, HashMap<u64, (String, String)>> = HashMap::new();
    let (mut h_exact, mut h_approx, mut h_failed) = (0, 0, 0);
    let mut approx_list = Vec::new();
    let mut failed_list = Vec::new();

    for (rel, item_id) in &failed_files {
        let content = fs::read_to_string(root.join(rel)).unwrap();
        let map = cache.entry(content.clone()).or_insert_with(|| {
            let doc = Document::from_json(&content).unwrap();
            let mut m = HashMap::new();
            for r in doc.roots() {
                if let Some(hb) = doc.build_history(r.id, &mut eng, &|| false) {
                    for (id, row) in hb.rows {
                        if let Some(it) = doc.item(id) {
                            if matches!(it.kind, Kind::Chamfer { .. }) {
                                if let Some(err) = &row.failure {
                                    m.insert(id, ("failed".into(), err.message.clone()));
                                } else if let Some(mesh) = &row.mesh {
                                    if mesh.exact {
                                        m.insert(id, ("exact".into(), format!("vol={:.6}", mesh.volume)));
                                    } else {
                                        let sv = mesh.shown_volume(0.);
                                        let why = mesh.approximation_reason().unwrap_or("none");
                                        m.insert(id, ("approx".into(), format!("vol={:.6} err={:.6} why={why}", sv.value, sv.error)));
                                    }
                                } else {
                                    m.insert(id, ("none".into(), "no mesh/err".into()));
                                }
                            }
                        }
                    }
                }
            }
            m
        });
        let (st, det) = map.get(item_id).cloned().unwrap_or(("missing".into(), "not in history".into()));
        match st.as_str() {
            "exact" => h_exact += 1,
            "approx" => { h_approx += 1; approx_list.push(format!("{rel} #{item_id}: {det}")); }
            _ => { h_failed += 1; failed_list.push(format!("{rel} #{item_id}: {st} {det}")); }
        }
    }
    println!("HISTORY_RECOVERY of 55 failed-in-solid_of: exact={h_exact} approx={h_approx} failed={h_failed}");
    println!("COMBINED TOTAL (249 rows): exact={} approx={} failed={} suppressed=1", 193 + h_exact, h_approx, h_failed);
    for a in &approx_list { println!("  HIST_APPROX: {a}"); }
    for f in &failed_list { println!("  HIST_FAILED: {f}"); }
}
