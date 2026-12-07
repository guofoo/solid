//! What the status says after the receipt (decisions N-137 and N-139): the health of every
//! part, made from the tree's marks at every take, and the notices of the rows whose notice the
//! last edit changed, once it has settled. Nothing here is remembered from an answer: each is
//! made again from the state, so a sentence cannot outlive its cause.
use super::combine::tree::{Mark, MarkedRow};
use super::{ItemId, State};
use std::collections::HashMap;

/// What the last receipt itself says of a row, as values (N-137, point 5): the failure of the
/// row it was made from, and the notice of the row whose count or warning it holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Holds {
    pub(crate) failure: Option<ItemId>,
    pub(crate) notice: Option<ItemId>,
    /// Delete's first hint ("Shift+Delete removes the whole part"): said after the receipt only
    /// while nothing follows it.
    pub(crate) hint: bool,
}

/// Delete's hint, the first time a feature row is deleted.
pub(crate) const DELETE_HINT: &str = "Shift+Delete removes the whole part";

/// The most parts said by name; the rest are counted.
const PARTS_SAID: usize = 3;
/// The most notices said by row; the rest are counted.
const NOTICES_SAID: usize = 3;

/// A piece of status1 put out, to see the table fail without it (N-103).
#[cfg(test)]
fn out(piece: &str) -> bool { std::env::var_os(piece).is_some() }

#[cfg(test)]
thread_local! {
    /// How many parts' sentences the health has made (status1, the cost of one edit).
    pub(crate) static SENTENCES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The notices of every row when the last edit settled, and those of the present edit.
#[derive(Default)]
pub(crate) struct SettledNotices {
    /// The document's revision and the display's round of the present edit, once it settled.
    pub(crate) key: Option<(u64, u64)>,
    /// What the last edit settled to: the present edit's notices are compared with it.
    pub(crate) baseline: HashMap<ItemId, String>,
    /// What the present edit has settled to so far (an exact answer can refine it).
    pub(crate) latest: HashMap<ItemId, String>,
    /// A document was just opened: its first settled state gives the notices, and says none.
    pub(crate) opened: bool,
    /// The present edit is the opening's: its notices are the baseline itself.
    pub(crate) quiet: bool,
}

impl State {
    /// A command's words that say `row`'s failure themselves: recorded as a value, so the
    /// health does not say it again (N-137, point 5).
    pub(crate) fn says_failure(&self, row: ItemId, words: String) -> String {
        self.receipt_holds.set(Holds { failure: Some(row), ..self.receipt_holds.get() });
        words
    }

    /// The health: for each part, in the tree's order, that has a row marked failed or waiting,
    /// its sentence; the first three, then the rest counted. `held`: the row whose failure the
    /// receipt already says.
    pub(crate) fn health(&self, rows: &[MarkedRow], held: Option<ItemId>) -> Vec<String> {
        let mut parts: Vec<(ItemId, Vec<&MarkedRow>)> = Vec::new();
        for row in rows.iter().filter(|r| !r.heading) {
            match parts.last_mut() {
                Some((part, list)) if *part == row.part => list.push(row),
                _ => parts.push((row.part, vec![row])),
            }
        }
        let failed: std::collections::HashSet<ItemId> = rows.iter().filter(|r| r.mark == Mark::Failed).map(|r| r.id).collect();
        let mut waiting: HashMap<ItemId, usize> = HashMap::new();
        for row in rows {
            if let Mark::Waiting(cause) = row.mark { *waiting.entry(cause).or_default() += 1; }
        }
        // While a sketch of a part is open its rows show their failures and the sketch's own
        // words are the status: the part is said again when the sketch is finished.
        let editing = self.editor.as_ref().and_then(|e| super::combine::root_of(&self.doc, e.id)).map(|i| i.id);
        let mut sentences = Vec::new();
        let mut more = 0;
        for (part, list) in parts.iter().filter(|(part, _)| Some(*part) != editing) {
            #[cfg(test)]
            if out("STATUS1_OUT_EVERY_PART") && !self.history.installed_at.get(part).is_some_and(|&r| r == self.doc.revision())
                && !list.iter().any(|r| r.mark == Mark::Failed && !self.history.parts.contains_key(part)) { continue; }
            let causes: Vec<ItemId> = list.iter().filter(|r| r.mark == Mark::Failed).map(|r| r.id).collect();
            // A part whose rows only wait for another part's failure is counted in that part's
            // sentence (refreshflake2, S2); one that waits for a row the tree does not mark
            // failed says so itself.
            let sentence = if causes.is_empty() {
                list.iter().find_map(|r| match r.mark {
                    Mark::Waiting(cause) if !failed.contains(&cause) => Some(format!("{} waits for {}",
                        self.doc.item(r.id)?.name, self.doc.item(cause)?.name)),
                    _ => None,
                })
            } else {
                self.part_sentence(*part, list, &causes, &waiting, held)
            };
            let Some(sentence) = sentence else { continue };
            if sentences.len() < PARTS_SAID { sentences.push(sentence) } else { more += 1 }
        }
        match more {
            0 => {}
            1 => sentences.push("1 more part has failed features".into()),
            n => sentences.push(format!("{n} more parts have failed features")),
        }
        sentences
    }

    /// One failing part's sentence, from its rows' marks and its history.
    fn part_sentence(&self, part: ItemId, rows: &[&MarkedRow], causes: &[ItemId],
        waiting: &HashMap<ItemId, usize>, held: Option<ItemId>) -> Option<String> {
        #[cfg(test)]
        SENTENCES.with(|n| n.set(n.get() + 1));
        let name = |id: ItemId| self.doc.item(id).map_or(String::new(), |i| i.name.clone());
        // The receipt says this part's one failure itself (a failed row selected): nothing to add.
        if causes.len() == 1 && held == Some(causes[0]) { return None; }
        let failed = match causes {
            [one] if self.doc.item(*one).is_some_and(|i| matches!(i.kind, solid_model::Kind::Hole { .. }))
                && self.failures.get(one).is_some_and(solid_engine::BuildError::is_missing_pick) =>
                format!("{} lost its face and failed", name(*one)),
            [one] => format!("{} failed", name(*one)),
            [one, two] => format!("{} and {} failed", name(*one), name(*two)),
            [one, rest @ ..] => format!("{} and {} other features failed", name(*one), rest.len()),
            [] => return None,
        };
        let count: usize = causes.iter().map(|c| waiting.get(c).copied().unwrap_or(0)).sum();
        let object = if causes.len() == 1 { "it" } else { "them" };
        let waits = match count {
            0 => None,
            1 => Some(format!("1 feature waits for {object}")),
            n => Some(format!("{n} features wait for {object}")),
        };
        let part_name = self.doc.part_name(part).unwrap_or_else(|| name(part));
        let others: Vec<&&MarkedRow> = rows.iter().filter(|r| !causes.contains(&r.id)).collect();
        let checking = others.iter().any(|r| matches!(r.mark, Mark::Checking | Mark::Building));
        // The cause's own words, said only where one row failed and the receipt does not say it.
        let reason = (causes.len() == 1 && held != Some(causes[0])).then(|| self.own_reason(causes[0])).flatten();
        let join = |pieces: &[Option<String>]| super::refresh::join_status(&pieces.iter().flatten().collect::<Vec<_>>());
        let Some((root, history)) = self.part_history(part) else {
            // The part's history has not answered: what is known so far.
            let then = checking.then(|| format!("The features after {object} are being checked"));
            return Some(join(&[Some(failed), reason, waits, then]));
        };
        let Some(top) = history.rows.get(&root) else { return Some(join(&[Some(failed), reason, waits])) };
        if top.mesh.is_none() {
            // Nothing of the part could be built: what waits for it; that nothing is shown,
            // unless the window keeps the part's last good body on the screen.
            let kept = self.bodies.contains_key(&root);
            return Some(match waits {
                Some(waits) => join(&[Some(failed), Some(waits)]),
                None if kept => join(&[Some(failed), reason]),
                None => join(&[Some(failed), reason, Some(format!("Nothing of {part_name} is shown"))]),
            });
        }
        if top.failure.is_some() {
            // The part's last row failed or waits, and passes on the body of the last row that
            // built: that row is on the screen.
            let showing = match Self::shown_row(&self.doc, root, history) {
                Some(row) => format!("Showing {}", row.name),
                None => format!("Nothing of {part_name} is shown"),
            };
            return Some(join(&[Some(failed), reason, Some(showing), waits]));
        }
        // The part built, the failed rows left out: say what else the tree shows of it.
        let left_out = format!("{failed} and {} left out", if causes.len() == 1 { "is" } else { "are" });
        if waits.is_some() || checking { return Some(join(&[Some(left_out), waits])); }
        #[cfg(test)]
        if out("STATUS1_OUT_TRUE_CLAIM") {
            let heading = match self.rollback.filter(|_| others.iter().any(|r| r.mark == Mark::RolledBack)).and_then(|anchor| self.doc.item(anchor)) {
                Some(anchor) => format!("before {}", anchor.name),
                None => format!("of {part_name}"),
            };
            return Some(format!("{left_out}. Every other feature {heading} is built"));
        }
        if others.iter().any(|r| !matches!(r.mark, Mark::Built | Mark::Suppressed | Mark::RolledBack)) {
            return Some(left_out);
        }
        let heading = match self.rollback.filter(|_| others.iter().any(|r| r.mark == Mark::RolledBack)).and_then(|anchor| self.doc.item(anchor)) {
            Some(anchor) => format!("before {}", anchor.name),
            None => format!("of {part_name}"),
        };
        let suppressed = if others.iter().any(|r| r.mark == Mark::Suppressed) { " that is not suppressed" } else { "" };
        Some(format!("{left_out}. Every other feature {heading}{suppressed} is built"))
    }

    /// A failed row's own words: its build's reason, or how many of its holes were cut.
    fn own_reason(&self, id: ItemId) -> Option<String> {
        let error = self.failures.get(&id)?;
        let detail = error.hole_failure.as_ref().filter(|r| r.0.owner == id).and_then(|_| self.copies_cut(id));
        let reason = detail.map_or_else(|| error.message.clone(), |(_, words)| words).trim_end_matches('.').to_owned();
        Some(reason)
    }

    /// The history that speaks for a part: the part's own, or, rolled back, the history of the
    /// body shown in its place.
    fn part_history(&self, part: ItemId) -> Option<(ItemId, &solid_model::HistoryBuild)> {
        if let Some(history) = self.history.parts.get(&part) { return Some((part, history)); }
        let shown = self.rollback_body().filter(|&body| super::combine::root_of(&self.doc, body).is_some_and(|r| r.id == part))?;
        self.history.parts.get(&shown).map(|history| (shown, history))
    }

    /// The round is over: nothing is being built or checked, and every history asked for has
    /// answered.
    pub(crate) fn settled(&self, rows: &[MarkedRow]) -> bool {
        self.root_builds.pending.is_empty() && self.nested_builds.pending.is_empty()
            && !rows.iter().any(|r| matches!(r.mark, Mark::Checking | Mark::Building))
            && self.doc.roots().iter().filter(|r| r.is_body() && self.failures.contains_key(&r.id))
                .all(|r| self.history.parts.contains_key(&r.id))
            && self.history.request.as_ref().is_none_or(|(revision, document, roots)| *revision != self.root_builds.revision
                || *document != self.doc.revision() || roots.iter().all(|id| self.history.parts.contains_key(id)))
    }

    /// Every built row's notice now, in the tree's order: a repeat's count with its reasons, a
    /// combination's warning (`change_notice`).
    fn row_notices(&self, rows: &[MarkedRow]) -> Vec<(ItemId, String)> {
        rows.iter().filter(|r| !r.heading && r.mark == Mark::Built)
            .filter_map(|r| Some((r.id, self.change_notice(r.id)?))).collect()
    }

    /// When the state has settled: the notices that differ from those of the last settled
    /// edit, in the tree's order (the row the receipt speaks for left out), the first three
    /// and the rest counted. The present edit's settled notices are kept, and become the
    /// baseline when the next edit settles; a later answer of the same edit (an exact body)
    /// refines them, so what is said is a function of the two settled states. `None` when
    /// nothing settled, or nothing changed since this edit last settled.
    pub(crate) fn settle_notices(&mut self, rows: &[MarkedRow], held: Option<ItemId>) -> Option<Vec<String>> {
        let key = (self.doc.revision(), self.root_builds.revision);
        #[cfg(test)]
        if out("STATUS1_TRACE") {
            eprintln!("settle? {key:?} settled={} root={:?} nested={:?} marks={:?} request={:?} notices={:?}", self.settled(rows),
                self.root_builds.pending, self.nested_builds.pending,
                rows.iter().filter(|r| !matches!(r.mark, Mark::Built)).map(|r| (r.id, r.mark)).collect::<Vec<_>>(),
                self.history.request.as_ref().map(|r| (r.0, r.1)), self.row_notices(rows));
        }
        if !self.settled(rows) { return None; }
        let now = self.row_notices(rows);
        let notices = &mut self.settled_notices;
        if notices.key != Some(key) {
            notices.quiet = std::mem::take(&mut notices.opened);
            notices.baseline = std::mem::take(&mut notices.latest);
            notices.key = Some(key);
        } else if now.len() == notices.latest.len() && now.iter().all(|(id, note)| notices.latest.get(id) == Some(note)) {
            return None;
        }
        notices.latest = now.iter().cloned().collect();
        if notices.quiet { notices.baseline = notices.latest.clone(); }
        // Put out, every notice there is is said, changed or not.
        #[cfg(test)]
        if out("STATUS1_OUT_SETTLED_NOTICE") { notices.baseline.clear(); }
        let changed: Vec<String> = now.iter()
            .filter(|(id, note)| Some(*id) != held && self.settled_notices.baseline.get(id) != Some(note))
            .filter_map(|(id, note)| Some(format!("{}: {note}", self.doc.item(*id)?.name))).collect();
        let mut said: Vec<String> = changed.iter().take(NOTICES_SAID).cloned().collect();
        match changed.len().saturating_sub(NOTICES_SAID) {
            0 => {}
            1 => said.push("1 more row has a new notice".into()),
            n => said.push(format!("{n} more rows have new notices")),
        }
        Some(said)
    }
}
