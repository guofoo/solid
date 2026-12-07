//! The lever through real documents (decisions N-117, N-119), a table from lists: the boss radius
//! (reviewer U's ten and 16.5), by the two ways the designer could tie the boss (coincident with
//! the origin and with the projected edge's centre, as they did; with the projected centre
//! alone), by the web's length (80, 100) and the fillet (R1, R3). Each fillet builds and its
//! volume, as the window reads it, is within 0.001 mm3 of the hand figure.
use makepad_strict_json::Value;
use solid_engine::{DisplayWorker, Job, Solid};
use solid_model::Document;
use std::sync::mpsc;
use std::time::{Duration, Instant};

const BUILT: &str = include_str!("../../../docs/notes/2026-12-04/by-hand-9/parts/lever-built.solid");
const WAIT: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));
const RADII: [f64; 11] = [15., 16.5, 17., 17.03, 17.06, 17.09, 17.125, 17.25, 17.375, 17.5, 18.];
const SMALL: f64 = 10.;
const WEB: f64 = 8.;
const BOSS: f64 = 16.;

#[derive(Clone, Copy, Debug)]
enum Tie {
    /// Sketch 2's boss centre coincident with the origin and with the projected arc's centre.
    OriginAndProjected,
    /// Coincident with the projected arc's centre alone.
    ProjectedAlone,
}

/// The window's volume of a body: the display worker's final answer.
fn final_volume(solid: Solid) -> Result<f64, String> {
    let (wake, events) = mpsc::channel();
    let worker = DisplayWorker::new(move || { let _ = wake.send(()); });
    worker.submit(Job { revision: 1, bodies: vec![(6, solid)] });
    let deadline = Instant::now() + WAIT;
    loop {
        while let Some((mut built, last)) = worker.poll() {
            if !last { continue; }
            return built.bodies.pop().unwrap().1.map(|m| { assert!(m.exact, "the final body is exact"); m.volume }).map_err(|e| e.message);
        }
        if let Some(error) = worker.take_failure() { panic!("{error}"); }
        events.recv_timeout(deadline.saturating_duration_since(Instant::now())).expect("waiting for the display worker's final body");
    }
}

/// The web's outline (two circles r1 at the origin and r2 at d, and their outer tangents).
fn outline_area(r1: f64, r2: f64, d: f64) -> f64 {
    let a = ((r1 - r2) / d).asin();
    (d * d - (r1 - r2).powi(2)).sqrt() * (r1 + r2) + r1 * r1 * (std::f64::consts::FRAC_PI_2 + a) + r2 * r2 * (std::f64::consts::FRAC_PI_2 - a)
}

/// The fillet's fill along the boss's foot on the web's top, between the web's two tangent
/// sides: the ring of the fillet's section swept about the boss axis, Simpson's rule in s with
/// u = s^2 the distance out from the boss.
fn fill(b: f64, r2: f64, d: f64, rr: f64) -> f64 {
    let a = ((b - r2) / d).asin();
    let f = |s: f64| {
        let u = s * s;
        let h = rr - s * (2. * rr - u).max(0.).sqrt();
        let theta = 2. * (std::f64::consts::FRAC_PI_2 - a - (b / (b + u)).acos());
        h * (b + u) * theta * 2. * s
    };
    let n = 200_000;
    let top = rr.sqrt();
    let step = top / n as f64;
    let inner: f64 = (1..n).map(|i| if i % 2 == 1 { 4. } else { 2. } * f(i as f64 * step)).sum();
    (f(0.) + f(top) + inner) * step / 3.
}

fn hand(r: f64, d: f64, rr: f64) -> f64 {
    outline_area(r, SMALL, d) * WEB + std::f64::consts::PI * r * r * (BOSS - WEB) + fill(r, SMALL, d, rr)
}

fn items(v: &mut Value) -> &mut Vec<Value> {
    let Value::Obj(top) = v else { panic!("a document") };
    let Some((_, Value::Arr(items))) = top.iter_mut().find(|(k, _)| k == "items") else { panic!("items") };
    items
}

fn get_mut<'a>(v: &'a mut Value, key: &str) -> &'a mut Value {
    let Value::Obj(fields) = v else { panic!("an object for {key}") };
    &mut fields.iter_mut().find(|(k, _)| k == key).unwrap_or_else(|| panic!("{key}")).1
}

/// Lever-built with the web r at the origin, 10 at `d`, 8 thick; the boss of radius r tied as
/// `tie`, 16 tall; their union; and one fillet of radius `rr` on the boss's foot on the web's top.
fn lever(r: f64, d: f64, rr: f64, tie: Tie) -> Document {
    let mut doc = Document::from_json(BUILT).unwrap();
    doc.sketch_set_dimension(1, 18, d).unwrap();
    doc.sketch_set_dimension(1, 3, r).unwrap();
    doc.sketch_set_dimension(3, 4, 2. * r).unwrap();
    assert!(doc.set_extrude(2, WEB, true));
    let mut v = makepad_strict_json::parse_depth(doc.to_json().as_bytes(), 64).unwrap();
    items(&mut v).retain(|item| item.get("id").and_then(|i| i.as_u64()).is_some_and(|id| id <= 5));
    if let Tie::ProjectedAlone = tie {
        let boss = items(&mut v).iter_mut().find(|i| i.get("id").and_then(|i| i.as_u64()) == Some(3)).unwrap();
        let Value::Arr(relations) = get_mut(get_mut(boss, "sketch"), "constraints") else { panic!("constraints") };
        let before = relations.len();
        relations.retain(|c| !(c.get("type").and_then(|t| t.as_str()) == Some("coincident")
            && c.get("a").and_then(|a| a.as_u64()) == Some(4) && c.get("b").and_then(|b| b.as_u64()) == Some(5)));
        assert_eq!(relations.len(), before - 1, "the boss's tie to the origin");
    }
    let a = 0.5 * ((r - SMALL) / d).acos();
    let pick = format!("[{}, {}, {}]", r * a.cos(), WEB / 2., r * a.sin());
    let fillet = format!(
        "{{\"id\": 6, \"name\": \"Fillet 1\", \"fillet\": {{\"source\": 5, \"radius\": {rr:?}, \"edges\": [{pick}]}}, \"suppressed\": false, \
         \"position\": [0.0, 0.0, 0.0], \"rotation\": [0.0, 0.0, 0.0], \"color\": [204, 176, 136], \"visible\": true}}"
    );
    items(&mut v).push(makepad_strict_json::parse_depth(fillet.as_bytes(), 16).unwrap());
    *get_mut(&mut v, "next_id") = Value::Int(7);
    let mut text = String::new();
    v.write_into(&mut text);
    Document::from_json(&text).expect("the lever opens")
}

#[test]
fn the_lever_fillet_builds_to_the_hand_figure_for_every_boss_tie_length_and_radius() {
    let mut failures = Vec::new();
    let mut worst = (0f64, String::new());
    let mut cells = 0;
    for r in RADII {
        for tie in [Tie::OriginAndProjected, Tie::ProjectedAlone] {
            for d in [80., 100.] {
                for rr in [1., 3.] {
                    cells += 1;
                    let cell = format!("r {r} {tie:?} d {d} R{rr}");
                    let doc = lever(r, d, rr, tie);
                    let want = hand(r, d, rr);
                    match final_volume(doc.tagged_solid_of(6).expect("the fillet's body")) {
                        Ok(got) => {
                            let off = got - want;
                            if std::env::var_os("ONE_POSE_REPORT").is_some() { println!("{cell}: {got:.6} hand {want:.6} off {off:+.3e}"); }
                            if off.abs() > worst.0.abs() { worst = (off, cell.clone()); }
                            if off.abs() > 1e-3 { failures.push(format!("{cell}: {got:.6}, hand {want:.6}, off {off:+.3e}")); }
                        }
                        Err(e) => failures.push(format!("{cell}: refused: {e}")),
                    }
                }
            }
        }
    }
    println!("{cells} cells; worst {:+.3e} at {}", worst.0, worst.1);
    assert_eq!(cells, 88);
    assert!(failures.is_empty(), "{} of {cells} cells:\n{}", failures.len(), failures.join("\n"));
}
