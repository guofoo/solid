//! Where each relation of a curve goes when the curve is cut or goes whole (trim2).
//!
//! `fate` is the one place this is decided, for every kind of relation, with no catch-all:
//! a new kind does not compile until it is given one. A relation of the curve as a curve
//! (Tangent, Equal radius, Parallel, Perpendicular, Horizontal, Vertical, a point on it, a
//! diameter) holds for its pieces and stays, on the piece it now concerns; what names the
//! extent that was cut (its length, its midpoint, a corner cut away) goes, with why. When the
//! curve goes whole, a relation moves only to its heir: a curve that the sketch's relations
//! already hold on its line or circle (`heir`), so that adding the relation to the heir before
//! the cut would have been redundant. Nothing else is made less free.
use super::*;

/// What becomes of one relation.
#[derive(Debug)]
pub(super) enum Fate {
    /// It stays as it is (on the piece kept under the curve's id, or it does not name it).
    Stays,
    /// It is replaced by this relation under the same id.
    Moves(Constraint),
    /// It goes, for this reason.
    Goes(String),
}

/// The curve being cut or going whole, and what is left of it.
pub(super) struct Cut<'a> {
    pub id: CurveId,
    pub old: Curve,
    pub old_span: Span,
    pub name: &'a str,
    /// What is left under its id and the new pieces, with their spans: empty when it went
    /// whole.
    pub pieces: Vec<(CurveId, Curve, Span)>,
    /// When it went whole: the curve its relations already hold on its line or circle.
    pub heir: Option<CurveId>,
}

/// The same relation with curve `from` replaced by `to`.
fn retarget(c: Constraint, from: CurveId, to: CurveId) -> Constraint {
    use Constraint::*;
    let r = |k: CurveId| if k == from { to } else { k };
    match c {
        Fix(_) | Coincident(..) | Distance(..) | TranslationX(..) | TranslationY(..) | HorizontalPoints(..)
        | VerticalPoints(..) => c,
        PointOn(p, k) => PointOn(p, r(k)),
        ArcContact(p, k) => ArcContact(p, r(k)),
        Midpoint(p, k) => Midpoint(p, r(k)),
        FilletCorner(p, k, q) => FilletCorner(p, r(k), q),
        DistanceToLine(p, k, v) => DistanceToLine(p, r(k), v),
        DiameterToLine(p, k, v) => DiameterToLine(p, r(k), v),
        DistanceToRound(mut spec, v) => {
            spec.rim = r(spec.rim);
            if let solid_engine::RoundDistanceFrom::Line(line) = spec.from {
                spec.from = solid_engine::RoundDistanceFrom::Line(r(line));
            }
            DistanceToRound(spec, v)
        }
        Symmetric(p, q, k) => Symmetric(p, q, r(k)),
        Horizontal(k) => Horizontal(r(k)),
        Vertical(k) => Vertical(r(k)),
        Length(k, v) => Length(r(k), v),
        Diameter(k, v) => Diameter(r(k), v),
        Radius(k, v) => Radius(r(k), v),
        Parallel(a, b) => Parallel(r(a), r(b)),
        Perpendicular(a, b) => Perpendicular(r(a), r(b)),
        Tangent(a, b) => Tangent(r(a), r(b)),
        TangentAt(a, b, p) => TangentAt(r(a), r(b), p),
        Equal(a, b) => Equal(r(a), r(b)),
        Angle(a, b, v) => Angle(r(a), r(b), v),
        OffsetRadius(a, b, v) => OffsetRadius(r(a), r(b), v),
    }
}

impl Sketch {
    /// The curve that a curve going whole hands its relations to: one the sketch's relations
    /// already hold on its line or circle. For a line, a line with both ends held on it, or
    /// one end held on it and the same direction by Horizontal, Vertical or Parallel; this is
    /// what Trim writes between the pieces of a line (both ends Point on the piece kept, or
    /// the same Horizontal or Vertical and one end Point on). For a round, a round about the
    /// same centre point with an end shared or held on it, or made Equal to it; this is what
    /// Trim writes between the pieces of a round. A curve that merely lies along it is not one.
    pub(super) fn heir(&self, id: CurveId, old: Curve) -> Option<CurveId> {
        use Constraint::*;
        let has = |c: Constraint| self.constraints.iter().any(|r| r.1 == c);
        self.curves.iter().map(|&(k, c)| (k, c)).filter(|&(k, _)| k != id && !self.is_construction(k)).find_map(|(k, c)| {
            let held = |p: PointId| self.held_on(p, id);
            let ok = match (old, c) {
                (Curve::Line { .. }, Curve::Line { a, b }) => {
                    let direction = has(Horizontal(k)) && has(Horizontal(id))
                        || has(Vertical(k)) && has(Vertical(id))
                        || has(Parallel(k, id))
                        || has(Parallel(id, k));
                    held(a) && held(b) || (held(a) || held(b)) && direction
                }
                (Curve::Circle { center, .. } | Curve::Arc { center, .. }, Curve::Arc { center: other, .. } | Curve::Circle { center: other, .. }) => {
                    self.coincident_class(center).contains(&other)
                        && (has(Equal(id, k)) || has(Equal(k, id)) || c.ends().is_some_and(|(s, e)| held(s) || held(e)))
                }
                _ => false,
            };
            ok.then_some(k)
        })
    }

    /// Where relation `c` goes when `cut.id` is cut or goes whole.
    pub(super) fn fate(&self, c: Constraint, cut: &Cut) -> Result<Fate, String> {
        use Constraint::*;
        let id = cut.id;
        if !c.operands().1.contains(&id) {
            return Ok(Fate::Stays);
        }
        let name = cut.name;
        let whole = cut.pieces.is_empty();
        let line = matches!(cut.old, Curve::Line { .. });
        let went = || Fate::Goes(format!("{name} went whole: it met nothing between its ends"));
        let end_piece = |p: PointId| {
            cut.pieces.iter().find_map(|(k, c, _)| c.ends().is_some_and(|(a, b)| a == p || b == p).then_some(*k))
        };
        let containing = |xy: P2| cut.pieces.iter().find_map(|(k, _, span)| span.contains(xy).then_some(*k));
        let to = |k: CurveId| if k == id { Fate::Stays } else { Fate::Moves(retarget(c, id, k)) };
        // A relation of the curve's line or circle: it stays on the piece kept, or moves to the
        // heir when the curve goes whole.
        let of_support = || match (whole, cut.heir) {
            (false, _) => Fate::Stays,
            (true, Some(heir)) => {
                let moved = retarget(c, id, heir);
                let operands = moved.operands().1;
                let heir_name = self.curve_name(heir).unwrap_or_else(|| format!("Curve {heir}"));
                if operands.iter().filter(|&&k| k == heir).count() > 1 {
                    Fate::Goes(format!("{name} went whole, and {heir_name} holds what was true of both"))
                } else if self.constraints.iter().any(|r| r.1 == moved) {
                    Fate::Goes(format!("{heir_name} holds it already"))
                } else {
                    Fate::Moves(moved)
                }
            }
            (true, None) => went(),
        };
        Ok(match c {
            // These name no curve.
            Fix(_) | Coincident(..) | Distance(..) | TranslationX(..) | TranslationY(..) | HorizontalPoints(..)
            | VerticalPoints(..) => Fate::Stays,
            // The extent that was cut.
            Length(..) if whole => went(),
            Length(..) => Fate::Goes(format!("the length of {name}, which was cut")),
            Midpoint(..) if whole => went(),
            Midpoint(..) => Fate::Goes(format!("the midpoint of {name}, which was cut")),
            Equal(..) if line && whole => went(),
            Equal(..) if line => Fate::Goes(format!("an equal length with {name}, which was cut")),
            FilletCorner(_, _, contact) => match end_piece(contact) {
                Some(piece) if !whole => to(piece),
                _ if whole => went(),
                _ => Fate::Goes(format!("its corner on {name} was cut away")),
            },
            // A point on the line or circle: on the piece holding it, or the piece kept; an
            // end of the heir needs no tie.
            PointOn(p, _) if !whole => to(containing(self.point(p)?).unwrap_or(id)),
            PointOn(p, _) => match cut.heir {
                Some(heir) if self.curve(heir).and_then(Curve::ends).is_some_and(|(a, b)| a == p || b == p) => {
                    let heir_name = self.curve_name(heir).unwrap_or_else(|| format!("Curve {heir}"));
                    Fate::Goes(format!("{name} went whole, and {heir_name} holds what was true of both"))
                }
                _ => of_support(),
            },
            // A contact holds of the drawn arc only.
            ArcContact(p, _) => {
                let xy = self.point(p)?;
                match containing(xy) {
                    Some(piece) => to(piece),
                    None if whole => match cut.heir {
                        Some(heir) if self.curve(heir).and_then(|c| Span::new(self, c).ok()).is_some_and(|s| s.contains(xy)) => of_support(),
                        _ => went(),
                    },
                    None => Fate::Goes(format!("Point {p} lay on the piece of {name} that was cut away")),
                }
            }
            // A Tangent at a point goes with its point: to the piece it is held on after the
            // cut. Where it is held on none, it stays; if nothing holds the point on the curve
            // any more, the plain Tangent of the two curves takes its place (holds.rs).
            TangentAt(_, _, p) if !whole => {
                let on = end_piece(p).or_else(|| self.point(p).ok().and_then(containing));
                to(on.unwrap_or(id))
            }
            TangentAt(..) => of_support(),
            // Of the line or circle as a whole.
            Horizontal(_) | Vertical(_) | Parallel(..) | Perpendicular(..) | Diameter(..) | Radius(..)
            | OffsetRadius(..) | DistanceToLine(..) | DiameterToLine(..) | DistanceToRound(..) | Symmetric(..)
            | Equal(..) => of_support(),
            // A tangency: on the piece holding the joint or the touch; where that was cut away,
            // the pieces left share the support and the relation holds of them.
            Tangent(a, b) if !whole => {
                let other_id = if a == id { b } else { a };
                let other = self.curve(other_id).unwrap();
                let shared = cut.old.ends().zip(other.ends()).and_then(|((a, b), (p, q))| {
                    [a, b].into_iter().find(|end| *end == p || *end == q)
                });
                match shared {
                    Some(p) => to(end_piece(p).unwrap_or(id)),
                    None => {
                        let hits: Vec<P2> = cut.old_span.touch(Span::new(self, other)?).into_iter().collect();
                        match hits[..] {
                            [at] => to(containing(at).unwrap_or(id)),
                            _ => Fate::Stays,
                        }
                    }
                }
            }
            Tangent(..) => of_support(),
            // An angle at a corner: on the piece holding the corner, or it goes with the corner.
            Angle(a, b, _) if !whole => {
                let other_id = if a == id { b } else { a };
                let other = self.curve(other_id).unwrap();
                let shared = cut.old.ends().zip(other.ends()).and_then(|((a, b), (p, q))| {
                    [a, b].into_iter().find(|end| *end == p || *end == q)
                });
                match shared {
                    Some(p) => match end_piece(p) {
                        Some(piece) => to(piece),
                        None => Fate::Goes(format!("its corner on {name} was cut away")),
                    },
                    None if line && matches!(other, Curve::Line { .. }) => Fate::Stays,
                    None => {
                        let other_span = Span::new(self, other)?;
                        match cut.old_span.support_crossings(other_span)[..] {
                            [at] => match containing(at) {
                                Some(piece) => to(piece),
                                None if cut.old_span.contains(at) => Fate::Goes(format!("its corner on {name} was cut away")),
                                None => Fate::Stays,
                            },
                            _ => Fate::Stays,
                        }
                    }
                }
            }
            // Of the two lines' directions, which the heir shares.
            Angle(..) => of_support(),
        })
    }

    /// Give every relation of the cut curve its fate.
    pub(super) fn apply_fates(&mut self, cut: &Cut, reasons: &mut Reasons) -> Result<(), String> {
        let mut kept = Vec::new();
        for (k, c) in self.constraints.clone() {
            match self.fate(c, cut)? {
                Fate::Stays => kept.push((k, c)),
                Fate::Moves(moved) => kept.push((k, moved)),
                Fate::Goes(why) => {
                    reasons.insert(k, why);
                }
            }
        }
        self.constraints = kept;
        Ok(())
    }

    pub(super) fn trim_relations(
        &mut self,
        id: CurveId,
        old: Curve,
        new_ids: &[CurveId],
        name: &str,
        reasons: &mut Reasons,
    ) -> Result<(), String> {
        let mut pieces = Vec::new();
        for k in std::iter::once(id).chain(new_ids.iter().copied()) {
            let c = self.curve(k).unwrap();
            pieces.push((k, c, Span::new(self, c)?));
        }
        let cut = Cut { id, old, old_span: Span::new(self, old)?, name, pieces, heir: None };
        self.apply_fates(&cut, reasons)
    }

    /// The curve goes whole: its relations move to its heir or go.
    pub(super) fn hand_on(&mut self, id: CurveId, old: Curve, name: &str, reasons: &mut Reasons) -> Result<(), String> {
        let heir = self.heir(id, old);
        let cut = Cut { id, old, old_span: Span::new(self, old)?, name, pieces: Vec::new(), heir };
        self.apply_fates(&cut, reasons)
    }
}
