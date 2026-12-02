//! Opt-in differential check for the complete release demo replay. The oracle
//! sees the very same seed, drag, temporary holds and permanent constraints.
use super::*;

pub(super) fn enabled() -> bool {
    static VERIFY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VERIFY.get_or_init(|| std::env::var_os("SOLID_SKETCH_COMPARE").is_some())
}

pub(super) fn compare(actual: &Result<Solved, SolveError>, old: &Result<Solved, SolveError>) {
    let (Ok(a), Ok(b)) = (actual, old) else {
        assert_eq!(actual, old, "sketch paths disagreed on a refusal");
        return;
    };
    assert_eq!(
        (
            a.state,
            a.freedom,
            &a.free_points,
            &a.free_radii,
            &a.redundant
        ),
        (
            b.state,
            b.freedom,
            &b.free_points,
            &b.free_radii,
            &b.redundant
        ),
        "sketch diagnostics changed"
    );
    assert_eq!(a.points.len(), b.points.len());
    for ((p, x), (q, y)) in a.points.iter().zip(&b.points) {
        assert_eq!(p, q);
        assert!(
            (x[0] - y[0]).hypot(x[1] - y[1]) <= 1e-9,
            "Point {p}: {x:?} versus reference {y:?}"
        );
    }
    assert_eq!(a.radii.len(), b.radii.len());
    for ((c, r), (d, s)) in a.radii.iter().zip(&b.radii) {
        assert_eq!(c, d);
        assert!(
            (r - s).abs() <= 1e-9,
            "Radius {c}: {r} versus reference {s}"
        );
    }
}
