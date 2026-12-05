//! Reviewer U: the kernel's smallest case, saved as parts, and a bisection of the boss radius.
use solid_engine::{DisplayWorker, Job, Mesh, Solid};
use solid_model::Document;
use std::{sync::{Arc, mpsc}, time::{Duration, Instant}};
const BUILT: &str = include_str!("../../../docs/notes/2026-12-04/by-hand-9/parts/lever-built.solid");
const WAIT: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
fn final_body(solid: Solid) -> Result<Arc<Mesh>, String> {
    let (wake, events) = mpsc::channel();
    let worker = DisplayWorker::new(move || { let _ = wake.send(()); });
    worker.submit(Job { revision: 1, bodies: vec![(6, solid)] });
    let deadline = Instant::now() + WAIT;
    loop {
        while let Some((mut built, last)) = worker.poll() {
            if !last { continue; }
            return built.bodies.pop().unwrap().1.map_err(|e| e.message);
        }
        if let Some(error) = worker.take_failure() { panic!("{error}"); }
        events.recv_timeout(deadline.saturating_duration_since(Instant::now())).expect("waiting for the final body");
    }
}
fn case(r: f64) -> (String, Solid) {
    let mut d = Document::from_json(BUILT).unwrap();
    d.sketch_set_dimension(1, 18, 100.).unwrap(); d.sketch_set_dimension(1, 3, r).unwrap();
    d.sketch_set_dimension(3, 4, 2. * r).unwrap(); assert!(d.set_extrude(2, 8., true));
    let a = 0.5 * ((r - 10.) / 100.).acos();
    let p = [r * a.cos(), 4., r * a.sin()];
    // Keep Sketch 1, Extrude 1, Sketch 2, Extrude 2, Union 1; add one R3 fillet with one positional pick.
    let json = d.to_json();
    let start = json.find("    {\n      \"id\": 6,").unwrap();
    let mut out = json[..start].trim_end().trim_end_matches(',').to_string();
    out.push_str(&format!(",\n    {{\n      \"id\": 6,\n      \"name\": \"Fillet 1\",\n      \"fillet\": {{\"source\": 5, \"radius\": 3.0, \"edges\": [[{}, {}, {}]]}},\n      \"suppressed\": false,\n      \"position\": [0.0, 0.0, 0.0],\n      \"rotation\": [0.0, 0.0, 0.0],\n      \"color\": [204, 176, 136],\n      \"visible\": true\n    }}\n  ]\n}}\n", p[0], p[1], p[2]));
    let out = out.replace("\"next_id\": 15", "\"next_id\": 7");
    let doc = Document::from_json(&out).expect("the reduced document opens");
    (out, doc.tagged_solid_of(6).unwrap())
}
#[test] fn kernel_case() {
    let dir = "/private/tmp/claude-501/s/283008210176/scratchpad/reviewU/kernel";
    std::fs::create_dir_all(dir).unwrap();
    for r in [15., 17., 17.25, 17.125, 17.375, 17.5, 18.] {
        let (json, solid) = case(r);
        std::fs::write(format!("{dir}/boss-r{r}.solid"), &json).unwrap();
        match final_body(solid) {
            Ok(m) => println!("KERNEL r={r}: BUILT exact={} volume={:.6}", m.exact, m.volume),
            Err(e) => println!("KERNEL r={r}: REFUSED {e:?}"),
        }
    }
}
