use solid_engine::{Engine, Mesh, MeshEngine, Solid};
use solid_model::{Document, Kind};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

fn mesh_bounds(mesh: &Mesh) -> [[f64; 3]; 2] {
    let mut mn = [f64::INFINITY; 3];
    let mut mx = [f64::NEG_INFINITY; 3];
    for (_, tri) in mesh.face_triangles() {
        for p in tri {
            for k in 0..3 {
                mn[k] = mn[k].min(p[k]);
                mx[k] = mx[k].max(p[k]);
            }
        }
    }
    [mn, mx]
}

fn is_closed_mesh(mesh: &Mesh) -> bool {
    let tris: Vec<[[f64; 3]; 3]> = mesh.face_triangles().map(|(_, t)| t).collect();
    if tris.is_empty() {
        return false;
    }
    // 1) Exact bit-level vertex pairing (matching shell/closure.rs first pass)
    let mut exact_edges: HashMap<([u64; 3], [u64; 3]), i32> = HashMap::new();
    let bit_key = |p: [f64; 3]| p.map(|x| if x == 0. { 0u64 } else { x.to_bits() });
    let mut kept = 0usize;
    for [a, b, c] in &tris {
        let ka = bit_key(*a);
        let kb = bit_key(*b);
        let kc = bit_key(*c);
        if ka == kb || kb == kc || kc == ka {
            continue;
        }
        kept += 1;
        for (u, v) in [(ka, kb), (kb, kc), (kc, ka)] {
            let (k, s) = if u < v { ((u, v), 1) } else { ((v, u), -1) };
            *exact_edges.entry(k).or_insert(0) += s;
        }
    }
    if kept == 0 {
        return false;
    }
    if exact_edges.values().all(|&v| v == 0) {
        return true;
    }
    // 2) Body-local quantized pairing at 5e-9 * span (matching shell/closure.rs reach)
    let [mn, mx] = mesh_bounds(mesh);
    let span = (mx[0] - mn[0])
        .max(mx[1] - mn[1])
        .max(mx[2] - mn[2])
        .max(1e-9);
    let pitch = 5e-9 * span;
    let q_key = |p: [f64; 3]| {
        [
            ((p[0] - mn[0]) / pitch).round() as i64,
            ((p[1] - mn[1]) / pitch).round() as i64,
            ((p[2] - mn[2]) / pitch).round() as i64,
        ]
    };
    let mut q_edges: HashMap<([i64; 3], [i64; 3]), i32> = HashMap::new();
    for [a, b, c] in &tris {
        let ka = q_key(*a);
        let kb = q_key(*b);
        let kc = q_key(*c);
        if ka == kb || kb == kc || kc == ka {
            continue;
        }
        for (u, v) in [(ka, kb), (kb, kc), (kc, ka)] {
            let (k, s) = if u < v { ((u, v), 1) } else { ((v, u), -1) };
            *q_edges.entry(k).or_insert(0) += s;
        }
    }
    q_edges.values().all(|&v| v == 0)
}

fn collect_finish_stocks<'a>(solid: &'a Solid, out: &mut Vec<&'a Solid>) {
    match solid {
        Solid::Fillet { solid: s, .. } | Solid::Chamfer { solid: s, .. } => {
            out.push(s);
            collect_finish_stocks(s, out);
        }
        Solid::Tagged { solid: s, .. }
        | Solid::Placed { solid: s, .. }
        | Solid::Pattern { solid: s, .. }
        | Solid::DeferredRepeat { solid: s, .. }
        | Solid::Shell { solid: s, .. }
        | Solid::Hole { solid: s, .. }
        | Solid::Holes { solid: s, .. }
        | Solid::HoleToNext(s)
        | Solid::Mirror { solid: s, .. }
        | Solid::Rib { solid: s, .. } => collect_finish_stocks(s, out),
        Solid::SketchHoles(sh) => collect_finish_stocks(&sh.stock, out),
        Solid::RadialHole(rh) => collect_finish_stocks(&rh.stock, out),
        Solid::ExtrudeUntil { stock, tool, .. } => {
            collect_finish_stocks(stock, out);
            collect_finish_stocks(tool, out);
        }
        Solid::Boolean { a, tools, .. } => {
            collect_finish_stocks(a, out);
            for t in tools {
                collect_finish_stocks(t, out);
            }
        }
        _ => {}
    }
}

fn bounds_misses_origin(bounds: [[f64; 3]; 2]) -> bool {
    let [mn, mx] = bounds;
    (0..3).any(|k| mn[k] > 0. || mx[k] < 0.)
}

#[derive(Clone)]
struct BodyRow {
    body_id: u64,
    body_name: String,
    has_finish: bool,
    has_off_origin_finish: bool,
    status: String,
    closed: String,
    volume: String,
    area: String,
    sentence: String,
}

fn eval_doc(content: &str, eng: &mut MeshEngine, tagged: bool) -> Vec<BodyRow> {
    let doc = match Document::from_json(content) {
        Ok(d) => d,
        Err(e) => {
            return vec![BodyRow {
                body_id: 0,
                body_name: "-".into(),
                has_finish: false,
                has_off_origin_finish: false,
                status: "open_err".into(),
                closed: "NA".into(),
                volume: "NA".into(),
                area: "NA".into(),
                sentence: e.replace(['\t', '\n', '\r'], " "),
            }];
        }
    };
    let doc_has_finish = doc.items().iter().any(|it| {
        !it.suppressed && matches!(it.kind, Kind::Fillet { .. } | Kind::Chamfer { .. })
    });
    let roots: Vec<_> = doc.roots().into_iter().filter(|it| it.is_body()).collect();
    if roots.is_empty() {
        return vec![BodyRow {
            body_id: 0,
            body_name: "-".into(),
            has_finish: doc_has_finish,
            has_off_origin_finish: false,
            status: "no_body".into(),
            closed: "NA".into(),
            volume: "NA".into(),
            area: "NA".into(),
            sentence: "".into(),
        }];
    }
    let mut out = Vec::with_capacity(roots.len());
    for root in roots {
        let Some(solid) = (if tagged {
            doc.tagged_solid_of(root.id)
        } else {
            doc.solid_of(root.id)
        }) else {
            out.push(BodyRow {
                body_id: root.id,
                body_name: root.name.replace(['\t', '\n', '\r'], " "),
                has_finish: doc_has_finish,
                has_off_origin_finish: false,
                status: "no_solid".into(),
                closed: "NA".into(),
                volume: "NA".into(),
                area: "NA".into(),
                sentence: "no solid".into(),
            });
            continue;
        };
        let mut finish_stocks = Vec::new();
        collect_finish_stocks(&solid, &mut finish_stocks);
        let has_finish = !finish_stocks.is_empty();
        let mut has_off_origin = false;
        for st in &finish_stocks {
            if let Ok(sm) = eng.build(st) {
                if bounds_misses_origin(mesh_bounds(&sm)) {
                    has_off_origin = true;
                    break;
                }
            }
        }
        match eng.build(&solid) {
            Ok(mesh) => {
                let closed = is_closed_mesh(&mesh);
                let sentence = mesh
                    .approximation_reason()
                    .unwrap_or("")
                    .replace(['\t', '\n', '\r'], " ");
                out.push(BodyRow {
                    body_id: root.id,
                    body_name: root.name.replace(['\t', '\n', '\r'], " "),
                    has_finish,
                    has_off_origin_finish: has_off_origin,
                    status: "shown".into(),
                    closed: if closed { "closed" } else { "open" }.into(),
                    volume: format!("{}", mesh.volume),
                    area: format!("{}", mesh.area),
                    sentence,
                });
            }
            Err(e) => {
                out.push(BodyRow {
                    body_id: root.id,
                    body_name: root.name.replace(['\t', '\n', '\r'], " "),
                    has_finish,
                    has_off_origin_finish: has_off_origin,
                    status: "refused".into(),
                    closed: "NA".into(),
                    volume: "NA".into(),
                    area: "NA".into(),
                    sentence: e.message.replace(['\t', '\n', '\r'], " "),
                });
            }
        }
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let tag = args.get(1).map(|s| s.as_str()).unwrap_or("head");
    let out_path = args.get(2).cloned().unwrap_or_else(|| {
        format!("/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4b/tracked_{tag}.tsv")
    });
    let tagged = args.get(3).map(|s| s.as_str()).unwrap_or("tagged") == "tagged";
    let root = Path::new("/Users/edwardtan/git/solid-new/.worktrees/new/meshS");
    let list_path = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4b/tracked_parts.txt";
    let files: Vec<String> = fs::read_to_string(list_path)
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().to_string())
        .collect();

    let mut unique: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut file_contents: Vec<(String, String)> = Vec::with_capacity(files.len());
    for rel in &files {
        let content = fs::read_to_string(root.join(rel)).unwrap();
        if seen.insert(content.clone()) {
            unique.push(content.clone());
        }
        file_contents.push((rel.clone(), content));
    }

    let next_idx = AtomicUsize::new(0);
    let results: Vec<Mutex<Option<Vec<BodyRow>>>> = (0..unique.len()).map(|_| Mutex::new(None)).collect();
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                let mut eng = MeshEngine::mesh_only();
                loop {
                    let i = next_idx.fetch_add(1, Ordering::Relaxed);
                    if i >= unique.len() {
                        break;
                    }
                    let rows = eval_doc(&unique[i], &mut eng, tagged);
                    *results[i].lock().unwrap() = Some(rows);
                }
            });
        }
    });

    let mut cache: HashMap<String, Vec<BodyRow>> = HashMap::with_capacity(unique.len());
    for (i, content) in unique.into_iter().enumerate() {
        cache.insert(content, results[i].lock().unwrap().take().unwrap());
    }

    let mut f = File::create(&out_path).unwrap();
    writeln!(
        f,
        "file\tbody_id\tbody_name\thas_finish\thas_off_origin_finish\tstatus\tclosed\tvolume\tarea\tsentence"
    )
    .unwrap();
    let (mut total_rows, mut shown, mut refused, mut open_cnt, mut other_st) = (0usize, 0usize, 0usize, 0usize, 0usize);
    for (rel, content) in &file_contents {
        for r in &cache[content] {
            total_rows += 1;
            match r.status.as_str() {
                "shown" => {
                    shown += 1;
                    if r.closed == "open" {
                        open_cnt += 1;
                    }
                }
                "refused" => refused += 1,
                _ => other_st += 1,
            }
            writeln!(
                f,
                "{rel}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                r.body_id,
                r.body_name,
                r.has_finish,
                r.has_off_origin_finish,
                r.status,
                r.closed,
                r.volume,
                r.area,
                r.sentence
            )
            .unwrap();
        }
    }
    println!(
        "DONE[{tag}] files={} unique={} rows={} shown={} (open={}) refused={} other={} -> {out_path}",
        files.len(),
        cache.len(),
        total_rows,
        shown,
        open_cnt,
        refused,
        other_st
    );
}
