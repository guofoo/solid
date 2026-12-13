//! The sketch solver's work on this thread, in counts (N-078: a cost is counted, never timed):
//! the platform's solves, their iterations, their row evaluations (the iterations, at least one,
//! times the system's rows), and the settles of a stored pose (N-119), the second ones (without
//! the holds) among them. A test takes the count around one step of a person's.
use makepad_csg_cad::constrain as cad;
use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    pub calls: usize,
    pub iterations: usize,
    pub rows: usize,
    pub settles: usize,
    pub second: usize,
}

thread_local! {
    static WORK: Cell<Work> = const { Cell::new(Work { calls: 0, iterations: 0, rows: 0, settles: 0, second: 0 }) };
}

/// The work counted on this thread since the last take; the count starts again at nothing.
pub fn take() -> Work {
    WORK.with(Cell::take)
}

/// Read a span within a larger measurement without resetting its counts.
pub fn calls() -> usize {
    WORK.get().calls
}

fn add(count: impl FnOnce(&mut Work)) {
    WORK.with(|work| {
        let mut w = work.get();
        count(&mut w);
        work.set(w);
    });
}

/// One settle begins; `second`: the one without the holds, after the first.
pub(crate) fn settle(second: bool) {
    add(|w| {
        w.settles += 1;
        w.second += usize::from(second);
    });
}

/// The platform's solve, counted.
pub(crate) trait Counted {
    fn counted(&mut self, options: &cad::Options) -> cad::Report;
}

impl Counted for cad::System {
    fn counted(&mut self, options: &cad::Options) -> cad::Report {
        let report = self.solve(options);
        let rows = self.constraints.len();
        add(|w| {
            w.calls += 1;
            w.iterations += report.iterations;
            w.rows += report.iterations.max(1) * rows;
        });
        report
    }
}
