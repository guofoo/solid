//! The ninth by-hand session's lever, including its third (small boss) pick as saved.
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
const WAIT: Duration = Duration::from_secs(include!("../../../tools/gate/hang-seconds"));

fn points(doc: &Document) -> Vec<P3> {
    let Kind::Fillet { edges, .. } = &doc.item(14).unwrap().kind else {
        panic!("missing fillet")
    };
    edges.clone()
}

fn final_body(id: u64, solid: Solid) -> Result<Arc<Mesh>, String> {
    let (wake, events) = mpsc::channel();
    let worker = DisplayWorker::new(move || {
        let _ = wake.send(());
    });
    worker.submit(Job {
        revision: 1,
        bodies: vec![(id, solid)],
    });
    let deadline = Instant::now() + WAIT;
    loop {
        while let Some((mut built, last)) = worker.poll() {
            if !last {
                continue;
            }
            return built.bodies.pop().unwrap().1.map_err(|e| e.message);
        }
        if let Some(error) = worker.take_failure() {
            panic!("building row {id}: {error}");
        }
        events
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .unwrap_or_else(|_| panic!("waiting for the final body of row {id}"));
    }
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
    let theta = ((boss - 10.) / distance).acos();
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
    assert!(
        body.exact && (body.volume - hand).abs() < 0.001,
        "exact={}, volume={} hand={hand}",
        body.exact,
        body.volume
    );
}

#[test]
fn the_saved_lever_fillet_follows_the_edits_and_reports_what_stopped_it() {
    let mut doc = Document::from_json(BUILT).unwrap();
    assert_eq!(doc.to_json(), BUILT);
    assert_volume(&build(&doc, 13).unwrap(), stock_volume(80., 15., 10.));
    assert_eq!(
        build(&doc, 14).unwrap_err(),
        "The boss stands 1 mm above the adjoining face. A 3 mm fillet needs 3 mm."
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
        let error = build(changed, 14).unwrap_err();
        assert!(
            error.contains("boss stands 4 mm")
                && error.contains("exact kernel")
                && error.contains("corner"),
            "{error}"
        );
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

#[test]
fn the_kernel_corner_refusal_needs_only_the_web_one_boss_and_one_pick() {
    let doc = Document::from_json(CHANGED).unwrap();
    assert_eq!(doc.to_json(), CHANGED);
    let fillet = Solid::Fillet {
        solid: Box::new(doc.tagged_solid_of(5).unwrap()),
        radius: 3.,
        edges: vec![points(&doc)[0]],
    };
    let error = final_body(14, fillet).unwrap_err();
    assert!(
        error.contains("boss stands 4 mm")
            && error.contains("exact kernel")
            && error.contains("corner"),
        "{error}"
    );
}
