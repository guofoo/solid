//! Item 6 probe: Every tracked .solid part's body roots on main and Trial S:
//! route (exact/approx), raw volume bits, written volume, and approximation/error sentence.
//! Runs on at most 4 worker threads, MeshEngine::build_within(120s).
use solid_engine::MeshEngine;
use solid_model::Document;
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Mutex,
    },
    time::Duration,
};

const CPU: Duration = Duration::from_secs(120);
const THREADS: usize = 4;

fn main() {
    let list_path = std::env::args().nth(1).expect("pass list file");
    let root_dir = PathBuf::from(std::env::args().nth(2).expect("pass repo root"));
    let files: Vec<String> = std::fs::read_to_string(&list_path)
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_owned)
        .collect();
    let total = files.len();
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<(usize, Vec<String>)>> = Mutex::new(Vec::with_capacity(total));

    std::thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| {
                let mut eng = MeshEngine::new();
                loop {
                    let idx = next.fetch_add(1, Ordering::Relaxed);
                    if idx >= total {
                        break;
                    }
                    let rel = &files[idx];
                    let full = root_dir.join(rel);
                    let mut rows = Vec::new();
                    match std::fs::read_to_string(&full)
                        .map_err(|e| e.to_string())
                        .and_then(|txt| Document::from_json(&txt).map_err(|e| e.to_string()))
                    {
                        Err(e) => {
                            rows.push(format!("{rel}\t-\tOPEN_ERR\t-\t-\t{}", e.replace('\n', " ")));
                        }
                        Ok(doc) => {
                            let bodies: Vec<_> = doc.roots().into_iter().filter(|it| it.is_body()).collect();
                            for item in bodies {
                                let Some(solid) = doc.tagged_solid_of(item.id) else {
                                    rows.push(format!("{rel}\t{}\tNO_SOLID\t-\t-\t-", item.id));
                                    continue;
                                };
                                match eng.build_within(&solid, CPU) {
                                    Ok(m) => {
                                        let route = if m.exact { "exact" } else { "approx" };
                                        let raw_bits = format!("{:016x}", m.volume.to_bits());
                                        let written = format!("{}", m.shown_volume(0.).shown());
                                        let sent = m
                                            .approximation_reason()
                                            .unwrap_or("")
                                            .replace('\t', " ")
                                            .replace('\n', " ");
                                        rows.push(format!(
                                            "{rel}\t{}\t{route}\t{raw_bits}\t{written}\t{sent}",
                                            item.id
                                        ));
                                    }
                                    Err(e) => {
                                        let msg = e.message.replace('\t', " ").replace('\n', " ");
                                        rows.push(format!("{rel}\t{}\tFAIL\t-\t-\t{msg}", item.id));
                                    }
                                }
                            }
                        }
                    }
                    results.lock().unwrap().push((idx, rows));
                    if (idx + 1) % 200 == 0 || idx + 1 == total {
                        eprintln!("  tracked {}/{total}", idx + 1);
                    }
                }
            });
        }
    });

    let mut out = results.into_inner().unwrap();
    out.sort_by_key(|(idx, _)| *idx);
    println!("file\troot_id\troute\traw_vol_bits\twritten_vol\tsentence");
    for (_, rows) in out {
        for r in rows {
            println!("{r}");
        }
    }
}
