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

/// A stored edge of a finishing feature on the drawing shown, for Edges.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StoredEdge {
    /// Found on this body as the build finds it: the display edge and a point on it.
    Found(u32, P3),
    /// Not on this exact body: the build fails for it.
    Lost,
    /// Not checked on this drawing, which is not exact; the edge drawn at its stored point,
    /// if any, is shown for it and nothing more is concluded.
    Unchecked(Option<(u32, P3)>),
}

impl StoredEdge {
    /// The display edge lit for it, found or only drawn at its point.
    pub fn lit(self) -> Option<(u32, P3)> {
        match self { Self::Found(e, p) => Some((e, p)), Self::Unchecked(at) => at, Self::Lost => None }
    }
}

impl Mesh {
    /// The one answer to "is this named edge found on this body" (see [`NamedEdge`]).
    pub fn named_edge(&self, name: &PickName, label: &str) -> NamedEdge {
        if !self.exact { return NamedEdge::Unchecked; }
        match self.pick_index(name, true, label) {
            Ok(i) => NamedEdge::Found(i),
            Err(e) => NamedEdge::Lost(e),
        }
    }

    /// For each stored edge of a finishing feature, where it is on this drawing. `points` are
    /// in the feature's frame, and `input` is where this mesh's body sits in that frame. An
    /// edge with a lasting name is found by [`Mesh::named_edge`] only: it is never matched by
    /// place to an edge that lies there now (N-097). An edge without a name is found at its
    /// stored point, as the build finds it, and is lost only on an exact body.
    pub fn stored_edges(&self, points: &[P3], names: &[Option<PickName>], input: (P3, P3)) -> Vec<StoredEdge> {
        let to_mesh = inverse_placement_matrix(placement_matrix(input.0, input.1));
        let at_point = |p: P3| self.edge_at(p).and_then(|e| Some((e, self.edge_pick_point(e as usize, p)?)));
        points.iter().enumerate().map(|(slot, &stored)| {
            let p = apply(to_mesh, stored);
            match names.get(slot).and_then(Option::as_ref).map(|name| self.named_edge(name, "Edge")) {
                Some(NamedEdge::Found(e)) => self.edge_pick_point(e, p).map_or(StoredEdge::Lost, |at| StoredEdge::Found(e as u32, at)),
                Some(NamedEdge::Lost(_)) => StoredEdge::Lost,
                Some(NamedEdge::Unchecked) => StoredEdge::Unchecked(at_point(p)),
                None => match at_point(p) {
                    Some((e, at)) => StoredEdge::Found(e, at),
                    None if self.exact => StoredEdge::Lost,
                    None => StoredEdge::Unchecked(None),
                },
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
