//! The invariant every Trim of the model's tests passes through (trim2, rounds four and
//! five): `checked_trim`. Shared by every test file that trims.
#![allow(dead_code)]
use solid_engine::{Constraint, Constraint::*, Curve, P2};
use solid_model::{Document, ItemId};

/// How many Trims the invariant below has checked, over every Trim of every table.
pub(crate) static MOVED_CHECKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// How many curves through the cut place each checked Trim had, and how many Trims the
/// freedoms check compared (every one).
pub(crate) static FREEDOMS_CHECKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The freedoms of `curves` within the sketch: how far they can move as the sketch allows,
/// the freedom of the whole less its freedom with each of their points fixed and each circle's
/// size fixed (the motions projected onto those curves).
pub(crate) fn freedoms_of(g: &solid_engine::SketchGeometry, curves: &[u32]) -> usize {
    let all = g.inspect(None).map(|s| s.freedom).unwrap_or(usize::MAX);
    let mut fixed = g.clone();
    let mut next = 1_000_000;
    for &(id, c) in &g.curves {
        if !curves.contains(&id) {
            continue;
        }
        let points: Vec<u32> = match c {
            Curve::Line { a, b } => vec![a, b],
            Curve::Circle { center, radius } => {
                next += 1;
                fixed.constraints.push((next, Diameter(id, 2. * radius)));
                vec![center]
            }
            Curve::Arc { center, start, end, .. } => vec![center, start, end],
        };
        for p in points {
            next += 1;
            fixed.constraints.push((next, Fix(p)));
        }
    }
    let rest = fixed.inspect(None).map(|s| s.freedom).unwrap_or(usize::MAX);
    all - rest
}

/// Trim, and hold the invariant of the fourth and fifth rounds on the SAVED document:
/// - every relation that names no piece of the curve cut, no point of it and no new end is
///   what it was, field for field (id, kind, operands, value);
/// - every relation after the cut either was in the sketch before (the same id, the same
///   relation), or names a piece of the curve that was cut, or ties a new end to a curve it
///   was cut against, and a new end has one such tie at most;
/// - every curve the trim did not cut is the same curve on the same points, with the
///   freedoms it had (`freedoms_of`): the same, or more where a relation that went with the
///   cut curve had held it, never fewer.
/// Every Trim of these tables passes here.
pub(crate) fn checked_trim(d: &mut Document, s: ItemId, k: u32, at: P2) -> Result<String, String> {
    let old = d.sketch_geometry(s).unwrap();
    let answer = d.sketch_trim(s, k, at);
    if answer.is_err() {
        return answer;
    }
    let saved = Document::from_json(&d.to_json()).map_err(|e| format!("reopen: {e}"))?;
    let now = saved.sketch_geometry(s).unwrap();
    let existed = |c: u32| old.curves.iter().any(|r| r.0 == c);
    // The pieces of the curve that was cut: its id, if a piece kept it, and every new curve.
    let pieces: Vec<u32> = now.curves.iter().map(|r| r.0).filter(|&c| c == k || !existed(c)).collect();
    let piece_ends: Vec<u32> = now.curves.iter().filter(|r| pieces.contains(&r.0)).filter_map(|r| r.1.ends()).flat_map(|(a, b)| [a, b]).collect();
    let old_points: Vec<u32> = old.curves.iter().filter(|r| r.0 == k).flat_map(|r| solid_model_points(r.1)).collect();
    let uncut: Vec<u32> = old.curves.iter().map(|r| r.0).filter(|&c| c != k && now.curves.iter().any(|r| r.0 == c)).collect();
    // What names nothing of the cut is what it was, field for field.
    for &(id, c) in &old.constraints {
        let (points, curves) = c.operands();
        let of_cut = curves.iter().any(|c| *c == k || pieces.contains(c))
            || points.iter().any(|p| old_points.contains(p) || piece_ends.contains(p));
        if !of_cut && !now.constraints.contains(&(id, c)) {
            let is = now.constraints.iter().find(|r| r.0 == id);
            return Err(format!("invariant: relation {id} {c:?} names nothing of the cut and is now {is:?}"));
        }
    }
    let mut tied: Vec<u32> = Vec::new();
    for &(id, c) in &now.constraints {
        if old.constraints.contains(&(id, c)) {
            continue;
        }
        let (points, curves) = c.operands();
        let names_piece = curves.iter().any(|c| pieces.contains(c));
        let tie = |c: &Constraint| match *c {
            PointOn(p, on) | ArcContact(p, on) => Some((p, on)),
            TangentAt(a, b, p) if pieces.contains(&a) && !pieces.contains(&b) => Some((p, b)),
            TangentAt(a, b, p) if pieces.contains(&b) && !pieces.contains(&a) => Some((p, a)),
            _ => None,
        };
        let ties_new_end = tie(&c).is_some_and(|(p, on)| piece_ends.contains(&p) && existed(on) && on != k);
        if ties_new_end {
            let (p, _) = tie(&c).unwrap();
            if tied.contains(&p) {
                return Err(format!("invariant: Point {p}, a new end, is tied twice: {c:?} and before it"));
            }
            tied.push(p);
        }
        if !names_piece && !ties_new_end {
            let _ = points;
            return Err(format!("invariant: relation {id} {c:?} after the cut was not there before, names no piece of the curve cut and ties no new end to its cutter"));
        }
    }
    // The same curve on the same points: a line or arc may be stored the other way round, and
    // a circle's radius is solved, not named.
    let points = |c: Curve| -> (u8, Vec<u32>) {
        match c {
            Curve::Line { a, b } => (0, { let mut v = vec![a, b]; v.sort(); v }),
            Curve::Circle { center, .. } => (1, vec![center]),
            Curve::Arc { center, start, end, .. } => (2, { let mut v = vec![start, end]; v.sort(); v.insert(0, center); v }),
        }
    };
    for &(id, c) in &old.curves {
        if id == k {
            continue;
        }
        match now.curves.iter().find(|r| r.0 == id) {
            Some(r) if points(r.1) == points(c) => {}
            other => return Err(format!("invariant: Curve {id}, which was not cut, was {c:?} and is {:?}", other.map(|r| r.1))),
        }
    }
    // The freedoms of the curves not cut: the same, or more where a relation that went had held
    // one of them; never fewer.
    let (before, after) = (freedoms_of(&old, &uncut), freedoms_of(&now, &uncut));
    // More is allowed only where something that held them went: a relation of the cut, or the
    // cut curve itself where it shared a point with one of them (an arc's ends lie on its circle).
    let uncut_points: Vec<u32> = old.curves.iter().filter(|r| uncut.contains(&r.0)).flat_map(|r| solid_model_points(r.1)).collect();
    let freed = old.constraints.iter().any(|&(id, _)| !now.constraints.iter().any(|r| r.0 == id))
        || old_points.iter().any(|p| uncut_points.contains(p));
    // A new end that is another curve's end (two ends at one place, the one tie there) holds
    // that end on the cut curve: one freedom each, at most. Nothing else may take one.
    let shared = piece_ends.iter().filter(|p| !old_points.contains(p) && uncut_points.contains(p)).collect::<std::collections::BTreeSet<_>>().len();
    if after + shared < before || (after > before && !freed) {
        return Err(format!("invariant: the curves not cut had {before} freedoms and have {after} ({shared} of their ends are new ends of the cut)"));
    }
    FREEDOMS_CHECKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    // `SOLID_TRIM_CHECKS=1` counts the Trims this invariant checked, a line each.
    if std::env::var_os("SOLID_TRIM_CHECKS").is_some() {
        eprintln!("TRIM-CHECKED field-for-field, one tie, freedoms");
    }
    MOVED_CHECKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    answer
}

/// The points a curve is made on.
pub(crate) fn solid_model_points(c: Curve) -> Vec<u32> {
    match c {
        Curve::Line { a, b } => vec![a, b],
        Curve::Circle { center, .. } => vec![center],
        Curve::Arc { center, start, end, .. } => vec![center, start, end],
    }
}


/// `sketch_trim` through the invariant, for any test that trims.
pub(crate) trait Checked {
    fn trim_checked(&mut self, s: ItemId, k: u32, at: P2) -> Result<String, String>;
}

impl Checked for Document {
    fn trim_checked(&mut self, s: ItemId, k: u32, at: P2) -> Result<String, String> {
        checked_trim(self, s, k, at)
    }
}
