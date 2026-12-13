//! A Fillet's or a Chamfer's stored edges found again on the body before it (v0.34, N-091),
//! so the window can light them and a person can add an edge or take one away. The set itself
//! is kept as the feature stores it, points in its frame and lasting names, never as the
//! numbers of one drawing's edges, which a new drawing changes (N-097).
use crate::{placement::inverse_placement_matrix, placement_matrix, BuildError, Mesh, PickName, P3};

fn apply(m: [[f64; 4]; 3], p: P3) -> P3 {
    std::array::from_fn(|i| (0..3).map(|k| m[i][k] * p[k]).sum::<f64>() + m[i][3])
}

/// Whether an edge stored by its lasting name is on a body. This is the one answer (review I3,
/// finding 6): the build of a Fillet or a Chamfer resolves its stored names with it on its
/// exact input, and Edges shows it and no other. Only an exact body answers; on any other
/// drawing (a preview, with or without names of its own, or an approximate body) the edge is
/// not checked, and is never called lost.
#[derive(Clone, Debug, PartialEq)]
pub enum NamedEdge {
    Found(usize),
    Lost(BuildError),
    Unchecked,
}

impl NamedEdge {
    fn require(self, name: &PickName, label: &str) -> Result<usize, BuildError> {
        match self {
            Self::Found(i) => Ok(i),
            Self::Lost(error) => Err(error),
            Self::Unchecked => Err(BuildError::about_feature(label, format_args!(
                "could not verify {} on its exact input.", name.description))),
        }
    }
}

/// A stored edge of a finishing feature on the drawing shown, for Edges.
/// Why a stored edge is not on the body, in the one rule's words (`edge_match`, N-135, N-151):
/// the Edges panel says what the row says.
/// A pick that has split carries its pieces, the display edges of this drawing among which the
/// rule could not choose (N-238): a click in Edges on one of them takes the pick's place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LostAs { Gone, Split(Vec<u32>), Changed }

impl LostAs {
    /// "is gone", "has split" or "has changed its ends".
    pub fn words(&self) -> &'static str {
        match self { Self::Gone => "is gone", Self::Split(_) => "has split", Self::Changed => "has changed its ends" }
    }

    /// The pieces of a pick that has split; none for any other.
    pub fn pieces(&self) -> &[u32] {
        match self { Self::Split(pieces) => pieces, _ => &[] }
    }

    /// Which, from the words a build gave for the edge named `description`: the rule's own
    /// sentences ("<edge> has split.", "<edge> has changed its ends."); anything else is gone.
    /// A split's pieces are filled by the caller.
    pub(crate) fn of(description: &str, message: &str) -> Self {
        if message.contains(&format!("{description} has split.")) { Self::Split(Vec::new()) }
        else if message.contains(&format!("{description} has changed its ends.")) { Self::Changed }
        else { Self::Gone }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum StoredEdge {
    /// Found on this body as the build finds it: the display edge and a point on it.
    Found(u32, P3),
    /// Not on this exact body: the build fails for it, for this reason.
    Lost(LostAs),
    /// Not checked on this drawing, which is not exact: no edge of it is taken for this one,
    /// not even the edge that lies at its stored point (review L, finding 1).
    Unchecked,
}

impl StoredEdge {
    /// The display edge lit for it: only an edge found as the build finds it.
    pub fn lit(&self) -> Option<(u32, P3)> {
        match self { Self::Found(e, p) => Some((*e, *p)), Self::Unchecked | Self::Lost(_) => None }
    }
}

/// A stored edge found on a body with an end it was picked at no longer at it (N-162, N-180,
/// `edge_match::unheld`): the edge it follows now runs past where it was picked ("ends
/// elsewhere"), or that end's face is no longer made ("end face gone"). The row says so, for as
/// long as it is so, until the edge is picked again.
#[derive(Clone, Debug, PartialEq)]
pub struct UnheldEnd {
    /// The row whose stored edge it is (0 when asked of a body directly).
    pub owner: u64,
    /// The stored name.
    pub name: PickName,
    /// The faces at its stored ends that no longer stand at the edge found, of each end a face
    /// of which is still made (or of a body without a recipe): the edge ends elsewhere.
    pub missing: Vec<crate::SurfaceName>,
    /// The same, of each end none of whose faces is made any more: its end face is gone.
    pub gone: Vec<crate::SurfaceName>,
    /// The length of the edge found, mm.
    pub length: f64,
    /// The edge of the body it is found as, where it is found on one: several stored picks
    /// of one row found as one edge are one edge, said once (review AL's third read, N-223).
    pub edge: Option<usize>,
}

impl Mesh {
    /// Whether the edge stored as `name` is found on this exact body, by the one rule, with an
    /// end it was picked at no longer at it; `others` as for the build.
    pub fn unheld_end(&self, name: &PickName, others: &[&PickName]) -> Option<UnheldEnd> {
        if !self.exact { return None; }
        let (i, unheld) = crate::bindings::index_of_edge_ends(self, name, "Edge", "", others).ok()?;
        if unheld.is_empty() { return None; }
        Some(UnheldEnd { owner: 0, name: name.clone(), missing: unheld.elsewhere, gone: unheld.gone, length: self.edge_info.get(i)?.length, edge: Some(i) })
    }
}

impl UnheldEnd {
    /// The kind its row says (N-180): an end whose face is still made ends elsewhere, and that
    /// is said first; an edge whose every unheld end is no longer made has its end face gone.
    pub fn ends_elsewhere(&self) -> bool { !self.missing.is_empty() }

    /// One record for each edge (review AL's third read, finding 2, N-223): the unheld ends of
    /// a row's stored picks found as one edge of the body, merged into the first of them, with
    /// each face the edge no longer ends at, and each gone face, once (a face of both lists is
    /// said as gone: none of its end's faces is made). A record found on no edge stands alone.
    /// In the order of the first record of each edge.
    pub fn merged<'a>(ends: impl IntoIterator<Item = &'a UnheldEnd>) -> Vec<UnheldEnd> {
        let mut out: Vec<UnheldEnd> = Vec::new();
        for end in ends {
            let at = end.edge.and_then(|e| out.iter().position(|o| o.owner == end.owner && o.edge == Some(e)));
            let record = match at {
                Some(i) => &mut out[i],
                None => {
                    out.push(UnheldEnd { missing: Vec::new(), gone: Vec::new(), ..end.clone() });
                    out.last_mut().unwrap()
                }
            };
            for face in &end.missing { if !record.missing.contains(face) { record.missing.push(face.clone()); } }
            for face in &end.gone { if !record.gone.contains(face) { record.gone.push(face.clone()); } }
            for (item, owner) in &end.name.removed_owners { record.name.removed_owners.entry(*item).or_insert_with(|| owner.clone()); }
        }
        for record in &mut out {
            let gone = record.gone.clone();
            record.missing.retain(|face| !gone.contains(face));
        }
        out
    }
}

/// Two lasting names of one edge: the faces it lies between and the faces at its ends. A set of
/// a Fillet's or a Chamfer's edges never holds one edge twice (review L, finding 2).
pub fn same_edge_name(a: Option<&PickName>, b: Option<&PickName>) -> bool {
    matches!((a, b), (Some(a), Some(b)) if a.faces == b.faces && a.ends == b.ends)
}

impl Mesh {
    /// The one answer to "is this named edge found on this body" (see [`NamedEdge`]).
    pub fn named_edge(&self, name: &PickName, label: &str) -> NamedEdge {
        self.named_edge_with(name, label, "The saved pick needs a replacement.", &[])
    }

    /// [`Mesh::named_edge`], with the help a refusal gives for this use.
    /// `others` are the row's other stored edges: an edge one of them finds by its own ends is
    /// not taken for this one (N-135, step 5).
    pub(crate) fn named_edge_with(&self, name: &PickName, label: &str, help: &str, others: &[&PickName]) -> NamedEdge {
        if !self.exact { return NamedEdge::Unchecked; }
        match crate::bindings::index_of_edge(self, name, label, help, others) {
            Ok(i) => NamedEdge::Found(i),
            Err(e) => NamedEdge::Lost(e),
        }
    }

    /// If a formerly point-picked split junction changes its incident faces, its
    /// original point is still an independent witness on this exact body.
    pub(crate) fn finish_edge_index(&self, name: &PickName, point: P3, label: &str, others: &[&PickName]) -> NamedEdge {
        let named = self.named_edge_with(name, label, "The saved pick needs a replacement.", others);
        if name.split_junction && matches!(named, NamedEdge::Lost(_)) {
            if let Some(i) = self.edge_at(point) {
                return NamedEdge::Found(i as usize);
            }
        }
        named
    }

    pub(crate) fn require_finish_edge(&self, name: &PickName, point: P3, label: &str, others: &[&PickName]) -> Result<usize, BuildError> {
        self.finish_edge_index(name, point, label, others).require(name, label)
    }

    /// The edge a build binds a stored name to, or why it cannot: every build that resolves
    /// an edge's name (a Fillet's or a Chamfer's edges, a pattern's direction or axis) asks
    /// here, and a body that is not exact cannot answer.
    pub(crate) fn build_edge_index(&self, name: &PickName, label: &str, help: &str) -> Result<usize, BuildError> {
        self.named_edge_with(name, label, help, &[]).require(name, label)
    }

    /// For each stored edge of a finishing feature, where it is on this drawing. `points` are
    /// in the feature's frame, and `input` is where this mesh's body sits in that frame. Only
    /// an exact body answers, as the build's does. An edge with a lasting name is found by
    /// the build's resolver. A split junction can also use its original point while
    /// its two incident faces change. An unnamed edge uses its stored point.
    pub fn stored_edges(&self, points: &[P3], names: &[Option<PickName>], input: (P3, P3)) -> Vec<StoredEdge> {
        let to_mesh = inverse_placement_matrix(placement_matrix(input.0, input.1));
        let at_point = |p: P3| self.edge_at(p).and_then(|e| Some((e, self.edge_pick_point(e as usize, p)?)));
        let others: Vec<&PickName> = names.iter().flatten().collect();
        points.iter().enumerate().map(|(slot, &stored)| {
            let p = apply(to_mesh, stored);
            if !self.exact { return StoredEdge::Unchecked; }
            match names.get(slot).and_then(Option::as_ref).map(|name| self.finish_edge_index(name, p, "Edge", &others)) {
                Some(NamedEdge::Found(e)) => self.edge_pick_point(e, p).map_or(StoredEdge::Lost(LostAs::Gone), |at| StoredEdge::Found(e as u32, at)),
                Some(NamedEdge::Lost(why)) => {
                    let name = names[slot].as_ref().unwrap();
                    match LostAs::of(&name.description, &why.message) {
                        LostAs::Split(_) => StoredEdge::Lost(LostAs::Split(
                            crate::bindings::split_pieces(self, name, &others).into_iter().map(|e| e as u32).collect())),
                        lost => StoredEdge::Lost(lost),
                    }
                }
                Some(NamedEdge::Unchecked) => StoredEdge::Unchecked,
                None => at_point(p).map_or(StoredEdge::Lost(LostAs::Gone), |(e, at)| StoredEdge::Found(e, at)),
            }
        }).collect()
    }

    /// The edges a Fillet or a Chamfer that lists none rounds: every sharp edge of the body,
    /// each with a point on it in this mesh's frame.
    pub fn every_finish_edge(&self) -> Vec<(u32, P3)> {
        self.edge_info.iter().enumerate().map(|(i, e)| (i as u32, e.middle)).collect()
    }

    /// An edge of this drawing as a finishing feature stores it: a point on it in the feature's
    /// frame (`input` as for [`Mesh::stored_edges`]) and its lasting name, where the drawing
    /// carries one.
    pub fn finish_edge(&self, edge: u32, near: P3, input: (P3, P3)) -> Option<(P3, Option<PickName>)> {
        let on = self.edge_pick_point(edge as usize, near)?;
        Some((apply(placement_matrix(input.0, input.1), on), self.edge_name_at(edge as usize, on)))
    }
}

#[cfg(test)]
mod tests {
    use crate::{Engine, MeshEngine, NamedEdge, PickName, Solid, StoredEdge};

    /// A body that is not exact answers no named edge, for Edges and for every build that
    /// resolves one: the build's refusal is reached here (review L, observation 3).
    #[test]
    fn a_body_that_is_not_exact_answers_no_named_edge() {
        let mesh = MeshEngine::mesh_only().build(&Solid::Box { size: [40., 20., 30.] }).unwrap();
        assert!(!mesh.exact);
        let name = PickName::new(Vec::new(), "Box 1 edge (front / right)".into());
        assert_eq!(mesh.named_edge(&name, "Fillet 1"), NamedEdge::Unchecked);
        let refused = mesh.build_edge_index(&name, "Fillet 1", "help").unwrap_err();
        assert!(refused.message.contains("could not verify Box 1 edge (front / right) on its exact input"), "{}", refused.message);
        // Nothing of a drawing that is not exact is taken for a stored edge, named or not.
        let at = mesh.edge_info[0].middle;
        assert_eq!(mesh.stored_edges(&[at, at], &[Some(name), None], ([0.; 3], [0.; 3])), [StoredEdge::Unchecked, StoredEdge::Unchecked]);
    }
}

#[cfg(test)]
mod same_edge {
    use crate::{same_edge_name, PickName, SurfaceName};

    fn face(item: u64, role: &str) -> SurfaceName { SurfaceName { item, role: role.into(), curve: None, parents: vec![] } }

    /// One edge's names are one name: the faces it lies between and those at its ends, never
    /// its words (review L, the second round reaches the guard here).
    #[test]
    fn two_names_are_one_edge_by_their_faces_and_ends() {
        let mut a = PickName::new(vec![face(1, "front"), face(1, "right")], "Box 1 edge (front / right)".into());
        let mut b = PickName::new(vec![face(1, "front"), face(1, "right")], "other words".into());
        assert!(same_edge_name(Some(&a), Some(&b)));
        b.ends = vec![vec![], vec![face(2, "side")]];
        assert!(!same_edge_name(Some(&a), Some(&b)), "a piece is another edge");
        a.ends = b.ends.clone();
        assert!(same_edge_name(Some(&a), Some(&b)));
        let c = PickName::new(vec![face(1, "back"), face(1, "right")], "Box 1 edge (back / right)".into());
        assert!(!same_edge_name(Some(&a), Some(&c)));
        assert!(!same_edge_name(Some(&a), None) && !same_edge_name(None, None), "an edge without a name is never folded");
    }
}
