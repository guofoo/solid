//! The settle (N-119) belongs to a pose that is stored (G1). A drag's tick, an inspection and a
//! refused edit store nothing: they settle nothing, and the solver does no more work for them than
//! on `main`. A stored edit settles once, and its cost is counted beside `main`'s. Counts from the
//! engine's own counters (`solid_engine::solver_work`; N-078), on the four sketches of review Z's
//! table, beside `fixtures/settle_cost-main.tsv`, written at 05:38 on 2026-12-06 by a build of `main`
//! (bc746045) carrying the same counters, with `SOLID_RECORD_SETTLE_COST` set.
#[path = "support/settle_cost.rs"]
mod settle_cost;
use solid_engine::solver_work::Work;
use std::collections::BTreeMap;
use std::path::Path;

/// Stored edits held by counts: every one whose row evaluations are above twice `main`'s, and
/// the four-trim cell's, where the settle cannot reach the floor (G2: it was 200 iterations a
/// drag's end and 210 a size typed at 798c311f). Each with the most iterations and row
/// evaluations this build may take, and why.
const HELD: &[(&str, &str, usize, usize, &str)] = &[
    ("channel", "drag end", 27, 12405,
        "the pose a drag stores settles once at release (held, then not: N-119, G3); main's drag is one call"),
    ("bushing", "drag end", 0, 73,
        "the same settle, which reaches the floor at once: two settles of one call each beside main's two"),
    ("four-trim", "drag end", 50, 1083,
        "the same settle, which cannot reach the floor: each of the two stops when a round of 10 iterations no longer halves the residual (G2)"),
    ("four-trim", "trim line 7 taken", 23, 531,
        "a Trim's pose, settled as a drag's end is, on a sketch main solves in one call without an iteration"),
    ("four-trim", "size 3 x1.01 taken", 130, 3683,
        "G2's figure: one settle that stops when it stops gaining, beside main's 110 iterations"),
];

fn read(text: &str) -> BTreeMap<(String, String), (bool, Work)> {
    text.lines().map(|l| {
        let f: Vec<&str> = l.split('\t').collect();
        let n = |i: usize| f[i].parse::<usize>().unwrap();
        ((f[0].to_owned(), f[1].to_owned()), (f[2] == "true", Work { calls: n(3), iterations: n(4), rows: n(5), settles: n(6), second: n(7) }))
    }).collect()
}

#[test]
fn a_pose_shown_and_thrown_away_settles_nothing_and_costs_no_more_than_on_main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if std::env::var_os("SOLID_SKETCH_COMPARE").is_some() {
        println!("not counted: SOLID_SKETCH_COMPARE solves every sketch twice");
        return;
    }
    let steps = settle_cost::steps(&root);
    if let Some(path) = std::env::var_os("SOLID_RECORD_SETTLE_COST") {
        let lines: Vec<_> = steps.iter().map(|s| s.line()).collect();
        std::fs::write(path, lines.join("\n") + "\n").unwrap();
        return;
    }
    let main = read(include_str!("fixtures/settle_cost-main.tsv"));
    let mut failures = Vec::new();
    let (mut thrown, mut stored) = (0, 0);
    println!("sketch\tstep\tstored\tcalls\titerations\trows\tsettles\tsecond\t| main calls iterations rows\tfactor (rows)");
    for s in &steps {
        let key = (s.sketch.to_owned(), s.step.clone());
        let w = s.work;
        let Some(&(was_stored, m)) = main.get(&key) else {
            failures.push(format!("{} {}: not a step on main", s.sketch, s.step));
            continue;
        };
        let factor = w.rows as f64 / m.rows.max(1) as f64;
        println!("{}\t| {} {} {}\t{factor:.2}", s.line(), m.calls, m.iterations, m.rows);
        if was_stored != s.stored {
            failures.push(format!("{} {}: stored {} here, {} on main", s.sketch, s.step, s.stored, was_stored));
        } else if !s.stored {
            thrown += 1;
            if w.settles > 0 || w.calls > m.calls || w.iterations > m.iterations {
                failures.push(format!("{} {}: stores nothing, yet {} settles, {} calls, {} iterations (main {} calls, {} iterations)",
                    s.sketch, s.step, w.settles, w.calls, w.iterations, m.calls, m.iterations));
            }
        } else {
            stored += 1;
            if w.settles - w.second != 1 {
                failures.push(format!("{} {}: a stored pose settles once, here {} first settles", s.sketch, s.step, w.settles - w.second));
            }
            match HELD.iter().find(|(sketch, step, ..)| *sketch == s.sketch && s.step.starts_with(step)) {
                Some(&(_, _, iterations, rows, _)) if w.iterations > iterations || w.rows > rows => failures.push(format!(
                    "{} {}: {} iterations, {} row evaluations, above its held {iterations} and {rows}", s.sketch, s.step, w.iterations, w.rows)),
                Some(_) => {}
                None if w.rows > 2 * m.rows => failures.push(format!(
                    "{} {}: {} row evaluations against main's {} (x{factor:.1}), not held", s.sketch, s.step, w.rows, m.rows)),
                None => {}
            }
        }
    }
    let here: Vec<_> = steps.iter().map(|s| (s.sketch.to_owned(), s.step.clone())).collect();
    for key in main.keys().filter(|k| !here.contains(k)) { failures.push(format!("{} {}: a step on main, not here", key.0, key.1)); }
    println!("{thrown} steps that store nothing, {stored} stored edits; {} failures", failures.len());
    assert!(failures.is_empty(), "{} steps:\n{}", failures.len(), failures.join("\n"));
}
