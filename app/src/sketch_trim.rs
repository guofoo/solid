//! Use the unsnapped pointer to distinguish the two sides of a crossing.
use super::*;

impl State {
    pub fn trim_at(&mut self, at: solid_engine::P2, reach: f64) -> String {
        let Some(e) = &self.editor else {
            return "Edit a sketch before trimming".into();
        };
        let pose = self.display_pose(e.id);
        let g = pose.as_deref().cloned().or_else(|| self.doc.sketch_geometry(e.id)).unwrap();
        let sk = features::sketch(&self.doc, e.id).unwrap();
        let mut hits: Vec<_> = g
            .curves
            .iter()
            .filter(|(id, _)| !sk.is_construction(*id))
            .filter_map(|&(id, c)| Some((id, dimensions::curve_distance(&g, c, at)?)))
            .filter(|&(_, d)| d <= reach)
            .collect();
        hits.sort_by(|a, b| a.1.total_cmp(&b.1));
        match hits.as_slice() {
            [] => "Click a drawing curve to trim".into(),
            [(_, d), (_, next), ..] if *next < reach / 4. && next - d < reach / 8. => {
                "Click inside a piece, away from the place where the curves meet".into()
            }
            [(id, _), ..] => {
                let trim = |doc: &mut Document| doc.sketch_trim(e.id, *id, at);
                match pose {
                    Some(g) => self.doc.edit_on_part(e.id, Some(&g), trim),
                    None => trim(&mut self.doc),
                }.unwrap_or_else(|why| why)
            }
        }
    }
}
