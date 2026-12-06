//! Tests only: the answers of the window's workers held and released by kind, so that a test
//! takes them in an order it chooses instead of the order a busy machine happens to give
//! (refreshflake). The workers go on building; only the window's taking of their answers is
//! held. With no gate in place (the program, and every other test) nothing changes.

use super::*;
use solid_engine::{Built, Worker};
use std::collections::{HashSet, VecDeque};

/// The kinds of answer a round of building gives the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Answer {
    /// The display worker's bodies for the shown parts, previews and final answers.
    Display,
    /// The nested worker's bodies for rows inside a part.
    Nested,
    /// A failed part's history, and its repair previews.
    History,
}

pub(crate) const ANSWERS: [Answer; 3] = [Answer::Display, Answer::Nested, Answer::History];

#[derive(Default)]
pub(crate) struct AnswerGate {
    pub(crate) held: HashSet<Answer>,
    display: VecDeque<(Built, bool)>,
    nested: VecDeque<(Built, bool)>,
    history: VecDeque<history::EvaluatedPart>,
    previews: VecDeque<Built>,
    /// The history request whose answers were last let through.
    released: Option<(u64, u64, Vec<ItemId>)>,
}

impl AnswerGate {
    pub(crate) fn holding_all() -> Self {
        Self { held: ANSWERS.into_iter().collect(), ..Default::default() }
    }
}

impl State {
    /// Everything the workers have answered so far, into the gate's queues.
    fn fill_gate(&mut self) {
        let Some(gate) = self.gate.as_mut() else { return };
        while let Some(reply) = self.worker.as_ref().and_then(DisplayWorker::poll) { gate.display.push_back(reply); }
        while let Some(reply) = self.nested_worker.as_ref().and_then(DisplayWorker::poll) { gate.nested.push_back(reply); }
        gate.history.extend(self.history.receive.iter().flat_map(|rx| rx.try_iter()));
        if let Some(built) = self.failed_worker.as_ref().and_then(Worker::poll) { gate.previews.push_back(built); }
    }

    fn gate_open(&self, answer: Answer) -> bool {
        self.gate.as_ref().is_some_and(|gate| !gate.held.contains(&answer))
    }

    pub(crate) fn gated_display(&mut self) -> Option<(Built, bool)> {
        self.fill_gate();
        if !self.gate_open(Answer::Display) { return None; }
        self.gate.as_mut().unwrap().display.pop_front()
    }

    pub(crate) fn gated_nested(&mut self) -> Option<(Built, bool)> {
        self.fill_gate();
        if !self.gate_open(Answer::Nested) { return None; }
        self.gate.as_mut().unwrap().nested.pop_front()
    }

    pub(crate) fn gated_history(&mut self) -> Vec<history::EvaluatedPart> {
        self.fill_gate();
        if !self.gate_open(Answer::History) { return Vec::new(); }
        self.gate.as_mut().unwrap().history.drain(..).collect()
    }

    pub(crate) fn gated_preview(&mut self) -> Option<Built> {
        self.fill_gate();
        if !self.gate_open(Answer::History) { return None; }
        self.gate.as_mut().unwrap().previews.pop_front()
    }

    /// Whether every answer of this kind that the current round will give is in the gate's
    /// queue: a final answer for each body still pending, or the whole of the history last
    /// asked for. `None` when there is nothing of this kind to wait for.
    pub(crate) fn gate_has_all(&mut self, answer: Answer) -> Option<bool> {
        self.fill_gate();
        let gate = self.gate.as_ref().unwrap();
        let finals = |queue: &VecDeque<(Built, bool)>, builds: &combine::BuildList| {
            if builds.pending.is_empty() { return None; }
            let answered: HashSet<_> = queue.iter().filter(|(b, last)| *last && b.revision == builds.revision)
                .flat_map(|(b, _)| b.bodies.iter().map(|(id, _)| *id)).collect();
            Some(builds.pending.iter().all(|id| answered.contains(id)))
        };
        match answer {
            Answer::Display => finals(&gate.display, &self.root_builds),
            Answer::Nested => finals(&gate.nested, &self.nested_builds),
            Answer::History => {
                let request = self.history.request.clone().filter(|r| gate.released.as_ref() != Some(r))?;
                // The repair-preview worker answers once it has sent every history it was asked for.
                Some(gate.previews.iter().any(|b| b.revision == request.0))
            }
        }
    }

    /// Let this kind through for the next take of answers; a history is marked as let through.
    pub(crate) fn gate_release(&mut self, answer: Answer) {
        let request = self.history.request.clone();
        let gate = self.gate.as_mut().unwrap();
        gate.held.remove(&answer);
        if answer == Answer::History { gate.released = request; }
    }

    pub(crate) fn gate_hold_all(&mut self) {
        self.gate.as_mut().unwrap().held = ANSWERS.into_iter().collect();
    }
}
