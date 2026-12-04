//! A Fillet's or a Chamfer's stored edges found again on the body before it (v0.34, N-091),
//! so the window can light them and a person can add an edge or take one away. The set itself
//! is kept as the feature stores it, points in its frame and lasting names, never as the
//! numbers of one drawing's edges, which a new drawing changes (N-097).
use crate::{placement::inverse_placement_matrix, placement_matrix, Mesh, PickName, P3};

fn apply(m: [[f64; 4]; 3], p: P3) -> P3 {
    std::array::from_fn(|i| (0..3).map(|k| m[i][k] * p[k]).sum::<f64>() + m[i][3])
}

impl Mesh {
    /// For each stored edge of a finishing feature, the display edge of this mesh it stands for
    /// and a point on it, in this mesh's frame. `points` are in the feature's frame, and `input`
    /// is where this mesh's body sits in that frame. An edge with a lasting name is found by
    /// that name on a drawing that carries names, and is `None` (lost) when the drawing does
    /// not hold it: it is never matched by place to an edge that lies there now (N-097). An
    /// edge without a name, or a drawing without names (a preview), uses the stored point.
    pub fn stored_edges(&self, points: &[P3], names: &[Option<PickName>], input: (P3, P3)) -> Vec<Option<(u32, P3)>> {
        let to_mesh = inverse_placement_matrix(placement_matrix(input.0, input.1));
        let named = self.has_named_topology();
        points.iter().enumerate().map(|(slot, &stored)| {
            let p = apply(to_mesh, stored);
            if let Some(name) = names.get(slot).and_then(Option::as_ref).filter(|_| named) {
                let edge = self.named_edge_index(name).ok()?;
                return Some((edge as u32, self.edge_pick_point(edge, p)?));
            }
            let edge = self.edge_at(p)?;
            Some((edge, self.edge_pick_point(edge as usize, p)?))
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
