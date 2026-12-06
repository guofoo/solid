//! Reviewer Z: the pillow's sharp edges, listed.
use solid_engine::{DisplayWorker, Job};
use solid_model::Document;
use std::sync::mpsc;
use std::time::{Duration, Instant};
#[test]
fn rz_edges() {
  let item = std::env::var("RZ_ITEM").unwrap_or("Chamfer 1".into());
  for file in std::env::var("RZ_FILE").unwrap().split(',') {
    let text = std::fs::read_to_string(file).unwrap();
    let doc = Document::from_json(&text).unwrap();
    let id = doc.items().iter().find(|i| i.name == item).unwrap().id;
    println!("FILE {file}");
    let (wake, events) = mpsc::channel();
    let worker = DisplayWorker::new(move || { let _ = wake.send(()); });
    worker.submit(Job { revision: 1, bodies: vec![(id, doc.tagged_solid_of(id).unwrap())] });
    let deadline = Instant::now() + Duration::from_secs(600);
    'outer: loop {
        while let Some((built, last)) = worker.poll() {
            if !last { continue; }
            let mesh = match built.bodies[0].1.as_ref() { Ok(m) => m, Err(e) => { println!("REFUSED {}", e.message); break 'outer; } };
            println!("exact {} volume {:.6} faces {} edges {}", mesh.exact, mesh.volume, mesh.face_info.len(), mesh.edge_info.len());
            let mut e: Vec<String> = mesh.edge_info.iter().map(|e| format!("EDGE {:.4} closed {} mid ({:.3}, {:.3}, {:.3})", e.length, e.closed, e.middle[0], e.middle[1], e.middle[2])).collect();
            e.sort();
            if std::env::var_os("RZ_LIST_EDGES").is_some() { for l in e { println!("{l}"); } }
            break 'outer;
        }
        if false { break; }
        events.recv_timeout(deadline.saturating_duration_since(Instant::now())).expect("worker");
    }
  }
}
