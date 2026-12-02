//! Transfer corner and contact relations to the pieces containing their original points.
use super::*;

impl Sketch {
    pub(super) fn trim_relations(&mut self, id: CurveId, old: Curve, new_ids: &[CurveId]) -> Result<(), String> {
        let mut kept = Vec::new();
        for k in std::iter::once(id).chain(new_ids.iter().copied()) {
            let c = self.curve(k).unwrap();
            kept.push((k, c, Span::new(self, c)?));
        }
        let old_span = Span::new(self, old)?;
        let endpoint = |point| {
            kept.iter()
                .find_map(|(k, c, _)| c.ends().is_some_and(|(a, b)| a == point || b == point).then_some(*k))
        };
        let containing = |xy| kept.iter().find_map(|(k, _, span)| span.contains(xy).then_some(*k));
        let line = matches!(old, Curve::Line { .. });
        let original = std::mem::take(&mut self.constraints);
        for (k, mut relation) in original {
            use Constraint::*;
            match &mut relation {
                Length(c, _) | Midpoint(_, c) if *c == id => continue,
                Equal(a, b) if line && (*a == id || *b == id) => continue,
                FilletCorner(_, c, p) if *c == id => {
                    let Some(piece) = endpoint(*p) else { continue };
                    *c = piece;
                }
                PointOn(p, c) | ArcContact(p, c) if *c == id => {
                    let piece = containing(self.point(*p)?);
                    if line {
                        *c = piece.unwrap_or(id);
                    }
                    // PointOn uses the extended line.
                    else if let Some(piece) = piece {
                        relation = ArcContact(*p, piece);
                    } else {
                        continue;
                    }
                }
                Diameter(c, d) if *c == id => {
                    relation = Radius(*c, *d / 2.);
                    self.dimension_numbers.remove(&k);
                }
                Angle(a, b, _) | Tangent(a, b) if *a == id || *b == id => {
                    let (pick, other) = if *a == id { (a, *b) } else { (b, *a) };
                    let other = self.curve(other).unwrap();
                    let shared = old
                        .ends()
                        .zip(other.ends())
                        .and_then(|((a, b), (p, q))| [a, b].into_iter().find(|end| *end == p || *end == q));
                    if let Some(p) = shared {
                        let Some(piece) = endpoint(p) else { continue };
                        *pick = piece;
                    } else if !line || !matches!(other, Curve::Line { .. }) {
                        let hits = old_span.support_crossings(Span::new(self, other)?);
                        if let [at] = hits[..] {
                            if old_span.contains(at) {
                                let Some(piece) = containing(at) else { continue };
                                *pick = piece;
                            }
                        }
                    }
                }
                _ => {}
            }
            self.constraints.push((k, relation));
        }
        Ok(())
    }
}
