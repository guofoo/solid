//! Ruling G of trim2's third round, and rulings 2 and 6 of the fourth: every kind of relation
//! has one stated fate when a curve is cut or goes. A table generated from the model's own list
//! of relation kinds (`Sketch::relation_kinds`, itself checked against the definition of the
//! kinds below, so that a new kind adds its cells): kind, by where its contact or named point
//! lies (on the piece clicked, on the survivor to the left, on the survivor to the right, at
//! the cut), by the later edit (the left survivor trimmed whole, the right one trimmed whole,
//! the right piece cut again). Each cell asserts on the saved document: a relation whose curve
//! survives is still there, true, and holds through a drag; a relation whose curve went whole
//! went with it and is named, and was handed to no other curve.
use super::holds_table::{gap, tangents_true};
use super::*;
use solid_model::Sketch;

/// The kind's name, as the definition spells it.
fn kind_name(c: Constraint) -> String {
    let debug = format!("{c:?}");
    debug[..debug.find('(').unwrap_or(debug.len())].to_owned()
}

/// Kinds whose cells are in another table, and why. The match has no catch-all: a new kind
/// does not compile here until it is placed.
fn elsewhere(c: Constraint) -> Option<&'static str> {
    match c {
        PointOn(..) | Midpoint(..) | DistanceToLine(..) | Symmetric(..) | Perpendicular(..) | Tangent(..)
        | TangentAt(..) | Angle(..) | Horizontal(..) | Length(..) | Equal(..) | Parallel(..) | Diameter(..)
        | Radius(..) | Fix(..) | Coincident(..) | Distance(..) | HorizontalPoints(..) | VerticalPoints(..)
        | TranslationX(..) | TranslationY(..) => None,
        Vertical(..) => Some("Horizontal turned a quarter: the neighbours table has its cells"),
        FilletCorner(..) => Some("Sketch Fillet's corner: the fillet tests in sketch_more"),
        ArcContact(..) => Some("a converted edge's contact: Trim refuses a converted edge; held by review_t"),
        DistanceToRound(..) => Some("a distance to a part's rim: the rim is a converted edge Trim refuses"),
        DiameterToLine(..) => Some("a revolve axis dimension: of the line as a whole, as DistanceToLine"),
        OffsetRadius(..) => Some("an offset's radius: of the circle as a whole, as Diameter"),
    }
}

/// The model's list names every kind the definition has, each once.
#[test]
fn the_models_list_of_relation_kinds_is_every_kind_of_the_definition() {
    let source = include_str!("../../../engine/src/sketch/solver.rs");
    let body = &source[source.find("pub enum Constraint {").unwrap()..];
    let body = &body[..body.find("\n}").unwrap()];
    let defined: Vec<String> = body
        .lines()
        .skip(1)
        .map(str::trim)
        .filter(|l| !l.starts_with("//") && !l.is_empty())
        .map(|l| l[..l.find(|ch: char| !ch.is_alphanumeric()).unwrap_or(l.len())].to_owned())
        .collect();
    let listed: Vec<String> = Sketch::relation_kinds().into_iter().map(kind_name).collect();
    let mut a = defined.clone();
    a.sort();
    let mut b = listed.clone();
    b.sort();
    b.dedup();
    assert_eq!(b.len(), listed.len(), "a kind is listed twice: {listed:?}");
    assert_eq!(a, b, "the model's list differs from the definition");
    assert!(defined.len() >= 27, "{defined:?}");
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    Clicked,
    Left,
    Right,
    AtCut,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Later {
    LeftGone,
    RightGone,
    RightCutAgain,
}

/// The base: a line from (-20, 0) to (25, 0) or an arc about (0, -40) of radius 40 through
/// the same span, with cutters at x = -5 and x = 5; the middle is clicked.
fn x_of(place: Place) -> f64 {
    match place {
        Place::Clicked => -1.5,
        Place::Left => -12.,
        Place::Right => 15.,
        Place::AtCut => 5.,
    }
}

struct Setup {
    d: Document,
    s: ItemId,
    base: u32,
    relation: u32,
    round: bool,
    /// The point the relation names or touches at, if any.
    contact: Option<P2>,
}

fn on_base(round: bool, x: f64) -> P2 {
    if round { [x, (1600. - x * x).sqrt() - 40.] } else { [x, 0.] }
}

fn setup(kind: Constraint, place: Place) -> Result<Setup, String> {
    let (mut d, s) = part();
    let round = matches!(kind, Diameter(..) | Radius(..));
    let base = if round {
        let at = |x: f64| on_base(true, x);
        d.sketch_add_path(s, at(-20.), &[Segment::Arc { through: at(2.), to: at(25.) }], &[])?[0]
    } else {
        line(&mut d, s, [-20., 0.], [25., 0.])
    };
    for x in [-5., 5.] {
        let y = on_base(round, x)[1];
        line(&mut d, s, [x, y - 3.], [x, y + 3.]);
    }
    let x = x_of(place);
    let at = on_base(round, x);
    let mut contact = Some(at);
    let relation = match kind {
        PointOn(..) => {
            let q = d.sketch_add_point(s, at, &[])?;
            d.sketch_constrain(s, PointOn(q, base))?
        }
        Midpoint(..) => {
            contact = Some([2.5, 0.]);
            let q = d.sketch_add_point(s, [2.5, 0.], &[])?;
            d.sketch_constrain(s, Midpoint(q, base))?
        }
        DistanceToLine(..) => {
            let q = d.sketch_add_point(s, [x, 6.], &[])?;
            d.sketch_constrain(s, DistanceToLine(q, base, 6.))?
        }
        Symmetric(..) => {
            let q = d.sketch_add_point(s, [x, 4.], &[])?;
            let r = d.sketch_add_point(s, [x, -4.], &[])?;
            d.sketch_constrain(s, Symmetric(q, r, base))?
        }
        Perpendicular(..) => {
            let v = line(&mut d, s, [x, 3.], [x, 9.]);
            d.sketch_constrain(s, Perpendicular(v, base))?
        }
        Tangent(..) => {
            let c = circle(&mut d, s, [x, 4.], 4.);
            d.sketch_constrain(s, Tangent(base, c))?
        }
        TangentAt(..) => {
            let c = circle(&mut d, s, [x, 4.], 4.);
            let q = d.sketch_add_point(s, at, &[])?;
            let ids = d.sketch_constrain_many(s, &[PointOn(q, base), PointOn(q, c), TangentAt(base, c, q)])?;
            ids[2]
        }
        Angle(..) => {
            let v = line(&mut d, s, [x - 3., -3.], [x + 3., 3.]);
            d.sketch_constrain(s, Angle(base, v, 45.))?
        }
        Horizontal(..) => {
            contact = None;
            d.sketch_constrain(s, Horizontal(base))?
        }
        Length(..) => {
            contact = None;
            d.sketch_constrain(s, Length(base, 45.))?
        }
        Equal(..) => {
            contact = None;
            let m = line(&mut d, s, [-20., 30.], [25., 30.]);
            d.sketch_constrain(s, Equal(base, m))?
        }
        Parallel(..) => {
            contact = None;
            let m = line(&mut d, s, [-20., 30.], [25., 30.]);
            d.sketch_constrain(s, Parallel(base, m))?
        }
        Diameter(..) => {
            contact = None;
            d.sketch_constrain(s, Diameter(base, 80.))?
        }
        Radius(..) => {
            contact = None;
            d.sketch_constrain(s, Radius(base, 40.))?
        }
        Fix(..) => {
            let q = d.sketch_add_point(s, at, &[])?;
            d.sketch_constrain(s, Fix(q))?
        }
        // Relations of points alone: two points standing by the contact.
        Coincident(..) | Distance(..) | HorizontalPoints(..) | VerticalPoints(..) | TranslationX(..) | TranslationY(..) => {
            contact = None;
            let q = d.sketch_add_point(s, [x, 6.], &[])?;
            let other = match kind {
                Coincident(..) => [x, 6.],
                VerticalPoints(..) | TranslationY(..) => [x, 9.],
                _ => [x + 3., 6.],
            };
            let r = d.sketch_add_point(s, other, &[])?;
            d.sketch_constrain(s, match kind {
                Coincident(..) => Coincident(q, r),
                Distance(..) => Distance(q, r, 3.),
                HorizontalPoints(..) => HorizontalPoints(q, r),
                VerticalPoints(..) => VerticalPoints(q, r),
                TranslationX(..) => TranslationX(q, r, 3.),
                _ => TranslationY(q, r, 3.),
            })?
        }
        Vertical(..) | FilletCorner(..) | ArcContact(..) | DistanceToRound(..) | DiameterToLine(..) | OffsetRadius(..) => {
            return Err(format!("placed elsewhere: {}", elsewhere(kind).unwrap()))
        }
    };
    Ok(Setup { d, s, base, relation, round, contact })
}

/// The curves now lying along the base, each with its span in x.
fn pieces(d: &Document, s: ItemId, round: bool) -> Vec<(u32, f64, f64)> {
    let mut out = Vec::new();
    for (k, c) in geometry(d, s).curves {
        let ok = match c {
            Curve::Line { a, b } if !round => {
                let (p, q) = (xy(d, s, a), xy(d, s, b));
                p[1].abs() < 1e-6 && q[1].abs() < 1e-6
            }
            Curve::Arc { center, .. } if round => (xy(d, s, center)[1] + 40.).abs() < 1e-6,
            _ => false,
        };
        if ok {
            let (a, b) = c.ends().unwrap();
            let (p, q) = (xy(d, s, a)[0], xy(d, s, b)[0]);
            out.push((k, p.min(q), p.max(q)));
        }
    }
    out
}

fn cell(kind: Constraint, place: Place, later: Later) -> Result<(), String> {
    let mut st = setup(kind, place)?;
    let s = st.s;
    let before = geometry(&st.d, s).constraints.iter().find(|r| r.0 == st.relation).unwrap().1;
    let round = st.round;
    let click = |x: f64| on_base(round, x);
    // The cut: the middle, between the cutters (or beside a touch on it).
    let middle = if place == Place::Clicked && matches!(kind, Tangent(..) | TangentAt(..) | PointOn(..)) { 2.5 } else { -2.5 };
    checked_trim(&mut st.d, s, st.base, click(middle))?;
    // What the relation names after the first cut.
    let first = geometry(&st.d, s).constraints.iter().find(|r| r.0 == st.relation).map(|r| r.1);
    // The later edit.
    let receipt = match later {
        Later::LeftGone => {
            let left = pieces(&st.d, s, round).into_iter().find(|p| p.1 <= -17. && -17. <= p.2).ok_or("no left piece")?;
            checked_trim(&mut st.d, s, left.0, click(-17.))?
        }
        Later::RightGone => {
            let right = pieces(&st.d, s, round).into_iter().find(|p| p.1 <= 22. && 22. <= p.2).ok_or("no right piece")?;
            checked_trim(&mut st.d, s, right.0, click(22.))?
        }
        Later::RightCutAgain => {
            let y = on_base(round, 20.)[1];
            line(&mut st.d, s, [20., y - 3.], [20., y + 3.]);
            let right = pieces(&st.d, s, round).into_iter().find(|p| p.1 <= 22. && 22. <= p.2).ok_or("no right piece")?;
            checked_trim(&mut st.d, s, right.0, click(22.5))?
        }
    };
    let g = geometry(&st.d, s);
    let now = g.constraints.iter().find(|r| r.0 == st.relation).map(|r| r.1);
    // Ruling 2: a relation of a piece that went whole went with it, named, handed to no one.
    if let Some(was) = first {
        if was.operands().1.iter().any(|&k| curve(&st.d, s, k).is_none()) {
            if let Some(c) = now {
                return Err(format!("{was:?} was handed on as {c:?} when its curve went whole"));
            }
            if !receipt.contains("went whole") {
                return Err(format!("the receipt does not say why it went: {receipt}"));
            }
            tangents_true(&st.d, s)?;
            return Ok(());
        }
    }
    let survivors = pieces(&st.d, s, round);
    // Does the piece the contact lies on survive?
    let held = st.contact.is_some_and(|at| survivors.iter().any(|p| p.1 - 1e-9 <= at[0] && at[0] <= p.2 + 1e-9));
    let of_extent = matches!(kind, Length(..) | Midpoint(..) | Equal(..));
    let of_support = matches!(kind, Horizontal(..) | Parallel(..) | Diameter(..) | Radius(..));
    match now {
        None if of_extent => {}
        None if kind.operands().1.is_empty() => return Err("a relation of points alone went".into()),
        None if held => return Err("its contact survives on a piece, but it went".into()),
        None if of_support
            && !survivors.is_empty()
            && !g.constraints.iter().any(|r| {
                std::mem::discriminant(&r.1) == std::mem::discriminant(&before)
                    && r.1.operands().1.iter().any(|k| survivors.iter().any(|p| p.0 == *k))
            }) =>
        {
            return Err("a relation of the line or circle went while a piece of it survives".into())
        }
        Some(_) if of_extent => return Err("a relation of the extent cut stayed".into()),
        Some(c) => {
            // It names only curves that exist, and a touch is a touch.
            for k in c.operands().1 {
                if curve(&st.d, s, k).is_none() {
                    return Err(format!("{c:?} names a curve that went"));
                }
            }
            if let Tangent(a, b) | TangentAt(a, b, _) = c {
                let gap = gap(&st.d, s, a, b);
                if !(gap < 1e-9) {
                    return Err(format!("{c:?} across a gap of {gap}"));
                }
            }
            if matches!(kind, TangentAt(..)) && held && !matches!(c, TangentAt(..)) {
                return Err(format!("its point survives on a piece, but it became {c:?}"));
            }
        }
        None => {}
    }
    tangents_true(&st.d, s)?;
    // A drag that kept the relation before keeps it after: the far end of the piece holding
    // the contact, moved up a little.
    if let (Some(c), Some(at)) = (now, st.contact) {
        if let Some(p) = survivors.iter().find(|p| p.1 - 1e-9 <= at[0] && at[0] <= p.2 + 1e-9) {
            let (a, b) = curve(&st.d, s, p.0).unwrap().ends().unwrap();
            let far = if (xy(&st.d, s, a)[0] - at[0]).abs() > (xy(&st.d, s, b)[0] - at[0]).abs() { a } else { b };
            let to = xy(&st.d, s, far);
            if st.d.sketch_move_point(s, far, [to[0], to[1] + 1.]).is_ok() {
                if !geometry(&st.d, s).constraints.iter().any(|r| r.0 == st.relation) {
                    return Err(format!("{c:?} went on a drag"));
                }
                tangents_true(&st.d, s)?;
            }
        }
    }
    let text = st.d.to_json();
    let reopened = Document::from_json(&text).map_err(|e| format!("reopen: {e}"))?;
    if reopened.to_json() != text {
        return Err("reopened differently".into());
    }
    Ok(())
}

#[test]
fn every_kind_of_relation_has_one_fate_when_its_curve_is_cut_or_goes() {
    let mut count = 0;
    let mut failed = Vec::new();
    for kind in Sketch::relation_kinds() {
        if elsewhere(kind).is_some() {
            continue;
        }
        let positioned = !matches!(kind, Horizontal(..) | Length(..) | Equal(..) | Parallel(..) | Diameter(..) | Radius(..) | Midpoint(..));
        let places: &[Place] = if positioned { &[Place::Clicked, Place::Left, Place::Right, Place::AtCut] } else { &[Place::Clicked] };
        for &place in places {
            for later in [Later::LeftGone, Later::RightGone, Later::RightCutAgain] {
                count += 1;
                if let Err(why) = cell(kind, place, later) {
                    failed.push(format!("{} {place:?} {later:?}: {why}", kind_name(kind)));
                }
            }
        }
    }
    eprintln!("fate table: {count} cells");
    assert!(failed.is_empty(), "{} of {count} cells failed:\n{}", failed.len(), failed.join("\n"));
}
