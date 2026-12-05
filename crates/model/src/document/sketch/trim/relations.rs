//! Where each relation of a curve goes when the curve is cut or goes whole (trim2).
//!
//! `fate` is the one place this is decided, for every kind of relation, with no catch-all:
//! a new kind does not compile until it is given one. A relation of the curve as a curve
//! (Tangent, Equal radius, Parallel, Perpendicular, Horizontal, Vertical, a point on it, a
//! diameter) holds for its pieces and stays, on the piece it now concerns; what names the
//! extent that was cut (its length, its midpoint, a corner cut away) goes, with why. When the
//! curve goes whole, every relation and dimension that names it goes with it and is named
//! (trim2, round four, ruling 2): Trim moves no relation onto a curve it did not cut.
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
        // A relation of the curve's line or circle: it stays on the piece kept, or goes with
        // the curve when the curve goes whole.
        let of_support = || if whole { went() } else { Fate::Stays };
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
            // A point on the line or circle: on the piece holding it, or the piece kept.
            PointOn(p, _) if !whole => to(containing(self.point(p)?).unwrap_or(id)),
            PointOn(..) => went(),
            // A contact holds of the drawn arc only.
            ArcContact(p, _) => {
                let xy = self.point(p)?;
                match containing(xy) {
                    Some(piece) => to(piece),
                    None if whole => went(),
                    None => Fate::Goes(format!("Point {p} lay on the piece of {name} that was cut away")),
                }
            }
            // A Tangent at a point goes with its point: to the piece that ends there or holds
            // it. It says by itself that the point is on both curves (round four, ruling 1), so
            // where the point is cut away the relation goes with it (`uses_removed`).
            TangentAt(_, _, p) if !whole => {
                let on = end_piece(p).or_else(|| self.point(p).ok().and_then(containing));
                to(on.unwrap_or(id))
            }
            TangentAt(..) => went(),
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
            Angle(..) => went(),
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
        let cut = Cut { id, old, old_span: Span::new(self, old)?, name, pieces };
        self.apply_fates(&cut, reasons)
    }

    /// The curve goes whole: every relation and dimension naming it goes, each with why.
    pub(super) fn goes_whole(&mut self, id: CurveId, old: Curve, name: &str, reasons: &mut Reasons) -> Result<(), String> {
        let cut = Cut { id, old, old_span: Span::new(self, old)?, name, pieces: Vec::new() };
        self.apply_fates(&cut, reasons)
    }
}
