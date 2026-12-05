//! Carry what is still true of a trimmed curve to its pieces; name why the rest goes.
//!
//! A relation of the curve as a curve (Tangent, Equal radius, Parallel, Perpendicular,
//! Horizontal, Vertical, a point on it) and a dimension of it as a curve (a diameter stays a
//! diameter, a radius) hold for a piece as well: they stay, on the piece they now concern.
//! Only what names something the trim removed goes: the length of a line that was cut, its
//! midpoint, a corner that was cut away, a point that lay on the piece removed.
use super::*;

impl Sketch {
    pub(super) fn trim_relations(
        &mut self,
        id: CurveId,
        old: Curve,
        new_ids: &[CurveId],
        name: &str,
        reasons: &mut Reasons,
    ) -> Result<(), String> {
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
            let tangent = matches!(relation, Tangent(..));
            let mut gone = |why: String| {
                reasons.insert(k, why);
            };
            match &mut relation {
                Length(c, _) if *c == id => {
                    gone(format!("the length of {name}, which was cut"));
                    continue;
                }
                Midpoint(_, c) if *c == id => {
                    gone(format!("the midpoint of {name}, which was cut"));
                    continue;
                }
                Equal(a, b) if line && (*a == id || *b == id) => {
                    gone(format!("an equal length with {name}, which was cut"));
                    continue;
                }
                FilletCorner(_, c, p) if *c == id => {
                    let Some(piece) = endpoint(*p) else {
                        gone(format!("its corner on {name} was cut away"));
                        continue;
                    };
                    *c = piece;
                }
                // Point on holds of the extended line or the whole circle, which every piece
                // shares: it stays, on the piece holding the point or the piece kept.
                PointOn(p, c) if *c == id => *c = containing(self.point(*p)?).unwrap_or(id),
                // A contact holds of the drawn arc only.
                ArcContact(p, c) if *c == id => match containing(self.point(*p)?) {
                    Some(piece) => *c = piece,
                    None => {
                        gone(format!("Point {p} lay on the piece of {name} that was cut away"));
                        continue;
                    }
                },
                Angle(a, b, _) | Tangent(a, b) if *a == id || *b == id => {
                    let (pick, other) = if *a == id { (a, *b) } else { (b, *a) };
                    let other = self.curve(other).unwrap();
                    let shared = old
                        .ends()
                        .zip(other.ends())
                        .and_then(|((a, b), (p, q))| [a, b].into_iter().find(|end| *end == p || *end == q));
                    if let Some(p) = shared {
                        match endpoint(p) {
                            Some(piece) => *pick = piece,
                            // A tangency holds of the curves' supports where their joint went.
                            None if tangent => {}
                            None => {
                                gone(format!("its corner on {name} was cut away"));
                                continue;
                            }
                        }
                    } else if !line || !matches!(other, Curve::Line { .. }) {
                        let other_span = Span::new(self, other)?;
                        let hits = if tangent {
                            old_span.touch(other_span).into_iter().collect()
                        } else {
                            old_span.support_crossings(other_span)
                        };
                        if let [at] = hits[..] {
                            // On the piece holding the touch; where that was cut away, the
                            // pieces left share the support, and the relation holds of them.
                            match containing(at) {
                                Some(piece) => *pick = piece,
                                None if tangent => {}
                                None if old_span.contains(at) => {
                                    gone(format!("its corner on {name} was cut away"));
                                    continue;
                                }
                                None => {}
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
