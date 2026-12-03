//! Use the unsnapped pointer to distinguish the two sides of a crossing.
use super::*;

pub(super) fn trim_hit(sk: &solid_model::Sketch, g: &solid_engine::SketchGeometry,
                       at: solid_engine::P2, reach: f64) -> Result<u32, &'static str> {
    let mut hits: Vec<_> = g.curves.iter()
        .filter(|(id, _)| !sk.is_construction(*id))
        .filter_map(|&(id, c)| Some((id, dimensions::curve_distance(g, c, at)?)))
        .filter(|&(_, d)| d <= reach)
        .collect();
    hits.sort_by(|a, b| a.1.total_cmp(&b.1));
    match hits.as_slice() {
        [] => Err("Click a drawing curve to trim"),
        [(_, d), (_, next), ..] if *next < reach / 4. && next - d < reach / 8. => {
            Err("Click inside a piece, away from the crossing")
        }
        [(id, _), ..] => Ok(*id),
    }
}

impl State {
    pub fn trim_at(&mut self, at: solid_engine::P2, reach: f64) -> String {
        self.trim_pieces(&[(at, reach)])
    }

    pub(super) fn trim_pieces(&mut self, pieces: &[(solid_engine::P2, f64)]) -> String {
        let Some(e) = &self.editor else { return "Edit a sketch before trimming".into(); };
        if pieces.is_empty() { return "Pick a piece to trim".into(); }
        let id = e.id;
        let pose = self.display_pose(id);
        self.doc.edit_on_part(id, pose.as_deref(), |doc| {
            let mut message = String::new();
            for &(at, reach) in pieces {
                let g = doc.sketch_geometry(id).unwrap();
                let sk = features::sketch(doc, id).unwrap();
                let curve = trim_hit(sk, &g, at, reach)?;
                message = doc.sketch_trim(id, curve, at)?;
            }
            Ok(if pieces.len() == 1 { message } else { format!("Trimmed {} pieces.", pieces.len()) })
        }).unwrap_or_else(|why| why)
    }
}
