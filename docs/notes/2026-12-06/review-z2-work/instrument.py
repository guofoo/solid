#!/usr/bin/env python3
"""Reviewer Z: count the platform solver's work in a private copy (never a checkout).

Every `<cad::System>.solve(` in crates/engine/src/sketch becomes `.solve_c(`, which counts calls
and the Report's iterations. Settle calls and the 798c311f second settle's moves are recorded
where the copy has them.
"""
import os, re, sys
root = sys.argv[1]
lib = os.path.join(root, 'crates/engine/src/lib.rs')
s = open(lib).read()
if 'pub mod rz_count' not in s:
    s = s.replace('#![forbid(unsafe_code)]\n', '''#![forbid(unsafe_code)]

/// Reviewer Z's counters (private copy only).
pub mod rz_count {
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    use std::sync::Mutex;
    pub static CALLS: AtomicUsize = AtomicUsize::new(0);
    pub static ITERS: AtomicUsize = AtomicUsize::new(0);
    pub static ROWS: AtomicUsize = AtomicUsize::new(0);
    pub static SETTLES: AtomicUsize = AtomicUsize::new(0);
    pub static SECOND: AtomicUsize = AtomicUsize::new(0);
    /// (largest move of a held point, largest move of any other point) between the two settles.
    pub static MOVES: Mutex<Vec<(f64, f64)>> = Mutex::new(Vec::new());
    pub fn reset() { for c in [&CALLS, &ITERS, &ROWS, &SETTLES, &SECOND] { c.store(0, Relaxed); } MOVES.lock().unwrap().clear(); }
    pub fn read() -> [usize; 5] { [CALLS.load(Relaxed), ITERS.load(Relaxed), ROWS.load(Relaxed), SETTLES.load(Relaxed), SECOND.load(Relaxed)] }
    pub trait C { fn solve_c(&mut self, o: &makepad_csg_cad::constrain::Options) -> makepad_csg_cad::constrain::Report; }
    impl C for makepad_csg_cad::constrain::System {
        fn solve_c(&mut self, o: &makepad_csg_cad::constrain::Options) -> makepad_csg_cad::constrain::Report {
            let r = self.solve(o);
            CALLS.fetch_add(1, Relaxed); ITERS.fetch_add(r.iterations, Relaxed);
            ROWS.fetch_add(r.iterations.max(1) * self.constraints.len(), Relaxed);
            r
        }
    }
    pub fn record(still: &[u32], before: &[(u32, [f64; 2])], after: &[(u32, [f64; 2])]) {
        SECOND.fetch_add(1, Relaxed);
        let (mut h, mut o) = (0f64, 0f64);
        for (id, p) in after {
            if let Some((_, q)) = before.iter().find(|(i, _)| i == id) {
                let d = (p[0] - q[0]).hypot(p[1] - q[1]);
                if still.contains(id) { h = h.max(d) } else { o = o.max(d) }
            }
        }
        MOVES.lock().unwrap().push((h, o));
    }
}
''', 1)
    open(lib, 'w').write(s)

n = 0
for d, _, fs in os.walk(os.path.join(root, 'crates/engine/src/sketch')):
    for f in fs:
        if not f.endswith('.rs'): continue
        p = os.path.join(d, f)
        t = open(p).read()
        if '.solve(' not in t: continue
        k = t.count('.solve(')
        t = t.replace('.solve(', '.solve_c(')
        # trait in scope: after the inner doc comments / first line that is not //!
        lines = t.split('\n')
        i = 0
        while i < len(lines) and lines[i].startswith('//!'): i += 1
        lines.insert(i, '#[allow(unused_imports)] use crate::rz_count::C as _;')
        open(p, 'w').write('\n'.join(lines)); n += k
print('solve sites', n)

st = os.path.join(root, 'crates/engine/src/sketch/solver/settle.rs')
if os.path.exists(st):
    t = open(st).read()
    o = ') -> (Vec<(PointId, P2)>, Vec<(CurveId, f64)>, SettleOutcome) {\n'
    assert t.count(o) == 1
    t = t.replace(o, o + '    crate::rz_count::SETTLES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);\n')
    open(st, 'w').write(t)
    sv = os.path.join(root, 'crates/engine/src/sketch/solver.rs')
    t = open(sv).read()
    o = '        (points, radii, SettleOutcome::Floor(_)) => settle::settle(sketch, legacy, &[], &points, &radii),\n'
    if o in t:
        t = t.replace(o, '''        (points, radii, SettleOutcome::Floor(_)) => {
            let r = settle::settle(sketch, legacy, &[], &points, &radii);
            if std::env::var("RZ_NO_SECOND").is_ok() { (points, radii, SettleOutcome::Floor(0)) } else {
            let still_ids: Vec<u32> = still.to_vec();
            let b: Vec<(u32, [f64; 2])> = points.to_vec();
            let a: Vec<(u32, [f64; 2])> = r.0.to_vec();
            crate::rz_count::record(&still_ids, &b, &a);
            r }
        }
''')
        open(sv, 'w').write(t)
        print('second settle instrumented')
