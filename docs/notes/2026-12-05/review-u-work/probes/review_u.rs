//! Reviewer U's probes (scratch only, never committed).
use solid_engine::{DisplayWorker, Job, Mesh, Solid, P3};
use solid_model::Document;
use std::{sync::{Arc, mpsc}, time::{Duration, Instant}};

const BUILT: &str = include_str!("../../../docs/notes/2026-12-04/by-hand-9/parts/lever-built.solid");
const CHANGED: &str = include_str!("../../../docs/notes/2026-12-04/by-hand-9/parts/lever-changed.solid");
const WAIT: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));

fn final_body(solid: Solid) -> Result<Arc<Mesh>, String> {
    let (wake, events) = mpsc::channel();
    let worker = DisplayWorker::new(move || { let _ = wake.send(()); });
    worker.submit(Job { revision: 1, bodies: vec![(14, solid)] });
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
fn say(label: &str, r: Result<Arc<Mesh>, String>) {
    match r {
        Ok(m) => println!("PROBE {label}: BUILT exact={} volume={:.6}", m.exact, m.volume),
        Err(e) => println!("PROBE {label}: REFUSED {e:?}"),
    }
}
fn cut(doc: &Document) -> Solid { doc.tagged_solid_of(13).unwrap() }
fn fillet(s: Solid, r: f64, e: Vec<P3>) -> Solid { Solid::Fillet { solid: Box::new(s), radius: r, edges: e } }
fn chamfer(s: Solid, r: f64, e: Vec<P3>) -> Solid { Solid::Chamfer { solid: Box::new(s), size: r, edges: e } }
fn large(d: f64, r: f64, t: f64, half: f64) -> P3 {
    let a = 0.5 * ((r - 10.) / d).acos();
    [r * a.cos(), t / 2., half * r * a.sin()]
}
fn doc() -> Document { Document::from_json(BUILT).unwrap() }

#[test] fn p01_small_step_exactly_r() {
    for (h, label) in [(16., "small step 3.000 R3"), (15.998, "small step 2.999 R3"), (16.002, "small step 3.001 R3")] {
        let mut d = doc(); assert!(d.set_extrude(7, h, true));
        say(label, final_body(fillet(cut(&d), 3., vec![[70., 5., 0.]])));
    }
    say("small step 1 R1 (step = R)", final_body(fillet(cut(&doc()), 1., vec![[70., 5., 0.]])));
    say("small step 1 R0.999", final_body(fillet(cut(&doc()), 0.999, vec![[70., 5., 0.]])));
    say("small step 1 R1.001", final_body(fillet(cut(&doc()), 1.001, vec![[70., 5., 0.]])));
}
#[test] fn p02_large_hair_under_and_two_heights() {
    let mut d = doc(); assert!(d.set_extrude(4, 15.998, true));
    say("large step 2.999 R3 one half", final_body(fillet(cut(&d), 3., vec![large(80., 15., 10., 1.)])));
    let mut d = doc(); assert!(d.set_extrude(4, 14., true)); assert!(d.set_extrude(7, 15., true));
    say("large step 2 + small step 2.5 R3", final_body(fillet(cut(&d), 3., vec![large(80., 15., 10., 1.), [70., 5., 0.]])));
    say("large step 2 alone R3", final_body(fillet(cut(&d), 3., vec![large(80., 15., 10., 1.)])));
}
#[test] fn p03_conical_small_boss() {
    for draft in [5., -5.] {
        let mut d = doc();
        if let Err(e) = d.set_extrude_draft(7, draft) { println!("PROBE draft {draft}: setter refused {e}"); continue; }
        let input = final_body(cut(&d)).unwrap();
        let mut found = None;
        for k in 0..=2000 { let rr = 8. + k as f64 * 0.002; let p = [80. - rr, 5., 0.]; if input.edge_at(p).is_some() { found = Some(p); break; } }
        let Some(p) = found else { println!("PROBE draft {draft}: no junction found"); continue };
        say(&format!("conical small boss draft {draft} step 1 R3 at {p:?}"), final_body(fillet(cut(&d), 3., vec![p])));
    }
}
#[test] fn p04_not_flush_small_boss() {
    let mut d = doc(); d.sketch_set_dimension(6, 2, 18.).unwrap();
    say("small boss R9 in web end R10, step 1, R3 near side", final_body(fillet(cut(&d), 3., vec![[71., 5., 0.]])));
    say("small boss R9, step 1, R0.5 near side", final_body(fillet(cut(&d), 0.5, vec![[71., 5., 0.]])));
    let mut d = doc(); d.sketch_set_dimension(6, 2, 18.).unwrap(); assert!(d.set_extrude(7, 16., true));
    say("small boss R9 in R10, step 3, R3 (1 mm across the web top)", final_body(fillet(cut(&d), 3., vec![[71., 5., 0.]])));
    say("small boss R9 in R10, step 3, R1.5", final_body(fillet(cut(&d), 1.5, vec![[71., 5., 0.]])));
}
#[test] fn p05_rimmed_small_boss() {
    let mut d = doc(); assert!(d.set_extrude(7, 16., true));
    say("small step 3, rim chamfer 1.5, R3", final_body(fillet(chamfer(cut(&d), 1.5, vec![[90., 8., 0.]]), 3., vec![[70., 5., 0.]])));
    say("small step 3, rim fillet 1.5, R3", final_body(fillet(fillet(cut(&d), 1.5, vec![[90., 8., 0.]]), 3., vec![[70., 5., 0.]])));
    let mut d = doc(); assert!(d.set_extrude(7, 20., true));
    say("small step 5, rim chamfer 3, R3 (wall 2 high)", final_body(fillet(chamfer(cut(&d), 3., vec![[90., 10., 0.]]), 3., vec![[70., 5., 0.]])));
}
#[test] fn p06_resized_large_radius() {
    let c = Document::from_json(CHANGED).unwrap();
    for r in [1., 2., 2.5, 3.5, 4.] {
        say(&format!("resized lever large half R{r}"), final_body(fillet(c.tagged_solid_of(5).unwrap(), r, vec![large(100., 18., 8., 1.)])));
    }
}
#[test] fn p07_boss_radius_bisection() {
    for r in [16., 17., 16.5, 17.5] {
        let mut d = doc();
        d.sketch_set_dimension(1, 18, 100.).unwrap(); d.sketch_set_dimension(1, 3, r).unwrap(); d.sketch_set_dimension(3, 4, 2. * r).unwrap(); assert!(d.set_extrude(2, 8., true));
        say(&format!("d100 t8 boss R{r} union only, R3 one half"), final_body(fillet(d.tagged_solid_of(5).unwrap(), 3., vec![large(100., r, 8., 1.)])));
    }
}
