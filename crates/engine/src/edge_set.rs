//! A Fillet's or a Chamfer's stored edges found again on the body before it (v0.34, N-091),
//! so the window can light them and a person can add an edge or take one away.
use crate::{placement::inverse_placement_matrix, placement_matrix, Mesh, PickName, P3};

impl Mesh {
    /// For each stored edge of a finishing feature, the display edge of this mesh it stands for
    /// and a point on it, in this mesh's frame: by its lasting name where it has one, else the
    /// edge through the stored point. `points` are in the feature's frame, and `input` is where
    /// this mesh's body sits in that frame. `None` where no edge of this mesh is found.
    pub fn stored_edges(&self, points: &[P3], names: &[Option<PickName>], input: (P3, P3)) -> Vec<Option<(u32, P3)>> {
        let to_mesh = inverse_placement_matrix(placement_matrix(input.0, input.1));
        let local = |p: P3| -> P3 { std::array::from_fn(|i| (0..3).map(|k| to_mesh[i][k] * p[k]).sum::<f64>() + to_mesh[i][3]) };
        points.iter().enumerate().map(|(slot, &stored)| {
            let p = local(stored);
            if let Some(edge) = names.get(slot).and_then(Option::as_ref).and_then(|n| self.named_edge_index(n).ok()) {
                return Some((edge as u32, self.edge_pick_point(edge, p)?));
            }
            let edge = self.edge_at(p)?;
            Some((edge, self.edge_pick_point(edge as usize, p)?))
        }).collect()
    }
}
