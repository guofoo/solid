//! A Fillet's or a Chamfer's edges changed after it is made (v0.34, decision N-091). Edges
//! shows the body as it was before the feature with the feature's edges lit; a click adds an
//! edge or takes a lit one away; Finish applies the new set as one edit, through the same
//! check and build as the feature's first pick; Escape keeps the feature as it was.
//! The document says what the edges are and the words; the engine finds them on the body.
//!
//! An edit of a set compares and stores names, never positions in a drawing that can be
//! replaced while a person works (N-097): what was there, what was added and what was taken
//! away are kept as the feature stores its edges, a point in its frame and a lasting name,
//! from the first click to Finish. The lit edges are worked out from them on each drawing.
use super::*;
use solid_engine::{PickName, StoredEdge, P3};
use solid_viewport::Part;

/// One edge of the set, as the feature stores it, with the words that say which edge it is.
#[derive(Clone, Debug)]
struct EdgeSlot {
    point: P3,
    name: Option<PickName>,
    words: String,
}

/// Edges pressed on this feature.
pub(crate) struct EdgeEdit {
    pub(crate) id: ItemId,
    /// Finish was pressed and the new set is being checked; input waits for the answer.
    pub(crate) submitted: bool,
    /// The feature stores no list: it rounds every edge of its part.
    every: bool,
    /// The edges stored, in their order (for a feature on every edge, every edge of the
    /// drawing once one is taken away), and which of them have been taken away.
    stored: Vec<EdgeSlot>,
    out: Vec<bool>,
    added: Vec<EdgeSlot>,
    /// It was said that every edge became a list.
    listed: bool,
    /// The drawing the edges were last lit on, and for each edge of the set (stored ones
    /// still in it, then added ones) where it is there: found, lost (on an exact body only,
    /// the one answer the build uses), or not checked on a drawing that is not exact.
    pub(crate) lit_on: Option<Arc<Mesh>>,
    found: Vec<StoredEdge>,
    /// Each stored pick of the set found with an end it was picked at no longer at it (N-162),
    /// as the engine reports it for the row, beside the edge of the body shown it is found as;
    /// its words are made when they are said, as the row's build then stands (N-180, 3).
    unheld: Vec<solid_engine::UnheldEnd>,
    /// For each edge of the set, in its order: the edge as it is now, by its own name, where it
    /// was found with such an end. Return keeps it so, which clears the row's notice (N-171, 2).
    renew: Vec<Option<EdgeSlot>>,
    /// What the status last said: lost and unchecked edges, and whether the body was drawn.
    told: (usize, usize, bool),
    /// The edge the last click left lit, on the drawing it was clicked on: the hint describes
    /// it (N-267), by the hit, whatever order the set lights its edges in.
    clicked: Option<(PickedPart, Arc<Mesh>)>,
}

/// What a click on an edge of the body before the feature does to the set (N-267): the one
/// decision. The click's handler applies it and decides nothing itself, and the status asks it
/// of every piece of every lost pick before saying what a click will do.
#[derive(Clone, Debug)]
enum ClickAnswer {
    /// A lit edge, the set's last: kept.
    Refused,
    /// A lit edge: the edges of the set at `taken` (its places) are taken out: every one found
    /// as it, and then each that the set left would find as it, until it is lit by none (N-275:
    /// a click is a statement about the edge clicked); `went_with`, those of them that were
    /// not found as it before the click (a lost pick that could only be that edge once its
    /// piece's name was gone). `listed`, the first taken from a feature on every edge, which
    /// then lists the others by name.
    TakenOut { listed: bool, taken: Vec<usize>, went_with: Vec<usize> },
    /// An unlit edge while the set means every edge: nothing changes.
    Every,
    /// Stored edges taken away in this edit that the click's edge is found as again, each by
    /// its stored name alone, where the set they would make, resolved whole, lights the edge
    /// clicked (N-275): put back as they were stored.
    PutBack(Vec<usize>),
    /// A piece of the lost pick at this place of the set: the piece, by its own name, takes
    /// its place (N-238).
    TakesPlace(usize, EdgeSlot),
    /// An edge the set does not hold: added, by its own name.
    Added(EdgeSlot),
    /// An edge whose name the set holds already.
    AlreadyIn,
    /// No edge the feature can take.
    NotAnEdge,
}

/// Which pick of the set an edge of a draft is: a stored one (its place among the stored), one
/// added in this edit (its place among the added), or the one a click adds.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pick { Stored(usize), Added(usize), New }

/// A set as it stands or as a click would leave it (N-275): which stored picks are out of it,
/// and the edges added, each with which pick it is. A click is decided on the set it would
/// leave, resolved whole as the drawing resolves it, and applied by taking that set.
#[derive(Clone, Debug)]
struct Draft { out: Vec<bool>, added: Vec<(Pick, EdgeSlot)> }

impl Draft {
    /// Take the `i`th edge of the set out of it.
    fn take_out(&mut self, i: usize) {
        let mut seen = 0;
        for slot in 0..self.out.len() {
            if self.out[slot] { continue; }
            if seen == i { self.out[slot] = true; return; }
            seen += 1;
        }
        self.added.remove(i - seen);
    }

    /// Take the edges at these places of the set out of it.
    fn take_out_all(&mut self, places: &[usize]) {
        let mut places = places.to_vec();
        places.sort_unstable_by(|a, b| b.cmp(a));
        places.dedup();
        for i in places { self.take_out(i); }
    }
}

/// What a press of Take Away Lost does next (N-267).
#[derive(Clone, Copy, Debug, PartialEq)]
enum TakeAway {
    /// The lost pick at this place of the set is taken out.
    Takes(usize),
    /// Every edge left is lost and one is left: the feature keeps it.
    KeepsLast,
    NoneLost,
}

impl TakeAway {
    /// The next press, with `count` edges in the set and the first lost at `first`.
    fn next(count: usize, first: Option<usize>) -> Self {
        match first {
            None => Self::NoneLost,
            Some(_) if count <= 1 => Self::KeepsLast,
            Some(i) => Self::Takes(i),
        }
    }

    /// How many presses in a row each take one out, from `count` edges with `lost` lost.
    fn presses(mut count: usize, mut lost: usize) -> usize {
        let mut n = 0;
        while let Self::Takes(_) = Self::next(count, (lost > 0).then_some(0)) { n += 1; count -= 1; lost -= 1; }
        n
    }
}

impl EdgeEdit {
    /// The set still means every edge of the part.
    fn every(&self) -> bool { self.every && !self.out.contains(&true) && self.added.is_empty() }

    /// Nothing taken away or added, no edge to keep as it is now (N-171, 2), and no edge of the
    /// body held twice.
    fn unchanged(&self) -> bool {
        !self.out.contains(&true) && self.added.is_empty() && self.renew.iter().all(Option::is_none) && !self.repeats().contains(&true)
    }

    /// The edge of the body shown that the `i`th edge of the set is found as.
    fn shown_edge(&self, i: usize) -> Option<u32> {
        self.lit_on.as_ref()?;
        self.found.get(i).and_then(|f| f.lit()).map(|(edge, _)| edge)
    }

    /// For each edge of the set, in its order, whether an earlier one is found as the same edge
    /// of the body shown: two stored picks found as one edge, the pieces of an edge whose
    /// divider is gone or suppressed. Edges counts, says and writes by edge of the body shown,
    /// so such an edge once; the stored picks themselves are not touched until Return (the
    /// architect's ruling on review AL's finding 1).
    fn repeats(&self) -> Vec<bool> {
        let mut seen = std::collections::HashSet::new();
        (0..self.set().len()).map(|i| self.shown_edge(i).is_some_and(|edge| !seen.insert(edge))).collect()
    }

    /// How many edges of the body the set holds: each edge once, however many stored picks it
    /// is found from, and each edge not found (lost, or not checked yet) on its own.
    fn edge_count(&self) -> usize { self.repeats().iter().filter(|r| !**r).count() }

    /// What Return stores: each edge of the set once, one found with an end it was picked at no
    /// longer at it as it is now, by its own name (N-171, 2), from whichever of its stored picks
    /// says so.
    fn kept(&self) -> Vec<&EdgeSlot> {
        let set = self.set();
        let repeats = self.repeats();
        set.iter().enumerate().filter(|(i, _)| !repeats[*i]).map(|(i, &s)| {
            let same = |j: usize| j == i || self.shown_edge(i).is_some() && self.shown_edge(j) == self.shown_edge(i);
            (0..set.len()).filter(|&j| same(j)).find_map(|j| self.renew.get(j).and_then(Option::as_ref)).unwrap_or(s)
        }).collect()
    }

    /// The edges of the set: the stored ones still in it, then the added ones.
    fn set(&self) -> Vec<&EdgeSlot> {
        if self.every() { return Vec::new(); }
        self.stored.iter().zip(&self.out).filter(|(_, out)| !**out).map(|(s, _)| s).chain(&self.added).collect()
    }

    /// Take the `i`th edge of the set out of it.
    fn take_out(&mut self, i: usize) {
        let mut draft = self.draft();
        draft.take_out(i);
        self.take(draft);
    }

    /// The set as it stands, as a draft a click can change.
    fn draft(&self) -> Draft {
        Draft { out: self.out.clone(), added: self.added.iter().cloned().enumerate().map(|(j, s)| (Pick::Added(j), s)).collect() }
    }

    /// The edges of a draft's set, in its order, each with which pick it is.
    fn members<'a>(&'a self, draft: &'a Draft) -> Vec<(Pick, &'a EdgeSlot)> {
        self.stored.iter().enumerate().filter(|(i, _)| !draft.out[*i]).map(|(i, s)| (Pick::Stored(i), s))
            .chain(draft.added.iter().map(|(p, s)| (*p, s))).collect()
    }

    /// Where each edge of a draft's set is found on `mesh`: the whole set resolved at once, by
    /// the resolver the drawing uses (`seed_edge_edit`), so a name found by elimination against
    /// another is found so here too.
    fn resolve(&self, draft: &Draft, mesh: &Mesh, pose: (P3, P3)) -> Vec<(Pick, StoredEdge)> {
        let members = self.members(draft);
        let points: Vec<_> = members.iter().map(|(_, s)| s.point).collect();
        let names: Vec<_> = members.iter().map(|(_, s)| s.name.clone()).collect();
        members.iter().map(|(p, _)| *p).zip(mesh.stored_edges(&points, &names, pose)).collect()
    }

    /// The set a click's answer leaves; none for an answer that changes nothing (or, taking an
    /// edge from a feature on every edge, lists the others first).
    fn after(&self, answer: &ClickAnswer) -> Option<Draft> {
        let mut draft = self.draft();
        match answer {
            ClickAnswer::TakenOut { listed: false, taken, .. } if !self.every() => draft.take_out_all(taken),
            ClickAnswer::PutBack(back) => for &i in back { draft.out[i] = false; },
            ClickAnswer::TakesPlace(i, slot) => { draft.take_out(*i); draft.added.push((Pick::New, slot.clone())); }
            ClickAnswer::Added(slot) => draft.added.push((Pick::New, slot.clone())),
            _ => return None,
        }
        Some(draft)
    }

    /// Take a draft as the set.
    fn take(&mut self, draft: Draft) {
        self.out = draft.out;
        self.added = draft.added.into_iter().map(|(_, s)| s).collect();
    }

    fn lost(&self, doc: &solid_model::Document) -> Vec<String> {
        if self.lit_on.is_none() { return Vec::new(); }
        // Each in the one rule's words, as its row says it (review AG, F3), after the model's
        // subject for the edge (N-223).
        self.set().into_iter().zip(&self.found).filter_map(|(s, f)| match f {
            StoredEdge::Lost(why) => Some(doc.lost_words(s.name.as_ref(), s.point, &why.words())),
            _ => None,
        }).collect()
    }

    /// The places in the set of its lost edges, with the pieces of each on the body shown.
    fn lost_places(&self) -> Vec<(usize, Vec<u32>)> {
        if self.lit_on.is_none() { return Vec::new(); }
        self.found.iter().enumerate().filter_map(|(i, f)| match f {
            StoredEdge::Lost(why) => Some((i, why.pieces().to_vec())),
            _ => None,
        }).collect()
    }

    /// How many edges of the set are not checked yet: the drawing shown is not exact.
    fn unchecked(&self) -> usize {
        if self.lit_on.is_none() { return self.set().len(); }
        self.found.iter().filter(|f| **f == StoredEdge::Unchecked).count()
    }

    /// How many edges of the set are lost (on the exact body shown).
    fn lost_count(&self) -> usize {
        if self.lit_on.is_none() { return 0; }
        self.set().into_iter().zip(&self.found).filter(|(_, f)| matches!(f, StoredEdge::Lost(_))).count()
    }

    fn summary(&self) -> (usize, usize, bool) { (self.lost_count(), self.unchecked(), self.lit_on.is_some()) }
}

/// What the feature being changed stands on, as the build answers it (N-050: a failed finish
/// passes its body on, so a feature on it has a body).
#[derive(Debug, PartialEq)]
enum StandsOn { Body, NoBody(ItemId, String), Waiting }

impl State {
    /// The body `input` gives the feature on it, by the part's history: no body when the
    /// history says the input failed with nothing to pass on (the feature waits for `cause`);
    /// waiting while an input has failed and the history has not answered yet.
    fn stands_on(&self, input: ItemId) -> StandsOn {
        let Some(edit) = self.edge_edit.as_ref() else { return StandsOn::Body };
        if let Some(row) = self.history.row(edit.id) {
            return match row.waiting_for.and_then(|cause| self.doc.item(cause)) {
                Some(cause) => StandsOn::NoBody(cause.id, cause.name.clone()),
                None => StandsOn::Body,
            };
        }
        if self.failed_input(edit.id).is_none() && !self.failures.contains_key(&input) { StandsOn::Body } else { StandsOn::Waiting }
    }

    /// How far a Fillet or a Chamfer runs, as the last build of a body that holds it says: the
    /// row's own, or its part's (`Mesh::finish_runs`, item 8): what the row's line says where
    /// the window holds no drawing of the body the finish is made on (N-339).
    pub(crate) fn finish_run(&self, id: ItemId) -> Option<solid_engine::FinishRun> {
        let own = self.bodies.get(&id).filter(|b| b.current).map(|b| &b.mesh.finish_runs)
            .or_else(|| self.nested_measures.get(&id).map(|m| &m.finish_runs));
        let part = super::combine::root_of(&self.doc, id).and_then(|root| self.bodies.get(&root.id))
            .filter(|b| b.current).map(|b| &b.mesh.finish_runs);
        own.into_iter().chain(part).flatten().find(|r| r.owner == id).copied()
    }

    fn edited_edges(&self) -> Option<solid_model::FinishEdges> {
        self.doc.finish_edges(self.edge_edit.as_ref()?.id)
    }

    /// Edges: the body before the feature, with its edges lit.
    pub(crate) fn start_edge_edit(&mut self) -> String {
        let need = "Select one Fillet or Chamfer, then press Edges";
        let [id] = self.inputs().rows()[..] else { return need.into() };
        let Some(edges) = self.doc.finish_edges(id) else { return need.into() };
        if self.rolled_rows().contains(&id) || self.rollback.is_some() { return edges.rolled_back(); }
        if self.doc.item(id).is_some_and(|item| item.suppressed) { return edges.suppressed(); }
        let stored: Vec<_> = edges.points.iter().zip(&edges.names).map(|(&point, name)| EdgeSlot {
            point, name: name.clone(),
            words: self.doc.edge_words(name.as_ref(), point),
        }).collect();
        self.edge_edit = Some(EdgeEdit {
            id, submitted: false, every: edges.every, out: vec![false; stored.len()], stored,
            added: Vec::new(), listed: false, lit_on: None, found: Vec::new(), unheld: Vec::new(), renew: Vec::new(), told: (0, 0, false),
            clicked: None,
        });
        self.begin_visit(false);
        self.repair_view = Some(id);
        self.tool = Tool::Select;
        self.set_tool_parts(Vec::new());
        self.seed_edge_edit();
        if let Some(edit) = self.edge_edit.as_mut() {
            edit.told = edit.summary();
        }
        self.edges_line()
    }

    /// Light the set's edges on the body before the feature, when that body is first shown or
    /// is drawn anew; whether they were lit anew.
    pub(crate) fn seed_edge_edit(&mut self) -> bool {
        let Some(edges) = self.edited_edges() else { return false };
        let Some(edit) = self.edge_edit.as_ref().filter(|e| !e.submitted) else { return false };
        // A body that is not the document's present one (an edit upstream is being built) is
        // no answer: nothing of it is lit as a member, and no click acts on it (review L2).
        let Some(body) = self.bodies.get(&edges.input).filter(|b| b.current && self.stands_on(edges.input) == StandsOn::Body) else {
            let edit = self.edge_edit.as_mut().unwrap();
            if edit.lit_on.take().is_none() { return false; }
            edit.found.clear();
            edit.unheld.clear();
            edit.renew.clear();
            self.set_tool_parts(Vec::new());
            return true;
        };
        if edit.lit_on.as_ref().is_some_and(|m| Arc::ptr_eq(m, &body.mesh)) { return false; }
        let mesh = body.mesh.clone();
        let mut unheld = Vec::new();
        let mut renew = Vec::new();
        let (found, lit): (Vec<StoredEdge>, Vec<(u32, P3)>) = if edit.every() {
            (Vec::new(), mesh.every_finish_edge())
        } else {
            let set = edit.set();
            let points: Vec<_> = set.iter().map(|s| s.point).collect();
            let names: Vec<_> = set.iter().map(|s| s.name.clone()).collect();
            let at = mesh.stored_edges(&points, &names, edges.input_pose);
            let others: Vec<_> = names.iter().flatten().collect();
            // An edge found from several stored picks carries every unheld end of those picks,
            // each with the edge it is found as: Edges counts by edge and says each sentence
            // once (review AL's second read, finding 2, N-214).
            for (name, f) in names.iter().zip(&at) {
                let now = f.lit().and_then(|(e, near)| {
                    let end = name.as_ref().and_then(|n| mesh.unheld_end(n, &others))?;
                    unheld.push(solid_engine::UnheldEnd { owner: edit.id, edge: Some(e as usize), ..end });
                    let (point, name) = mesh.finish_edge(e, near, edges.input_pose)?;
                    Some(EdgeSlot { words: self.doc.edge_words(name.as_ref(), point), point, name })
                });
                renew.push(now);
            }
            let lit = at.iter().filter_map(|f| f.lit()).collect();
            (at, lit)
        };
        let mut seen = std::collections::HashSet::new();
        let hits = lit.into_iter().filter(|(edge, _)| seen.insert(*edge)).map(|(edge, point)| PickedPart {
            body: edges.input, part: Part::Edge(edge), point, normal: [0.; 3],
        }).collect();
        let edit = self.edge_edit.as_mut().unwrap();
        edit.found = found;
        edit.unheld = unheld;
        edit.renew = renew;
        edit.lit_on = Some(mesh);
        let owner = edit.id;
        self.set_edge_operands(owner, hits);
        true
    }

    fn relight_edge_edit(&mut self) {
        if let Some(edit) = self.edge_edit.as_mut() { edit.lit_on = None; }
        self.seed_edge_edit();
    }

    /// How many edges the set has, and how many of them are lost; `None` for every edge of a
    /// part not yet drawn.
    fn edge_counts(&self) -> Option<(usize, usize)> {
        let edit = self.edge_edit.as_ref()?;
        if edit.every() { return edit.lit_on.is_some().then_some((self.inputs().parts().len(), 0)); }
        Some((edit.edge_count(), edit.lost(&self.doc).len()))
    }

    /// The status line while the edges are being changed.
    fn edges_line(&self) -> String {
        let (Some(edges), Some(edit)) = (self.edited_edges(), self.edge_edit.as_ref()) else { return String::new() };
        match self.stands_on(edges.input) {
            StandsOn::NoBody(id, cause) => return self.says_failure(id, edges.input_failed(&cause)),
            StandsOn::Waiting => return edges.status_checking(edit.set().len(), edit.set().len()),
            StandsOn::Body => {}
        }
        if edit.every() { return edges.status_every(self.edge_counts().map(|(n, _)| n)); }
        let count = edit.edge_count();
        let lost = edit.lost(&self.doc);
        if lost.is_empty() && edit.unchecked() > 0 { return edges.status_checking(count, edit.unchecked()); }
        let line = edges.status_lost(count, &self.lost_picks(&lost), TakeAway::presses(count, lost.len()));
        // An edge found with an end it was picked at no longer at it says so, each in its own
        // sentence as its row says it, and how Return keeps it as it is now (N-162, N-171,
        // N-180). A row that has not built has rounded nothing: its words say only the length.
        // One record for each edge, said by the model's one function, as the row says it (N-223).
        let built = self.build_failure(edit.id).is_none();
        let words = self.doc.unheld_words(&edit.unheld, built);
        if words.sentences.is_empty() || edit.lit_on.is_none() { return line; }
        // These words say the row's notice themselves: the health does not say it again
        // (status1, N-137 point 5; N-180 (2): both kinds are health).
        self.receipt_holds.set(crate::health::Holds { notice: Some(edit.id), ..self.receipt_holds.get() });
        format!("{}: {}; Return keeps it as it is now. {line}", edges.name, words.text())
    }

    /// The panel's count while the edges are being changed: "3 edges, 1 lost".
    pub(crate) fn edges_count_words(&self) -> Option<String> {
        self.edge_edit.as_ref()?;
        // Counted per edge, by the row caption's precedence (N-180): an edge with an end whose
        // face is still made ends elsewhere; one whose every such end is no longer made has its
        // end face gone. An edge found from several stored picks is one edge, of every kind its
        // picks' ends say (N-214).
        let unheld = self.edge_edit.as_ref().filter(|e| e.lit_on.is_some()).map_or(&[][..], |e| &e.unheld[..]);
        let built = self.edge_edit.as_ref().is_some_and(|e| self.build_failure(e.id).is_none());
        let solid_model::UnheldWords { elsewhere, gone, .. } = self.doc.unheld_words(unheld, built);
        Some(match self.edge_counts() {
            Some((count, lost)) => {
                let mut words = solid_model::FinishEdges::edit_count(count, lost);
                if elsewhere > 0 { words += &format!(", {elsewhere} ending elsewhere"); }
                if gone > 0 { words += &format!(", {gone} whose end face is gone"); }
                words
            }
            None => "every edge".into(),
        })
    }

    /// Whether the set being changed holds an edge whose name is gone.
    pub(crate) fn edges_lost(&self) -> bool {
        self.edge_edit.as_ref().is_some_and(|e| !e.lost(&self.doc).is_empty())
    }

    /// The status, when a body drawn since it was last said changes what it says: an edge
    /// lost or no longer lost, edges checked on the exact body, how many edges "every edge" is.
    pub(crate) fn edge_edit_news(&mut self) -> Option<String> {
        let edit = self.edge_edit.as_mut()?;
        let now = edit.summary();
        if now == edit.told { return None; }
        edit.told = now;
        Some(self.edges_line())
    }

    /// A click while the edges are being changed: add an edge, or take a lit one away.
    pub(crate) fn edge_edit_click(&mut self, hit: Option<PickedPart>) -> String {
        self.seed_edge_edit();
        let Some(edges) = self.edited_edges() else { return String::new() };
        let Some(hit) = hit else { return self.edges_line() };
        if hit.body != edges.input { return edges.other_part(); }
        let Part::Edge(edge) = hit.part else { return edges.not_an_edge() };
        match self.stands_on(edges.input) {
            StandsOn::NoBody(id, cause) => return self.says_failure(id, edges.input_failed(&cause)),
            StandsOn::Waiting => return edges.checking_click(),
            StandsOn::Body => {}
        }
        // What is lit is what a click acts on, and it is the build's answer: only the exact
        // body of the document's present revision has one, so no click changes the set on any
        // other drawing (review L).
        let Some(mesh) = self.bodies.get(&hit.body).filter(|b| b.current).map(|b| b.mesh.clone()) else { return edges.checking_click() };
        if !mesh.exact { return edges.checking_click(); }
        let what = self.part_words(&hit).unwrap_or_else(|_| "the edge".into());
        self.pick_intent += 1;
        let count = self.edge_counts().map_or(0, |(n, _)| n);
        let answer = self.click_answer(&edges, &mesh, edge, hit.point);
        let before = self.lit_edges(edges.input);
        let edit = self.edge_edit.as_mut().unwrap();
        edit.clicked = match answer {
            ClickAnswer::TakenOut { .. } | ClickAnswer::NotAnEdge | ClickAnswer::Every | ClickAnswer::AlreadyIn => None,
            _ => Some((hit, mesh.clone())),
        };
        // The words of the lost picks that go with the edge clicked, as the set holds them now.
        let went: Vec<String> = match &answer {
            ClickAnswer::TakenOut { went_with, .. } => { let set = edit.set(); went_with.iter().map(|&i| set[i].words.clone()).collect() }
            _ => Vec::new(),
        };
        match &answer {
            ClickAnswer::Refused => return edges.last_edge(),
            ClickAnswer::NotAnEdge => return edges.not_an_edge(),
            ClickAnswer::Every => return self.edges_line(),
            ClickAnswer::AlreadyIn => return edges.already_in(&what, &self.edges_line()),
            ClickAnswer::TakenOut { .. } if edit.every() => {
                // Every edge becomes the list of the others, by name, from this click on.
                if edit.stored.is_empty() {
                    let every: Vec<_> = mesh.every_finish_edge().into_iter().filter_map(|(e, p)| {
                        let (point, name) = mesh.finish_edge(e, p, edges.input_pose)?;
                        Some((EdgeSlot { words: self.doc.edge_words(name.as_ref(), point), point, name }, e))
                    }).collect();
                    edit.found = every.iter().map(|(slot, e)| StoredEdge::Found(*e, slot.point)).collect();
                    edit.stored = every.into_iter().map(|(slot, _)| slot).collect();
                    edit.out = vec![false; edit.stored.len()];
                } else {
                    let points: Vec<_> = edit.stored.iter().map(|s| s.point).collect();
                    let names: Vec<_> = edit.stored.iter().map(|s| s.name.clone()).collect();
                    edit.found = mesh.stored_edges(&points, &names, edges.input_pose);
                }
                edit.listed = true;
                for i in (0..edit.found.len()).rev() {
                    if edit.found[i].lit().is_some_and(|(e, _)| e == edge) { edit.take_out(i); }
                }
            }
            _ => {
                // The set the decision left, taken whole; the edge a click adds is said by the
                // words of the click.
                let Some(mut draft) = edit.after(&answer) else { return self.edges_line() };
                for (pick, slot) in &mut draft.added {
                    if *pick == Pick::New { slot.words = what.clone(); }
                }
                edit.take(draft);
            }
        }
        self.relight_edge_edit();
        // Whatever else the click changed on the drawing is said, read from the edges lit
        // before and after it, not from the answer (N-275, c).
        let line = format!("{}{}", self.lights_changed(edges.input, &mesh, edge, &before), self.edges_line());
        match answer {
            ClickAnswer::TakenOut { listed: true, .. } => edges.listed_from_every(&what, count - 1),
            ClickAnswer::TakenOut { .. } => edges.removed_with(&what, &went, &line),
            ClickAnswer::PutBack(_) => edges.put_back(&what, &line),
            ClickAnswer::TakesPlace(..) => edges.piece_taken(&what, &line),
            _ => format!("Picked: {what}. Added to {}. {line}", edges.name),
        }
    }

    /// The edges of `body` lit as the set.
    fn lit_edges(&self, body: ItemId) -> std::collections::BTreeSet<u32> {
        self.inputs().parts().iter().filter(|p| p.body == body).filter_map(|p| match p.part { Part::Edge(e) => Some(e), _ => None }).collect()
    }

    /// Each edge of `body` other than `clicked` lit now and not in `before`, and each in
    /// `before` not lit now, in words and length (N-275, c).
    fn lights_changed(&self, body: ItemId, mesh: &Mesh, clicked: u32, before: &std::collections::BTreeSet<u32>) -> String {
        let now = self.lit_edges(body);
        let words = |e: &u32| {
            let Some(info) = mesh.edge(*e) else { return "an edge".to_string() };
            let hit = PickedPart { body, part: Part::Edge(*e), point: info.middle, normal: [0.; 3] };
            format!("{}, {} mm", self.part_words(&hit).unwrap_or_else(|_| "an edge".into()), crate::fields::show_number(info.length))
        };
        let lit: Vec<String> = now.difference(before).filter(|e| **e != clicked).map(words).collect();
        let dark: Vec<String> = before.difference(&now).filter(|e| **e != clicked).map(words).collect();
        solid_model::FinishEdges::lights_changed(&lit, &dark)
    }

    /// What a click on `edge` of the exact body `mesh`, near `near`, does to the set (N-267):
    /// the one decision, of the edit as it stands, made on the set it would leave and the edge
    /// clicked (N-275). A lit edge is taken out with every pick found as it, and then with each
    /// pick the set left would find as it, so it is lit by none; the last kept (and a click
    /// that would leave no edge). On a feature on every edge an unlit edge changes nothing. An
    /// edge taken away in this edit and found again by its stored name alone is put back, where
    /// the set that makes, resolved whole, lights it; a piece of a lost pick that has split
    /// takes its place (the first such pick's); another edge is added by its own name, unless
    /// the set holds that name already.
    fn click_answer(&self, edges: &solid_model::FinishEdges, mesh: &Mesh, edge: u32, near: P3) -> ClickAnswer {
        let Some(edit) = self.edge_edit.as_ref() else { return ClickAnswer::NotAnEdge };
        let pose = edges.input_pose;
        let lights = |found: &StoredEdge| found.lit().is_some_and(|(e, _)| e == edge);
        let lit = self.inputs().parts().iter().any(|p| p.body == edges.input && p.part == Part::Edge(edge));
        if lit {
            if self.edge_counts().map_or(0, |(n, _)| n) <= 1 { return ClickAnswer::Refused; }
            if edit.every() { return ClickAnswer::TakenOut { listed: !edit.listed, taken: Vec::new(), went_with: Vec::new() }; }
            let places = edit.set().len();
            let mut taken: Vec<usize> = (0..edit.found.len().min(places)).filter(|&i| lights(&edit.found[i])).collect();
            let mut went_with = Vec::new();
            loop {
                let mut draft = edit.draft();
                draft.take_out_all(&taken);
                let kept: Vec<usize> = (0..places).filter(|i| !taken.contains(i)).collect();
                if kept.is_empty() { return ClickAnswer::Refused; }
                let more: Vec<usize> = edit.resolve(&draft, mesh, pose).iter().zip(&kept)
                    .filter(|((_, f), _)| lights(f)).map(|(_, &i)| i).collect();
                if more.is_empty() { break; }
                went_with.extend(&more);
                taken.extend(more);
            }
            return ClickAnswer::TakenOut { listed: false, taken, went_with };
        }
        if edit.every() { return ClickAnswer::Every; }
        let back: Vec<usize> = (0..edit.stored.len()).filter(|&i| edit.out[i]).collect();
        let points: Vec<_> = back.iter().map(|&i| edit.stored[i].point).collect();
        let names: Vec<_> = back.iter().map(|&i| edit.stored[i].name.clone()).collect();
        let put_back: Vec<usize> = mesh.stored_edges(&points, &names, pose).into_iter().zip(&back)
            .filter(|(f, _)| lights(f)).map(|(_, &i)| i).collect();
        if !put_back.is_empty() {
            // Put back only where the set it makes, resolved whole, lights the edge clicked: a
            // name that finds it only by elimination against one not coming back does not.
            let answer = ClickAnswer::PutBack(put_back);
            let lit_after = edit.after(&answer).is_some_and(|d| edit.resolve(&d, mesh, pose).iter().any(|(_, f)| lights(f)));
            if lit_after { return answer; }
        }
        let Some((point, name)) = mesh.finish_edge(edge, near, pose) else { return ClickAnswer::NotAnEdge };
        let slot = EdgeSlot { words: self.doc.edge_words(name.as_ref(), point), point, name };
        let split = (0..edit.found.len()).find(|&i| match &edit.found[i] {
            StoredEdge::Lost(why) => why.pieces().contains(&edge),
            _ => false,
        });
        if let Some(i) = split { return ClickAnswer::TakesPlace(i, slot); }
        // A set never holds the same edge twice: a name it holds already is not added.
        if edit.set().iter().any(|held| solid_engine::same_edge_name(held.name.as_ref(), slot.name.as_ref())) {
            return ClickAnswer::AlreadyIn;
        }
        ClickAnswer::Added(slot)
    }

    /// The edge the last click in Edges left lit, while it is lit on the drawing it was clicked
    /// on: the hint describes it (N-267).
    pub(crate) fn edge_click_hint(&self) -> Option<&PickedPart> {
        let (hit, mesh) = self.edge_edit.as_ref()?.clicked.as_ref()?;
        let shown = self.bodies.get(&hit.body).is_some_and(|b| Arc::ptr_eq(&b.mesh, mesh));
        (shown && self.inputs().parts().iter().any(|p| p.body == hit.body && p.part == hit.part)).then_some(hit)
    }

    /// Each lost edge of the set (`sentences`, in its order) with what a click on each of its
    /// pieces answers, asked of the click's own decision (N-267).
    fn lost_picks(&self, sentences: &[String]) -> Vec<solid_model::LostPick> {
        let (Some(edges), Some(edit)) = (self.edited_edges(), self.edge_edit.as_ref()) else { return Vec::new() };
        let Some(mesh) = edit.lit_on.clone() else { return Vec::new() };
        let middles: std::collections::HashMap<u32, P3> = mesh.every_finish_edge().into_iter().collect();
        // The lost picks a click on a lit edge takes out with it (N-275).
        let mut going = std::collections::HashSet::new();
        for e in self.lit_edges(edges.input) {
            let near = middles.get(&e).copied().unwrap_or([0.; 3]);
            if let ClickAnswer::TakenOut { went_with, .. } = self.click_answer(&edges, &mesh, e, near) { going.extend(went_with); }
        }
        edit.lost_places().into_iter().zip(sentences).map(|((i, pieces), sentence)| {
            let answers: Vec<_> = pieces.iter().map(|&piece| {
                let near = middles.get(&piece).copied().unwrap_or([0.; 3]);
                self.click_answer(&edges, &mesh, piece, near)
            }).collect();
            let put_back_pieces = answers.iter().filter(|a| matches!(a, ClickAnswer::PutBack(_))).count();
            solid_model::LostPick {
                sentence: sentence.clone(),
                takes_place: answers.iter().any(|a| matches!(a, ClickAnswer::TakesPlace(at, _) if *at == i)),
                put_back: put_back_pieces > 0,
                put_back_pieces,
                goes_with: going.contains(&i),
            }
        }).collect()
    }

    /// Take Away Lost: the first lost edge of the set, taken out by its name.
    pub(crate) fn take_away_lost_edge(&mut self) -> String {
        self.seed_edge_edit();
        let Some(edges) = self.edited_edges() else { return "Press Edges on a Fillet or a Chamfer first".into() };
        let Some(edit) = self.edge_edit.as_mut().filter(|e| !e.submitted) else { return "Press Edges on a Fillet or a Chamfer first".into() };
        let first = edit.lit_on.as_ref().and(edit.found.iter().position(|f| matches!(f, StoredEdge::Lost(_))));
        let i = match TakeAway::next(edit.edge_count(), first) {
            TakeAway::NoneLost => return edges.none_lost(),
            TakeAway::KeepsLast => return edges.last_edge(),
            TakeAway::Takes(i) => i,
        };
        let words = edit.set()[i].words.clone();
        edit.take_out(i);
        self.pick_intent += 1;
        self.relight_edge_edit();
        let edit = self.edge_edit.as_mut().unwrap();
        edit.told = edit.summary();
        let (count, lost) = (edit.edge_count(), edit.lost(&self.doc));
        edges.lost_taken(&words, count, &self.lost_picks(&lost), TakeAway::presses(count, lost.len()))
    }

    /// Whether Finish would leave the set as it was.
    pub(crate) fn edges_unchanged(&self) -> bool {
        self.edge_edit.as_ref().is_some_and(EdgeEdit::unchanged)
    }

    /// Escape, Cancel or another command: the feature stays as it was.
    pub(crate) fn end_edge_edit(&mut self) {
        if self.edge_edit.take().is_none() { return; }
        self.repair_view = None;
        self.clear_tool_topology();
        self.pick_intent += 1;
    }
}

impl App {
    pub(super) fn edge_edit_command(&mut self, cx: &mut Cx, command: Command) {
        let message = match command {
            Command::EditEdges => { self.s.visit_for_properties(false); self.s.start_edge_edit() }
            Command::CancelEdges if self.end_visit(cx) => return,
            Command::CancelEdges => "Nothing is being changed".into(),
            Command::FinishEdges => self.finish_edges(),
            Command::TakeAwayLostEdge => self.s.take_away_lost_edge(),
            _ => unreachable!("not an edge command"),
        };
        self.status(cx, &message);
        self.document_changed(cx);
    }

    fn finish_edges(&mut self) -> String {
        let Some((id, edges)) = self.s.edge_edit.as_ref().filter(|e| !e.submitted)
            .and_then(|e| Some((e.id, self.s.doc.finish_edges(e.id)?))) else {
            return "Press Edges on a Fillet or a Chamfer first".into();
        };
        if self.s.edges_unchanged() {
            let message = if edges.every { edges.unchanged_every() } else { edges.unchanged(edges.points.len()) };
            self.s.end_edge_edit();
            return message;
        }
        let edit = self.s.edge_edit.as_ref().unwrap();
        let (points, names): (Vec<_>, Vec<_>) = edit.kept().into_iter().map(|s| (s.point, s.name.clone())).unzip();
        let count = points.len();
        self.s.pending_pattern = None;
        match self.s.edge_set_job(id, points, names) {
            Ok(job) => match ensure_build_worker(&mut self.s.modifier_worker) {
                Ok(()) => {
                    finish::submit_finish(self.s.modifier_worker.as_ref().unwrap(), job);
                    if let Some(edit) = self.s.edge_edit.as_mut() { edit.submitted = true; }
                    // The edit is over when Finish is pressed: what comes before the answer
                    // waits for it and is then ordinary input (N-097).
                    self.hold_input_until_edit_answers();
                    format!("Building {} with {}", edges.name, solid_model::FinishEdges::count_words(count))
                }
                Err(reason) => { self.s.pending_modifier = None; reason }
            },
            Err(reason) => reason,
        }
    }
}

#[cfg(test)]
mod tests;
