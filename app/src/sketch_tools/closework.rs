//! Decide before the first trial, including the trial under a typed join cue.
use super::*;
use solid_model::{Sketch, SketchTie};

struct Work {
    per_call: usize,
    calls: usize,
}

impl Work {
    fn units(&self) -> usize {
        // Setup dominates tiny sketches. The two-contact crossing alone
        // took 7 ms even with no background curves. Allow 14 ms.
        self.calls.saturating_mul(self.per_call).max(2_000_000)
    }
}

impl Drawing {
    /// N-262. The grid's free rectangle took 10 calls, a tie to an arc 43
    /// (allow another 34 per contact), then two drags per connected point
    /// up to the 32-point budget. Cubic size best tracked the grid. The
    /// extra 16 component cubes cover the high cost per drag even on just
    /// eight Equal arcs with 31 connected points. On this machine 7 ns/unit
    /// covered the worst rate. 14 million leaves about a tenth of a second
    /// of window CPU, with 66.5 ms the worst retained commit measured.
    pub(crate) fn needs_worker(&self, sk: &Sketch, effect: &Effect) -> bool {
        if crate::dimension_edit::large(sk) {
            return true;
        }
        self.work(sk, effect).units() > 14_000_000
    }

    fn work(&self, sk: &Sketch, effect: &Effect) -> Work {
        let d = self.completed.as_deref().unwrap_or(self);
        let join = matches!(effect, Effect::CheckJoin);
        let sides = match effect {
            Effect::Path { segments, .. } => segments.len(),
            Effect::Add(Outline::Path { segments, .. }) => segments.len().saturating_add(1),
            Effect::CheckJoin => d.segments.len().saturating_add(1),
            _ => 4,
        };
        let contacts = d
            .ties
            .iter()
            .fold(d.part_snaps.len(), |n, (_, ties)| {
                n.saturating_add(ties.len())
            })
            .saturating_add(
                d.placements
                    .iter()
                    .filter(|(_, at)| at.point.is_some())
                    .count(),
            )
            .saturating_add(usize::from(join));
        let size = sk
            .points
            .len()
            .max(sk.curves.len())
            .saturating_add(sides)
            .max(sk.constraints.len().saturating_add(sides.saturating_mul(2)));
        // A pending join or projected edge can still introduce references.
        let old = if contacts == 0 {
            0
        } else if join || !d.part_snaps.is_empty() {
            sk.points.len()
        } else {
            d.reached(sk)
        };
        let free = sides.saturating_add(old).min(32);
        Work {
            calls: (10 + 2 * free).saturating_add(contacts.saturating_mul(34)),
            per_call: size.saturating_pow(3).saturating_add(16 * free.pow(3)),
        }
    }

    fn reached(&self, sk: &Sketch) -> usize {
        let mut g = sk.geometry();
        sk.hold_part(&mut g);
        let ties = self.ties.iter().flat_map(|(_, v)| v.iter());
        let points =
            self.placements
                .iter()
                .filter_map(|(_, at)| at.point)
                .chain(ties.clone().filter_map(|tie| match tie {
                    SketchTie::Point(p) => Some(*p),
                    _ => None,
                }));
        let curves = ties.filter_map(|tie| match tie {
            SketchTie::Curve(k) => Some(*k),
            _ => None,
        });
        trade_component::attached(&g, points, curves)
    }
}

#[cfg(test)]
thread_local! {
    static WORKER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
pub(crate) fn on_worker() {
    WORKER.set(true);
}

#[cfg(test)]
impl Drawing {
    pub(crate) fn collect_probes(&mut self) {
        self.worker_probes = PROBES.get();
    }
}

#[cfg(test)]
pub(super) struct Count {
    before: usize,
    per_call: usize,
}

#[cfg(test)]
pub(super) fn watch(d: &Drawing, doc: &Document, id: ItemId, effect: &Effect) -> Option<Count> {
    if WORKER.get() || crate::dimension_edit::drawn_here() {
        return None;
    }
    let work = d.work(crate::features::sketch(doc, id)?, effect);
    Some(Count {
        before: solid_engine::solver_work::calls(),
        per_call: work.per_call,
    })
}

#[cfg(test)]
impl Drop for Count {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }
        let calls = solid_engine::solver_work::calls() - self.before;
        // Price the actual solves at both cubic sizes. The most expensive
        // count retained on the grid was 13,762,560. Allow 25% for the
        // test-only fresh edit that checks the bytes of a reused trial.
        let work = calls.saturating_mul(self.per_call);
        assert!(
            work <= 17_203_200,
            "window sketch commit: {calls} calls, {work} weighted"
        );
    }
}

/// Direct document tests have no UI dispatcher. Run their counters and
/// comparison modes on the same thread as the real edit.
#[cfg(test)]
pub(crate) fn routed<T: Send + 'static>(
    d: &mut Drawing,
    doc: &mut Document,
    id: ItemId,
    effect: Effect,
    run: impl FnOnce(&mut Drawing, &mut Document, Effect) -> T + Send + 'static,
) -> T {
    let worker = d.needs_worker(crate::features::sketch(doc, id).unwrap(), &effect);
    let run = move |d: &mut Drawing, doc: &mut Document| run(d, doc, effect);
    if !worker {
        return run(d, doc);
    }
    let mut draft = std::mem::take(d);
    let mut file = std::mem::replace(doc, Document::new());
    let (send, receive) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        on_worker();
        let answer = run(&mut draft, &mut file);
        send.send((draft, file, answer)).unwrap();
    });
    let (draft, file, answer) = receive
        .recv_timeout(crate::worker_failures::GATE_WAIT)
        .expect("waiting for the drawing receipt and its saved edit");
    worker.join().unwrap();
    *d = draft;
    *doc = file;
    answer
}
