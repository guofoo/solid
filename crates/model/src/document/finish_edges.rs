//! A Fillet's or a Chamfer's edges, changed after it is made (v0.34, decision N-091): what the
//! feature has, and the words the window shows while a person adds or takes away an edge.
use super::{Document, ItemId, Kind};
use solid_engine::{PickName, P3};

/// The edges of a Fillet or a Chamfer as the document stores them.
#[derive(Clone, Debug, PartialEq)]
pub struct FinishEdges {
    /// The feature: "Fillet 1".
    pub name: String,
    /// "Fillet" or "Chamfer".
    pub kind: &'static str,
    /// A point on each edge, in the feature's frame. Empty: the feature rounds every edge of
    /// its body (see `every`).
    pub points: Vec<P3>,
    /// Each edge's lasting name, where it has one.
    pub names: Vec<Option<PickName>>,
    /// The single pick as displayed, including an older file's removal
    /// mark. Do not put that mark into the pick returned to the editor.
    picked: Option<String>,
    /// The body the feature rounds, as the feature's first pick saw it, and its name.
    pub input: ItemId,
    pub input_name: String,
    /// Where that body sits in the feature's frame.
    pub input_pose: (P3, P3),
    /// The feature lists no edge, which the builder reads as every edge of the body.
    pub every: bool,
}

/// A lost edge of the set being changed, as Edges says it (N-267): its sentence, and what a
/// click on each of its pieces answers, as the click's own decision answers it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LostPick {
    /// "The edge Extrude 1 edge (Line 1 / end) has split" ([`Document::lost_words`]).
    pub sentence: String,
    /// A click on one of its pieces takes its place.
    pub takes_place: bool,
    /// A click on one of its pieces puts back a stored edge taken away in this edit.
    pub put_back: bool,
    /// How many of its pieces answer so.
    pub put_back_pieces: usize,
    /// A click on a lit piece takes it out with that piece (N-275): once the piece's own name is
    /// gone it could only be found as that piece, and a click leaves the edge it is on dark.
    pub goes_with: bool,
}

fn edges(count: usize) -> String {
    if count == 1 { "1 edge".into() } else { format!("{count} edges") }
}

/// What the window holds of a Fillet's or a Chamfer's build (N-340): the build's count of
/// its run on an exact body; a body that is approximate, on which how far it runs is not
/// known; the row failed; or no answer yet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FinishAnswer {
    Ran(solid_engine::FinishRun),
    Approximate,
    Failed,
    Waiting,
}

/// How far a Fillet or a Chamfer picked on edges of a body runs on that body (N-339): the
/// picks, and every edge the finish takes, the picks and the edges tangent to them, in edges
/// and in length. The one reading for the line said of the picks before the build, the
/// receipt of a finish made at once, and the row's line after the build; read on the body
/// the finish is made on with [`solid_engine::Mesh::tangent_run`], a lookup in what the
/// body already holds (no kernel is asked).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FinishReach {
    /// The display edges picked, each once.
    pub picked: usize,
    /// The display edges the finish takes.
    pub edges: usize,
    /// Their length in all, mm.
    pub length: f64,
}

impl FinishReach {
    /// Read on `mesh`, the body the finish is made on, `picks` its display edges. None where
    /// the body cannot say how far a finish runs: one built from triangles has no runs (a
    /// finish on it takes the picks alone), and an approximate drawing of an exact part is not
    /// the body the finish is made on. None with no edge picked.
    pub fn on(mesh: &solid_engine::Mesh, picks: &[usize]) -> Option<Self> {
        if !mesh.exact { return None; }
        let mut picked: Vec<usize> = picks.iter().copied().filter(|&e| e < mesh.edge_info.len()).collect();
        picked.sort_unstable();
        picked.dedup();
        if picked.is_empty() { return None; }
        let run = mesh.tangent_run(&picked);
        let length = run.iter().filter_map(|&e| mesh.edge_info.get(e)).map(|e| e.length).sum();
        Some(Self { picked: picked.len(), edges: run.len(), length })
    }

    /// The build's own answer (`Mesh::finish_runs`): what the row says where the window holds
    /// no drawing of the body the finish is made on (a part that built: its rows before the
    /// last are not drawn). The tables hold it to [`FinishReach::on`]'s reading.
    pub fn of_build(run: solid_engine::FinishRun) -> Self {
        Self { picked: run.picked, edges: run.edges, length: run.length }
    }

    /// The finish takes more than the picks.
    pub fn runs_on(&self) -> bool { self.edges > self.picked }

    /// "Fillet 2 runs on from it round the edges tangent to it: 7 edges, 141.115 mm in all":
    /// `name` the feature's, `picks` how many edges it names.
    pub fn words(&self, name: &str, picks: usize) -> String {
        let them = if picks == 1 { "it" } else { "them" };
        format!("{name} runs on from {them} round the edges tangent to {them}: {}, {} mm in all", edges(self.edges), millimetres(self.length))
    }
}

impl FinishEdges {
    /// The panel's line: "2 edges".
    pub fn count_words(count: usize) -> String { edges(count) }

    /// The panel's line for the feature as stored: "2 edges", or "every edge".
    pub fn stored_count(&self) -> String {
        if self.every { "every edge".into() } else { edges(self.points.len()) }
    }

    /// The panel's line for the feature as stored: what was picked, and what the build made of
    /// it (smalls2 B, N-339, N-340). Where the build ran the finish on round edges tangent to
    /// the picks, how far: "1 edge picked: Extrude 1 edge (Line 1 / top). Fillet 1 runs on
    /// from it round the edges tangent to it: 4 edges, 215.398 mm in all", read on the body
    /// the feature is made on (`input`) by [`FinishReach::on`], the reading the line before
    /// the build makes, where it is the build's count, and otherwise the build's own count.
    /// Where the build made the finish on an approximate body or it failed, no count and no
    /// length: a clause says the run is not known. Before the answer, the picks alone. The
    /// edge picked is named as that body names it, or by its stored name.
    pub fn stored_words(&self, input: Option<&solid_engine::Mesh>, answer: FinishAnswer) -> String {
        if self.every || self.points.is_empty() { return self.stored_count(); }
        let found: Vec<usize> = input.map(|mesh| mesh.stored_edges(&self.points, &self.names, self.input_pose).iter()
            .filter_map(|f| f.lit()).map(|(e, _)| e as usize).collect()).unwrap_or_default();
        // The one edge picked, in the words the Edges panel gives it.
        let words = match (self.points.len(), &found[..]) {
            (1, &[edge]) => input.and_then(|mesh| mesh.edge_description(edge)).map(str::to_owned),
            _ => None,
        }.or_else(|| self.picked.clone());
        let picked = match words {
            Some(words) => format!("1 edge picked: {words}"),
            None => format!("{} picked", edges(self.points.len())),
        };
        let them = if self.points.len() == 1 { "it" } else { "them" };
        let unknown = |why: String| format!("{picked}. How far {} runs on round the edges tangent to {them} is not known {why}", self.name);
        let reach = match answer {
            FinishAnswer::Waiting => None,
            FinishAnswer::Approximate => return unknown("on an approximate body".into()),
            FinishAnswer::Failed => return unknown(format!("while {} fails", self.name)),
            FinishAnswer::Ran(run) => Some(input.and_then(|mesh| FinishReach::on(mesh, &found))
                .filter(|reach| reach.edges == run.edges).unwrap_or_else(|| FinishReach::of_build(run))),
        };
        match reach.filter(FinishReach::runs_on) {
            Some(reach) => format!("{picked}. {}", reach.words(&self.name, self.points.len())),
            None => picked,
        }
    }

    /// A finish's failure beside a face too narrow for it, with the edge the face is beside
    /// named from the body the finish is made on, as the Edges panel words a pick (smalls2 B).
    /// Unchanged where the failure names no edge or the body does not hold it.
    pub fn name_beside(error: &mut solid_engine::BuildError, input: &solid_engine::Mesh) {
        let Some(name) = error.beside_edge() else { return };
        let Some(words) = input.named_edge_index(name).ok().and_then(|i| input.edge_description(i)) else { return };
        let words = words.to_owned();
        error.name_beside(&words);
    }

    /// The panel's line while the edges are being changed: "3 edges, 1 lost".
    pub fn edit_count(count: usize, lost: usize) -> String {
        if lost == 0 { edges(count) } else { format!("{}, {lost} lost", edges(count)) }
    }

    /// What the status says while the edges are being changed.
    pub fn status(&self, count: usize) -> String {
        format!("{}: {}. {}", self.name, edges(count), Self::HOW)
    }

    const HOW: &'static str = "Click an edge to add it, a lit edge to take it away. Return or Finish applies; Escape keeps it as it was";

    /// The status while the set still means every edge of the part, counted on the body shown.
    pub fn status_every(&self, count: Option<usize>) -> String {
        let count = count.map(|n| format!(": {}", edges(n))).unwrap_or_default();
        format!("{} rounds every edge of its part{count}. Click a lit edge to take it away. Return or Finish applies; Escape keeps it as it was", self.name)
    }

    /// The status with edges that are lost: the first is named with why, in the words its row
    /// gives ("... has split", "... has changed its ends", "... is gone"), and then what a
    /// click and Take Away Lost will do with them. `lost` holds, for each lost edge of the set
    /// in its order, its sentence ([`Document::lost_words`]) and what a click on each of its
    /// pieces answers, as the click's own decision answers it (N-267); `presses`, how many
    /// presses of Take Away Lost will each take one out. Each clause states only what is so: a
    /// click that takes a lost edge's place, of the edges some piece answers so for; a piece
    /// taken away in this edit that a click puts back, where there is one; a click on a lit
    /// piece that takes a lost edge out with it (N-275), of the edges it does so for; "stays as
    /// saved", of the edges no click answers; Take Away Lost, for the presses that will be
    /// taken.
    pub fn status_lost(&self, count: usize, lost: &[LostPick], presses: usize) -> String {
        let [first, more @ ..] = lost else { return self.status(count) };
        let gone = match more.len() {
            0 => first.sentence.clone(),
            1 => format!("{}, and 1 more is lost", first.sentence),
            n => format!("{}, and {n} more are lost", first.sentence),
        };
        format!("{}: {}. {gone}; {}. Click an edge to add it, a lit edge to take it away; Return applies",
            self.name, Self::edit_count(count, lost.len()), Self::what_next(lost, presses))
    }

    /// What a click and Take Away Lost will do with the lost edges: see [`Self::status_lost`].
    fn what_next(lost: &[LostPick], presses: usize) -> String {
        let one = lost.len() == 1;
        let pick = |k: usize| -> String {
            const ORD: [&str; 5] = ["first", "second", "third", "fourth", "fifth"];
            ORD.get(k).map_or_else(|| format!("lost edge {}", k + 1), |w| w.to_string())
        };
        let which = |ks: &[usize]| -> String {
            let names: Vec<_> = ks.iter().map(|&k| pick(k)).collect();
            match &names[..] {
                [a] => format!("the {a}"),
                [rest @ .., last] => format!("the {} and {last}", rest.join(", ")),
                [] => String::new(),
            }
        };
        let replaced: Vec<usize> = (0..lost.len()).filter(|&k| lost[k].takes_place).collect();
        let going: Vec<usize> = (0..lost.len()).filter(|&k| lost[k].goes_with).collect();
        let stays: Vec<usize> = (0..lost.len()).filter(|&k| !lost[k].takes_place && !lost[k].put_back && !lost[k].goes_with).collect();
        let put_back = lost.iter().any(|l| l.put_back);
        let mut clauses = vec![];
        if put_back {
            clauses.push(if lost.iter().map(|l| l.put_back_pieces).sum::<usize>() == 1 {
                "a click on the piece taken away puts it back".to_string()
            } else {
                "a click on a piece taken away puts it back".to_string()
            });
        }
        if !replaced.is_empty() {
            let other = if put_back { "another" } else { "one" };
            clauses.push(match (one, replaced.len() == lost.len()) {
                (true, _) => format!("a click on {other} of its pieces takes its place"),
                (false, true) => format!("a click on {other} of the pieces of a lost edge takes that edge's place"),
                (false, false) => format!("a click on {other} of the pieces of {} takes its place", which(&replaced)),
            });
        }
        if !going.is_empty() {
            clauses.push(match (one, going.len() == lost.len()) {
                (true, _) => "a click on a lit piece takes it out with that piece".to_string(),
                (false, true) => "a click on a lit piece of a lost edge takes that edge out with it".to_string(),
                (false, false) => format!("a click on a lit piece of {} takes that edge out with it", which(&going)),
            });
        }
        let take = match (presses, one) {
            (0, _) => None,
            (_, true) => Some("Take Away Lost takes it out".to_string()),
            (p, false) if p >= lost.len() => Some("Take Away Lost takes them out, one a press".to_string()),
            (p, false) if p + 1 == lost.len() => Some("Take Away Lost takes out all but the last, one a press".to_string()),
            (p, false) => Some(format!("Take Away Lost takes out the first {p}, one a press")),
        };
        if !stays.is_empty() {
            let subject = match (one, stays.len() == lost.len()) {
                (true, _) => "it stays".to_string(),
                (false, true) => "they stay".to_string(),
                (false, false) => format!("{} {}", which(&stays), if stays.len() == 1 { "stays" } else { "stay" }),
            };
            clauses.push(match (&take, one) {
                (Some(_), true) => format!("{subject} as saved until Take Away Lost takes it out"),
                (None, true) => format!("{subject} as saved until another edge is added and Take Away Lost takes it out"),
                (_, false) => format!("{subject} as saved"),
            });
            if !one { clauses.extend(take); }
            return clauses.join("; ");
        }
        // Every lost edge answers a click: Take Away Lost is the other way, said last.
        let words = clauses.join("; ");
        match take {
            Some(take) if one => format!("{words}, or {take}"),
            Some(take) => format!("{words}; {take}"),
            None => words,
        }
    }

    /// The status while some named edges of the set are not checked: the drawing shown is
    /// a preview or an approximate body, and only the exact body says whether an edge is lost.
    pub fn status_checking(&self, count: usize, unchecked: usize) -> String {
        let which = if unchecked == count { "its edges".to_string() } else { format!("{unchecked} of its edges") };
        format!("{}: {}. Checking {which} on the exact body; click when the part is drawn exactly", self.name, edges(count))
    }

    /// A click while the edges are being checked: no click changes the set until the exact
    /// body answers which edges are in it.
    pub fn checking_click(&self) -> String {
        format!("{} changes its edges on the exact body, which is still being built: click again when it is drawn", self.name)
    }

    /// Edges while the body before the feature did not build: nothing can be clicked on it.
    pub fn input_failed(&self, cause: &str) -> String {
        format!("{cause} did not build, so {} has no body to stand on and its edges cannot be changed until it does. Escape keeps {} as it was", self.name, self.name)
    }

    /// A click on an edge the set holds already, by its name.
    pub fn already_in(&self, what: &str, line: &str) -> String { format!("{what} is already one of the edges of {}. {line}", self.name) }

    /// The first edge taken away from a feature on every edge: said once, with what the set becomes.
    pub fn listed_from_every(&self, what: &str, others: usize) -> String {
        format!("Took away {what}. {} rounded every edge of its part; it now lists the other {others} by name, so an edge the part gains later is not rounded. {}",
            self.name, self.status(others))
    }

    /// A lost edge taken out of the set by name.
    /// A click on a piece of a pick that has split: the piece takes its place (N-238).
    pub fn piece_taken(&self, what: &str, line: &str) -> String {
        format!("Picked: {what}. It takes the place of the edge that had split in {}. {line}", self.name)
    }

    pub fn lost_taken(&self, what: &str, count: usize, lost: &[LostPick], presses: usize) -> String {
        format!("Took away the lost edge, {what}. {}", self.status_lost(count, lost, presses))
    }

    /// A click on a piece taken away in this edit, found again by its stored name alone: it is
    /// put back as it was stored (N-267: not "Added"). The count that follows says it where
    /// the click lights more than the edge clicked.
    pub fn put_back(&self, what: &str, line: &str) -> String {
        format!("Picked: {what}. Put back in {} as it was stored. {line}", self.name)
    }

    /// Take Away Lost with no lost edge.
    pub fn none_lost(&self) -> String { format!("No edge of {} is lost", self.name) }

    /// Edges on a suppressed feature.
    pub fn suppressed(&self) -> String {
        format!("{} is suppressed: Unsuppress it, then press Edges to change its edges", self.name)
    }

    /// Edges while the part is rolled back.
    pub fn rolled_back(&self) -> String {
        format!("Roll Forward to the end of the part, then press Edges to change the edges of {}", self.name)
    }

    /// A click that would take away the last edge.
    pub fn last_edge(&self) -> String {
        format!("A {} needs an edge, so {} keeps this one. Delete removes {}", self.kind, self.name, self.name)
    }

    /// A click on a face, or on another part.
    pub fn not_an_edge(&self) -> String { format!("Click an edge: {} rounds edges", self.name) }
    pub fn other_part(&self) -> String {
        format!("That edge is on another part. {} takes only edges of the part it is on", self.name)
    }

    /// The edge just added or taken away, by its words, then the status line as it now is.
    pub fn added(&self, what: &str, line: &str) -> String { format!("Added {what}. {line}") }
    pub fn removed(&self, what: &str, line: &str) -> String { format!("Took away {what}. {line}") }

    /// A lit edge taken away with the lost edges that would have been found as it once its own
    /// name was gone (N-275): each is named, and goes with it, so the edge clicked is dark.
    pub fn removed_with(&self, what: &str, went: &[String], line: &str) -> String {
        let Some((last, rest)) = went.split_last() else { return self.removed(what, line) };
        let (noun, list) = if rest.is_empty() { ("the lost edge", last.clone()) } else { ("the lost edges", format!("{} and {last}", rest.join(", "))) };
        format!("Took away {what}, and with it {noun} {list}, which would have been found as that edge. {line}")
    }

    /// What else a click changed on the drawing (N-275, c): each edge other than the one
    /// clicked that is lit now and was not, and each that was lit and is not, by its words and
    /// length; nothing when no other edge changed.
    pub fn lights_changed(now: &[String], dark: &[String]) -> String {
        let mut said = String::new();
        if !now.is_empty() { said += &format!("Lit now as well: {}. ", now.join("; ")); }
        if !dark.is_empty() { said += &format!("No longer lit: {}. ", dark.join("; ")); }
        said
    }

    /// Finish with the same edges as before: no edit.
    pub fn unchanged(&self, count: usize) -> String { format!("{} keeps its {}: nothing changed", self.name, edges(count)) }
    /// Finish with every edge still in the set: no edit.
    pub fn unchanged_every(&self) -> String { format!("{} keeps every edge: nothing changed", self.name) }
    /// Escape or Cancel.
    pub fn kept(&self) -> String { format!("{} kept its edges", self.name) }
    /// Finish applied.
    pub fn applied(&self, count: usize) -> String { format!("{} now has {}", self.name, edges(count)) }
    /// Finish applied, and the new set could not be built.
    pub fn applied_failed(&self, count: usize, reason: &str) -> String {
        format!("{} now has {}, and it failed: {}. Undo takes the edit back", self.name, edges(count), reason.trim_end_matches('.'))
    }
}

impl Document {
    /// What starts a sentence about a stored edge (review AL's second and third reads, N-214,
    /// N-223). Words made now from the document get their start from what the edge is, never
    /// from the words, which hold names a designer chose (a row may be named "the edge"; a
    /// row's name keeps its case): an edge between two faces of one row, "Extrude 1 edge (Line 1
    /// / end)", is "The edge Extrude 1 edge (Line 1 / end)"; one between two rows' faces, whose
    /// words the engine makes "edge at Extrude 1 top / Extrude 3 Circle 1", is "The edge at
    /// ..."; a corner, "The edge the corner where ... meet". Words that cannot be made now (an
    /// owner gone and recorded nowhere, as files written before removed owners were recorded)
    /// leave only the text stored with the pick, of no known form: its visible text is said
    /// whole, quoted, "The edge saved as "...""; the mark "(owner removed)" stays inside the
    /// quotation, once, where an owner is removed; a pick stored with no visible text says so
    /// ([`SavedPick::subject`]). An edge stored without a name, by the point it passes through.
    pub(crate) fn edge_subject(&self, name: Option<&PickName>, point: P3) -> String {
        let Some(n) = name else { return format!("The edge through {}, {}, {}", point[0], point[1], point[2]) };
        match self.pick_words_now(n) {
            Some(words) if n.corner_first().is_none() && matches!(n.faces.as_slice(), [a, b] if a.item != b.item) => format!("The {words}"),
            Some(words) => format!("The edge {words}"),
            None => self.saved_pick(n).subject(),
        }
    }

    /// Which edge this is, in words, for Edges' slots and its receipts: its lasting name's,
    /// made now or as the engine made it on the body; a saved pick whose words cannot be made
    /// now, from what was saved with it ([`Document::saved_pick`]); an edge without a name, by
    /// the point it passes through.
    pub fn edge_words(&self, name: Option<&PickName>, point: P3) -> String {
        match name {
            None => format!("the edge through {}, {}, {}", point[0], point[1], point[2]),
            Some(n) if !n.on_copy() && self.pick_words_now(n).is_some() => n.description.clone(),
            Some(n) => self.pick_description(n),
        }
    }

    /// A lost edge's sentence for Edges' status: which edge ([`Document::edge_subject`]), then
    /// why, in the words its row gives ("has split", "has changed its ends", "is gone"): "The
    /// edge Extrude 1 edge (Line 1 / end) has changed its ends".
    pub fn lost_words(&self, name: Option<&PickName>, point: P3, why: &str) -> String {
        format!("{} {why}", self.edge_subject(name, point))
    }

    /// The edges of a Fillet or a Chamfer, for changing them; `None` for any other row.
    pub fn finish_edges(&self, id: ItemId) -> Option<FinishEdges> {
        let item = self.item(id)?;
        let (kind, points) = match &item.kind {
            Kind::Fillet { edges, .. } => ("Fillet", edges.clone()),
            Kind::Chamfer { edges, .. } => ("Chamfer", edges.clone()),
            _ => return None,
        };
        let input = self.inputs_of(id).first().copied()?;
        let mut names = item.pick_names.clone();
        names.resize(points.len(), None);
        // Each name says its words made now; one whose words cannot be made now keeps the text
        // saved with it, as saved, and is said from it ([`Document::saved_pick`]; N-254).
        for name in names.iter_mut().flatten() {
            if let Some(words) = self.pick_words_now(name) { name.description = words; }
        }
        let picked = match &names[..] {
            [Some(name)] => Some(self.pick_description(name)),
            _ => None,
        };
        Some(FinishEdges {
            picked,
            name: item.name.clone(), kind, every: points.is_empty(), points, names, input_name: input.name.clone(),
            input: input.id, input_pose: (input.position, input.rotation),
        })
    }
}

/// A length as the panels show it: up to three decimals, no trailing zeros.
fn millimetres(v: f64) -> String {
    let mut text = format!("{v:.3}");
    while text.contains('.') && (text.ends_with('0') || text.ends_with('.')) { text.pop(); }
    text
}

impl Document {
    /// What a row says of a stored edge found with an end it was picked at no longer at it
    /// (N-162, N-180), after the row's name as the status and the panel put it. One sentence
    /// for each kind of end the engine reports:
    /// - an end whose face is still made: "Extrude 1 edge (Line 4 / Line 5) no longer ends at
    ///   the end of Extrude 2 where it was picked; it is rounded from end to end, 100 mm";
    /// - an end none of whose faces is made any more, which claims only that: "Extrude 1 edge
    ///   (Line 1 / end) ended at the side of Extrude 2 along a curve no longer in its sketch
    ///   where it was picked, and that face is gone; it is rounded from end to end, 65 mm now".
    ///
    /// A face whose feature is gone is named by the feature ("Extrude 2 (removed)"). A sketch's
    /// says only the edge's length now ("the edge is 100 mm now"): a line drawn on a whole edge
    /// runs its length, an arc on a rim that became whole keeps its extent (N-142). So does a
    /// Fillet's or a Chamfer's whose row has not `built`: nothing was rounded (N-180, 3). Each
    /// sentence begins with a capital letter. None for a row that is not a Fillet, a Chamfer or
    /// a sketch.
    ///
    /// Said of one merged record of an edge ([`Document::unheld_words`] makes them): its
    /// sentences, each kept in parts so that one true of several edges can say how many.
    pub(crate) fn unheld_end_words(&self, end: &solid_engine::UnheldEnd, built: bool) -> Vec<EndSentence> {
        let Some(item) = self.item(end.owner) else { return vec![] };
        let done = match &item.kind {
            Kind::Fillet { .. } if built => Done::Rounded,
            Kind::Chamfer { .. } if built => Done::Bevelled,
            Kind::Fillet { .. } | Kind::Chamfer { .. } | Kind::Sketch(_) => Done::Length,
            _ => return vec![],
        };
        let faces = |missing: &[solid_engine::SurfaceName]| {
            let mut at: Vec<String> = missing.iter().map(|face| {
                if self.item(face.item).is_none() {
                    return end.name.removed_owners.get(&face.item)
                        .map_or_else(|| "a face that is no longer made".to_owned(), |owner| format!("{owner} (removed)"));
                }
                let mut one = PickName::new(vec![face.clone()], String::new());
                one.removed_owners = end.name.removed_owners.clone();
                one.removed_repeats = end.name.removed_repeats.clone();
                // A curve its sketch no longer has (deleted, or drawn again as a new curve) has
                // no name to give: the face is said along a curve no longer in its sketch, as
                // the face's curve and the sketch say (N-223).
                one.words(|f, saved| self.face_words(&one, f, saved, None, Some("a curve no longer in its sketch"), None))
                    .unwrap_or_else(|| "a face that is no longer made".to_owned())
            }).collect();
            at.dedup();
            at
        };
        let subject = self.edge_subject(Some(&end.name), [0.; 3]);
        let length = millimetres(end.length);
        let mut said = Vec::new();
        if !end.missing.is_empty() {
            said.push(EndSentence { subject: subject.clone(), faces: faces(&end.missing), gone: false, done, length: length.clone(), split: false });
        }
        if !end.gone.is_empty() {
            said.push(EndSentence { subject: subject.clone(), faces: faces(&end.gone), gone: true, done, length: length.clone(), split: false });
        }
        // A sketch's line on an edge picked whole that has split, found as the piece nearest
        // where it was (N-135 step 5): which it follows, and how long that is (N-294).
        if end.split {
            said.push(EndSentence { subject, faces: vec![], gone: false, done, length, split: true });
        }
        said
    }
}

/// What a saved pick holds that words made now cannot give ([`Document::saved_pick`]): its
/// visible text and whether an owner of it is removed.
#[derive(Clone, Debug, PartialEq)]
pub struct SavedPick {
    /// The returned sentence in full, or the cleaned legacy description.
    pub text: String,
    /// An owner of the pick is not in the document.
    pub owner_removed: bool,
    /// The sentence already marks the missing row at its name.
    pub(crate) inline: bool,
    /// The pick is of an edge (or a corner), not of one face.
    pub(crate) edge: bool,
}

impl SavedPick {
    pub(crate) const MARK: &'static str = "(owner removed)";

    fn mark(&self) -> &'static str { if self.owner_removed && !self.inline { " (owner removed)" } else { "" } }

    fn none(&self) -> &'static str { if self.edge { "the edge saved with no description" } else { "the face saved with no description" } }

    /// The pick in a sentence's middle: its visible text, or "the edge saved with no
    /// description", then the mark once where an owner is removed.
    pub fn words(&self) -> String {
        if self.text.is_empty() { format!("{}{}", self.none(), self.mark()) } else { format!("{}{}", self.text, self.mark()) }
    }

    /// The pick at a sentence's start (N-223): its visible text quoted whole, with the mark
    /// inside the quotation, `The edge saved as "Box 1 (owner removed)"`, or "The edge saved
    /// with no description (owner removed)".
    pub fn subject(&self) -> String {
        if self.text.is_empty() {
            let none = self.none();
            format!("{}{}{}", none[..1].to_uppercase(), &none[1..], self.mark())
        } else {
            format!("The edge saved as \"{}{}\"", self.text, self.mark())
        }
    }
}

/// What is said to have been done along an edge found with an end it was picked at no longer
/// at it: a built Fillet's round, a built Chamfer's bevel, or (a sketch's line, a row that has
/// not built) only its length now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Done { Rounded, Bevelled, Length }

/// One sentence of [`Document::unheld_end_words`], in parts: the edge, the faces of its end,
/// whether they are gone or the edge no longer ends at them, and what is done along it. Said of
/// one edge, or of several whose sentence is the same, with the number inside it (N-254).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EndSentence {
    subject: String,
    faces: Vec<String>,
    gone: bool,
    done: Done,
    length: String,
    /// The edge has split and the line follows the piece nearest where it was (N-294).
    split: bool,
}

impl EndSentence {
    /// The sentence, true of `edges` edges (one or more): "{subject} no longer ends at F where
    /// it was picked; it is rounded from end to end, 100 mm"; of three, "{subject} and 2 more
    /// edges that read the same no longer end at F where they were picked; each is rounded from
    /// end to end, 100 mm".
    pub(crate) fn say(&self, edges: usize) -> String {
        let (who, they, each) = match edges {
            0 | 1 => (self.subject.clone(), "it was", "it is"),
            2 => (format!("{} and 1 more edge that reads the same", self.subject), "they were", "each is"),
            n => (format!("{} and {} more edges that read the same", self.subject, n - 1), "they were", "each is"),
        };
        let one = edges <= 1;
        let length = &self.length;
        if self.split {
            return if one { format!("{who} has split; the line follows the piece nearer where it was, {length} mm now") }
                else { format!("{who} have split; each line follows the piece nearer where it was, {length} mm now") };
        }
        let done = match self.done {
            Done::Rounded => format!("{each} rounded from end to end, {length} mm{}", if self.gone { " now" } else { "" }),
            Done::Bevelled => format!("{each} bevelled from end to end, {length} mm{}", if self.gone { " now" } else { "" }),
            Done::Length if one => format!("the edge is {length} mm now"),
            Done::Length => format!("each edge is {length} mm now"),
        };
        let at = self.faces.join(" and ");
        if self.gone {
            let which = if self.faces.len() == 1 { "that face is" } else { "those faces are" };
            format!("{who} ended at {at} where {they} picked, and {which} gone; {done}")
        } else {
            let ends = if one { "ends" } else { "end" };
            format!("{who} no longer {ends} at {at} where {they} picked; {done}")
        }
    }
}

/// What a row says of its stored edges found with an end they were picked at no longer at
/// them: each distinct sentence once, and how many edges are of each kind.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UnheldWords {
    /// Each distinct sentence, once, in the order of the first stored pick it is said of; one
    /// true of more than one edge says how many inside itself (N-254).
    pub sentences: Vec<String>,
    /// Edges with an end whose face is still made (the row's caption "ends elsewhere").
    pub elsewhere: usize,
    /// Edges whose every unheld end's face is no longer made ("end face gone").
    pub gone: usize,
    /// Edges picked whole that have split, each line following the nearer piece, with no end
    /// of either kind ("edge split"; N-294).
    pub split: usize,
    /// For each sentence, whether it says an edge has split (its door is a piece to follow, not
    /// the same edge kept; N-316).
    pub splits: Vec<bool>,
}

impl UnheldWords {
    /// The sentences as one text, each after the one before.
    pub fn text(&self) -> String { self.sentences.join(". ") }
}

impl Document {
    /// The one place a row's unheld ends become words (review AL's third read, finding 2, and
    /// the ruling N-223): the row's notice, its panel and Edges' status all say them from here.
    /// `ends` are the records of one row's stored picks; those found as one edge are merged into
    /// one record of the edge ([`solid_engine::UnheldEnd::merged`]), the faces it no longer ends
    /// at and the gone faces each once, and that record's sentences are made
    /// ([`Document::unheld_end_words`]). What is said once is the sentence, not the edge
    /// (review AL's fifth read, N-254): each distinct sentence is said once, with the edges it
    /// is true of counted inside it ("... and 1 more edge that reads the same ..."), so no two
    /// sentences of one notice are the same, whether two groups of alike edges stand on one
    /// row or two edges share one sentence of two. The counts are by edge.
    pub fn unheld_words(&self, ends: &[solid_engine::UnheldEnd], built: bool) -> UnheldWords {
        let mut out = UnheldWords::default();
        let mut said: Vec<(EndSentence, String, usize)> = Vec::new();
        for record in solid_engine::UnheldEnd::merged(ends) {
            let sentences = self.unheld_end_words(&record, built);
            if sentences.is_empty() { continue; }
            if record.ends_elsewhere() { out.elsewhere += 1; } else if !record.gone.is_empty() { out.gone += 1; } else { out.split += 1; }
            for sentence in sentences {
                let one = sentence.say(1);
                match said.iter_mut().find(|(_, s, _)| *s == one) {
                    Some((_, _, edges)) => *edges += 1,
                    None => said.push((sentence, one, 1)),
                }
            }
        }
        out.sentences = said.iter().map(|(sentence, _, edges)| sentence.say(*edges)).collect();
        out.splits = said.iter().map(|(sentence, _, _)| sentence.split).collect();
        out
    }
}
