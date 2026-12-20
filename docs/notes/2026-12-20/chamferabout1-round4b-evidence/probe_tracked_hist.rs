use solid_engine::MeshEngine;
use solid_model::Document;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

#[derive(Clone)]
struct HRow {
    root_id: u64,
    item_id: u64,
    status: String,
    vol: String,
    area: String,
    msg: String,
}

fn eval_doc(content: &str, eng: &mut MeshEngine) -> Vec<HRow> {
    let Ok(doc) = Document::from_json(content) else {
        return vec![];
    };
    let mut out = Vec::new();
    for root in doc.roots().into_iter().filter(|it| it.is_body()) {
        if let Some(hb) = doc.build_history(root.id, eng, &|| false) {
            let sorted: BTreeMap<_, _> = hb.rows.into_iter().collect();
            for (id, row) in sorted {
                if let Some(err) = row.failure {
                    out.push(HRow {
                        root_id: root.id,
                        item_id: id,
                        status: "refused".into(),
                        vol: "NA".into(),
                        area: "NA".into(),
                        msg: err.message.replace(['\t', '\n', '\r'], " "),
                    });
                } else if let Some(m) = row.mesh {
                    out.push(HRow {
                        root_id: root.id,
                        item_id: id,
                        status: "shown".into(),
                        vol: format!("{}", m.volume),
                        area: format!("{}", m.area),
                        msg: m.approximation_reason().unwrap_or("").replace(['\t', '\n', '\r'], " "),
                    });
                }
            }
        }
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let tag = &args[1];
    let out_path = &args[2];
    let root = Path::new("/Users/edwardtan/git/solid-new/.worktrees/new/meshS");
    let list_path = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4b/tracked_parts.txt";
    let files: Vec<String> = fs::read_to_string(list_path)
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().to_string())
        .collect();

    let mut unique = Vec::new();
    let mut seen = HashSet::new();
    let mut file_contents = Vec::with_capacity(files.len());
    for rel in &files {
        let content = fs::read_to_string(root.join(rel)).unwrap();
        if seen.insert(content.clone()) {
            unique.push(content.clone());
        }
        file_contents.push((rel.clone(), content));
    }

    let next_idx = AtomicUsize::new(0);
    let results: Vec<Mutex<Option<Vec<HRow>>>> = (0..unique.len()).map(|_| Mutex::new(None)).collect();
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                let mut eng = MeshEngine::mesh_only();
                loop {
                    let i = next_idx.fetch_add(1, Ordering::Relaxed);
                    if i >= unique.len() {
                        break;
                    }
                    let rows = eval_doc(&unique[i], &mut eng);
                    *results[i].lock().unwrap() = Some(rows);
                }
            });
        }
    });

    let mut cache: HashMap<String, Vec<HRow>> = HashMap::with_capacity(unique.len());
    for (i, content) in unique.into_iter().enumerate() {
        cache.insert(content, results[i].lock().unwrap().take().unwrap());
    }

    let mut f = File::create(out_path).unwrap();
    writeln!(f, "file\troot_id\titem_id\tstatus\tvol\tarea\tmsg").unwrap();
    let mut total = 0usize;
    for (rel, content) in &file_contents {
        for r in &cache[content] {
            total += 1;
            writeln!(f, "{rel}\t{}\t{}\t{}\t{}\t{}\t{}", r.root_id, r.item_id, r.status, r.vol, r.area, r.msg).unwrap();
        }
    }
    println!("HIST[{tag}] rows={total} -> {out_path}");
}
