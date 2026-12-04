//! Review L, digits4: has anything moved? Run on main and on the branch; diff the output.
use solid_engine::{Engine, MeshEngine, Mesh};
use solid_model::Document;
use std::time::Duration;

fn r(x: f64) -> String { format!("{:.6}", (x * 1e6).round() / 1e6 + 0.) }
fn p(v: [f64; 3]) -> String { format!("({},{},{})", r(v[0]), r(v[1]), r(v[2])) }

fn digest(m: &Mesh) -> Vec<String> {
    let mut out = vec![format!("exact={} volume={} bounds={:?}", m.exact, r(m.volume), m.exact_bounds.map(|b| [p(b[0]), p(b[1])]))];
    let mut faces: Vec<String> = m.face_info.iter().zip(&m.face_names).map(|(f, n)| format!("F {} {} n={} name={:?}", r(f.area), p(f.middle), f.normal.map_or("-".into(), p), n.as_ref().map(|n| (&n.description, format!("{:?}", n.faces))))).collect();
    faces.sort();
    let mut edges: Vec<String> = m.edge_info.iter().zip(&m.edge_names).map(|(e, n)| format!("E {} {} name={:?}", r(e.length), p(e.middle), n.as_ref().map(|n| (&n.description, format!("{:?}|{:?}", n.faces, n.ends))))).collect();
    edges.sort();
    out.extend(faces);
    out.extend(edges);
    out
}

#[test]
fn l_what_each_saved_part_builds() {
    let list = std::env::var("L_LIST").expect("L_LIST");
    let secs: u64 = std::env::var("L_SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(120);
    for file in std::fs::read_to_string(list).unwrap().lines().filter(|l| !l.is_empty()) {
        let text = std::fs::read_to_string(file).unwrap();
        let doc = match Document::open(std::path::Path::new(file)) { Ok(d) => d, Err(e) => { println!("FILE {file}: open failed {e:?}"); continue; } };
        println!("FILE {file}: same bytes={} modified={}", doc.to_json() == text, doc.is_modified());
        for root in doc.roots().into_iter().filter(|r| r.is_body()) {
            let Some(solid) = doc.tagged_solid_of(root.id) else { println!("ROOT {} no solid", root.name); continue };
            match MeshEngine::new().build_within(&solid, Duration::from_secs(secs)) {
                Ok(m) => { println!("ROOT {} #{}", root.name, root.id); for l in digest(&m) { println!("  {l}"); } }
                Err(e) => println!("ROOT {} #{}: error {}", root.name, root.id, e.message),
            }
            let h = doc.build_history(root.id, &mut MeshEngine::new(), &|| false);
            match h {
                Some(h) => { let mut f: Vec<String> = h.rows.iter().filter(|(_, r)| r.failure.is_some() || r.waiting_for.is_some()).map(|(id, r)| format!("{id}:{:?}", r.failure.as_ref().map(|e| e.message.clone()))).collect(); f.sort(); println!("  HISTORY failing={f:?}"); }
                None => println!("  HISTORY none"),
            }
        }
    }
}
