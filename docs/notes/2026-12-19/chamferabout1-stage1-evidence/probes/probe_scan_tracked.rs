use solid_engine::{Engine, MeshEngine};
use solid_model::{Document, Kind};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::Path;

fn main() {
    let root = Path::new("/Users/edwardtan/git/solid-new/.worktrees/new/meshS");
    let out_dir = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1";
    let list = fs::read_to_string(format!("{out_dir}/tracked_chamfer_files.txt")).unwrap();
    let files: Vec<&str> = list.lines().filter(|l| !l.trim().is_empty()).collect();

    let mut eng = MeshEngine::new();
    let mut cache: HashMap<String, Vec<(u64, String, bool, String, String)>> = HashMap::new();
    let mut out = fs::File::create(format!("{out_dir}/tracked_chamfer_scan.tsv")).unwrap();
    writeln!(out, "file\titem_id\titem_name\tsuppressed\tstatus\tdetail").unwrap();

    let mut total_rows = 0usize;
    let mut n_exact = 0usize;
    let mut n_approx = 0usize;
    let mut n_failed = 0usize;
    let mut n_suppressed = 0usize;
    let mut approx_rows = Vec::new();
    let mut failed_rows = Vec::new();

    for rel in &files {
        let content = fs::read_to_string(root.join(rel)).unwrap();
        let rows = cache.entry(content.clone()).or_insert_with(|| {
            let doc = Document::from_json(&content).unwrap_or_else(|e| panic!("parse {rel}: {e}"));
            let mut res = Vec::new();
            for item in doc.items() {
                if !matches!(item.kind, Kind::Chamfer { .. }) {
                    continue;
                }
                if item.suppressed {
                    res.push((item.id, item.name.clone(), true, "suppressed".into(), "suppressed".into()));
                    continue;
                }
                let solid = doc.solid_of(item.id);
                match solid {
                    None => res.push((item.id, item.name.clone(), false, "no_solid".into(), "solid_of returned None".into())),
                    Some(s) => match eng.build(&s) {
                        Ok(m) if m.exact => res.push((item.id, item.name.clone(), false, "exact".into(), format!("vol={:.6}", m.volume))),
                        Ok(m) => {
                            let sv = m.shown_volume(0.);
                            let why = m.approximation_reason().unwrap_or("none");
                            res.push((item.id, item.name.clone(), false, "approx".into(), format!("vol={:.6} err={:.6} why={why}", sv.value, sv.error)));
                        }
                        Err(e) => res.push((item.id, item.name.clone(), false, "failed".into(), e.message)),
                    },
                }
            }
            res
        }).clone();

        for (id, name, sup, status, detail) in rows {
            total_rows += 1;
            match status.as_str() {
                "exact" => n_exact += 1,
                "approx" => { n_approx += 1; approx_rows.push(format!("{rel} #{id} {name}: {detail}")); }
                "failed" => { n_failed += 1; failed_rows.push(format!("{rel} #{id} {name}: {detail}")); }
                "suppressed" => n_suppressed += 1,
                _ => {}
            }
            writeln!(out, "{rel}\t{id}\t{name}\t{sup}\t{status}\t{detail}").unwrap();
        }
    }

    println!("TRACKED_SCAN files={} unique={} total_rows={} exact={} approx={} failed={} suppressed={}",
        files.len(), cache.len(), total_rows, n_exact, n_approx, n_failed, n_suppressed);
    for a in &approx_rows {
        println!("  APPROX: {a}");
    }
    for f in &failed_rows {
        println!("  FAILED: {f}");
    }
}
