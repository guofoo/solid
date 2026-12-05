//! Use the unsnapped pointer to distinguish the two sides of a crossing.
//!
//! Every pickable thing of the sketch under the pointer is ranked: drawing curves, construction
//! curves, reference edges and points. The nearest is the thing clicked; on a tie a curve is
//! nearer than a point (a curve passes through its own ends). A construction curve or a
//! reference edge clicked is the model's refusal, in its words; a point clicked is the model's
//! refusal for a point; and nothing is cut (trim2, rulings I and 4).
use super::*;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Thing {
    Curve(solid_engine::CurveId),
    Point(solid_engine::PointId),
}

impl State {
    pub fn trim_at(&mut self, at: solid_engine::P2, reach: f64) -> String {
        let Some(e) = &self.editor else {
            return "Edit a sketch before trimming".into();
        };
        let pose = self.display_pose(e.id);
        let g = pose.as_deref().cloned().or_else(|| self.doc.sketch_geometry(e.id)).unwrap();
        let curves = g.curves.iter().filter_map(|&(id, c)| Some((Thing::Curve(id), dimensions::curve_distance(&g, c, at)?)));
        let points = g.points.iter().map(|&(id, p)| (Thing::Point(id), (p[0] - at[0]).hypot(p[1] - at[1])));
        let mut hits: Vec<_> = curves.chain(points).filter(|&(_, d)| d <= reach).collect();
        hits.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| matches!(a.0, Thing::Point(_)).cmp(&matches!(b.0, Thing::Point(_)))));
        let trim = |doc: &mut Document, id: solid_engine::CurveId| doc.sketch_trim(e.id, id, at);
        let next_curve = hits.iter().skip(1).find_map(|&(t, d)| matches!(t, Thing::Curve(_)).then_some(d));
        match hits.first().copied() {
            None => "Click a drawing curve to trim".into(),
            Some((Thing::Point(p), _)) => self.doc.sketch_trim_point(e.id, p),
            Some((Thing::Curve(_), d)) if next_curve.is_some_and(|next| next < reach / 4. && next - d < reach / 8.) => {
                "Click inside a piece, away from the place where the curves meet".into()
            }
            // The model refuses a construction curve or a reference edge, and says why.
            Some((Thing::Curve(id), _)) => {
                match pose {
                    Some(g) => self.doc.edit_on_part(e.id, Some(&g), |doc| trim(doc, id)),
                    None => trim(&mut self.doc, id),
                }.unwrap_or_else(|why| why)
            }
        }
    }
}
