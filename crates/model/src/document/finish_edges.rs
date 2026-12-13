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
    /// The body the feature rounds, as the feature's first pick saw it, and its name.
    pub input: ItemId,
    pub input_name: String,
    /// Where that body sits in the feature's frame.
    pub input_pose: (P3, P3),
    /// The feature lists no edge, which the builder reads as every edge of the body.
    pub every: bool,
}

fn edges(count: usize) -> String {
    if count == 1 { "1 edge".into() } else { format!("{count} edges") }
}

impl FinishEdges {
    /// The panel's line: "2 edges".
    pub fn count_words(count: usize) -> String { edges(count) }

    /// Which edge this is, in words: its lasting name's, or the point it passes through. A name
    /// [`Document::finish_edges`] leaves with no text was saved with none and cannot be said now.
    pub fn edge_words(name: Option<&PickName>, point: P3) -> String {
        name.map_or_else(|| format!("the edge through {}, {}, {}", point[0], point[1], point[2]), |n| match n.description.as_str() {
            "" => "the edge saved with no description (owner removed)".into(),
            words => words.to_owned(),
        })
    }

    /// The panel's line for the feature as stored: "2 edges", or "every edge".
    pub fn stored_count(&self) -> String {
        if self.every { "every edge".into() } else { edges(self.points.len()) }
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
    /// gives ("... has split", "... has changed its ends", "... is gone"), and how to take it
    /// out. `lost` holds each lost edge's sentence ([`Document::lost_words`]).
    pub fn status_lost(&self, count: usize, lost: &[String]) -> String {
        let [first, more @ ..] = lost else { return self.status(count) };
        let first = first.clone();
        let gone = match more.len() { 0 => first, 1 => format!("{first}, and 1 more is lost"), n => format!("{first}, and {n} more are lost") };
        let stays = if more.is_empty() { "it stays as saved until Take Away Lost takes it out" }
            else { "they stay as saved until Take Away Lost takes them out, one a press" };
        format!("{}: {}. {gone}; {stays}. Click an edge to add it, a lit edge to take it away; Return applies",
            self.name, Self::edit_count(count, lost.len()))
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

    pub fn lost_taken(&self, what: &str, count: usize, lost: &[String]) -> String {
        format!("Took away the lost edge, {what}. {}", self.status_lost(count, lost))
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
    /// leave only the text stored with the pick, of no known form: it is said whole, quoted,
    /// "The edge saved as "...""; the mark "(owner removed)" that the words held for such a pick
    /// carry stays inside the quotation, always (`PickName::saved_words` adds it once), and a
    /// pick stored with no words says so. An edge stored without a name, by the point it passes
    /// through.
    pub(crate) fn edge_subject(&self, name: Option<&PickName>, point: P3) -> String {
        let Some(n) = name else { return format!("The edge through {}, {}, {}", point[0], point[1], point[2]) };
        match self.pick_words_now(n) {
            Some(words) if n.corner_first().is_none() && matches!(n.faces.as_slice(), [a, b] if a.item != b.item) => format!("The {words}"),
            Some(words) => format!("The edge {words}"),
            None if n.description.is_empty() => "The edge saved with no description (owner removed)".into(),
            None => format!("The edge saved as \"{}\"", self.pick_description(n)),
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
        // What was saved is tested for emptiness before anything is added to it: a pick saved
        // with no text whose words cannot be made now keeps it, and is said "The edge saved
        // with no description (owner removed)" ([`Document::edge_subject`]; N-238).
        for name in names.iter_mut().flatten() {
            if name.description.is_empty() && self.pick_words_now(name).is_none() { continue; }
            self.describe_pick(name);
        }
        Some(FinishEdges {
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
    /// Said of one merged record of an edge ([`Document::unheld_words`] makes them).
    pub(crate) fn unheld_end_words(&self, end: &solid_engine::UnheldEnd, built: bool) -> Option<String> {
        let item = self.item(end.owner)?;
        let length = millimetres(end.length);
        let (done, now) = match &item.kind {
            Kind::Fillet { .. } if built => (format!("it is rounded from end to end, {length} mm"), " now"),
            Kind::Chamfer { .. } if built => (format!("it is bevelled from end to end, {length} mm"), " now"),
            Kind::Fillet { .. } | Kind::Chamfer { .. } | Kind::Sketch(_) => (format!("the edge is {length} mm now"), ""),
            _ => return None,
        };
        let faces = |missing: &[solid_engine::SurfaceName]| {
            let mut at: Vec<String> = missing.iter().map(|face| {
                if self.item(face.item).is_none() {
                    return end.name.removed_owners.get(&face.item)
                        .map_or_else(|| "a face that is no longer made".to_owned(), |owner| format!("{owner} (removed)"));
                }
                let mut one = PickName::new(vec![face.clone()], String::new());
                one.removed_owners = end.name.removed_owners.clone();
                // A curve its sketch no longer has (deleted, or drawn again as a new curve) has
                // no name to give: the face is said along a curve no longer in its sketch, as
                // the face's curve and the sketch say (N-223).
                one.saved_words(|f, saved| self.face_words(&one, f, saved, None, Some("a curve no longer in its sketch")))
            }).collect();
            at.dedup();
            at
        };
        let subject = self.edge_subject(Some(&end.name), [0.; 3]);
        let mut said = Vec::new();
        if !end.missing.is_empty() {
            said.push(format!("{subject} no longer ends at {} where it was picked; {done}", faces(&end.missing).join(" and ")));
        }
        if !end.gone.is_empty() {
            let at = faces(&end.gone);
            let which = if at.len() == 1 { "that face is" } else { "those faces are" };
            said.push(format!("{subject} ended at {} where it was picked, and {which} gone; {done}{now}", at.join(" and ")));
        }
        if said.is_empty() { return None; }
        Some(said.join(". "))
    }
}

/// What a row says of its stored edges found with an end they were picked at no longer at
/// them: each edge's sentences, and how many edges are of each kind.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UnheldWords {
    /// For each edge, in the order of its first stored pick, its sentences, joined; edges whose
    /// words are the same are said once, with how many more they are true of.
    pub sentences: Vec<String>,
    /// Edges with an end whose face is still made (the row's caption "ends elsewhere").
    pub elsewhere: usize,
    /// Edges whose every unheld end's face is no longer made ("end face gone").
    pub gone: usize,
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
    /// at and the gone faces each once, and that record is said ([`Document::unheld_end_words`]).
    /// The counts are by edge. Two different edges whose words are the same, word for word
    /// (two 45 mm pieces of one stored line, both cut off by a deleted curve), are said once,
    /// followed by how many more edges they are true of: "... The same is true of 1 more edge
    /// that reads the same" (N-238). The counts still count each of them.
    pub fn unheld_words(&self, ends: &[solid_engine::UnheldEnd], built: bool) -> UnheldWords {
        let mut out = UnheldWords::default();
        let mut alike: Vec<usize> = Vec::new();
        for record in solid_engine::UnheldEnd::merged(ends) {
            let Some(words) = self.unheld_end_words(&record, built) else { continue };
            if record.ends_elsewhere() { out.elsewhere += 1; } else { out.gone += 1; }
            match out.sentences.iter().position(|s| *s == words) {
                Some(i) => alike[i] += 1,
                None => { out.sentences.push(words); alike.push(0); }
            }
        }
        for (words, more) in out.sentences.iter_mut().zip(alike) {
            match more {
                0 => (),
                1 => words.push_str(". The same is true of 1 more edge that reads the same"),
                n => words.push_str(&format!(". The same is true of {n} more edges that read the same")),
            }
        }
        out
    }
}
