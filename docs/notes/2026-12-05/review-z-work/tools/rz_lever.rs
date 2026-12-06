//! Reviewer Z: the designer's lever (old lever-changed.solid), by the designer's steps, through
//! the document's own edits. Prints the display worker's final volumes; the hand figure is worked
//! in tools/lever_hand.py.
use solid_engine::{DisplayWorker, Job, Solid};
use solid_model::Document;
use std::sync::mpsc;
use std::time::{Duration, Instant};

fn final_volume(solid: Solid) -> Result<(f64, bool), String> {
    let (wake, events) = mpsc::channel();
    let worker = DisplayWorker::new(move || { let _ = wake.send(()); });
    worker.submit(Job { revision: 1, bodies: vec![(1, solid)] });
    let deadline = Instant::now() + Duration::from_secs(600);
    loop {
        while let Some((mut built, last)) = worker.poll() {
            if !last { continue; }
            return built.bodies.pop().unwrap().1.map(|m| (m.volume, m.exact)).map_err(|e| e.message);
        }
        if let Some(error) = worker.take_failure() { panic!("{error}"); }
        events.recv_timeout(deadline.saturating_duration_since(Instant::now())).expect("display worker");
    }
}

#[test]
fn rz_lever() {
    let old = std::fs::read_to_string(std::env::var("RZ_LEVER").unwrap()).unwrap();
    for r in [15., 16.5, 17.03, 17.125, 18.] {
        let mut doc = Document::from_json(&old).unwrap();
        let a = doc.sketch_set_dimension(1, 3, r);
        let b = doc.sketch_set_dimension(3, 4, 2. * r);
        let states: Vec<String> = doc.items().iter().map(|i| format!("{}", i.name)).collect();
        let _ = states;
        let cut = doc.tagged_solid_of(13).map(final_volume);
        let boss = doc.sketch_geometry(3).unwrap().points.iter().find(|p| p.0 == 4).unwrap().1;
        println!("LEVER r {r}: set {a:?} {b:?} boss centre ({:?},{:?}) cut1 {:?}", boss[0], boss[1], cut.as_ref().map(|r| r.as_ref().map(|v| format!("{:.6} exact {}", v.0, v.1))));
        let text = doc.to_json();
        for rr in [1., 2., 3., 4.] {
            // the designer picks the boss's foot again: the stored points scaled to the new boss
            let s = r / 18.;
            let from = "\"edges\": [[16.17089147221012, 4.0, -7.904661661120487], [4.9551925673995605, 4.0, 17.303983486143537]]";
            assert!(text.contains(from) || text.contains("\"radius\": 3.0"), "fillet text");
            let to = format!("\"edges\": [[{:?}, 4.0, {:?}], [{:?}, 4.0, {:?}]]", 16.17089147221012 * s, -7.904661661120487 * s, 4.9551925673995605 * s, 17.303983486143537 * s);
            let t = text.replacen(from, &to, 1).replacen("\"fillet\": {\"source\": 13, \"radius\": 3.0", &format!("\"fillet\": {{\"source\": 13, \"radius\": {rr:?}"), 1);
            let d = Document::from_json(&t).unwrap();
            let v = d.tagged_solid_of(14).map(final_volume);
            println!("LEVER r {r} R{rr}: fillet1 {:?}", v.as_ref().map(|r| r.as_ref().map(|v| format!("{:.6} exact {}", v.0, v.1))));
        }
    }
}
