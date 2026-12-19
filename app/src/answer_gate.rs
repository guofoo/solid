//! Tests only: the answers of the window's workers held and released by kind, so that a test
//! takes them in an order it chooses instead of the order a busy machine happens to give
//! (refreshflake). The workers go on building; only the window's taking of their answers is
//! held. A kind is let through whole, or for a number of messages (one message is one reply
//! of a display worker, or one part's history), then held again (refreshflake2). With no gate
//! in place (the program, and every other test) nothing changes.

use super::*;
use solid_engine::{Built, Worker};
use std::collections::{HashMap, HashSet, VecDeque};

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
    /// Actual worker submissions, independent of revisions and the number of bodies.
    pub(crate) root_jobs: usize,
    pub(crate) nested_jobs: usize,
    pub(crate) held: HashSet<Answer>,
    /// A kind let through for this many more messages, then held.
    budget: HashMap<Answer, usize>,
    display: VecDeque<(Built, bool)>,
    nested: VecDeque<(Built, bool)>,
    history: VecDeque<history::EvaluatedPart>,
    previews: VecDeque<Built>,
    /// The history request whose answers were last let through.
    released: Option<(u64, u64, Vec<ItemId>)>,
    /// Bodies whose final answers stay in the gate while every other answer is let through: a
    /// long exact build the window is still waiting for (review AI, finding 1; N-159).
    pub(crate) withheld: HashSet<ItemId>,
}

impl AnswerGate {
    pub(crate) fn holding_all() -> Self {
        let gate = Self { held: ANSWERS.into_iter().collect(), ..Default::default() };
        #[cfg(feature = "testtime")]
        gate.record_holds();
        gate
    }

    #[cfg(feature = "testtime")]
    pub(crate) fn record_holds(&self) {
        solid_engine::testtime::gate(ANSWERS.map(|kind| self.held.contains(&kind)), &self.withheld);
    }

    /// A final answer for a withheld body: kept until the body is no longer withheld.
    fn kept(&self, built: &Built, last: bool) -> bool {
        last && built.bodies.iter().any(|(id, _)| self.withheld.contains(id))
    }

    /// The first answer in this queue that may be let through.
    fn next(&self, queue: &VecDeque<(Built, bool)>) -> Option<usize> {
        queue.iter().position(|(built, last)| !self.kept(built, *last))
    }

    /// One message of this kind was let through: count it against the kind's budget.
    fn spent(&mut self, answer: Answer) {
        if let Some(left) = self.budget.get_mut(&answer) {
            *left -= 1;
            if *left == 0 {
                self.budget.remove(&answer);
                self.held.insert(answer);
                #[cfg(feature = "testtime")]
                self.record_holds();
            }
        }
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
        let gate = self.gate.as_mut().unwrap();
        let at = gate.next(&gate.display)?;
        let reply = gate.display.remove(at)?;
        gate.spent(Answer::Display);
        Some(reply)
    }

    pub(crate) fn gated_nested(&mut self) -> Option<(Built, bool)> {
        self.fill_gate();
        if !self.gate_open(Answer::Nested) { return None; }
        let gate = self.gate.as_mut().unwrap();
        let at = gate.next(&gate.nested)?;
        let reply = gate.nested.remove(at)?;
        gate.spent(Answer::Nested);
        Some(reply)
    }

    pub(crate) fn gated_history(&mut self) -> Vec<history::EvaluatedPart> {
        self.fill_gate();
        let mut answers = Vec::new();
        let current = (self.root_builds.revision, self.doc.revision());
        while self.gate_open(Answer::History) {
            let gate = self.gate.as_mut().unwrap();
            let Some(answer) = gate.history.pop_front() else { break };
            // A history for an earlier round is passed on (the window drops it) and not counted.
            if (answer.revision, answer.document) == current { gate.spent(Answer::History); }
            answers.push(answer);
        }
        answers
    }

    /// The repair previews come with the histories they follow and are not counted.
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

    /// The kinds with a message waiting in the gate.
    pub(crate) fn gate_waiting(&mut self) -> Vec<Answer> {
        self.fill_gate();
        let gate = self.gate.as_ref().unwrap();
        ANSWERS.into_iter().filter(|answer| match answer {
            Answer::Display => gate.next(&gate.display).is_some(),
            Answer::Nested => gate.next(&gate.nested).is_some(),
            Answer::History => !gate.history.is_empty() || !gate.previews.is_empty(),
        }).collect()
    }

    /// The histories of the present round waiting in the gate.
    pub(crate) fn gate_histories(&mut self) -> usize {
        self.fill_gate();
        let current = (self.root_builds.revision, self.doc.revision());
        self.gate.as_ref().unwrap().history.iter().filter(|a| (a.revision, a.document) == current).count()
    }

    /// Let this kind through for the next take of answers; a history is marked as let through.
    pub(crate) fn gate_release(&mut self, answer: Answer) {
        let request = self.history.request.clone();
        let gate = self.gate.as_mut().unwrap();
        gate.held.remove(&answer);
        #[cfg(feature = "testtime")]
        gate.record_holds();
        gate.budget.remove(&answer);
        if answer == Answer::History { gate.released = request; }
    }

    /// Let `count` messages of this kind through, then hold it again.
    pub(crate) fn gate_release_some(&mut self, answer: Answer, count: usize) {
        self.gate_release(answer);
        self.gate.as_mut().unwrap().budget.insert(answer, count);
    }

    pub(crate) fn gate_hold_all(&mut self) {
        let gate = self.gate.as_mut().unwrap();
        gate.held = ANSWERS.into_iter().collect();
        gate.budget.clear();
        #[cfg(feature = "testtime")]
        gate.record_holds();
    }
}
