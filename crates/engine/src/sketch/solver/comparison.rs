//! Opt-in differential check for the complete release demo replay. The oracle
//! sees the very same seed, drag, temporary holds and permanent constraints.
use super::*;
use std::io::Write;

pub(super) fn enabled() -> bool {
    static VERIFY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VERIFY.get_or_init(|| std::env::var_os("SOLID_SKETCH_COMPARE").is_some())
}

pub(super) fn compare(actual: &Result<Solved, SolveError>, old: &Result<Solved, SolveError>) {
    let difference = difference(actual, old);
    if let Some(path) = std::env::var_os("SOLID_SKETCH_COMPARISON_LOG") {
        // A worker may recover from a panic. Leave its mismatch for the demo
        // runner even if the window can subsequently complete the script.
        let mut log = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        let outcome = if difference.is_some() {
            "mismatch"
        } else if actual.is_ok() {
            "solved"
        } else {
            "refused"
        };
        writeln!(log, "{outcome}").unwrap();
    }
    if let Some(reason) = difference {
        panic!("{reason}");
    }
}

fn difference(
    actual: &Result<Solved, SolveError>,
    old: &Result<Solved, SolveError>,
) -> Option<String> {
    let (Ok(a), Ok(b)) = (actual, old) else {
        return (actual != old).then(|| {
            format!("sketch paths disagreed on a refusal: {actual:?} versus reference {old:?}")
        });
    };
    let state = |s: &Solved| (s.state, s.freedom);
    if state(a) != state(b)
        || a.free_points != b.free_points
        || a.free_radii != b.free_radii
        || a.redundant != b.redundant
    {
        return Some(format!(
            "sketch diagnostics changed: {a:?} versus reference {b:?}"
        ));
    }
    if a.points.len() != b.points.len() || a.radii.len() != b.radii.len() {
        return Some("sketch paths returned different geometry counts".into());
    }
    for ((p, x), (q, y)) in a.points.iter().zip(&b.points) {
        if p != q || !((x[0] - y[0]).hypot(x[1] - y[1]) <= 1e-9) {
            return Some(format!("Point {p} {x:?} versus reference {q} {y:?}"));
        }
    }
    for ((c, r), (d, s)) in a.radii.iter().zip(&b.radii) {
        if c != d || !((r - s).abs() <= 1e-9) {
            return Some(format!("Radius {c} {r} versus reference {d} {s}"));
        }
    }
    None
}
