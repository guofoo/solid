//! The steps whose solver work is counted (G4; decision N-078: calls, iterations and row
//! evaluations, never seconds), on the four sketches of review Z's table: the channel's, the
//! bracket's, the bushing's and `four-trim-main.solid`'s. The steps are review Z's (its cost probe,
//! `docs/notes/2026-12-06/review-z2-work/rz_cost.rs.txt`), each on a fresh copy of the opened
//! document, plus the two a person's window takes that the probe did not: an inspection
//! (`sketch_state`) and a drag's tick (the preview the window solves at each move, which stores
//! nothing). Shared with the build of `main` that wrote `settle_cost-main.tsv`.
#![allow(dead_code)]
use solid_engine::{solver_work, Constraint, Curve};
use solid_model::{Document, ItemId, Kind};
use std::path::Path;

pub const SKETCHES: [(&str, &str, ItemId); 4] = [
    ("channel", "docs/notes/2026-12-02/by-hand-5/channel.solid", 3),
    ("bracket", "tools/gate/parts/bracket.solid", 9),
    ("bushing", "docs/notes/2026-12-04/by-hand-9/parts/bushing.solid", 1),
    ("four-trim", "docs/notes/2026-12-05/review-t-work/four-trim-main.solid", 1),
];

/// One step: the sketch, what was done, whether its pose is stored (the edit was taken), and the
/// solver's work on this thread while it ran.
pub struct Step {
    pub sketch: &'static str,
    pub step: String,
    pub stored: bool,
    pub work: solver_work::Work,
}

impl Step {
    pub fn line(&self) -> String {
        let w = self.work;
        format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", self.sketch, self.step, self.stored, w.calls, w.iterations, w.rows, w.settles, w.second)
    }
}

fn counted<T>(run: impl FnOnce() -> T) -> (T, solver_work::Work) {
    solver_work::take();
    let value = run();
    (value, solver_work::take())
}

/// Every step on every sketch, in order.
pub fn steps(root: &Path) -> Vec<Step> {
    let mut out = Vec::new();
    for (sketch, file, s) in SKETCHES {
        let text = std::fs::read_to_string(root.join(file)).unwrap();
        let fresh = || Document::from_json(&text).unwrap();
        let mut push = |step: String, stored: bool, work| out.push(Step { sketch, step, stored, work });
        let d0 = fresh();
        let g = d0.sketch_geometry(s).unwrap();
        let lines: Vec<_> = g.curves.iter().filter(|(_, c)| matches!(c, Curve::Line { .. })).map(|(id, c)| (*id, *c)).collect();
        let at = |p: u32| g.points.iter().find(|(i, _)| *i == p).unwrap().1;

        let d = fresh();
        let ((), work) = counted(|| { d.sketch_state(s).unwrap(); });
        push("inspection".into(), false, work);

        // A relation: Horizontal and Vertical on each line, then Parallel of neighbours; the
        // first try, and the first of six that is taken (review Z tried 60 and found none).
        let mut cands = vec![];
        for (id, _) in &lines { cands.push(Constraint::Horizontal(*id)); cands.push(Constraint::Vertical(*id)); }
        for w in lines.windows(2) { cands.push(Constraint::Parallel(w[0].0, w[1].0)); }
        for (i, c) in cands.iter().take(6).enumerate() {
            let mut d = fresh();
            let (ok, work) = counted(|| d.sketch_constrain(s, *c).is_ok());
            if i == 0 || ok { push(format!("relation {c:?} {}", if ok { "taken" } else { "refused" }), ok, work); }
            if ok { break; }
        }
        // A size typed: the first dimension, 1% larger and 1% smaller.
        if let Some((id, v)) = g.constraints.iter().find_map(|(id, c)| c.dimension_value().map(|v| (*id, v))) {
            for f in [1.01, 0.99] {
                let mut d = fresh();
                let (ok, work) = counted(|| d.sketch_set_dimension(s, id, v * f).is_ok());
                push(format!("size {id} x{f} {}", if ok { "taken" } else { "refused" }), ok, work);
            }
        }
        // A Trim at the middle of each line: the first try, and the first of twelve that is taken
        // (review Z tried 40).
        for (i, (id, c)) in lines.iter().take(12).enumerate() {
            let Curve::Line { a, b } = c else { continue };
            let (pa, pb) = (at(*a), at(*b));
            let mid = [(pa[0] + pb[0]) / 2., (pa[1] + pb[1]) / 2.];
            let mut d = fresh();
            let (ok, work) = counted(|| d.sketch_trim(s, *id, mid).is_ok());
            if i == 0 || ok { push(format!("trim line {id} {}", if ok { "taken" } else { "refused" }), ok, work); }
            if ok { break; }
        }
        // Drags: each point moved 0.01 mm in x, the first 10 whose end is taken. The tick is the
        // window's preview of that move (its pose is shown and thrown away); the end stores it.
        let mut taken = 0;
        for (p, q) in g.points.iter().take(80) {
            let target = [q[0] + 0.01, q[1]];
            let mut d = fresh();
            let (ok, end) = counted(|| d.sketch_move_point(s, *p, target).is_ok());
            if !ok { continue; }
            let d = fresh();
            let Kind::Sketch(sk) = &d.item(s).unwrap().kind else { unreachable!() };
            let mut geometry = sk.geometry();
            sk.hold_part(&mut geometry);
            let (_, tick) = counted(|| sk.preview_point_move(&geometry, *p, target).is_ok());
            push(format!("drag tick point {p}"), false, tick);
            push(format!("drag end point {p}"), true, end);
            taken += 1;
            if taken == 10 { break; }
        }
    }
    out
}
