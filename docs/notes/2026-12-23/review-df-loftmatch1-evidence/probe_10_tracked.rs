// Review DF probe for Item 10: Every tracked .solid part's roots on both trees
// (route, volume, area, steps, sentence). Deduplicates identical file texts, uses 4 threads.
use solid_engine::{rounded_within, shown_step, MeshEngine};
use solid_model::Document;
use std::collections::HashMap;
use std::io::Write;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[test]
fn df_item10_tracked_parts() {
    let out_path = std::env::var("DF_OUT").expect("DF_OUT env");
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let ls = Command::new("git")
        .args(["ls-files", "*.solid"])
        .current_dir(&root)
        .output()
        .expect("git ls-files");
    assert!(ls.status.success());
    let mut files: Vec<String> = String::from_utf8(ls.stdout)
        .unwrap()
        .lines()
        .map(|s| s.to_string())
        .collect();
    files.sort();

    // Group identical file texts so we evaluate each unique document once, then emit for all paths.
    let mut by_text: HashMap<String, Vec<String>> = HashMap::new();
    for rel in &files {
        let text = std::fs::read_to_string(root.join(rel)).unwrap();
        by_text.entry(text).or_default().push(rel.clone());
    }
    let mut unique: Vec<(String, Vec<String>)> = by_text.into_iter().collect();
    // Sort so files mentioning loft or shell come first
    unique.sort_by_key(|(text, paths)| {
        let lower = text.to_ascii_lowercase();
        let prio = if lower.contains("\"loft\"") {
            0
        } else if lower.contains("\"shell\"") {
            1
        } else {
            2
        };
        (prio, paths[0].clone())
    });

    let total_unique = unique.len();
    eprintln!(
        "DF_TRACKED total_files={} unique_texts={}",
        files.len(),
        total_unique
    );

    let items = Arc::new(unique);
    let next_idx = Arc::new(AtomicUsize::new(0));
    let results: Arc<Mutex<Vec<(String, String)>>> = Arc::new(Mutex::new(Vec::new()));
    let filter_mode = std::env::var("DF_TRACKED_FILTER").unwrap_or_default();

    std::thread::scope(|s| {
        for _ in 0..4 {
            let items = Arc::clone(&items);
            let next_idx = Arc::clone(&next_idx);
            let results = Arc::clone(&results);
            let filter_mode = filter_mode.clone();
            s.spawn(move || {
                let mut engine = MeshEngine::new();
                loop {
                    let i = next_idx.fetch_add(1, Ordering::Relaxed);
                    if i >= items.len() {
                        break;
                    }
                    if i % 200 == 0 {
                        eprintln!("DF_TRACKED progress {i}/{}", items.len());
                    }
                    let (ref text, ref paths) = items[i];
                    if filter_mode == "loft_shell" {
                        let lower = text.to_ascii_lowercase();
                        if !lower.contains("\"loft\"") && !lower.contains("\"shell\"") {
                            continue;
                        }
                    }
                    let mut rows_for_doc = Vec::new();
                    match Document::from_json(text) {
                        Err(e) => {
                            rows_for_doc.push(format!("0\tOPEN_ERR\t0\t0\t0\t0\t0\t0\t{}", e.replace('\t', " ").replace('\n', " ")));
                        }
                        Ok(doc) => {
                            for root_item in doc.roots() {
                                let root_id = root_item.id;
                                let miss = doc.sketch_miss(root_id);
                                match doc.tagged_solid_of(root_id) {
                                    None => {
                                        rows_for_doc.push(format!("{root_id}\tNO_SOLID\t0\t0\t0\t0\t0\t0\t"));
                                    }
                                    Some(solid) => {
                                        match engine.build_within(&solid, Duration::from_secs(120)) {
                                            Err(e) => {
                                                rows_for_doc.push(format!(
                                                    "{root_id}\tERR\t0\t0\t0\t0\t0\t0\t{}",
                                                    e.message.replace('\t', " ").replace('\n', " ")
                                                ));
                                            }
                                            Ok(m) => {
                                                let sv = m.shown_volume(miss);
                                                let sa = m.shown_area(miss);
                                                let vw = rounded_within(sv.value, sv.error);
                                                let vs = shown_step(sv.error);
                                                let aw = rounded_within(sa.value, sa.error);
                                                let as_ = shown_step(sa.error);
                                                let route = if m.exact { "exact" } else { "about" };
                                                let reason = m
                                                    .approximation_reason()
                                                    .map(|r| r.replace('\t', " ").replace('\n', " "))
                                                    .unwrap_or_default();
                                                rows_for_doc.push(format!(
                                                    "{root_id}\t{route}\t{:.9}\t{:.9}\t{:.9}\t{:.9}\t{:.9}\t{:.9}\t{reason}",
                                                    m.volume, vw, vs, m.area, aw, as_
                                                ));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    let mut out = results.lock().unwrap();
                    for p in paths {
                        for r in &rows_for_doc {
                            out.push((p.clone(), format!("{p}\t{r}")));
                        }
                    }
                }
            });
        }
    });

    let mut out = results.lock().unwrap();
    out.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    let mut f = std::fs::File::create(&out_path).unwrap();
    writeln!(f, "file\troot\troute\tvol\tvw\tvs\tarea\taw\tas\tsentence").unwrap();
    for (_, line) in out.iter() {
        writeln!(f, "{line}").unwrap();
    }
}
