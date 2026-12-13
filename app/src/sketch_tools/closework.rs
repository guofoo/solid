//! Decide before the first trial, including the trial under a typed join cue.
use super::*;
use solid_model::{Sketch, SketchTie};

const LIMIT: usize = 14_000_000;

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
    /// N-268, extended grid. D is the largest of point, curve and
    /// constraint counts after allowing a side and two relations per side.
    /// The two cubes price whole-sketch solves and motion of a connected
    /// group. See work() for the measured families. At 7 ns/unit, 14M
    /// targets 98 ms of window CPU on the measurement machine. The old
    /// 64-curve or 64-constraint floor still applies to every edit.
    /// Worst kept on this grid: 57.82 ms, worst rate below 7 ns/unit.
    pub(crate) fn needs_worker(&self, sk: &Sketch, effect: &Effect) -> bool {
        crate::dimension_edit::large(sk) || self.work(sk, effect).units() > LIMIT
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
        let size = sk
            .points
            .len()
            .max(sk.curves.len())
            .saturating_add(sides)
            .max(sk.constraints.len().saturating_add(sides.saturating_mul(2)));
        let target = if join { d.join_target() } else { None };
        let ties = d
            .ties
            .iter()
            .flat_map(|(_, ties)| ties)
            .chain(target.into_iter().flat_map(|on| &on.ties));
        let curves = ties.clone().filter_map(|tie| match tie {
            SketchTie::Curve(k) => Some(*k),
            _ => None,
        });
        let points = d
            .placements
            .iter()
            .filter_map(|(_, at)| at.point)
            .chain(ties.filter_map(|tie| match tie {
                SketchTie::Point(p) => Some(*p),
                _ => None,
            }));
        // A projected edge is fixed. Pay for the contact, without walking
        // from every other point in the sketch. For a pending typed join
        // the cue has already picked the exact target.
        let contacts = d
            .part_snaps
            .len()
            .saturating_add(curves.clone().count())
            .saturating_add(target.map_or(0, |on| {
                on.ties
                    .iter()
                    .filter(|t| matches!(t, SketchTie::Edge(..)))
                    .count()
            }));
        let circle = curves.clone().any(|k| {
            sk.curves
                .iter()
                .any(|(id, c)| *id == k && matches!(c, solid_engine::Curve::Circle { .. }))
        });
        let points_count = points.clone().count();
        let trade = d.may_trade(effect);
        let joined = join || d.joined_side().is_some();
        let reached =
            if !(trade || joined) || (points_count == 0 && curves.clone().next().is_none()) {
                0
            } else {
                let mut g = sk.geometry();
                sk.hold_part(&mut g);
                trade_component::attached(&g, points, curves)
            };
        let free = if trade {
            sides.saturating_add(reached).min(32)
        } else {
            0
        };
        // Free rectangle 10 solves plus test replay. The middle arc took
        // 71 with replay and 14 drags. A circle in an Equal group took
        // 111 even without a drag. Point joints just share the vertex.
        // No trade: open tie 12, three arcs 21, joined point 10. Reserve
        // extra trials for the joined size and for curve attachments.
        let calls = if trade {
            (14 + 2 * free + 54 * usize::from(circle))
                .saturating_add(44usize.saturating_mul(contacts))
        } else if !joined
            && contacts == 0
            && sides <= 3
            && sk.constraints.is_empty()
            && matches!(effect, Effect::Path { .. })
            && points_count == 1
        {
            // A short open path sharing one existing vertex: one
            // insertion, 1–4 solves on the 63 and 90 curve outlines.
            4
        } else {
            (12 + 16 * usize::from(joined)).saturating_add(24usize.saturating_mul(contacts))
        };
        // Free lines use the Cartesian shortcut (60 lines, 6 ms).
        // On a curved tie the call allowance includes a fresh test edit
        // absent from the app (57/71 on the middle arc). A plain, free
        // polyline attached by one vertex cost 8 ms for 31 points.
        let mut price = size.saturating_pow(3);
        if sk
            .curves
            .iter()
            .all(|(_, c)| matches!(c, solid_engine::Curve::Line { .. }))
        {
            price /= 4;
        } else if trade && contacts > 0 {
            price = (price / 5).saturating_mul(4);
        }
        if !trade && contacts > 1 {
            // With several landings a failed insertion can diagnose
            // each contact and retry with ties, then without them
            // (three arcs, 42 calls, 28 ms or 316 ms on conflict).
            price = price.saturating_mul(contacts.saturating_add(2));
        }
        let group = if joined {
            reached.min(32).max(free)
        } else {
            free
        };
        let factor = if reached > 0 && contacts == 0 && sk.constraints.is_empty() {
            4
        } else {
            16
        };
        Work {
            calls,
            per_call: price.saturating_add(factor * group.pow(3)),
        }
    }

    // No drag loop on an open path, a sloping return, a closing arc or
    // a chain without opposing typed runs. Use the same pick as the trade.
    fn may_trade(&self, effect: &Effect) -> bool {
        if self.made.is_empty()
            || !matches!(
                effect,
                Effect::Add(Outline::Path { .. }) | Effect::Path { .. }
            )
        {
            return false;
        }
        let plan = self.relations(effect);
        let Some(chain) = &plan.chain else {
            return false;
        };
        let Some(axis) = plan.inferred.iter().find_map(|&r| chain.closing_axis(r)) else {
            return false;
        };
        let sides: Vec<_> = self
            .made
            .iter()
            .filter(|(i, _)| i + 1 < chain.far_corners.len())
            .map(|(_, side)| {
                (
                    side.length,
                    [side.to[0] - side.from[0], side.to[1] - side.from[1]],
                )
            })
            .collect();
        gives_way(&sides, axis).is_some()
    }
}

#[cfg(test)]
thread_local! {
    pub(crate) static WINDOW_COMMITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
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
    predicted: usize,
    per_call: usize,
}

#[cfg(test)]
pub(super) fn watch(d: &Drawing, doc: &Document, id: ItemId, effect: &Effect) -> Option<Count> {
    if WORKER.get() {
        return None;
    }
    WINDOW_COMMITS.set(WINDOW_COMMITS.get() + 1);
    if crate::dimension_edit::drawn_here() {
        return None;
    }
    let work = d.work(crate::features::sketch(doc, id)?, effect);
    Some(Count {
        before: solid_engine::solver_work::calls(),
        predicted: work.units(),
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
        // Count actual solves at the route's own price. Allow 25% above
        // the route for test-only replays of accepted trial edits. This
        // cannot detect a solver that gets slower per call (N-268).
        // A price too low for this sketch also understates this count:
        // the ceiling uses the same price per call as the route.
        let work = calls.saturating_mul(self.per_call);
        assert!(
            work <= LIMIT + LIMIT / 4,
            "window sketch commit: {calls} calls, {work} weighted"
        );
        // The explicit comparison mode tries every direction, including
        // those the product skips. It still pays the same ceiling above.
        assert!(
            try_every_direction() || work <= self.predicted,
            "window sketch commit: {calls} calls, {work} weighted, forecast {}",
            self.predicted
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
