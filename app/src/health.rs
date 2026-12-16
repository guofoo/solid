//! What the status says after the receipt (decisions N-137, N-159, N-163 and N-165): the
//! health of every part, made from the tree's marks and notices at every take. A part's health
//! is its failed rows and the notices of its rows that say something is missing or did nothing
//! (N-165, point 2); a full count is the tree's alone, and the bar says it only in the receipt
//! of the command whose own row it is. Nothing here is remembered from an answer or from an
//! earlier take: each is made again from the state, so a sentence cannot outlive its cause.
use super::combine::tree::{Mark, MarkedRow};
use super::{ItemId, State};
use std::collections::HashMap;

/// What the last receipt itself says of a row, as values (N-137, point 5): the failure of the
/// row it was made from, and the notice of the row whose count or warning it holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Holds {
    pub(crate) failure: Option<ItemId>,
    /// The row whose failure, with its reason, a command's words said ([`State::says_failure`]):
    /// only that is left out of its part's sentence; what the view shows of the part and what
    /// waits for the row stay (N-301: "Showing Mirror 1" after Return in Edges).
    pub(crate) said: Option<ItemId>,
    pub(crate) notice: Option<ItemId>,
    /// The row the command acted on (its own row, N-139 (a) as N-165 keeps it): the receipt is
    /// completed with that row's full count in the take the tree shows it.
    pub(crate) own: Option<ItemId>,
    /// Delete's first hint ("Shift+Delete removes the whole part"): said after the receipt only
    /// while nothing follows it.
    pub(crate) hint: bool,
}

impl Holds {
    /// The row a field's receipt is about, whose full count completes it (N-165, point 4): the
    /// field's row, except for a rename, whose receipt is the rename alone (N-175 (2): "Renamed
    /// to Corner holes. 4 of 4 holes cut" was true and one sentence too many).
    pub(crate) fn field_own(field: crate::fields::Field, owner: ItemId) -> Option<ItemId> {
        (!matches!(field, crate::fields::Field::Name | crate::fields::Field::PartName)).then_some(owner)
    }
}

/// Delete's hint, the first time a feature row is deleted.
pub(crate) const DELETE_HINT: &str = "Shift+Delete removes the whole part";

/// The most parts said by name; the rest are counted.
const PARTS_SAID: usize = 3;
/// The most notices said by row; the rest are counted.
const NOTICES_SAID: usize = 3;

/// A piece of status1 put out, to see the table fail without it (N-103).
#[cfg(test)]
pub(crate) fn out(piece: &str) -> bool { std::env::var_os(piece).is_some() }

#[cfg(test)]
thread_local! {
    /// How many parts' sentences the health has made (status1, the cost of one edit).
    pub(crate) static SENTENCES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// A row's notice, classed where it is made (`State::row_notice`): `short` when it says that
/// something is missing or did nothing, and so is health (N-165).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Notice {
    pub(crate) words: String,
    pub(crate) short: bool,
}

impl State {
    /// A command's words that say `row`'s failure themselves: recorded as a value, so the
    /// health does not say it again (N-137, point 5), and says the rest of its part's sentence
    /// (N-301).
    pub(crate) fn says_failure(&self, row: ItemId, words: String) -> String {
        self.receipt_holds.set(Holds { said: Some(row), ..self.receipt_holds.get() });
        words
    }

    /// The health: for each part, in the tree's order, that has a row marked failed or waiting,
    /// its sentence, then the notices of its rows that say something is missing (N-165); the
    /// first three parts and the first three notices, then the rest counted. `holds`: what the
    /// receipt already says itself (a failure, a row's notice).
    #[cfg(test)]
    pub(crate) fn health(&self, rows: &[MarkedRow], holds: Holds) -> Vec<String> {
        self.health_pieces(rows, holds).into_iter().map(|piece| piece.words).collect()
    }

    pub(crate) fn health_pieces(&self, rows: &[MarkedRow], holds: Holds) -> Vec<RowPiece> {
        let held = holds.failure;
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
        // While a sketch is open or a question stands, the bar is theirs: the tree marks the
        // rows, and the command that ends the sketch or answers the question says the health
        // again (N-159, an exception to N-137 (ii)). A question to discard unsaved changes (New,
        // Open, Close ...) is one (N-163): the bar keeps it while it stands and is armed.
        #[cfg(test)]
        let holds_bar = !out("STATUS1_OUT_HOLD");
        #[cfg(not(test))]
        let holds_bar = true;
        if holds_bar && (self.editor.is_some() || self.delete_question.is_some() || self.confirm_discard.is_some()) { return Vec::new(); }
        let mut sentences = Vec::new();
        let mut more = 0;
        let mut other_failures = Vec::new();
        let mut parts_named = 0;
        let (mut notices, mut more_notices) = (0, Vec::new());
        for (part, list) in parts.iter() {
            // The part's rows whose notice, as the tree shows it now, says something is missing.
            let short: Vec<_> = list.iter().filter(|r| matches!(r.mark, Mark::Built | Mark::Building) && holds.notice != Some(r.id))
                .filter_map(|r| self.row_notice(r.id).filter(|n| n.short).map(|n| (r.id, n)))
                .filter_map(|(id, n)| Some(RowPiece::one(id, format!("{}: {}", self.doc.item(id)?.name, n.words)))).collect();
            #[cfg(test)]
            let short = if out("STATUS1_OUT_SHORT_HEALTH") { Vec::new() } else { short };
            #[cfg(test)]
            if out("STATUS1_OUT_EVERY_PART") && !self.history.installed_at.get(part).is_some_and(|&r| r == self.doc.revision())
                && !list.iter().any(|r| r.mark == Mark::Failed && !self.history.parts.contains_key(part)) { continue; }
            let causes: Vec<ItemId> = list.iter().filter(|r| r.mark == Mark::Failed).map(|r| r.id).collect();
            // A part whose rows only wait for another part's failure is counted in that part's
            // sentence (refreshflake2, S2); one that waits for a row the tree does not mark
            // failed says so itself.
            let mut owners = causes.clone();
            let sentence = if causes.is_empty() {
                list.iter().find_map(|r| match r.mark {
                    Mark::Waiting(cause) if !failed.contains(&cause) => {
                        owners.push(r.id);
                        Some(format!("{} waits for {}", self.doc.item(r.id)?.name, self.doc.item(cause)?.name))
                    }
                    _ => None,
                })
            } else {
                self.part_sentence(*part, list, &causes, &waiting, held, holds.said)
            };
            let said = match sentence {
                Some(words) if parts_named < PARTS_SAID => {
                    sentences.push(RowPiece { words, owners });
                    parts_named += 1;
                    true
                }
                Some(_) => { more += 1; other_failures.extend(owners); false }
                None => true,
            };
            for notice in short {
                if said && notices < NOTICES_SAID { sentences.push(notice); notices += 1 } else { more_notices.extend(notice.owners) }
            }
        }
        if more > 0 {
            let words = if more == 1 { "1 more part has failed features".into() } else { format!("{more} more parts have failed features") };
            sentences.push(RowPiece { words, owners: other_failures });
        }
        if !more_notices.is_empty() {
            let words = match more_notices.len() {
                1 => "1 more row has a notice".into(),
                n => format!("{n} more rows have notices"),
            };
            sentences.push(RowPiece { words, owners: more_notices });
        }
        sentences
    }

    /// The receipt's own row's full count, as the tree shows it now (N-139 (a), N-165 point
    /// 4): empty where the receipt names no row, says that row's notice itself, or the tree shows
    /// no full count for it (a short one is health).
    pub(crate) fn own_notice(&self, rows: &[MarkedRow], holds: Holds) -> Vec<String> {
        #[cfg(test)]
        if out("STATUS1_OUT_OWN_COUNT") { return Vec::new(); }
        let Some(own) = holds.own.filter(|&own| holds.notice != Some(own)) else { return Vec::new() };
        if !rows.iter().any(|r| r.id == own && !r.heading && matches!(r.mark, Mark::Built | Mark::Building)) { return Vec::new(); }
        self.row_notice(own).filter(|n| !n.short).map(|n| n.words).into_iter().collect()
    }

    /// A selected failure's stock belongs with the selection. Putting
    /// it after the repair instructions lets a narrow bar drop the name
    /// as another row. Recompute it when the history arrives (N-425).
    pub(crate) fn selected_stock(&self, holds: Holds, rows: &[MarkedRow]) -> Option<String> {
        let id = holds.failure?;
        if self.properties_row() != Some((id, false)) { return None; }
        let part = rows.iter().find(|r| r.id == id && !r.heading && r.mark == Mark::Failed)?.part;
        // With several failures, the part's own sentence below already
        // identifies what survived at its root.
        if rows.iter().any(|r| r.part == part && r.id != id && !r.heading && r.mark == Mark::Failed) {
            return None;
        }
        let history = self.history.part_containing(id)?;
        history.rows.get(&id)?.mesh.as_ref()?;
        let shown = Self::shown_row(&self.doc, id, history)?;
        if shown.id == id { return None; }
        Some(if part == id && self.doc.item(part)?.visible {
            format!("Showing {}", shown.name)
        } else {
            format!("Properties measures {}", shown.name)
        })
    }

    /// One failing part's sentence, from its rows' marks and its history.
    fn part_sentence(&self, part: ItemId, rows: &[&MarkedRow], causes: &[ItemId],
        waiting: &HashMap<ItemId, usize>, held: Option<ItemId>, said: Option<ItemId>) -> Option<String> {
        #[cfg(test)]
        SENTENCES.with(|n| n.set(n.get() + 1));
        let name = |id: ItemId| self.doc.item(id).map_or(String::new(), |i| i.name.clone());
        // The selection identifies its stock and carries the failure itself.
        if causes.len() == 1 && held == Some(causes[0]) { return None; }
        // The receipt said this part's one failure and its reason (a command's words): the rest
        // of the sentence is said, the waiting counted by the row's name (N-301).
        let words_said = causes.len() == 1 && said == Some(causes[0]);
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
        let object = if words_said { name(causes[0]) } else if causes.len() == 1 { "it".into() } else { "them".into() };
        let waits = match count {
            0 => None,
            1 => Some(format!("1 feature waits for {object}")),
            n => Some(format!("{n} features wait for {object}")),
        };
        let part_name = self.doc.part_name(part).unwrap_or_else(|| name(part));
        // A hidden part shows nothing: "P is hidden" stands where "Showing Y" or "Nothing of P
        // is shown" would (N-159, review AI finding 2).
        let hidden = self.doc.item(part).is_some_and(|i| !i.visible);
        let nothing = || if hidden { format!("{part_name} is hidden") } else { format!("Nothing of {part_name} is shown") };
        let others: Vec<&&MarkedRow> = rows.iter().filter(|r| !causes.contains(&r.id)).collect();
        let checking = others.iter().any(|r| matches!(r.mark, Mark::Checking | Mark::Building));
        // The cause's own words, said only where one row failed and the receipt does not say it.
        let reason = (causes.len() == 1 && held != Some(causes[0]) && !words_said).then(|| self.own_reason(causes[0])).flatten();
        let failed = (!words_said).then_some(failed);
        let join = |pieces: &[Option<String>]| {
            let said = super::refresh::join_status(&pieces.iter().flatten().collect::<Vec<_>>());
            (!said.is_empty()).then_some(said)
        };
        let Some((root, history)) = self.part_history(part) else {
            // The part's history has not answered: what is known so far.
            let then = checking.then(|| format!("The features after {object} are being checked"));
            return join(&[failed, reason, waits, then]);
        };
        let Some(top) = history.rows.get(&root) else { return join(&[failed, reason, waits]) };
        if top.mesh.is_none() {
            // Nothing of the part could be built: what waits for it; that nothing is shown,
            // unless the window keeps the part's last good body on the screen.
            let kept = self.bodies.contains_key(&root);
            return match waits {
                Some(waits) => join(&[failed, Some(waits)]),
                None if kept && !hidden => join(&[failed, reason]),
                None => join(&[failed, reason, Some(nothing())]),
            };
        }
        if top.failure.is_some() {
            // The part's last row failed or waits, and passes on the body of the last row that
            // built: that row is on the screen.
            let showing = match Self::shown_row(&self.doc, root, history) {
                Some(_) if hidden => nothing(),
                Some(row) => format!("Showing {}", row.name),
                None => nothing(),
            };
            return join(&[failed, reason, Some(showing), waits]);
        }
        // The part built, the failed rows left out: say what else the tree shows of it.
        // A receipt that said the failure leaves "X failed" out, and with it "and is left out".
        let left_out = failed.map(|failed| format!("{failed} and {} left out", if causes.len() == 1 { "is" } else { "are" }));
        if waits.is_some() || checking { return join(&[left_out, waits]); }
        #[cfg(test)]
        if out("STATUS1_OUT_TRUE_CLAIM") {
            let heading = match self.rollback.filter(|_| others.iter().any(|r| r.mark == Mark::RolledBack)).and_then(|anchor| self.doc.item(anchor)) {
                Some(anchor) => format!("before {}", anchor.name),
                None => format!("of {part_name}"),
            };
            return join(&[left_out, Some(format!("Every other feature {heading} is built"))]);
        }
        // A repeat idle because a row of its chain is switched off reads as it did before its
        // mark (seed1, N-203): the row below it that is off makes " that is not suppressed".
        if others.iter().any(|r| !matches!(r.mark, Mark::Built | Mark::Suppressed | Mark::RolledBack | Mark::Idle(_))) {
            return join(&[left_out]);
        }
        let heading = match self.rollback.filter(|_| others.iter().any(|r| r.mark == Mark::RolledBack)).and_then(|anchor| self.doc.item(anchor)) {
            Some(anchor) => format!("before {}", anchor.name),
            None => format!("of {part_name}"),
        };
        let suppressed = if others.iter().any(|r| r.mark == Mark::Suppressed) { " that is not suppressed" } else { "" };
        join(&[left_out, Some(format!("Every other feature {heading}{suppressed} is built"))])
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
}

/// The rows to visit for this piece. A part can have several failures and
/// the health counts further rows together after the last one named.
#[derive(Clone, Debug, PartialEq, Default)]
pub(crate) struct RowPiece {
    pub(crate) words: String,
    pub(crate) owners: Vec<ItemId>,
}

impl RowPiece {
    pub(crate) fn one(id: ItemId, words: String) -> Self { Self { words, owners: vec![id] } }
}
