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
    /// A point on each edge, in the feature's frame.
    pub points: Vec<P3>,
    /// Each edge's lasting name, where it has one.
    pub names: Vec<Option<PickName>>,
    /// The body the feature rounds, as the feature's first pick saw it.
    pub input: ItemId,
    /// Where that body sits in the feature's frame.
    pub input_pose: (P3, P3),
}

fn edges(count: usize) -> String {
    if count == 1 { "1 edge".into() } else { format!("{count} edges") }
}

impl FinishEdges {
    /// The panel's line: "2 edges".
    pub fn count_words(count: usize) -> String { edges(count) }

    /// What the status says while the edges are being changed.
    pub fn status(&self, count: usize) -> String {
        format!("{}: {}. Click an edge to add it, a lit edge to take it away. Return or Finish applies; Escape keeps it as it was", self.name, edges(count))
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

    /// The edge just added or taken away, by its words.
    pub fn added(&self, what: &str, count: usize) -> String { format!("Added {what}. {}", self.status(count)) }
    pub fn removed(&self, what: &str, count: usize) -> String { format!("Took away {what}. {}", self.status(count)) }

    /// Finish with the same edges as before: no edit.
    pub fn unchanged(&self, count: usize) -> String { format!("{} keeps its {}: nothing changed", self.name, edges(count)) }
    /// Escape or Cancel.
    pub fn kept(&self) -> String { format!("{} kept its edges", self.name) }
    /// Finish applied.
    pub fn applied(&self, count: usize) -> String { format!("{} now has {}", self.name, edges(count)) }
    /// Finish applied, and the new set could not be built.
    pub fn applied_failed(&self, count: usize, reason: &str) -> String {
        format!("{} now has {}, and it failed: {reason}. Undo takes the edit back", self.name, edges(count))
    }
}

impl Document {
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
        Some(FinishEdges {
            name: item.name.clone(), kind, points, names,
            input: input.id, input_pose: (input.position, input.rotation),
        })
    }
}
