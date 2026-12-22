//! What the window shows: the status line, the scene, the tree, the panels and the title.

use super::*;
#[cfg(test)]
use crate::combine::tree::Mark;

/// Join complete status messages. Keep the punctuation a worker already supplied.
pub(crate) fn join_status(parts: &[impl AsRef<str>]) -> String {
    let mut status = String::new();
    for part in parts.iter().map(AsRef::as_ref).filter(|part| !part.is_empty()) {
        if !status.is_empty() {
            if !status.ends_with(['.', '?', '!']) { status.push('.'); }
            status.push(' ');
        }
        status.push_str(part);
    }
    #[cfg(test)]
    crate::tests::status::check_stops(parts, &status);
    status
}

/// What closes a status from which a row's notice was left: the rows marked in the tree say it.
pub(crate) const STATUS_MORE: &str = "There is more: select a marked row in the tree to read it";
/// The most lines the bar ever takes, of everything together (N-283, ruling 3).
pub(crate) const STATUS_LINES: usize = 3;
/// What ends a status the bar cuts in its last step (N-283, ruling 3).
pub(crate) const STATUS_CUT: &str = "…";

/// Keep the identifying ends of a name and leave the direction intact.
/// Two occurrences, even in wide letters, must fit the 483-point bar.
pub(crate) fn direction_name(name: &str, room: usize) -> String {
    let end = room * 3 / 10;
    let start = room - end;
    if name.chars().count() <= start + end + 1 {
        return name.to_owned();
    }
    let first = name.char_indices().nth(start).unwrap().0;
    let last = name.char_indices().rev().nth(end - 1).unwrap().0;
    format!("{}{STATUS_CUT}{}", &name[..first], &name[last..])
}
/// The bar's spacing between its widgets (`Bar` in `layout.rs`).
const BAR_SPACING: f64 = 4.;
/// The status's sides beyond its text: its padding (3 and 3) and its ground's margin (1).
const STATUS_SIDES: f64 = 7.;
/// The hint's sides beyond its text: its padding (3 and 3, `layout.rs`).
const HINT_SIDES: f64 = 6.;
/// The least room the hint is shown in, about a word's; with less it takes none.
const HINT_LEAST: f64 = 48.;

/// A status as it was made, in its pieces (review AS, ruling 1): the receipt (a command's
/// words, a prompt, a tip), then what rows of the tree say (a part's failure, a row's notice
/// or count), then what a worker reported. Only the rows' pieces are ever left out of the bar.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct StatusPieces {
    pub(crate) receipt: String,
    pub(crate) rows: Vec<crate::health::RowPiece>,
    /// A marked feature whose own Properties are on view, never a part
    /// heading or the operands of an active tool.
    pub(crate) shown: Option<ItemId>,
    // Only omitted owners matter. Capture their destinations with the
    // pieces so a width or hint change can fit a different suffix.
    hidden: std::collections::HashMap<ItemId, HiddenRow>,
    pub(crate) picking: bool,
    pub(crate) prompt: Option<&'static str>,
    pub(crate) after: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
struct HiddenRow {
    part: ItemId,
    heading: String,
    row: String,
    refused: bool,
}

impl StatusPieces {
    fn closing(&self, kept: usize) -> String {
        if self.hidden.is_empty() { return self.visible_closing(kept).into(); }
        let mut owners = Vec::new();
        let mut parts = Vec::new();
        let mut here = false;
        for &id in self.rows[kept..].iter().flat_map(|piece| &piece.owners) {
            if Some(id) == self.shown { here = true; continue; }
            if !owners.contains(&id) { owners.push(id); }
            if let Some(row) = self.hidden.get(&id) {
                if !parts.iter().any(|p: &&HiddenRow| p.part == row.part) { parts.push(row); }
            }
        }
        let Some(last) = parts.pop() else { return self.visible_closing(kept).into() };
        // The click's own receipt already directs the reader to show
        // this part. Complete that direction without giving it twice.
        if !self.picking && owners.len() == 1 && last.refused {
            return if here {
                format!("Read the notice in Properties, then select {} in the tree", last.row)
            } else {
                format!("Then select {} in the tree to read the notice", last.row)
            };
        }
        let mut show = last.heading.clone();
        if !parts.is_empty() {
            let others = parts.iter().map(|p| p.heading.as_str()).collect::<Vec<_>>().join(", ");
            show = format!("{others} and {show}");
        }
        let start = if self.picking { "There is more: leave the tool, show" }
            else if here { "Read the notice in Properties. Show" }
            else { "There is more: show" };
        let what = if owners.len() == 1 { &last.row }
            else if !parts.is_empty() && owners.iter().all(|id| self.hidden.contains_key(id)) { "their marked rows" }
            else { "the marked rows" };
        format!("{start} {show}, then select {what} in the tree")
    }

    fn visible_closing(&self, kept: usize) -> &'static str {
        // A feature picker consumes a tree click as an operand (N-355).
        if self.picking { return "There is more: leave the tool, then select a marked row in the tree to read it"; }
        let Some(shown) = self.shown else { return STATUS_MORE };
        let mut owners = self.rows[kept..].iter().flat_map(|p| &p.owners);
        if !owners.clone().any(|&id| id == shown) {
            "There is more: select another marked row in the tree to read it"
        } else if owners.all(|&id| id == shown) {
            "The rest is in Properties"
        } else {
            "The rest is in Properties and at the other marked rows in the tree"
        }
    }

    /// The status with the first rows kept, directing the reader to the rest.
    pub(crate) fn joined(&self, rows: usize) -> String {
        let more = (rows < self.rows.len()).then(|| self.closing(rows));
        let mut kept = self.rows[..rows].iter().map(|p| p.words.as_str());
        let pieces: Vec<&str> = std::iter::once(self.receipt.as_str()).chain(kept.next()).chain(self.prompt).chain(kept)
            .chain(self.after.iter().map(String::as_str)).chain(more.as_deref()).collect();
        join_status(&pieces)
    }
}

/// The rows' pieces of what the bar shows: the receipt, then the rows' pieces in order, each
/// whole or not at all, while the bar stays within three lines; then the closing words if a
/// piece was left out, counted in the three lines. A status not made of pieces is as said.
/// What still takes more than three lines is cut by [`cap_status`].
pub(crate) fn fit_status(said: &str, pieces: Option<&StatusPieces>, mut fits: impl FnMut(&str) -> bool) -> String {
    let Some(pieces) = pieces else { return said.to_owned() };
    if fits(said) { return said.to_owned(); }
    // A longer prefix can have a shorter closing.
    (1..pieces.rows.len()).rev().map(|n| pieces.joined(n)).find(|text| fits(text))
        .unwrap_or_else(|| pieces.joined(0))
}

// A no-break space can group digits in a name, as in “Load 1 400 N”.
fn bar_word_break(c: char) -> bool {
    c.is_whitespace() && !matches!(c, '\u{a0}' | '\u{2007}' | '\u{202f}')
}

/// The bar's last step (N-283, ruling 3), on what is about to be shown, whatever made it: a
/// text that takes more than three lines is cut at the end of the last word with which it fits,
/// and ends in "…". Its beginning is kept: a receipt's first words say what was done.
pub(crate) fn cap_status(text: &str, mut fits: impl FnMut(&str) -> bool) -> String {
    if fits(text) { return text.to_owned(); }
    let cut = |end: usize| format!("{}{STATUS_CUT}", text[..end].trim_end_matches([',', ';', ':', '.', ' ']));
    // The ends of words, in order; the longest cut that fits is found by halving.
    let ends: Vec<usize> = text.match_indices(bar_word_break).map(|(i, _)| i).collect();
    let (mut fit, mut over) = (None, ends.len());
    let mut low = 0;
    while low < over {
        let middle = (low + over) / 2;
        if fits(&cut(ends[middle])) { fit = Some(middle); low = middle + 1; } else { over = middle; }
    }
    match fit {
        Some(k) => cut(ends[k]),
        // Keep the letter fallback for oversized names, but never split
        // the first token if its parts were deliberately joined.
        None => {
            let first = &text[..ends.first().copied().unwrap_or(text.len())];
            if first.contains(char::is_whitespace) { return STATUS_CUT.to_owned(); }
            let letters: Vec<usize> = first.char_indices().map(|(i, _)| i).skip(1).collect();
            let k = letters.partition_point(|&end| fits(&cut(end)));
            if k == 0 { STATUS_CUT.to_owned() } else { cut(letters[k - 1]) }
        }
    }
}

struct BarFit {
    status: String,
    lift: f64,
    hint: Option<f64>,
    readout: String,
    below: f64,
}

/// The name a document shows in the title bar.
pub(crate) fn title_of(path: &Option<PathBuf>, modified: bool) -> String {
    let name = path.as_ref().and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy()).unwrap_or("Untitled".into());
    format!("{name}{} - Solid", if modified { " *" } else { "" })
}

/// N-264. Only the document and the position of the rollback bar determine
/// which feature repeats have nothing to repeat. A repeat switched off itself
/// is out of play too (repeats_nothing_for only asks about its inputs).
fn idle_repeats(doc: &Document, rollback: Option<ItemId>) -> Vec<(ItemId, ItemId)> {
    let rolled = rollback.map(|id| doc.rolled_back_rows(id)).unwrap_or_default();
    doc.tree_order().into_iter().filter_map(|id| {
        if rolled.contains(&id) || doc.item(id)?.suppressed { return None; }
        doc.repeats_nothing_for(id).map(|off| (id, off))
    }).collect()
}

impl App {
    pub(crate) fn status(&mut self, cx: &mut Cx, text: &str) {
        self.publish_answer(cx, text, self.displayed_revision != self.s.doc.revision());
    }

    /// The window's answer to what was typed in a field (`FieldExit::finish_displayed`, the one
    /// place a field's text is read). It stays the answer for the document's revision even when
    /// that revision is already drawn: a build of it that reports afterwards (an exact body, a
    /// failure) is added to it, not put in its place (by-hand 8: "abc" was answered with the
    /// Hole's earlier failure).
    pub(crate) fn field_answer(&mut self, cx: &mut Cx, text: &str) {
        self.publish_answer(cx, text, true);
    }

    /// A command's own words: the receipt, until the next command writes one (N-137). The
    /// health of the parts follows it at once, made from the state as it is now.
    fn publish_answer(&mut self, cx: &mut Cx, text: &str, keep: bool) {
        self.publish_with_target(cx, text, keep, None);
    }

    pub(super) fn hidden_row_answer(&mut self, cx: &mut Cx, id: ItemId, heading: &str) {
        let keep = self.displayed_revision != self.s.doc.revision();
        self.publish_with_target(cx, &format!("Show {heading} to select its rows"), keep, Some(id));
    }

    fn publish_with_target(&mut self, cx: &mut Cx, text: &str, keep: bool, refused: Option<ItemId>) {
        self.end_sketch_answer(cx);
        // The cancellation said earlier in this input stays beside a later receipt: a value,
        // set after the cancellation's own words were published, left out only where the
        // receipt is those words said again, whole; a receipt that holds them among others
        // keeps it (review AI, finding 7: a row renamed "Fillet cancelled").
        let visit = self.visit_notice.clone().filter(|notice| notice != text);
        let revision = self.s.doc.revision();
        self.hole_creation_notice = None;
        let holds = self.s.receipt_holds.take();
        let (answer, row) = self.s.split_row(text);
        let mut edit = EditStatus::new(revision, answer, keep, holds);
        edit.row = row;
        edit.refused_hidden_row = refused;
        edit.visit = visit;
        // N-357, law 5: what a click elsewhere took from a dimension's ask, at the head of the
        // click's own answer.
        edit.earlier.extend(self.ask_said.take().map(|said| said.words));
        let rows = self.s.marked_rows();
        edit.stock = self.s.selected_stock(holds, &rows);
        edit.health = self.s.health_pieces(&rows, holds);
        edit.notices = self.s.own_notice(&rows, holds);
        self.edit_status = Some(edit);
        self.answer_written();
        self.show_edit_status(cx);
    }

    /// A redraw can finish a replayed camera press. Replace just that
    /// answer, even if another held press has already answered after it.
    pub(super) fn cue_status(&mut self, cx: &mut Cx, text: String, view: Option<usize>) {
        if let (Some(index), Some(edit)) = (view, &mut self.edit_status) {
            if let Some(answer) = edit.earlier.get_mut(index) {
                *answer = text;
            } else {
                edit.answer = text;
            }
            self.show_edit_status(cx);
        } else {
            self.status(cx, &text);
        }
    }

    /// The receipt's words made again (a count that arrived after them, a hole's coordinates),
    /// what follows them kept.
    pub(crate) fn replace_receipt(&mut self, cx: &mut Cx, text: String) {
        let (text, row) = self.s.split_row(&text);
        match self.edit_status.as_mut() {
            Some(edit) => {
                edit.answer = text;
                // A replay or a name amendment can already have split
                // the selection. Only a fresh row replaces that piece.
                if row.is_some() { edit.row = row; }
                self.answer_written();
                self.show_edit_status(cx);
            }
            None => self.publish_answer(cx, &text, false),
        }
    }

    pub(crate) fn hole_status_ready(&mut self, cx: &mut Cx, text: String) {
        self.hole_creation_notice = None;
        let text = if self.s.hole_picking() { self.s.feature_pick_message(text) } else { text };
        if self.edit_status.as_ref().is_some_and(|e| e.revision == self.s.doc.revision()) {
            self.replace_receipt(cx, text);
        } else {
            self.publish_answer(cx, &text, true);
        }
    }

    /// A receipt that is not a row's (Save's, Undo's, Redo's) stands for its revision as a
    /// row's does, whether or not the display has already drawn that revision.
    pub(crate) fn receipt(&mut self, cx: &mut Cx, text: &str) {
        self.publish_answer(cx, text, true);
    }

    /// What a worker reported (a worker that stopped, a moved centreline): it follows the
    /// receipt and the health, and never takes their place, until the next receipt or report.
    pub(crate) fn build_status(&mut self, cx: &mut Cx, detail: String) {
        match self.edit_status.as_mut() {
            Some(edit) => {
                // A later report takes the place of an earlier one.
                edit.events = vec![detail].into_iter().filter(|d| !d.is_empty()).collect();
                self.show_edit_status(cx);
            }
            None => {
                // No command has spoken yet: the report stands with the health after it.
                let mut edit = EditStatus::new(self.s.doc.revision(), String::new(), false, Default::default());
                edit.health = self.s.health_pieces(&self.s.marked_rows(), Default::default());
                edit.events = vec![detail];
                self.edit_status = Some(edit);
                self.show_edit_status(cx);
            }
        }
    }

    /// The status written from its pieces, joined once.
    pub(super) fn show_edit_status(&mut self, cx: &mut Cx) {
        let Some(edit) = self.edit_status.as_ref() else { return };
        let message = edit.message();
        // Delete's hint counts as shown only once it has been on the bar (review AI, finding 5).
        if edit.holds.hint && !edit.follows() { self.s.delete_hint_shown = true; }
        #[cfg(test)]
        crate::tests::status::composed(&edit.health, edit.earlier.iter().map(String::as_str).chain([edit.last_answer().as_str()]).chain(edit.row.iter().map(|r| r.piece.words.as_str())).chain(edit.row.as_ref().and_then(|r| r.prompt)).chain(edit.notices.iter().map(String::as_str))
            .chain(edit.events.iter().map(String::as_str)));
        let prompt = edit.row.as_ref().and_then(|r| r.prompt);
        let rows: Vec<_> = edit.row.iter().map(|row| row.piece.clone()).chain(edit.health.iter().cloned())
            .chain(edit.notices.iter().map(|words| crate::health::RowPiece {
                words: words.clone(), owners: edit.holds.own.into_iter().collect(),
            })).collect();
        let picking = self.s.feature_pick.is_some();
        let shown = self.s.properties_row().and_then(|(id, heading)| (!heading && !picking &&
            self.s.pending_feature_name().is_none() && self.s.inputs().parts().is_empty() &&
            !(self.s.visit.is_some() && !self.s.inputs().rows().is_empty()) &&
            (self.s.failures.contains_key(&id) || self.s.row_notice(id).is_some())).then_some(id));
        let hidden = rows.iter().flat_map(|piece| &piece.owners).filter_map(|&id| {
            let (part, heading) = self.s.hidden_part(id)?;
            Some((id, HiddenRow {
                part, heading, row: self.s.doc.item(id)?.name.clone(), refused: edit.refused_hidden_row == Some(id),
            }))
        }).collect();
        let pieces = StatusPieces { receipt: edit.receipt(), rows, hidden, shown, picking, prompt, after: edit.events.clone() };
        #[cfg(test)]
        assert_eq!(pieces.joined(pieces.rows.len()), message, "the bar's pieces are not the status");
        self.show_status_keeping(cx, &message, Some(pieces));
    }

    /// The status made again from the state after a take or an edit: the health from the
    /// tree's marks and notices, and the receipt's own row's full count where the tree shows it
    /// (N-137, N-165). Nothing is kept from an earlier take. Written only when what follows the
    /// receipt changed.
    pub(crate) fn compose_status(&mut self, cx: &mut Cx) {
        #[cfg(test)]
        // The command's own words stay at the start (Delete's hint, said only while nothing
        // follows them, may go when the health comes).
        // The status as said, whole (the bar may show it cut), starts with them (smalls2).
        let primary = self.edit_status.as_ref().filter(|e| e.revision == self.s.doc.revision())
            .map(|e| join_status(&e.earlier.iter().chain([&e.answer]).collect::<Vec<_>>()))
            .filter(|answer| !answer.is_empty() && self.status_text().starts_with(answer));
        let rows = self.s.marked_rows();
        let holds = self.edit_status.as_ref().map(|e| e.holds).unwrap_or_default();
        let notices = self.s.own_notice(&rows, holds);
        let Some(edit) = self.edit_status.as_mut() else {
            // No command has spoken yet: the health is the status.
            let health = self.s.health_pieces(&rows, Default::default());
            let mut edit = EditStatus::new(self.s.doc.revision(), String::new(), false, Default::default());
            edit.health = health;
            if edit.follows() {
                self.edit_status = Some(edit);
                self.show_edit_status(cx);
            }
            return;
        };
        let health = self.s.health_pieces(&rows, edit.holds);
        let stock = self.s.selected_stock(edit.holds, &rows);
        let mut changed = health != edit.health || stock != edit.stock;
        edit.stock = stock;
        edit.health = health;
        changed |= notices != edit.notices;
        edit.notices = notices;
        if changed { self.show_edit_status(cx); }
        #[cfg(test)]
        if let Some(answer) = primary {
            crate::tests::status::receipt(&answer, &self.status_text());
        }
    }

    pub(crate) fn show_status(&mut self, cx: &mut Cx, text: &str) {
        self.end_sketch_answer(cx);
        self.show_status_keeping(cx, text, None);
    }

    pub(super) fn end_sketch_answer(&mut self, cx: &mut Cx) {
        self.pending_sketch_hint = None;
        if self.sketch_readout.take().is_some() {
            self.ui.widget(cx, ids!(hint)).set_visible(cx, !self.s.measuring());
            self.status_fitted = None;
            self.refit_bar(cx);
        }
    }

    pub(super) fn show_status_keeping(&mut self, cx: &mut Cx, text: &str, pieces: Option<StatusPieces>) {
        let closing;
        let (text, pieces) = match (&self.s.file, self.closing) {
            (Some(_), Closing::AfterSave(kind) | Closing::AfterCopy(kind)) => {
                closing = self.held_close_notice(kind);
                (closing.as_str(), None)
            }
            (Some(file), _) => (file.operation.message(), None),
            (None, _) => (text, pieces),
        };
        self.ui.widget(cx, ids!(hint)).set_visible(cx, self.sketch_readout.is_none() && !self.s.measuring());
        self.write_status_keeping(cx, text, pieces);
    }

    fn write_status_keeping(&mut self, cx: &mut Cx, text: &str, pieces: Option<StatusPieces>) {
        // N-423. Leave the answer itself alone. Fit the note as the
        // first part of the receipt so a narrow bar never loses it.
        let prefixed;
        let (text, pieces) = match self.wait_note() {
            Some(wait) if self.waiting_for_ask() => (wait, None),
            Some(note) => {
                let pieces = pieces.map(|mut p| {
                    p.receipt = join_status(&[note, &p.receipt]);
                    p
                });
                prefixed = join_status(&[note, text]);
                (prefixed.as_str(), pieces)
            }
            None => (text, pieces),
        };
        #[cfg(test)]
        crate::tests::status::check(text);
        // Every status a test writes is read at the bar's widths (smalls2 A, rule 3).
        self.pick_hover.base = None;
        self.status_said = (text.to_owned(), pieces);
        #[cfg(test)]
        {
            let (said, pieces) = &*self.bar_content();
            tests::bar_fit::check(self, cx, said, pieces.as_ref());
        }
        self.status_fitted = None;
        self.refit_bar(cx);
    }

    /// The status as said, whole: what the bar shows, before any cut to its three lines.
    pub(crate) fn status_text(&self) -> String {
        self.bar_content().0.clone()
    }

    /// Only the bar gets the request and its end. Neither belongs to
    /// a receipt that a file operation or a worker can replace.
    fn bar_content(&self) -> std::borrow::Cow<'_, (String, Option<StatusPieces>)> {
        if self.s.entry.is_none() && self.entry_end.is_none() {
            return std::borrow::Cow::Borrowed(&self.status_said);
        }
        let (mut text, mut pieces) = self.status_said.clone();
        if let Some(request) = &self.s.entry {
            text = join_status(&[&request.wait, &text]);
            if let Some(parts) = &mut pieces {
                parts.receipt = join_status(&[&request.wait, &parts.receipt]);
            }
        }
        if let Some(end) = self.entry_end {
            text = join_status(&[&text, end.words()]);
            if let Some(parts) = &mut pieces {
                parts.after.push(end.words().into());
            }
        }
        std::borrow::Cow::Owned((text, pieces))
    }

    /// A status write invalidates the fit. Installing the sketch readout
    /// hides the hint, changing the key. Never read a label's last width.
    pub(crate) fn refit_bar(&mut self, cx: &mut Cx) {
        let hint = self.ui.label(cx, ids!(hint));
        let words = hint.visible().then(|| hint.text());
        let bar = self.ui.view(cx, ids!(status_bar));
        let mut share = bar.area().rect(cx).size.x - bar.borrow().map_or(0., |b| b.layout.padding.width());
        if words.is_some() || self.sketch_readout.is_some() {
            // Use the same full line as a zero-room hint (including its padding).
            share += BAR_SPACING - HINT_SIDES;
        }
        let key = (share, words);
        if self.status_fitted.as_ref() == Some(&key) { return; }
        let fit = self.fit_bar(cx, key.1.as_deref(), share);
        self.status_fitted = Some(key);
        let label = self.ui.label(cx, ids!(status));
        if label.text() != fit.status { label.set_text(cx, &fit.status); }
        let line = self.ui.view(cx, ids!(status_line));
        if let Some(mut inner) = line.borrow_mut() {
            // A Fill label starts three points into its line. Keep its
            // right edge inside the shared ground when a readout is up.
            let right = if self.sketch_readout.is_some() { 3. } else { 0. };
            if inner.layout.padding.bottom != fit.below || inner.layout.padding.right != right {
                inner.layout.padding.bottom = fit.below;
                inner.layout.padding.right = right;
                inner.redraw(cx);
            }
        }
        let readout = self.ui.label(cx, ids!(sketch_status));
        if readout.text() != fit.readout { readout.set_text(cx, &fit.readout); }
        readout.set_visible(cx, !fit.readout.is_empty());
        self.lift_status(cx, fit.lift + fit.below);
        let Some(room) = fit.hint else { return };
        if let Some(mut inner) = hint.borrow_mut() {
            // A hint given no room gives back the bar's spacing too.
            let (width, margin) = if room > 0. { (Size::Fixed(room), 0.) } else { (Size::Fixed(0.), -BAR_SPACING) };
            if inner.walk.width != width || inner.walk.margin.left != margin {
                inner.walk.width = width;
                inner.walk.margin.left = margin;
                inner.redraw(cx);
            }
        };
    }

    /// The label's layout width is the box less the ground's one-point margin.
    /// Only after fitting the status can we offer the hint what remains (N-283).
    fn fit_bar(&self, cx: &mut Cx, hint: Option<&str>, share: f64) -> BarFit {
        let width = share - 1.;
        let (said, pieces) = &*self.bar_content();
        let status = self.bar_shows(cx, said, pieces.as_ref(), width);
        let lift = self.status_lift(cx, &status, width);
        let hint = hint.and_then(|hint| if lift > 0. { Some(0.) } else { self.hint_room(cx, &status, hint, share) });
        let mut fit = BarFit { status, lift, hint, readout: String::new(), below: 0. };
        let Some((_, _, note)) = &self.sketch_readout else { return fit };
        if width <= 0. {
            // A windowless tree still exposes the whole message. If the bar
            // actually has a width but no text room, show no readout.
            if self.ui.view(cx, ids!(status_bar)).area().rect(cx).size.x == 0. {
                fit.readout = note.clone();
            }
            return fit;
        }
        let status = self.ui.label(cx, ids!(status));
        let status = status.borrow().unwrap();
        let lines = status.draw_text.layout(cx, 0., 0., Some(width as f32), true, Align::default(), &fit.status);
        let Some(last) = lines.rows.last() else { return fit };
        let beside = width - last.width_without_hanging_in_lpxs() as f64 - BAR_SPACING;
        let readout = self.ui.label(cx, ids!(sketch_status));
        let readout = readout.borrow().unwrap();
        let mut measure = |s: &str| readout.draw_text.layout(cx, 0., 0., None, false, Align::default(), s).size_in_lpxs.width as f64;
        let whole = measure(note);
        let below = whole > beside && lines.rows.len() < STATUS_LINES;
        let room = if below { width } else { beside };
        if whole <= room {
            fit.readout = note.clone();
        } else {
            // No letter fallback here: half a number is a different number.
            let ends: Vec<_> = note.match_indices(bar_word_break).map(|(i, _)| i).collect();
            let cut = |end: usize| format!("{}{STATUS_CUT}", note[..end].trim_end_matches(bar_word_break));
            let n = ends.partition_point(|&end| measure(&cut(end)) <= room);
            if n > 0 { fit.readout = cut(ends[n - 1]); }
        }
        if below && !fit.readout.is_empty() {
            fit.below = self.status_lift(cx, "A\nB", width);
        }
        fit
    }

    /// The hint's width on a bar line of `share` points that the status's box and the hint
    /// divide (with the bar's spacing between them), the status saying `shown`: what the status
    /// leaves, at most the hint's own width, or 0 where that is under [`HINT_LEAST`]. None
    /// where the line's width is not known (no window).
    pub(crate) fn hint_room(&self, cx: &mut Cx, shown: &str, hint: &str, share: f64) -> Option<f64> {
        if share <= BAR_SPACING { return None; }
        let one_line = |label: LabelRef, text: &str, cx: &mut Cx| label.borrow().map(|inner|
            inner.draw_text.layout(cx, 0., 0., None, false, Align::default(), text).size_in_lpxs.width as f64);
        let status = one_line(self.ui.label(cx, ids!(status)), shown, cx)? + STATUS_SIDES;
        let hint = one_line(self.ui.label(cx, ids!(hint)), hint, cx)?;
        let left = share - BAR_SPACING - status;
        Some(if left < HINT_LEAST { 0. } else { left.min(hint.ceil() + 1. + HINT_SIDES) })
    }

    /// A status of more lines than one grows upward out of the bar's one-line box, over the
    /// bottom of the view, its last line where the one line is (N-272): the ground is raised by
    /// the height the further lines take. The box, the bar and the view keep their places.
    fn lift_status(&mut self, cx: &mut Cx, lift: f64) {
        let ground = self.ui.widget(cx, ids!(status_ground));
        if let Some(mut inner) = ground.borrow_mut::<crate::status_ground::StatusGround>() {
            // Taller than its box, the ground is laid at the box's top (the bottom alignment
            // that puts one line a point up does not reach past it): the point is given back.
            let top = if lift > 0. { 1. - lift } else { 0. };
            // A readout can reach the right edge of the bar's content.
            // The status line itself keeps the inset inside that ground.
            let right = if self.sketch_readout.is_some() { 0. } else { 1. };
            if inner.view.walk.margin.top != top || inner.view.walk.margin.right != right {
                inner.view.walk.margin.top = top;
                inner.view.walk.margin.right = right;
                inner.view.redraw(cx);
            }
        };
    }

    /// How much higher than one line the bar's text of this status is, at this width.
    pub(crate) fn status_lift(&self, cx: &mut Cx, shown: &str, width: f64) -> f64 {
        if width <= 0. { return 0.; }
        let label = self.ui.label(cx, ids!(status));
        let Some(inner) = label.borrow() else { return 0. };
        let mut height = |text: &str| inner.draw_text.layout(cx, 0., 0., Some(width as f32), true, Align::default(), text).size_in_lpxs.height as f64;
        (height(shown) - height("Ready")).max(0.)
    }

    // N-429. Fit whole rows first. When even the shortest form is
    // too long, reserve the cancellation before spending any remaining
    // space on the reply. A direction to Properties may follow the end.
    fn fit_entry_end(&self, said: &str, fitted: &str, end: &str, mut fits: impl FnMut(&str) -> bool) -> String {
        let (before, direction) = fitted.rsplit_once(end).expect("the bar keeps the entry end after the rows");
        let lost_first_row = before.is_empty() && !said.starts_with(end);
        if !lost_first_row && fits(fitted) { return fitted.to_owned(); }
        // If the reply was itself the first health row, keep its beginning.
        let before = if lost_first_row { said.strip_suffix(end).unwrap() } else { before };
        let reply = before.trim_end();
        let with_end = |text: &str| join_status(&[text, end]);
        let mut short = reply.to_owned();
        if !fits(&with_end(reply)) {
            // Use the actual file name even when the receipt also has a
            // note. A slash in a face description is not a path.
            let saved = self.s.path.as_deref().and_then(|p| p.to_str()).filter(|p| reply.contains(p))
                .or_else(|| reply.strip_prefix("Saved ")?.strip_suffix('.'));
            if let Some((path, name)) = saved.and_then(|p| Some((p, p.rsplit_once('/')?.1))) {
                let compact = editor_entry::short_name(path, 1 + name.chars().count());
                short = reply.replace(path, &compact);
                if !fits(&with_end(&short)) {
                    short = reply.replace(path, &format!("…/{name}"));
                }
            } else {
                for item in self.s.doc.items() {
                    if item.name.chars().count() > 36 && short.contains(&item.name) {
                        short = short.replace(&item.name, &editor_entry::short_name(&item.name, 10));
                    }
                }
                // A previous name may already have left the document.
                for word in reply.split_whitespace().filter(|w| w.chars().count() > 36) {
                    short = short.replace(word, &editor_entry::short_name(word, 10));
                }
            }
        }
        let mut shown = with_end(&short);
        if !fits(&shown) {
            let cut = cap_status(&short, |text| fits(&format!("{text} {end}")));
            shown = format!("{cut} {end}");
            if !fits(&shown) { return end.to_owned(); }
        }
        let directed = format!("{shown}{direction}");
        if fits(&directed) { directed } else { shown }
    }

    /// What the bar shows of a status at this width of its text, the one place the bar's text
    /// is made: the rows' pieces fitted to three lines of the bar's own font ([`fit_status`]),
    /// then the last step ([`cap_status`]); whole where the width is not known.
    pub(crate) fn bar_shows(&self, cx: &mut Cx, said: &str, pieces: Option<&StatusPieces>, width: f64) -> String {
        let label = self.ui.label(cx, ids!(status));
        let shown = match label.borrow() {
            Some(inner) if width > 0. => {
                let mut fits = |text: &str| inner.draw_text.layout(cx, 0., 0., Some(width as f32), true, Align::default(), text).rows.len() <= STATUS_LINES;
                let fitted = fit_status(said, pieces, &mut fits);
                match self.entry_end.map(editor_entry::End::words).filter(|end| said.ends_with(end)) {
                    Some(end) => self.fit_entry_end(said, &fitted, end, &mut fits),
                    None => cap_status(&fitted, &mut fits),
                }
            }
            _ => said.to_owned(),
        };
        shown
    }

    /// How many lines the bar takes for this text at this width of its text.
    #[cfg(test)]
    pub(crate) fn bar_lines(&self, cx: &mut Cx, text: &str, width: f64) -> usize {
        let label = self.ui.label(cx, ids!(status));
        let inner = label.borrow().unwrap();
        inner.draw_text.layout(cx, 0., 0., Some(width as f32), true, Align::default(), text).rows.len()
    }

    /// Refresh after an edit, a selection change or a change of tool.
    pub(crate) fn document_changed(&mut self, cx: &mut Cx) {
        self.refresh_document(cx, false);
    }

    /// The one rule of seed1 (N-242): at every refresh after an edit, each feature repeat that
    /// repeats nothing now and did not before (or was not there) is named after what the edit
    /// itself said, whatever the command. One idle before and still idle is not said again.
    fn say_newly_idle(&mut self, cx: &mut Cx) {
        let now = idle_repeats(&self.s.doc, self.s.rollback);
        let Some(previous) = self.s.idle_seen.replace(now) else { return };
        let now = self.s.idle_seen.as_deref().unwrap();
        // Worker replies leave this set unchanged. Keep the sentence on the
        // receipt even when the worker replaces its count or health report.
        if previous == now { return; }
        let receipt = self.edit_status.as_mut().filter(|e| e.revision == self.s.doc.revision());
        let subject = receipt.as_ref().and_then(|edit| edit.holds.own);
        let Some(words) = self.s.idle_receipt(&previous, now, subject) else { return };
        if let Some(edit) = receipt {
            edit.idle_words = Some(words);
        } else {
            let mut edit = EditStatus::new(self.s.doc.revision(), String::new(), true, Default::default());
            edit.idle_words = Some(words);
            self.edit_status = Some(edit);
        }
        self.show_edit_status(cx);
    }

    pub(crate) fn refresh_document(&mut self, cx: &mut Cx, recovered_inputs: bool) {
        if self.sketch_readout.as_ref().is_some_and(|(revision, id, _)|
            *revision != self.s.doc.revision() || features::sketch(&self.s.doc, *id).is_none()) {
            self.end_sketch_answer(cx);
        }
        if let Some(previous) = self.s.take_stale_measurement() {
            if self.status_text() == previous.status() {
                self.status(cx, &self.s.measurement.status());
            }
        }
        let edited = self.displayed_revision != self.s.doc.revision();
        if self.s.confirm_discard == Some(Discard::Reload) && edited {
            self.s.confirm_discard = None;
        }
        // A row that came back into view beside a row of its name was given a number: say so
        // once, after what the edit itself said (review I3, finding 12).
        let notes = self.s.doc.take_name_notes();
        if !notes.is_empty() {
            // Said once, after what the edit itself said: part of its receipt.
            let notes = notes.join(". ");
            match self.edit_status.as_ref().map(|e| e.answer.clone()) {
                Some(answer) => self.replace_receipt(cx, join_status(&[answer, notes])),
                None => self.publish_answer(cx, &notes, true),
            }
        }
        self.displayed_revision = self.s.doc.revision();
        let previous_root_revision = self.s.root_builds.revision;
        let s = &mut self.s;
        s.added.retain(|id| s.doc.parent_of(*id).is_none() && s.doc.item(*id).is_some_and(|i| i.visible));
        s.retain_visible_selection();
        let build_view = (s.rollback, s.repair_inputs());
        let view_changed = self.build_view != build_view;
        self.build_view = build_view;
        let plan = edited || view_changed || recovered_inputs;
        let mut display_failure = None;
        let notice = s.rollback_notice();
        let banner = self.ui.label(cx, ids!(rollback_status));
        if let Some(anchor) = s.rollback.and_then(|id| s.doc.item(id)) {
            banner.set_text(cx, &format!("Rolled back to before {}. {}", anchor.name, export::ROLL_FORWARD));
        }
        banner.set_visible(cx, notice.is_some());
        self.ui.widget(cx, ids!(roll_forward)).set_visible(cx, notice.is_some());
        s.remember_selection();
        let editing = s.editor.as_ref().is_some_and(|e| s.properties_row() == Some((e.id, false)));
        if let Some(e) = &mut s.editor {
            if let Some(sk) = features::sketch(&s.doc, e.id).filter(|_| editing) {
                e.picked.retain(|pick| pick.exists(sk));
                e.remember_fillet_value(sk);
            } else {
                s.editor = None;
            }
        }
        s.sync_build_drag();
        if let Some(mut job) = plan.then(|| s.next_job()).flatten() {
            // Successful modifier validation already supplied the new root's mesh.
            job.bodies.retain(|(id, _)| !s.bodies.get(id).is_some_and(|b| b.current
                && (s.root_builds.finalized.contains(id)
                    || b.mesh.has_topology_for(*id) && !s.root_builds.pending.contains(id))));
            if let Some(worker) = &mut s.worker {
                if worker.stopped() {
                    display_failure = worker.take_failure();
                    *worker = display_worker();
                }
                s.root_builds.mark_pending(&job, worker.refines());
                #[cfg(all(test, feature = "testtime"))]
                let _origin = solid_engine::testtime::document(|| s.doc.to_json(), s.rollback, "root").enter(0);
                #[cfg(test)]
                if let Some(gate) = &mut s.gate { gate.root_jobs += 1; }
                worker.submit_with_previous(job, |id| s.bodies.get(&id).map(|body| body.mesh.as_ref()));
            }
        }
        let projecting = s.projection_target().is_some_and(|id| !s.plane_projection_requested(id)
            && !s.doc.projection_bodies(id, &s.rolled_rows()).is_empty());
        let nested = if plan || projecting { s.nested_job() } else { s.selected_nested_job() };
        if let Some(mut job) = nested {
            job.bodies.retain(|(id, _)| !s.nested_builds.finalized.contains(id));
            if !job.bodies.is_empty() || s.nested_worker.is_some() {
                let dragging = !s.accepts_commands();
                let worker = s.nested_worker.get_or_insert_with(display_worker);
                if worker.stopped() {
                    display_failure = worker.take_failure().or(display_failure);
                    *worker = display_worker();
                }
                worker.set_dragging(dragging);
                s.nested_builds.mark_pending(&job, worker.refines());
                #[cfg(all(test, feature = "testtime"))]
                let _origin = solid_engine::testtime::document(|| s.doc.to_json(), s.rollback, "nested").enter(0);
                #[cfg(test)]
                if let Some(gate) = &mut s.gate { gate.nested_jobs += 1; }
                worker.submit(job);
            }
        }
        let repair_error = if plan { s.request_failed_previews().err() } else { None };
        let modifier_pending = s.pending_modifier.is_some() || s.pending_pattern.is_some();
        if s.pending_modifier.as_ref().is_some_and(|pending| !pending.current(s)) {
            s.pending_modifier = None;
        }
        if s.pending_pattern.as_ref().is_some_and(|pending| !pending.current(s)) {
            s.pending_pattern = None;
        }
        if modifier_pending && s.pending_modifier.is_none() && s.pending_pattern.is_none() {
            if let Some(worker) = &s.modifier_worker { worker.cancel(); }
        }
        if s.pending_sections.as_ref().is_some_and(|pending| !pending.current(s)) {
            s.pending_sections = None;
            if let Some(worker) = &s.section_worker { worker.cancel(); }
        }
        if s.pending_revolve.is_some_and(|(rev, intent)| rev != s.doc.revision() || s.pick_intent != intent || s.editor.is_some()) {
            s.pending_revolve = None;
            if let Some(worker) = &s.revolve_worker { worker.cancel(); }
        }
        if s.pending_extrusion.as_ref().is_some_and(|pending| !pending.current(s)) {
            s.pending_extrusion = None;
            if let Some(worker) = &s.extrusion_worker { worker.cancel(); }
        }
        let sketch_selection: Vec<_> = s.inputs().rows().iter().copied()
            .filter(|&id| features::sketch(&s.doc, id).is_some()).collect();
        let sketch_changed = self.sketch_selection != sketch_selection;
        self.sketch_selection = sketch_selection;
        if self.s.root_builds.revision != previous_root_revision { self.cancel_replacements(cx); }
        self.refresh_driving_dimensions();
        if plan { self.show_scene(cx); } else { self.refresh_scene_selection(cx); }
        let editor_changed = self.s.editor.is_some() || self.sketch_frame.is_some();
        if plan || sketch_changed || editor_changed { self.refresh_sketches(cx); }
        if plan {
            self.refresh_panels(cx);
        } else {
            self.refresh_selection_panels(cx);
            if editor_changed { self.refresh_title(cx); }
        }
        self.show_revolve_question(cx);
        if edited {
            let mut notices = self.s.doc.sketch_motion_notices().to_vec();
            notices.extend(self.s.doc.revolve_notices().iter().filter_map(|&(id, words)| {
                Some(format!("{}: {words}.", self.s.doc.item(id)?.name))
            }));
            if !notices.is_empty() { self.build_status(cx, join_status(&notices)); }
        }
        if let Some(error) = repair_error { self.show_status(cx, &error); }
        if let Some(error) = display_failure { self.build_status(cx, error); }
        // An edit's status is made from the state it leaves, whether or not anything is
        // built again for it (review AD, finding 3: an edit that writes nothing).
        #[cfg(test)]
        let composed = !crate::health::out("STATUS1_OUT_EDIT_COMPOSE");
        #[cfg(not(test))]
        let composed = true;
        if composed && (edited || view_changed) { self.compose_status(cx); }
        self.cancel_stale_hole_points(cx);
    }

    /// Only visible roots with a preview can be drawn or picked.
    pub(crate) fn show_scene(&mut self, cx: &mut Cx) {
        if let Some(scene) = self.s.scene_to_publish() {
            self.ui.solid_viewport(cx, ids!(viewport)).set_scene(cx, scene);
            // A Fit asked for before the part was shown is done when it is (N-088).
            if self.s.fit_when_shown && !self.s.first_body_pending() {
                self.s.fit_when_shown = false;
                self.ui.solid_viewport(cx, ids!(viewport)).fit(cx);
            }
        }
        self.refresh_scene_selection(cx);
    }

    pub(crate) fn refresh_scene_selection(&mut self, cx: &mut Cx) {
        // The body before a Fillet arrived: light its edges, and count them in the panel.
        if self.s.seed_edge_edit() {
            self.refresh_selection_panels(cx);
            if let Some(news) = self.s.edge_edit_news() { self.status(cx, &news); }
        }
        if self.s.editor.is_some() {
            self.s.section.picking_face = false;
        }
        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        self.sync_view_settings(cx);
        self.sync_pattern_pick(cx);
        self.sync_plane_pick(cx);
        let s = &self.s;
        let (selected, marked) = s.view_selection();
        viewport.set_selection(cx, &selected);
        viewport.set_marked(cx, &marked);
        viewport.set_tool(cx, match s.tool {
            Tool::Select | Tool::Measure => solid_viewport::Tool::Select,
            Tool::Move => solid_viewport::Tool::Move,
            Tool::Rotate => solid_viewport::Tool::Rotate,
        });
        viewport.set_part_picking(cx, s.part_picking() && !s.waiting_for_repair_input());
        viewport.set_surface_picking(cx, s.measuring());
        viewport.set_sketch_point_picking(s.hole_picking());
        viewport.set_picked_parts(cx, s.highlighted_parts());
        let radial = s.inputs().rows().iter().chain(s.props_item.iter())
            .any(|&id| s.doc.cylinder_hole(id).is_some());
        if s.editor.is_none() && (s.doc.has_planes() || radial) {
            self.refresh_measure_overlay(cx);
        }
    }

    pub(crate) fn show_field(&mut self, cx: &mut Cx, path: &[LiveId], field: Field, text: String) {
        let binding = self.s.props_item.map(|id| self.s.panel_text.property(id, path[0], field));
        self.publish_panel_text(cx, path, binding, &text);
        // Hole coordinates can arrive after their empty fields were shown.
        // The panel must carry the latest value even when a draft covers it.
        self.s.shown_fields.retain(|(key, _, _)| *key != path[0]);
        self.s.shown_fields.push((path[0], field, text));
    }

    pub(crate) fn refresh_part_ready(&self, cx: &mut Cx) {
        let attached = self.s.editor.as_ref().filter(|e| e.on_picked_face || self.s.doc.sketch_attachment(e.id).is_some()
            || self.s.plane_projection_requested(e.id));
        self.ui.widget(cx, ids!(part_ready)).set_visible(cx, attached.is_some());
        if let Some(editor) = attached {
            let help = if self.s.doc.item(editor.id).is_some_and(|item| item.is_fixed_face_sketch()) {
                "Fixed sketch: no snaps or dimensions to the part"
            } else if self.s.part_sketches.get(&editor.id).is_some_and(|p| !p.edges.is_empty()) {
                "Pick a support edge or face"
            } else if self.s.nested_builds.pending.contains(&editor.id) {
                "Checking support edges"
            } else {
                "Part references need an exact support body"
            };
            self.ui.label(cx, ids!(part_ready)).set_text(cx, help);
        }
    }

    /// Selection upkeep can end a rollback. Take the set here, after that
    /// upkeep, on every path that hands rows to the window (N-255, N-264).
    pub(crate) fn show_tree(&mut self, cx: &mut Cx) {
        self.say_newly_idle(cx);
        let rows = self.s.tree_rows();
        #[cfg(test)]
        {
            let idle = idle_repeats(&self.s.doc, self.s.rollback);
            assert_eq!(self.s.idle_seen.as_ref(), Some(&idle), "idle repeats at the window");
            let mut unseen: std::collections::HashMap<_, _> = idle.into_iter().collect();
            for row in rows.iter().filter(|row| !row.heading) {
                let off = unseen.remove(&row.id);
                match row.mark {
                    Mark::Idle(cause) => assert_eq!(off, Some(cause), "{}", row.name),
                    Mark::Checking | Mark::Waiting(_) | Mark::Failed => {}
                    _ => assert_eq!(off, None, "missing idle mark on {}", row.name),
                }
            }
            assert!(unseen.is_empty(), "idle rows missing from tree: {unseen:?}");
        }
        self.ui.object_list(cx, ids!(object_list)).set_rows(cx, rows);
    }

    pub(crate) fn refresh_panels(&mut self, cx: &mut Cx) {
        let _timer = solid_engine::sketch_trace::span("panel");
        #[cfg(test)]
        combine::TREES.with(|n| n.set(n.get() + 1));
        self.show_tree(cx);
        self.refresh_selection_panels(cx);
        self.refresh_title(cx);
    }

    pub(crate) fn refresh_selection_panels(&mut self, cx: &mut Cx) {
        self.s.seed_edge_edit();
        self.sync_feature_pick(cx);
        let s = &self.s;
        self.ui.object_list(cx, ids!(object_list)).set_selection(cx, &s.tree_selection(), &s.tool_rows(), s.delete_question.as_ref().map_or(&[], |q| q.rows.as_slice()));
        let sketching = s.editor.is_some();
        self.ui.view(cx, ids!(feature_bar)).set_visible(cx, !sketching);
        self.ui.view(cx, ids!(operation_bar)).set_visible(cx, !sketching);
        self.ui.check_box(cx, ids!(sketch_marks)).set_active(cx, self.s.show_marks, Animate::No);
        self.ui.view(cx, ids!(sketch_bar)).set_visible(cx, sketching);
        self.ui.view(cx, ids!(relation_bar)).set_visible(cx, sketching);
        // Release and Replace Reference are there wherever the words for a lost curve name them
        // (`lost_curve_repairs`, delete4 ruling 2), and where a sketch brings in a part's edges.
        self.ui.view(cx,ids!(part_sketch_bar)).set_visible(cx, s.editor.as_ref().is_some_and(|e| e.on_picked_face
            || s.doc.lost_curve_repairs(e.id).contains(&solid_model::CurveRepair::Release) || s.plane_projection_requested(e.id)));
        self.refresh_part_ready(cx);
        let single = s.properties_row().and_then(|(id, _)| s.doc.item(id)).cloned();
        let panel = single.as_ref().map(|item| {
            let large_idle = !sketching && features::sketch(&s.doc, item.id).is_some_and(sketch_presentation::large);
            if large_idle && s.doc.cached_sketch_state(item.id).is_none() {
                let state = if self.sketch_presentation.inspect(&s.doc, item.id) {
                    "Inspecting sketch constraints"
                } else {
                    "Sketch constraints could not be inspected"
                };
                dimensions::Panel { state: state.into(), ..Default::default() }
            } else {
                s.sketch_panel(item.id)
            }
        }).unwrap_or_default();
        for (path, text) in [(ids!(sketch_state), &panel.state), (ids!(sketch_picks), &panel.picked)] {
            self.ui.widget(cx, path).set_visible(cx, !text.is_empty());
            self.ui.label(cx, path).set_text(cx, text);
        }
        self.refresh_constraint_rows(cx, &panel.rows);
        self.refresh_pick_labels(cx);
        let locked = single.as_ref().is_some_and(|item| s.rolled_rows().contains(&item.id)) || s.pending_feature_name().is_some();
        self.ui.view(cx, ids!(name_row)).set_visible(cx, single.is_some());
        self.ui.widget(cx, ids!(name)).set_disabled(cx, locked);
        self.ui.view(cx, ids!(props)).set_visible(cx, single.is_some() && !locked);
        self.ui.view(cx, ids!(placement_fields)).set_visible(cx, !sketching);
        let previous_fields = std::mem::take(&mut self.s.shown_fields);
        let item_id = single.as_ref().map(|item| item.id);
        self.s.hole_draft = self.s.hole_draft.filter(|(id,rev,_)| Some(*id) == item_id && *rev == self.s.doc.revision());
        self.s.props_item = item_id;
        self.queue_missing_hole_fields(cx);
        if let Some(item) = &single {
            let heading = self.s.properties_row() == Some((item.id, true));
            if heading {
                self.show_field(cx, ids!(name), Field::PartName, self.s.doc.part_name(item.id).unwrap_or_default());
            } else {
                self.show_field(cx, ids!(name), Field::Name, item.name.clone());
            }
            self.ui
                .label(cx, ids!(size_heading))
                .set_text(cx, &self.s.size_heading(item));
            self.ui
                .label(cx, ids!(position_heading))
                .set_text(cx, &self.s.position_heading(item.id));
            let extrusion = self.s.doc.extrusion_settings(item.id);
            let standalone_end = extrusion_ends::standalone_end(&self.s.doc, item.id);
            let shown = !heading && (!sketching || matches!(item.kind, solid_model::Kind::Sketch(_)));
            self.ui.widget(cx, ids!(size_heading)).set_visible(cx, shown);
            let radial = self.s.doc.cylinder_hole(item.id);
            let params = if heading { Vec::new() } else if sketching {
                panel.fields
            } else if let Some(settings) = extrusion {
                extrusion_ends::fields(settings)
            } else if let Some(tool) = self.s.doc.revolve_feature_inputs(item.id).and_then(|(_, tool)| self.s.doc.item(tool)) {
                // A Revolve Cut's row shows its Revolve's Angle and Axis (decision N-093).
                let mut params = sketch_ui::body_params(&self.s, tool);
                params.extend(features::axis_field(&self.s.doc, &tool.kind).map(|axis| ("Axis", axis)));
                params
            } else {
                let mut params = sketch_ui::body_params(&self.s,item);
                if let solid_model::Kind::Hole { spec, diameter, sketch: Some(sketch), .. } = item.kind {
                    // Two rows keep the size fields in their places; the points are in the sketch.
                    let points = self.s.doc.sketch_hole_points(sketch).len();
                    params.push(("Points", points.to_string()));
                    params.push(("Sketch", self.s.doc.item(sketch).map_or_else(String::new, |i| i.name.clone())));
                    params.extend(finish::hole_spec::fields(spec, diameter));
                } else if let (Some(place), solid_model::Kind::Hole { spec, diameter, .. }) = (radial, &item.kind) {
                    let from_end = self.s.cylinder_hole_guide(item.id).map_or(place.from_end, |g| g.measured.from_end);
                    params.extend(crate::fields::shown::radial_hole(from_end, self.s.cylinder_hole_angle(item.id).unwrap_or(place.angle)));
                    params.extend(finish::hole_spec::fields(*spec, *diameter));
                } else if let solid_model::Kind::Hole { at, spec, diameter, .. } = item.kind {
                    let uv = self.s.hole_draft.map(|(_,_,uv)| uv).or_else(||self.s.shown_hole_face.as_ref().map(|f| f.coordinates(at)));
                    let edges=self.s.doc.hole_edge_distances(item.id);
                    let uv=self.s.hole_draft.map(|r|r.2).or(edges).or(uv);
                    params.extend(crate::fields::shown::hole_place(uv, edges.is_some()));
                    params.extend(finish::hole_spec::fields(spec, diameter));
                }
                if let Some(end) = standalone_end { params.push(("End", end.into())); }
                if let Some(axis) = features::axis_field(&self.s.doc, &item.kind) { params.push(("Axis", axis)); }
                params
            };
            for path in [ids!(colour_heading), ids!(colour_row)] {
                self.ui.widget(cx, path).set_visible(cx, item.is_body());
            }
            let modifier = !heading && item.kind.is_modifier();
            let repeated = !heading && item.kind.repeatable() && self.s.doc.repeated_by(item.id).is_some();
            // A Fillet's or a Chamfer's edges: how many, and Edges to change them (N-091).
            let edges = (!heading && !sketching).then(|| self.s.doc.finish_edges(item.id)).flatten();
            let editing = self.s.edge_edit.as_ref().is_some_and(|e| e.id == item.id);
            self.ui.widget(cx, ids!(edges_row)).set_visible(cx, edges.is_some());
            self.refresh_edges_said(cx);
            if let Some(edges) = &edges {
                let count = self.s.edges_count_words().filter(|_| editing).unwrap_or_else(|| edges.stored_count());
                self.ui.label(cx, ids!(edges_count)).set_text(cx, &count);
                self.ui.widget(cx, ids!(take_away_lost)).set_visible(cx, editing && self.s.edges_lost());
                self.ui.widget(cx, ids!(edit_edges)).set_visible(cx, !editing);
                self.ui.widget(cx, ids!(finish_edges)).set_visible(cx, editing);
                self.ui.widget(cx, ids!(cancel_edges)).set_visible(cx, editing);
            }
            let repair_button = self.s.repair_button(item.id);
            self.ui.button(cx, ids!(use_pick)).set_text(cx, repair_button.unwrap_or("Use Pick"));
            self.ui.widget(cx, ids!(use_pick)).set_visible(cx, !heading && !editing &&
                (self.s.selected_repair() == Some(item.id) || !sketching && repair_button.is_some()));
            self.ui.widget(cx, ids!(remove_feature)).set_visible(cx, modifier || repeated);
            self.ui.widget(cx, ids!(suppressed)).set_visible(cx, !heading && (modifier || repeated || item.suppressed));
            if modifier || repeated || item.suppressed {
                self.ui.check_box(cx, ids!(suppressed)).set_active(cx, item.suppressed, Animate::No);
            }
            let attachment=self.s.doc.sketch_stock(item.id).filter(|_|self.s.doc.parent_of(item.id).is_none());
            self.ui.widget(cx,ids!(separate_body)).set_visible(cx,attachment.is_some() && !sketching);
            if let Some((_, separate))=attachment { self.ui.check_box(cx,ids!(separate_body)).set_active(cx,separate,Animate::No); }
            let both = self.ui.check_box(cx, ids!(both_sides));
            self.ui
                .widget(cx, ids!(both_sides))
                .set_visible(cx, !heading && (extrusion.is_some() || matches!(item.kind, solid_model::Kind::Extrude { .. })));
            if let Some(settings) = extrusion {
                both.set_active(cx, settings.both, Animate::No);
            } else if let solid_model::Kind::Extrude { both: value, .. } = item.kind {
                both.set_active(cx, value, Animate::No);
            }
            let reversed = self.s.doc.extrusion_reversed(item.id).or_else(|| self.s.doc.hole_reversed(item.id));
            self.ui.widget(cx, ids!(reverse_direction)).set_visible(cx, !heading && reversed.is_some());
            if let Some(reversed) = reversed {
                self.ui.check_box(cx, ids!(reverse_direction)).set_active(cx, reversed, Animate::No);
            }
            let edge_values=self.s.doc.hole_edge_distances(item.id);
            self.ui.button(cx,ids!(from_edges)).set_text(cx,if self.s.edge_hole.is_some(){"Cancel edge picks"}else if edge_values.is_some(){"Use X and Y"}else{"From two edges"});
            self.ui.widget(cx, ids!(centre_slot)).set_visible(cx, !heading && matches!(item.kind, solid_model::Kind::Hole { .. }) && radial.is_none());
            let sketch_hole = self.s.doc.hole_sketch(item.id).is_some();
            self.ui.widget(cx, ids!(from_edges)).set_visible(cx, !sketch_hole);
            self.ui.button(cx, ids!(hole_points)).set_text(cx, if sketch_hole { "Edit points" } else { "Sketch points" });
            self.ui.widget(cx, ids!(centre_hole)).set_visible(cx, !sketch_hole && (self.s.shown_hole_face.is_some() || self.s.selected_repair() == Some(item.id)) && edge_values.is_none());
            self.ui.widget(cx,ids!(rib_flip)).set_visible(cx,!heading && matches!(item.kind,solid_model::Kind::Rib {..}));
            if let solid_model::Kind::Rib {flipped,..} = item.kind { self.ui.check_box(cx,ids!(rib_flip)).set_active(cx,flipped,Animate::No); }
            let grid = matches!(item.kind, solid_model::Kind::Pattern { pattern: solid_model::PatternKind::LinearGrid { .. }, .. });
            let linear = grid || matches!(item.kind, solid_model::Kind::Pattern {
                pattern: solid_model::PatternKind::Linear { .. } | solid_model::PatternKind::LinearEdge { .. }, ..
            });
            let second = self.ui.check_box(cx, ids!(pattern_second));
            self.ui.widget(cx, ids!(pattern_second)).set_visible(cx, !heading && linear);
            second.set_active(cx, grid, Animate::No);
            let whole = item.kind.whole_body().filter(|_| self.s.doc.inputs_of(item.id)[0].kind.repeatable());
            self.ui.widget(cx, ids!(whole_body)).set_visible(cx, !heading && whole.is_some());
            if let Some(value) = whole {
                self.ui.check_box(cx, ids!(whole_body)).set_active(cx, value, Animate::No);
            }
            self.ui.widget(cx, ids!(keep_original))
                .set_visible(cx, !heading && matches!(item.kind, solid_model::Kind::Mirror { .. }));
            if let solid_model::Kind::Mirror { keep, .. } = item.kind {
                self.ui.check_box(cx, ids!(keep_original)).set_active(cx, keep, Animate::No);
            }
            let rows = [
                (ids!(param0_row), ids!(param0_label), ids!(param0)),
                (ids!(param1_row), ids!(param1_label), ids!(param1)),
                (ids!(param2_row), ids!(param2_label), ids!(param2)),
                (ids!(param3_row), ids!(param3_label), ids!(param3)),
                (ids!(param4_row), ids!(param4_label), ids!(param4)),
                (ids!(param5_row), ids!(param5_label), ids!(param5)),
                (ids!(param6_row), ids!(param6_label), ids!(param6)),
                (ids!(param7_row), ids!(param7_label), ids!(param7)),
            ];
            // Each row's field: what a Return in it would edit.
            let targets: Vec<(Field, String)> = params.iter().enumerate().map(|(i, (caption, value))| {
                let default = if extrusion.is_some() && i == 0 || standalone_end.is_some() && i == 2 { Field::ExtrusionEnd } else { Field::Size(i) };
                let target = self.s.editor.as_ref().map_or(default, |e| match e.picked.as_slice() {
                    [dimensions::Pick::Point(p)] => Field::Point(*p, i),
                    [dimensions::Pick::Label(k)] if *caption == "Measure to" => Field::RoundMeasure(*k),
                    [dimensions::Pick::Label(k)] if i == 1 && self.s.doc.sketch_axis_measure(item.id, *k).is_some() => Field::AxisMeasure(*k),
                    [dimensions::Pick::Label(k)] => Field::Dimension(*k),
                    _ => e.picked_outline(&self.s.doc).map_or(Field::Size(i), |key| Field::Outline(key, i)),
                });
                if let Field::Outline(outline, index @ (2 | 3)) = target {
                    features::sketch(&self.s.doc, item.id)
                        .and_then(|sketch| sketch.outline_size_dimension(outline, index - 2))
                        .map_or_else(|| (target, value.clone()), |(id, value)| (Field::Dimension(id), fields::field_number(value)))
                } else {
                    (target, value.clone())
                }
            }).collect();
            // What the panel says each row means, before any row is shown (draft2).
            let kind = field_choices::field_kind(&self.s.doc, item.id).unwrap_or(&item.kind);
            let meaning = panel_text::Meaning {
                rows: params.iter().zip(&targets).map(|((caption, _), (target, _))| {
                    (caption.to_string(), panel_text::depends_on(kind, *target, extrusion.is_some(), radial.is_some()))
                }).collect(),
                controls: targets.iter().zip(panel_text::ROWS)
                    .filter(|((target, _), _)| field_choices::Choices::for_field(kind, *target).is_some())
                    .map(|((_, value), key)| (key, value.clone()))
                    .chain(panel_text::TOGGLES.into_iter().map(|key| (key, self.ui.check_box(cx, &[key]).active(cx).to_string())))
                    .chain(radial.map(|place| (live_id!(cylinder_other_end), place.upper.to_string())))
                    .collect(),
            };
            self.s.panel_text.meaning = meaning;
            for (i, (row, label, field)) in rows.into_iter().enumerate() {
                self.ui.view(cx, row).set_visible(cx, i < params.len());
                if let Some((caption, _)) = params.get(i) {
                    let ready = !matches!(item.kind, solid_model::Kind::Hole { .. }) || !(2..=3).contains(&i) || self.s.shown_hole_face.is_some() || self.s.selected_repair() == Some(item.id)
                        || self.s.doc.hole_sketch(item.id).is_some() || radial.is_some();
                    // A planar Hole's coordinates can be temporarily unavailable
                    // between two meshes. Keep its active edit bound during that gap.
                    let binding = self.s.panel_text.property(item.id, field[0], Field::Size(i));
                    let held = if !ready && self.s.panel_text.is_draft(cx, field[0], binding, &self.ui.text_input(cx, field)) {
                        previous_fields.iter().find(|(key, f, _)| *key == field[0] && *f == Field::Size(i))
                    } else { None };
                    self.ui.widget(cx, field).set_visible(cx, ready || held.is_some());
                    self.ui.label(cx, label).set_text(cx, caption);
                    if !ready {
                        if let Some((_, target, committed)) = held { self.show_field(cx, field, *target, committed.clone()); }
                        continue;
                    }
                    let (target, value) = targets[i].clone();
                    if let Some((_,button)) = field_choices::controls().into_iter().find(|(key,_)| *key == field[0]) {
                        let kind = field_choices::field_kind(&self.s.doc, item.id).unwrap_or(&item.kind);
                        let choices = field_choices::Choices::for_field(kind,target);
                        self.ui.widget(cx,&[button]).set_visible(cx,choices.is_some());
                        if let Some(name) = choices.map(|c| c.button_name(kind, target)) {
                            let mut button = self.ui.button(cx,&[button]);
                            script_apply_eval!(cx, button, { a11y_name: #(name) });
                        }
                    }
                    self.show_field(cx, field, target, value);
                }
            }
            let attached = self.s.doc.sketch_has_support(item.id) || item.reference_plane().is_some();
            for field in [ids!(pos_x),ids!(pos_y),ids!(pos_z),ids!(rot_x),ids!(rot_y),ids!(rot_z)] {
                self.ui.widget(cx,field).set_disabled(cx,attached);
            }
            self.ui.widget(cx, ids!(density_row)).set_visible(cx, item.is_body());
            let source = match &item.kind {
                solid_model::Kind::Combine { inputs, .. } => inputs.first().and_then(|&id| self.s.doc.item(id)),
                _ => None,
            };
            let density_source = self.ui.label(cx, ids!(density_source));
            density_source.set_visible(cx, source.is_some());
            if let Some(base) = source {
                density_source.set_text(cx, &format!("{}'s density. First body: {}", item.name, base.name));
            }
            if item.is_body() {
                self.show_field(cx, ids!(density), Field::Density, crate::fields::field_number(item.density));
            }
            if !sketching && attached {
                self.refresh_face_placement(cx,item.id);
            } else if !sketching {
                let [x, y, z, a, b, c] = crate::fields::shown::placement(item.position, item.rotation);
                for (i, (field, text)) in [(ids!(pos_x), x), (ids!(pos_y), y), (ids!(pos_z), z)].into_iter().enumerate() {
                    self.show_field(cx, field, Field::Position(i), text);
                }
                for (i, (field, text)) in [(ids!(rot_x), a), (ids!(rot_y), b), (ids!(rot_z), c)].into_iter().enumerate() {
                    self.show_field(cx, field, Field::Rotation(i), text);
                }
            }
        }
        if locked {
            self.s.shown_fields.clear();
        }
        self.show_driving_field(cx);
        self.forget_hidden_properties();
        self.finish_hole_notice(cx);
        self.refresh_measure(cx);
        self.ui.redraw(cx);
    }

    pub(crate) fn refresh_face_placement(&mut self, cx: &mut Cx, id: ItemId) {
        if self.s.editor.is_some() || self.s.props_item != Some(id) { return; }
        let Some(item) = self.s.doc.item(id) else { return };
        if !self.s.doc.sketch_has_support(id) && item.reference_plane().is_none() { return; }
        let frame = self.s.plane_frame(id).or_else(|| self.s.doc.base_plane_sketch_frame(id))
            .or_else(|| self.s.sketch_frames.get(&id).copied());
        let (p,r) = frame.map_or((item.position,item.rotation), |f| (f.position,f.rotation));
        for (field,text) in [ids!(pos_x),ids!(pos_y),ids!(pos_z),ids!(rot_x),ids!(rot_y),ids!(rot_z)]
            .into_iter().zip(crate::fields::shown::placement(p, r)) {
            // Attached placement fields are read-only.
            self.publish_panel_text(cx, field, None, &text);
        }
    }

    pub(crate) fn refresh_title(&self, cx: &mut Cx) {
        let title = title_of(&self.s.path, self.s.is_modified());
        self.ui.window(cx, ids!(main_window)).set_title(cx, &title);
    }

    /// The line under a Fillet's or a Chamfer's edge count: the edge picked, and how far the
    /// finish runs, read on the body it is made on (`FinishEdges::stored_words`). Said again
    /// whenever a build is taken, so the run is on the panel when the build's answer arrives,
    /// without another pick (N-339, law 5).
    pub(crate) fn refresh_edges_said(&mut self, cx: &mut Cx) {
        let item = self.s.props_item.filter(|&id| self.s.properties_row() == Some((id, false)) && self.s.editor.is_none());
        let edges = item.and_then(|id| self.s.doc.finish_edges(id));
        let editing = self.s.edge_edit.as_ref().is_some_and(|e| Some(e.id) == item);
        let said = edges.as_ref().filter(|_| !editing)
            .map(|e| {
                let input = item.and_then(|id| self.s.finish_input_mesh(id, e.input));
                e.stored_words(input.as_deref(), item.map_or(solid_model::FinishAnswer::Waiting, |id| self.s.finish_answer(id)))
            })
            .filter(|said| edges.as_ref().is_some_and(|e| *said != e.stored_count()));
        self.ui.widget(cx, ids!(edges_said)).set_visible(cx, said.is_some());
        if let Some(said) = &said { self.ui.label(cx, ids!(edges_said)).set_text(cx, said); }
        // A receipt that said the run is said again without it once the build has not made it,
        // as a receipt is made again when a count arrives after it.
        if let Some((id, revision, receipt)) = self.s.unsaid_run() {
            if self.edit_status.as_ref().is_some_and(|e| e.revision == revision && e.holds.own == Some(id) && e.answer.starts_with("Created ")) {
                self.replace_receipt(cx, receipt);
            }
        }
    }

    /// Refresh both read-only measurements from the current selection and build.
    pub(crate) fn refresh_measure(&mut self, cx: &mut Cx) {
        let readout_box = self.ui.widget(cx, ids!(readout_box));
        if let Some(mut inner) = readout_box.borrow_mut::<crate::readouts::ReadoutBox>() {
            inner.set_item(self.s.props_item);
        }
        self.refresh_edges_said(cx);
        let guide = self.s.props_item.filter(|id| self.s.properties_row() == Some((*id, false)) && self.s.editor.is_none())
            .and_then(|id| self.s.cylinder_hole_guide(id));
        for path in [ids!(cylinder_end_words), ids!(cylinder_zero_words)] {
            self.ui.widget(cx, path).set_visible(cx, guide.is_some());
        }
        let radial = self.s.props_item.is_some_and(|id| self.s.properties_row() == Some((id, false))
            && self.s.editor.is_none() && self.s.doc.cylinder_hole(id).is_some());
        self.ui.widget(cx, ids!(cylinder_other_end)).set_visible(cx, radial);
        if let Some(guide) = guide {
            // A version-38 distance is displayed in the exact datum once the input
            // arrives. Preserve any text the person has started typing meanwhile.
            let [(_, value), _] = crate::fields::shown::radial_hole(guide.measured.from_end, guide.measured.angle);
            if self.s.shown_fields.iter().any(|(key, _, shown)| *key == live_id!(param2) && *shown != value) {
                self.show_field(cx, ids!(param2), Field::Size(2), value);
            }
            self.ui.label(cx, ids!(cylinder_end_words)).set_text(cx, &format!("From {}", guide.end));
            let angle = self.s.props_item.and_then(|id| self.s.cylinder_hole_angle(id)).unwrap_or(guide.measured.angle);
            self.ui.label(cx, ids!(cylinder_zero_words)).set_text(cx, &crate::fields::shown::radial_angle_words(angle, &guide.zero_direction));
        }
        let (readout, mass, body_mass) = self.s.props_item.and_then(|id| self.s.doc.item(id))
            .map(|item| (self.s.measure_readout(item), self.s.mass_note(item), self.s.body_mass(item)))
            .unwrap_or_default();
        let recovered = self.s.props_item.and_then(|id| self.s.history.row(id))
            .is_some_and(|row| row.mesh.is_some());
        let failed = !recovered && self.s.props_item.is_some_and(|id| self.s.failures.contains_key(&id));
        for slot in [ids!(size_note_slot),ids!(mass_note_slot)] {
            self.ui.widget(cx,slot).set_visible(cx,!failed);
        }
        let sizes = self.ui.widget(cx, ids!(measure));
        let state = readout.state_text();
        sizes.set_text(cx, readout.numbers.as_deref().unwrap_or(&state));
        sizes.set_visible(cx, readout.numbers.is_some() || matches!(readout.state, combine::MeasureState::Ready));
        let failure = self.s.props_item.and_then(|id| {
            self.s.history.row(id)?.reason().map(|reason| self.s.failure_with_repair(id, reason))
        });
        self.ui.label(cx, ids!(build_state)).set_text(cx, failure.as_deref().unwrap_or(&state));
        let rebuild = self.ui.widget(cx, ids!(rebuild));
        let target = self.s.panel_rebuild_target();
        rebuild.set_action_data(target);
        rebuild.set_visible(cx, target.is_some());
        self.ui.label(cx, ids!(body_mass)).set_text(cx, body_mass.as_deref().unwrap_or_default());
        let note = self.ui.widget(cx, ids!(mass_note));
        note.set_text(cx, mass.as_deref().unwrap_or_default());
        note.set_visible(cx, mass.is_some());
    }
}

#[cfg(test)]
pub(crate) mod tests;
