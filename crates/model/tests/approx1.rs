//! approx1, stage 1 (decision N-302): one document, two routes, two answers. The engine's side:
//! the display worker, driven as the window drives it (`refresh_document`'s
//! `submit_with_previous`), answers the same by every road. The window's side is
//! `app/src/refresh/tests/approx1.rs`.
use solid_engine::{DisplayWorker, Job, Mesh};
use solid_model::{Document, ItemId};
use std::sync::Arc;
use std::time::Duration;

const HANG: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
const C_LINK: &str = include_str!("seed_off/by-hand-13-c-link.solid");
const FILLET: &str = r#"{"id": 8, "name": "Fillet 1", "pick_names": [{"faces": [{"item": 2, "role": "side", "curve": 1}, {"item": 2, "role": "top", "parents": [{"item": 2, "role": "outline 1", "arity": 0}]}], "description": "Extrude 1 edge (Line 1 / top)", "curve_labels": ["Line 1", null]}], "fillet": {"source": 7, "radius": 4.0, "edges": [[35.0, 10.0, -8.332589209825245e-16]]}, "suppressed": false, "position": [0.0, 0.0, 0.0], "rotation": [0.0, 0.0, 0.0], "color": [204, 176, 136], "visible": true}"#;
const ROOT: ItemId = 8;

fn link(radius: f64) -> Document {
    let end = C_LINK.rfind(']').unwrap();
    let text = format!("{},\n{}\n{}", C_LINK[..end].trim_end(), FILLET, &C_LINK[end..]).replace("\"next_id\": 8", "\"next_id\": 9");
    let mut doc = Document::from_json(&text).unwrap();
    if radius != 4. { doc.set_fillet(ROOT, radius); }
    doc
}

fn say(r: &Result<Arc<Mesh>, String>) -> String {
    match r {
        Ok(m) if m.exact => format!("exact {:.3}", m.volume),
        Ok(m) => format!("approximate {:.3} ({})", m.volume, m.approximation_reason().unwrap_or("no reason")),
        Err(e) => format!("failed: {e}"),
    }
}

struct W { worker: DisplayWorker, woken: std::sync::mpsc::Receiver<()>, revision: u64 }
impl W {
    fn new() -> Self {
        let (wake, woken) = std::sync::mpsc::channel();
        W { worker: DisplayWorker::new(move || { let _ = wake.send(()); }), woken, revision: 0 }
    }
    /// The final answer, and every preview sent before it.
    fn answer(&mut self, doc: &Document, previous: Option<&Mesh>) -> (Result<Arc<Mesh>, String>, Vec<String>) {
        self.revision += 1;
        let job = Job { revision: self.revision, bodies: vec![(ROOT, doc.tagged_solid_of(ROOT).unwrap())] };
        self.worker.submit_with_previous(job, |_| previous);
        let mut previews = vec![];
        loop {
            if let Some((built, last)) = self.worker.poll() {
                if last { return (built.bodies.into_iter().next().unwrap().1.map_err(|e| e.message), previews); }
                previews.extend(built.bodies.into_iter().map(|(_, r)| say(&r.map_err(|e| e.message))));
                continue;
            }
            if let Some(failure) = self.worker.take_failure() { panic!("the display worker stopped: {failure}"); }
            self.woken.recv_timeout(HANG).unwrap_or_else(|_| panic!("waited {} s for the final answer", HANG.as_secs()));
        }
    }
}

/// At the seam the window uses, the display worker's final answer for the link at 5.5 is the
/// same failure by every road to it: after the exact body at 4 in the same worker or not, with
/// the body at 4 handed in as the previous one or not. Only the preview differs: the triangle
/// body at 5.5 can be made only when the names of the body at 4 are at hand (from the worker's
/// own last exact answer, or from the previous body handed in); without them it is not sent.
#[test]
fn every_road_to_the_link_at_5_5_ends_in_the_same_final_failure_at_the_display_worker() {
    // The engine's words since `smalls2` (N-261): the edge is reached by running on; the model
    // names it in the window's words.
    const REFUSED: &str = "failed: The face of Extrude 1 is 5 mm wide beside an edge this fillet runs on to from the edge picked. A 5.5 mm fillet needs 5.5 mm.";
    let mut w = W::new();
    let (r4, previews) = w.answer(&link(4.), None);
    assert_eq!((say(&r4), previews.len()), ("exact 19598.262".to_string(), 0));
    let kept = r4.unwrap();
    let roads: Vec<(&str, (Result<Arc<Mesh>, String>, Vec<String>))> = vec![
        ("after 4 in the same worker, the body at 4 handed in", w.answer(&link(5.5), Some(&kept))),
        ("a fresh worker", W::new().answer(&link(5.5), None)),
        ("a fresh worker, the body at 4 handed in", W::new().answer(&link(5.5), Some(&kept))),
        ("after 4 in the same worker, nothing handed in", { let mut w = W::new(); w.answer(&link(4.), None).0.unwrap(); w.answer(&link(5.5), None) }),
    ];
    for (road, (last, previews)) in &roads {
        eprintln!("{road}: previews {previews:?}, final {}", say(last));
        assert_eq!(say(last), REFUSED, "{road}");
        let expected: &[&str] = if *road == "a fresh worker" { &[] } else { &["approximate 19126.400 (no reason)"] };
        assert_eq!(previews, expected, "{road}");
    }
}
