//! The ninth by-hand session's lever, including its third (small boss) pick as saved.
#[path = "../../engine/tests/support/answer.rs"]
mod answer;
use solid_engine::{DisplayWorker, Job, Mesh, NamedEdge, NodeTag, P3, Solid};
use solid_model::{Document, FinishPick, Kind};
use std::{
    f64::consts::PI,
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};

const BUILT: &str =
    include_str!("../../../docs/notes/2026-12-04/by-hand-9/parts/lever-built.solid");
const CHANGED: &str =
    include_str!("../../../docs/notes/2026-12-04/by-hand-9/parts/lever-changed.solid");
// The large-boss radii at which the kernel builds the lever's R3 foot fillet (100 mm
// between centres, 8 mm web). The document regression and the isolated corner replay
// both consult this one list. kernel2 (N-117) turned it from "17.09 and below" to every
// radius the reviewer bisected, 18 included.
const KERNEL_BUILDS_AT: &[f64] = &[
    15., 16., 16.5, 17., 17.03, 17.06, 17.09, 17.125, 17.25, 17.375, 17.5, 18.,
];
// The lever's filleted volume against its hand figure. Not finer: the sketch hands the
// kernel the boss about 4e-11 mm off the web end's centre and the fillet magnifies that
// to as much as 6.7e-3 mm3 (exact1-report, sections 2 and 6). `exact2` (N-119) makes
// the centres one and takes this to 0.001.
const LEVER_VOLUME_TOLERANCE: f64 = 0.001;
const WAIT: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));

fn points(doc: &Document) -> Vec<P3> {
    let Kind::Fillet { edges, .. } = &doc.item(14).unwrap().kind else {
        panic!("missing fillet")
    };
    edges.clone()
}

struct DisplayBuild {
    worker: DisplayWorker,
    events: mpsc::Receiver<()>,
    revision: u64,
}

impl DisplayBuild {
    fn new() -> Self {
        let (wake, events) = mpsc::channel();
        let worker = DisplayWorker::new(move || {
            let _ = wake.send(());
        });
        Self {
            worker,
            events,
            revision: 0,
        }
    }

    fn row(&mut self, doc: &Document, id: u64) -> Result<Arc<Mesh>, String> {
        self.body(id, doc.tagged_solid_of(id).unwrap())
    }

    fn body(&mut self, id: u64, solid: Solid) -> Result<Arc<Mesh>, String> {
        self.revision += 1;
        self.worker.submit(Job {
            revision: self.revision,
            bodies: vec![(id, solid)],
        });
        let deadline = Instant::now() + WAIT;
        loop {
            while let Some((mut built, last)) = self.worker.poll() {
                if last && built.revision == self.revision {
                    let result = built.bodies.pop().unwrap().1;
                    answer::display(&self.worker, &result);
                    return result.map_err(|e| e.message);
                }
            }
            if let Some(error) = self.worker.take_failure() {
                panic!("building row {id}: {error}");
            }
            self.events
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .unwrap_or_else(|_| panic!("waiting for the final body of row {id}"));
        }
    }
}

fn final_body(id: u64, solid: Solid) -> Result<Arc<Mesh>, String> {
    DisplayBuild::new().body(id, solid)
}

fn build(doc: &Document, id: u64) -> Result<Arc<Mesh>, String> {
    final_body(id, doc.tagged_solid_of(id).unwrap())
}

fn resize(doc: &mut Document, distance: f64, radius: f64, depth: f64) {
    if distance != 80. {
        doc.sketch_set_dimension(1, 18, distance).unwrap();
    }
    if radius != 15. {
        doc.sketch_set_dimension(1, 3, radius).unwrap();
        doc.sketch_set_dimension(3, 4, 2. * radius).unwrap();
    }
    if depth != 10. {
        assert!(doc.set_extrude(2, depth, true));
    }
}

fn stock_volume(d: f64, r: f64, t: f64) -> f64 {
    // Two circular sectors and the two triangles swept out by their common tangents.
    let theta = ((r - 10.) / d).acos();
    let tangent = (d * d - (r - 10.).powi(2)).sqrt();
    let web = r * r * (PI - theta) + 100. * theta + (r + 10.) * tangent;
    t * web + PI * (r * r * (16. - t) + 100. * (12. - t) - 64. * 16. - 25. * 12.)
        - t * (24. * 6. + 9. * PI)
}

// Intersect the round with the two tangent sides of the web. At radial offset u
// from the boss the fill is h(u) high and the web subtends the angle below.
// Independently, at height y the horizontal footprint is a circular sector less
// the two half segments outside the tangent lines. Integrate in both directions.
fn fillet_fill(distance: f64, boss: f64, radius: f64) -> f64 {
    tangent_fill(distance, boss, 10., radius)
}

fn tangent_fill(distance: f64, boss: f64, other: f64, radius: f64) -> f64 {
    let theta = ((boss - other) / distance).acos();
    let reach = |v: f64| radius - (v * (2. * radius - v)).sqrt();
    let slices = 100_000;
    let step = radius / f64::from(slices);
    let mut shells = 0.;
    let mut layers = 0.;
    for i in 0..slices {
        let u = (f64::from(i) + 0.5) * step;
        let r = boss + u;
        shells += 2. * (theta - (boss / r).acos()) * r * reach(u) * step;
        let q = boss + reach(u);
        layers += (theta * (q * q - boss * boss) - q * q * (boss / q).acos()
            + boss * (q * q - boss * boss).sqrt())
            * step;
    }
    assert!((shells - layers).abs() < 0.00001);
    shells
}

fn assert_volume(body: &Mesh, hand: f64) {
    assert_volume_within(body, hand, 0.001);
}

fn assert_volume_within(body: &Mesh, hand: f64, tolerance: f64) {
    assert!(
        body.exact && (body.volume - hand).abs() < tolerance,
        "exact={}, volume={} hand={hand}",
        body.exact,
        body.volume
    );
}

#[test]
fn the_saved_lever_fillet_follows_the_edits_and_reports_what_stopped_it() {
    let mut doc = Document::from_json(BUILT).unwrap();
    // Old files (N-122): opening settles their sketches by less than the tolerance (N-119), so
    // each saves to its own text but for those numbers.
    for (text, saved) in [(BUILT, doc.to_json()), (CHANGED, Document::from_json(CHANGED).unwrap().to_json())] {
        let ((saved, moved), (stored, was)) = (old_files::split(&saved), old_files::split(text));
        assert_eq!(saved, stored);
        assert!(moved.iter().all(|(k, v)| (v - was[k]).abs() < 1e-6));
    }
    assert_volume(&build(&doc, 13).unwrap(), stock_volume(80., 15., 10.));
    assert_eq!(
        build(&doc, 14).unwrap_err(),
        "The wall of Extrude 3 is 1 mm high beside this edge. A 3 mm fillet needs 3 mm."
    );

    // Edges removes the small boss. The command captures the two previously unnamed
    // points on the exact input, then saves those names in the edited feature.
    let pair = points(&doc)[..2].to_vec();
    let pick = FinishPick::Edges(pair.clone());
    let mut tag = NodeTag::new(14, "Fillet 1");
    tag.capture = true;
    tag.set_edge_hits(pair.iter().copied());
    let recipe = doc.repick_recipe(14, &pick).unwrap().tagged(tag);
    let finished = final_body(14, recipe).unwrap();
    // Radial shells and horizontal slices of the quarter-round, clipped to the
    // two tangent sides of the web, independently give 75.116894 mm³ of fill.
    assert_volume(
        &finished,
        stock_volume(80., 15., 10.) + fillet_fill(80., 15., 3.),
    );
    assert_eq!(finished.captured.iter().flatten().count(), 2);
    assert!(doc.apply_repick(14, &pick, finished.captured.clone()));
    let mut doc = Document::from_json(&doc.to_json()).unwrap();
    resize(&mut doc, 100., 18., 8.);
    for changed in [&doc, &Document::from_json(CHANGED).unwrap()] {
        assert_volume(&build(changed, 13).unwrap(), stock_volume(100., 18., 8.));
        check_corner(build(changed, 14), 18., stock_volume(100., 18., 8.), 100.);
    }
}

#[test]
fn each_junction_member_keeps_its_end_and_its_side_through_the_size_changes() {
    let original = Document::from_json(BUILT).unwrap();
    let old = build(&original, 13).unwrap();
    let mut failures = Vec::new();
    for d in [80., 100.] {
        for r in [15., 18.] {
            for t in [10., 8.] {
                let mut doc = Document::from_json(BUILT).unwrap();
                resize(&mut doc, d, r, t);
                let mesh = build(&doc, 13).unwrap();
                assert_volume(&mesh, stock_volume(d, r, t));
                for side in [-1., 1.] {
                    for (boss, half) in [("large", -1.), ("large", 1.), ("small", 0.)] {
                        // Pick a point halfway round this individual trim. The large junction
                        // has a periodic seam at angle zero; the small junction is one trim.
                        let point = |d: f64, r: f64, t: f64| {
                            let angle = 0.5 * ((r - 10.) / d).acos();
                            if boss == "small" {
                                [d - 10., side * t / 2., 0.]
                            } else {
                                [r * angle.cos(), side * t / 2., half * r * angle.sin()]
                            }
                        };
                        let from = old.edge_at(point(80., 15., 10.)).unwrap();
                        let expected = mesh.edge_at(point(d, r, t)).unwrap();
                        let name = old.edge_name(from as usize);
                        if !name.is_some_and(|n| {
                            mesh.named_edge(&n, "Fillet 1") == NamedEdge::Found(expected as usize)
                        }) {
                            failures.push((d, r, t, side, boss, half));
                        }
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} of 48 cells failed: {failures:?}",
        failures.len()
    );
}

#[path = "lever_fillet/flush.rs"]
mod flush;

// The levers of exact1-report (sections 2 and 6): boss radius and the filleted
// volume worked there by hand, independently of `fillet_fill`.
const LEVERS: [(f64, f64); 11] = [
    (15., 29839.817175),
    (16.5, 32847.973092),
    (17., 33889.901324),
    (17.03, 33953.041744),
    (17.06, 34016.252929),
    (17.09, 34079.534884),
    (17.125, 34153.453287),
    (17.25, 34418.234152),
    (17.375, 34684.244391),
    (17.5, 34951.484474),
    (18., 36032.752668),
];

#[test]
fn the_lever_foot_fillet_with_one_boss_and_one_pick_at_every_bisected_radius() {
    let d = 100.;
    for (r, hand) in LEVERS {
        let mut doc = Document::from_json(BUILT).unwrap();
        resize(&mut doc, d, r, 8.);
        let theta = ((r - 10.) / d).acos();
        let tangent = (d * d - (r - 10.).powi(2)).sqrt();
        let stock =
            8. * (r * r * (PI - theta) + 100. * theta + (r + 10.) * tangent) + 8. * PI * r * r;
        // Two hands: the midpoint shells here and exact1's Simpson sum agree to 3e-6.
        assert!((stock + fillet_fill(d, r, 3.) - hand).abs() < 1e-5, "radius {r}");
        let half = theta * 0.5;
        let fillet = Solid::Fillet {
            solid: Box::new(doc.tagged_solid_of(5).unwrap()),
            radius: 3.,
            edges: vec![[r * half.cos(), 4., r * half.sin()]],
        };
        check_corner(final_body(14, fillet), r, stock, d);
    }
}

fn check_corner(body: Result<Arc<Mesh>, String>, radius: f64, stock: f64, distance: f64) {
    if KERNEL_BUILDS_AT.contains(&radius) {
        let hand = stock + fillet_fill(distance, radius, 3.);
        let body = body.unwrap();
        eprintln!("lever r {radius}: {:.6} against {hand:.6} ({:+.1e})", body.volume, body.volume - hand);
        assert_volume_within(&body, hand, LEVER_VOLUME_TOLERANCE);
    } else {
        // A radius off the list is refused in the kernel's words (since kernel2 the
        // facade names where the fillet cannot end), never with an engine width.
        let reason = body.unwrap_err();
        assert!(
            reason.starts_with("The exact kernel reports that ")
                && !reason.contains("beside this edge"),
            "{reason}"
        );
    }
}

#[path = "lever_fillet/compatibility.rs"]
mod compatibility;
#[path = "old_files/mod.rs"]
mod old_files;
#[path = "lever_fillet/widths.rs"]
mod widths;
#[path = "lever_fillet/words.rs"]
mod words;
