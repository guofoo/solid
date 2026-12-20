//! How an edge's lasting name is found again on a body (decision N-135). This is the one rule:
//! a sketch's references to the part (`part_reference`), a Fillet's or a Chamfer's edges, a
//! pattern's direction or axis and a Hole's two edge distances (`bindings`) all ask here.
//!
//! 1. The candidates are the edges between the same two faces. None: the edge is gone.
//! 2. A face named at a stored end, that its own feature still makes (see [`Makers`]), must stand
//!    at an end of a candidate. An end that names no face, or only faces that can no longer be
//!    made, is silent (N-151): (2a) it is excused for a candidate only when the name's other end
//!    is found on that candidate at a face where one of the edge's own two faces stops (a face
//!    of the same feature, next to it in the feature's own shape: [`Makers::stops`]), since
//!    beyond such a face the edge's own face does not go on and no other piece of the edge lies
//!    there; (2b) otherwise it speaks against the candidate. Another feature's face at an end (a
//!    hole's wall, a cut's, a boss's, a blend) never excuses: two pieces of an edge split by a
//!    crossing face both end on it (review AG, F1).
//! 3. One candidate left: it is the edge.
//! 4. Several left: the one whose ends are the stored ends exactly. That is the rule until
//!    N-135, so a name found before is found on the same edge, and found first, at no cost.
//! 5. Still several: an edge another reference of the same row finds by its own ends is not a
//!    candidate; then, where the caller knows where the edge last was (a sketch's curve), the
//!    nearest piece; else the edge has split.
//! 6. Candidates there and every one spoken against: the edge has changed its ends.
//!
//! And (N-142): a closed candidate between a plane and a cylinder, a cone or a sphere is the
//! whole of the one curve where those two faces meet, so every piece that ever lay between them
//! lay on it, and stored ends say nothing against it.
//!
//! And (N-158), the whole edge of one feature: when the edge's two faces are neighbours in one
//! feature's shape ([`Makers::stops`]: neighbouring sides of one profile loop, a cap and a side),
//! exactly one edge stands between them, and each of its own ends is at a face of that feature
//! where one of its two faces stops, it is everything the two faces have in common, so every
//! piece that ever lay between them lay on it, and the stored ends are not asked. A piece picked
//! then takes the whole edge once what cut it no longer does (a bracket's gussets moved off its
//! inside corner).
//!
//! And (N-162, N-180): an edge found here whose stored end no longer stands at it ([`unheld`]:
//! the whole edge above, a piece whose divider was deleted or moved off, an end whose face is no
//! longer made) is said on its row, by the end that is not there and the length now, for as
//! long as it is so. A stored end is held only by one of its own faces standing at an end of
//! the edge found: nothing stored tells a face drawn again from its neighbour (review AG, fifth
//! read, F1). It is said in one of two kinds, by whether a face of that end is still made.
use crate::names::NodeTag;
use crate::{PickName, SurfaceName};
use std::collections::HashSet;

/// What the recipe of a body still makes: each tagged item, each sketch curve an item is
/// made from, the repeats that actually mark any face of this body (`marked_repeats`, N-472 R(c)),
/// and the `(base_surface, repeat_id)` pairs where every instance of `repeat_id` merged into one
/// face (`merged_originals`, N-472 R(b)).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Makers {
    made: HashSet<(u64, Option<u32>)>,
    shapes: std::collections::BTreeMap<u64, Vec<Vec<u32>>>,
    marked_repeats: HashSet<u64>,
    merged_originals: HashSet<(SurfaceName, u64)>,
}

impl Makers {
    pub(crate) fn from_build(
        tags: &[NodeTag],
        face_origins: &std::collections::HashMap<u32, Vec<PickName>>,
        merged_originals: HashSet<(SurfaceName, u64)>,
    ) -> Self {
        fn collect_marked(face: &SurfaceName, out: &mut HashSet<u64>) {
            if face.role.starts_with("instance ") {
                out.insert(face.item);
            }
            for parent in &face.parents {
                collect_marked(parent, out);
            }
        }
        let mut made = HashSet::new();
        let mut shapes: std::collections::BTreeMap<u64, Vec<Vec<u32>>> = Default::default();
        for tag in tags {
            made.insert((tag.item, None));
            for (curve, _) in tag.curves.iter().chain(tag.loops.iter().flatten()) {
                made.insert((tag.item, Some(*curve)));
            }
            // The profile's own loops; a tag's `curves` alone (a Rib's chain) when it has none.
            // A whole profile's `curves` is its loops run together, not one loop.
            let mine = shapes.entry(tag.item).or_default();
            if tag.loops.is_empty() && !tag.curves.is_empty() { mine.push(tag.curves.iter().map(|c| c.0).collect()); }
            for l in &tag.loops { mine.push(l.iter().map(|c| c.0).collect()); }
        }
        let mut marked_repeats = HashSet::new();
        for names in face_origins.values() {
            for pick in names {
                for face in &pick.faces {
                    collect_marked(face, &mut marked_repeats);
                }
            }
        }
        Self { made, shapes, marked_repeats, merged_originals }
    }

    /// The same reading from a document's rows without a build (Delete's bar): each row that
    /// stays, and the curves of its profile loops in their order (a Rib's chain as one).
    pub fn from_profiles(rows: impl IntoIterator<Item = (u64, Vec<Vec<u32>>)>) -> Self {
        let mut made = HashSet::new();
        let mut shapes: std::collections::BTreeMap<u64, Vec<Vec<u32>>> = Default::default();
        for (item, loops) in rows {
            made.insert((item, None));
            for c in loops.iter().flatten() { made.insert((item, Some(*c))); }
            shapes.entry(item).or_default().extend(loops);
        }
        Self { made, shapes, marked_repeats: HashSet::new(), merged_originals: HashSet::new() }
    }

    /// Whether `g` is a face where the edge's own face `f` stops (N-151): a face of the same
    /// feature, next to it in the feature's own shape. Two sides from neighbouring curves of one
    /// profile loop; a cap (`top`, `bottom`, `start`, `end`, a Loft's `section cap`) and a side; two faces of a primitive
    /// that are not opposite (a wall and its caps). Read from the recipe's profile loops and the
    /// faces' names: a feature whose shape is not read so (an imported body, a Combine, a Loft's
    /// later sections, a blend) never excuses.
    pub fn stops(&self, f: &SurfaceName, g: &SurfaceName) -> bool {
        if f.item != g.item || f == g || !self.makes(g) { return false; }
        let cap = |s: &SurfaceName| s.curve.is_none() && matches!(s.role.as_str(), "top" | "bottom" | "start" | "end" | "start cap" | "end cap" | "section cap");
        match (f.curve, g.curve) {
            (Some(a), Some(b)) => self.shapes.get(&f.item).is_some_and(|loops| loops.iter().any(|l| {
                let n = l.len();
                n > 1 && (0..n).any(|k| {
                    let (x, y) = (l[k], l[(k + 1) % n]);
                    (x == a && y == b) || (x == b && y == a)
                })
            })),
            (Some(_), None) => cap(g),
            (None, Some(_)) => cap(f),
            (None, None) => {
                let primitive = |s: &str| matches!(s, "top" | "bottom" | "front" | "back" | "left" | "right" | "wall" | "floor");
                let opposite = matches!((f.role.as_str(), g.role.as_str()),
                    ("top", "bottom") | ("bottom", "top") | ("front", "back") | ("back", "front")
                    | ("left", "right") | ("right", "left") | ("top", "floor") | ("floor", "top"));
                primitive(&f.role) && primitive(&g.role) && !opposite
                    && self.shapes.get(&f.item).is_none_or(|loops| loops.is_empty())
            }
        }
    }

    /// Whether stored end `k` of an edge's name is silent: it names no face but the edge's own,
    /// or only faces that can no longer be made (N-151).
    pub fn silent(&self, name: &PickName, k: usize) -> bool {
        !name.ends[k].iter().any(|f| !name.faces.contains(f) && self.makes(f))
    }

    /// Whether silent end `k` is excused by the name's other end (N-151, 2a): it names a face
    /// still made where one of the edge's own faces stops, standing (where `at_end` is given, a
    /// candidate's faces) at the candidate. Delete's bar asks it from the name alone.
    pub fn excused(&self, name: &PickName, k: usize, at_end: Option<&dyn Fn(&SurfaceName) -> bool>) -> bool {
        name.ends.len() == 2 && name.ends[1 - k].iter().any(|g| !name.faces.contains(g)
            && name.faces.iter().any(|f| self.stops(f, g))
            && at_end.is_none_or(|stands| stands(g)))
    }

    /// Whether any face of this body carries an `instance` mark (any slot) of repeat `id` (N-472 R(c)).
    pub(crate) fn marks_repeat(&self, id: u64) -> bool {
        self.marked_repeats.contains(&id)
    }

    /// Whether every instance of `repeat` merged into `base` so its mark was stripped (N-472 R(b)).
    pub(crate) fn is_merged_original(&self, base: &SurfaceName, repeat: u64) -> bool {
        self.merged_originals.contains(&(base.clone(), repeat))
    }

    /// Whether the feature that named this face still makes it.
    pub fn makes(&self, face: &SurfaceName) -> bool {
        self.made.contains(&(face.item, face.curve))
    }
}

/// The answer for one stored name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EdgeMatch {
    Found(usize),
    Gone,
    Split,
    /// Edges stand between the two faces, and the faces at their ends speak against each.
    Changed,
}

impl EdgeMatch {
    /// The words of a refusal, before the caller's help: "<edge> is gone.", "<edge> has split."
    /// or "<edge> has changed its ends."
    pub(crate) fn words(self, description: &str) -> Option<String> {
        match self {
            Self::Found(_) => None,
            Self::Gone => Some(format!("{description} is gone.")),
            Self::Split => Some(format!("{description} has split.")),
            Self::Changed => Some(format!("{description} has changed its ends.")),
        }
    }
}

/// What a caller knows beside the edges and the name.
pub(crate) struct Context<'a> {
    /// Equality of two lists of face names. The sketch's projection onto a free plane passes
    /// over an explicit "instance 0" of a whole-part repeat.
    pub same: &'a dyn Fn(&[SurfaceName], &[SurfaceName]) -> bool,
    /// What the body's recipe still makes. None (a body without an exact recipe): every
    /// stored end speaks, the rule until N-135.
    pub makers: Option<&'a Makers>,
    /// Whether a face stands at an end of candidate `i`, read from the body's vertices (the
    /// faces met at each end point), not from the candidate's name, whose ends a unique
    /// straight edge does not keep.
    pub at_end: &'a dyn Fn(usize, &SurfaceName) -> bool,
    /// The row's other stored references (step 5).
    pub others: &'a [&'a PickName],
    /// Where the edge last was: a distance for a candidate, smaller is nearer (step 5).
    pub near: Option<&'a dyn Fn(usize) -> Option<f64>>,
    /// Whether candidate `i` is closed and lies between a plane and a cylinder, a cone or a
    /// sphere (N-142). Asked only once the exact ends have not decided.
    pub whole: &'a dyn Fn(usize) -> bool,
    /// The faces met at end `k` (0 or 1) of candidate `i`, read as `at_end` is (N-158).
    pub end_faces: &'a dyn Fn(usize, usize) -> Vec<SurfaceName>,
}



/// The ends are the stored ends exactly (a name stored without ends takes any).
/// Always passes `(body, saved)` to `cx.same`.
fn same_ends(cx: &Context, stored: &PickName, now: &PickName) -> bool {
    stored.ends.is_empty() || stored.ends.len() == now.ends.len()
        && stored.ends.iter().zip(&now.ends).all(|(a, b)| (cx.same)(b, a))
}

/// Two pieces apart by less than this are not told apart by where the edge last was.
const NEAR_TIE: f64 = 1e-6;

/// Find `name` among `edges` (index and name), by N-135. A corner of a sketch is not asked
/// here: its one end is what it is.
pub(crate) fn find<'n>(edges: impl Iterator<Item = (usize, &'n PickName)> + Clone, name: &PickName, cx: &Context) -> EdgeMatch {
    find_pieces(edges, name, cx).0
}

/// [`find`], with the pieces the rule could not choose between where the answer is
/// [`EdgeMatch::Split`] (N-238: Edges takes a click on one of them as the pick's place).
pub(crate) fn find_pieces<'n>(edges: impl Iterator<Item = (usize, &'n PickName)> + Clone, name: &PickName, cx: &Context) -> (EdgeMatch, Vec<usize>) {
    let (m, pieces) = find_with(edges, name, cx);
    if m == EdgeMatch::Split { (m, pieces) } else { (m, Vec::new()) }
}

/// [`find`], and whether the edge found is the piece nearest where the edge last was, chosen
/// by step 5 among several pieces that nothing else told apart (a sketch's line on an edge
/// picked whole that has split): the choice is the same as `find`'s, only reported (N-294).
pub(crate) fn find_nearest<'n>(edges: impl Iterator<Item = (usize, &'n PickName)> + Clone, name: &PickName, cx: &Context) -> (EdgeMatch, bool) {
    let (m, pieces) = find_with(edges, name, cx);
    let nearest = matches!(m, EdgeMatch::Found(_)) && pieces.len() > 1;
    (m, nearest)
}

/// The answer, with: for [`EdgeMatch::Split`], the pieces it could not choose between; for an
/// edge found by where the edge last was (step 5), the pieces it chose among; else none.
fn find_with<'n>(edges: impl Iterator<Item = (usize, &'n PickName)> + Clone, name: &PickName, cx: &Context) -> (EdgeMatch, Vec<usize>) {
    let none = Vec::new;
    let pair: Vec<_> = edges.clone().filter(|(_, p)| (cx.same)(&p.faces, &name.faces)).collect();
    if pair.is_empty() {
        return (EdgeMatch::Gone, none());
    }
    let literal: Vec<_> = pair.iter().filter(|(_, p)| same_ends(cx, name, p)).copied().collect();
    if let [(i, _)] = literal.as_slice() {
        return (EdgeMatch::Found(*i), none());
    }
    let Some(makers) = cx.makers else {
        return if literal.is_empty() { (EdgeMatch::Gone, none()) } else { (EdgeMatch::Split, literal.iter().map(|(i, _)| *i).collect()) };
    };
    let telling: Vec<&SurfaceName> = name.ends.iter().flatten()
        .filter(|f| !name.faces.contains(f) && makers.makes(f)).collect();
    // A silent end speaks against a candidate unless the other end excuses it there (N-151). A
    // candidate whose ends are the stored ends exactly is not spoken against.
    let ends_hold = |i: usize| (0..name.ends.len()).all(|k| !makers.silent(name, k)
        || makers.excused(name, k, Some(&|g: &SurfaceName| (cx.at_end)(i, g))));
    // N-158: the one edge between two neighbouring faces of one feature, from that feature's
    // own boundary to its own boundary, is the whole of what they have in common.
    let own_whole = |i: usize| pair.len() == 1 && name.faces.len() == 2
        && makers.stops(&name.faces[0], &name.faces[1])
        && (0..2).all(|k| (cx.end_faces)(i, k).iter().any(|g| !name.faces.contains(g)
            && name.faces.iter().any(|f| makers.stops(f, g))));
    let kept: Vec<_> = pair.iter().filter(|(i, _)| (cx.whole)(*i) || own_whole(*i) || literal.iter().any(|(j, _)| j == i)
        || (ends_hold(*i) && telling.iter().all(|f| (cx.at_end)(*i, f)))).copied().collect();
    match kept.as_slice() {
        [] => return (EdgeMatch::Changed, none()),
        [(i, _)] => return (EdgeMatch::Found(*i), none()),
        _ => {}
    }
    let pool = if literal.is_empty() { kept } else { literal };
    // An edge another reference of this row finds by its own ends is that reference's.
    let taken: HashSet<usize> = cx.others.iter().filter(|o| ***o != *name)
        .filter_map(|o| {
            let mut own = edges.clone().filter(|(_, p)| (cx.same)(&p.faces, &o.faces) && same_ends(cx, o, p));
            match (own.next(), own.next()) { (Some((i, _)), None) => Some(i), _ => None }
        }).collect();
    let free: Vec<_> = pool.iter().filter(|(i, _)| !taken.contains(i)).copied().collect();
    let pool = match free.as_slice() {
        [(i, _)] => return (EdgeMatch::Found(*i), none()),
        [] => pool,
        _ => free,
    };
    if let Some(near) = cx.near {
        let mut by: Vec<(f64, usize)> = pool.iter().filter_map(|(i, _)| Some((near(*i)?, *i))).collect();
        by.sort_by(|a, b| a.0.total_cmp(&b.0));
        if by.len() == pool.len() {
            if let [(d, i), (e, _), ..] = by.as_slice() {
                if e - d > NEAR_TIE { return (EdgeMatch::Found(*i), pool.iter().map(|(i, _)| *i).collect()); }
            }
        }
    }
    (EdgeMatch::Split, pool.iter().map(|(i, _)| *i).collect())
}

/// The stored ends of an edge found that no longer stand at it (N-162, N-180), by their faces,
/// in two kinds told apart by one known fact (`Makers::makes`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Unheld {
    /// The faces of each such end a face of which is still made: the edge ends elsewhere.
    pub elsewhere: Vec<SurfaceName>,
    /// The faces of each such end none of whose faces is made any more: its end face is gone.
    /// Never filled for a body without a recipe, where nothing can say what is made.
    pub gone: Vec<SurfaceName>,
    /// The edge has split and the one found is the piece nearest where it last was (step 5;
    /// N-294): a sketch's line on an edge picked whole.
    pub split: bool,
}

impl Unheld {
    pub fn is_empty(&self) -> bool { self.elsewhere.is_empty() && self.gone.is_empty() && !self.split }
}

/// The stored ends of `name` that no longer stand at the edge `i` it was found on (N-162,
/// N-180). A stored end that named a face besides the edge's own two is held where one of those
/// faces stands at an end of `i`, and by nothing else: whoever made the face, and whether or not
/// it is still made. Otherwise it is given, with its faces: as ending elsewhere where one of them
/// is still made (or the body has no recipe), as gone where none is. Empty when the edge still
/// ends where it was picked (a piece still between its stored ends, an edge picked whole).
/// Asked only of an edge `find` found; the row's words then say which end is no longer there,
/// and the length now.
pub(crate) fn unheld(name: &PickName, i: usize, cx: &Context) -> Unheld {
    let mut out = Unheld::default();
    for end in &name.ends {
        let told: Vec<&SurfaceName> = end.iter().filter(|f| !name.faces.contains(f)).collect();
        if told.is_empty() || told.iter().any(|f| (cx.at_end)(i, f)) { continue; }
        let gone = cx.makers.is_some_and(|m| told.iter().all(|f| !m.makes(f)));
        if gone { &mut out.gone } else { &mut out.elsewhere }.extend(told.into_iter().cloned());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face(item: u64, role: &str, curve: Option<u32>) -> SurfaceName {
        SurfaceName { item, role: role.into(), curve, parents: vec![] }
    }
    fn edge(ends: [Vec<SurfaceName>; 2]) -> PickName {
        let mut n = PickName::new(vec![face(2, "side", Some(1)), face(2, "top", None)], "Extrude 1 edge (Arc 1 / top)".into());
        n.ends = ends.into();
        n.ends.sort();
        n
    }
    fn makers(curves: &[u32]) -> Makers {
        let mut m = Makers::default();
        m.made.insert((2, None));
        for c in curves { m.made.insert((2, Some(*c))); }
        m
    }
    fn run(edges: &[PickName], name: &PickName, made: Option<&Makers>, others: &[&PickName]) -> EdgeMatch {
        let same = |a: &[SurfaceName], b: &[SurfaceName]| a == b;
        let at_end = |i: usize, f: &SurfaceName| edges[i].ends.iter().flatten().any(|g| g == f);
        let end_faces = |i: usize, k: usize| edges[i].ends.get(k).cloned().unwrap_or_default();
        find(edges.iter().enumerate(), name, &Context { same: &same, makers: made, at_end: &at_end, others, near: None, whole: &|_| false, end_faces: &end_faces })
    }

    #[test]
    fn a_neighbour_redrawn_says_nothing_and_the_one_edge_is_found() {
        let stored = edge([vec![face(2, "side", Some(4))], vec![face(2, "side", Some(5))]]);
        let now = edge([vec![face(2, "side", Some(5))], vec![face(2, "side", Some(7))]]);
        assert_eq!(run(&[now.clone()], &stored, Some(&makers(&[1, 2, 5, 7])), &[]), EdgeMatch::Found(0));
        // Before N-135, and wherever the recipe is not known, it was gone.
        assert_eq!(run(&[now], &stored, None, &[]), EdgeMatch::Gone);
    }

    #[test]
    fn a_seam_that_went_says_nothing_and_a_face_still_made_and_absent_speaks() {
        let half = edge([vec![], vec![face(2, "side", Some(4))]]);
        let whole = edge([vec![face(2, "side", Some(4))], vec![face(2, "side", Some(5))]]);
        assert_eq!(run(&[whole], &half, Some(&makers(&[1, 4, 5])), &[]), EdgeMatch::Found(0));
        // The piece cut away with its end face, which its feature still makes: the other piece
        // is spoken against.
        let left = edge([vec![face(2, "side", Some(9))], vec![face(7, "wall", None)]]);
        let right = edge([vec![face(7, "wall", None)], vec![face(2, "side", Some(5))]]);
        let mut m = makers(&[1, 5, 9]);
        m.made.insert((7, None));
        assert_eq!(run(&[right], &left, Some(&m), &[]), EdgeMatch::Changed);
    }

    /// N-142: a closed candidate between a plane and a cylinder, a cone or a sphere is the whole
    /// of the curve its two faces meet in: the stored ends (still made, at no end of it) say
    /// nothing against it. Between other kinds of faces they still do.
    #[test]
    fn a_rim_that_became_whole_is_found_between_a_plane_and_a_round_face_only() {
        let stored = edge([vec![face(2, "side", Some(4))], vec![face(2, "side", Some(5))]]);
        let mut closed = edge([vec![], vec![]]);
        closed.ends.clear();
        let edges = [closed];
        let same = |a: &[SurfaceName], b: &[SurfaceName]| a == b;
        let at_end = |_: usize, _: &SurfaceName| false;
        let m = makers(&[1, 4, 5]);
        for (whole, answer) in [(true, EdgeMatch::Found(0)), (false, EdgeMatch::Changed)] {
            let whole = move |_: usize| whole;
            let cx = Context { same: &same, makers: Some(&m), at_end: &at_end, others: &[], near: None, whole: &whole, end_faces: &|_, _| vec![] };
            assert_eq!(find(edges.iter().enumerate(), &stored, &cx), answer);
        }
    }

    /// N-158: the bracket's inside corner (sides along Line 4 and Line 5, neighbours in Extrude
    /// 1's loop), picked between two gussets (item 5's faces, still made). The gussets moved off:
    /// one edge, from Extrude 1's cap to its cap, is found though the stored ends stand nowhere
    /// on it. One gusset left on it (two pieces), or the one edge ending at another feature's
    /// face (review AG's F1): still refused.
    #[test]
    fn the_whole_edge_of_one_feature_is_found_and_only_it() {
        let side = |c| face(2, "side", Some(c));
        let mut stored = PickName::new(vec![side(4), side(5)], "Extrude 1 edge (Line 4 / Line 5)".into());
        stored.ends = vec![vec![face(5, "top", None)], vec![face(5, "bottom", None)]];
        let mut m = makers(&[1, 2, 3, 4, 5, 6]);
        m.made.insert((5, None));
        m.shapes.insert(2, vec![vec![1, 2, 3, 4, 5, 6]]);
        let piece = |a: SurfaceName, b: SurfaceName| {
            let mut n = PickName::new(vec![side(4), side(5)], String::new());
            n.ends = vec![vec![side(4), side(5), a], vec![side(4), side(5), b]];
            n
        };
        let caps = piece(face(2, "top", None), face(2, "bottom", None));
        assert_eq!(run(&[caps.clone()], &stored, Some(&m), &[]), EdgeMatch::Found(0));
        // Without the rule's recipe nothing is excused.
        assert_eq!(run(&[caps], &stored, None, &[]), EdgeMatch::Gone);
        // Two pieces (one gusset still on the corner): refused.
        let left = piece(face(2, "top", None), face(5, "bottom", None));
        let right = piece(face(5, "top", None), face(2, "bottom", None));
        let mut one = stored.clone();
        one.ends = vec![vec![face(5, "top", None)], vec![face(9, "top", None)]];
        m.made.insert((9, None));
        assert_eq!(run(&[left, right], &one, Some(&m), &[]), EdgeMatch::Changed);
        // One edge, ending at another feature's face (a hole's wall): refused.
        let at_hole = piece(face(7, "wall", None), face(2, "bottom", None));
        m.made.insert((7, None));
        assert_eq!(run(&[at_hole], &stored, Some(&m), &[]), EdgeMatch::Changed);
        // Two faces that are not neighbours (Line 4 and Line 6): not asked.
        let mut far = stored.clone();
        far.faces = vec![side(4), side(6)];
        let mut far_edge = piece(face(2, "top", None), face(2, "bottom", None));
        far_edge.faces = far.faces.clone();
        assert_eq!(run(&[far_edge], &far, Some(&m), &[]), EdgeMatch::Changed);
    }

    /// N-162, N-180: an edge found whose stored end no longer stands at it names that end, in
    /// its kind; a piece still between its stored ends, and an edge picked whole, name none.
    #[test]
    fn an_end_no_longer_at_the_edge_found_is_named_and_only_it() {
        let side = |c| face(2, "side", Some(c));
        let unheld_by = |now: &PickName, stored: &PickName, makers: Option<&Makers>| {
            let edges = [now.clone()];
            let at_end = |i: usize, f: &SurfaceName| edges[i].ends.iter().flatten().any(|g| g == f);
            let end_faces = |i: usize, k: usize| edges[i].ends.get(k).cloned().unwrap_or_default();
            let cx = Context { same: &|a, b| a == b, makers, at_end: &at_end, others: &[], near: None, whole: &|_| false, end_faces: &end_faces };
            unheld(stored, 0, &cx)
        };
        let elsewhere = |faces: Vec<SurfaceName>| Unheld { elsewhere: faces, gone: vec![], split: false };
        let gone = |faces: Vec<SurfaceName>| Unheld { elsewhere: vec![], gone: faces, split: false };
        let unheld_of = |now: &PickName, stored: &PickName| unheld_by(now, stored, None);
        let named = |ends: [Vec<SurfaceName>; 2]| {
            let mut n = PickName::new(vec![side(4), side(5)], String::new());
            n.ends = ends.into();
            n
        };
        let whole = named([vec![side(4), side(5), face(2, "top", None)], vec![side(4), side(5), face(2, "bottom", None)]]);
        let piece = named([vec![face(2, "top", None)], vec![face(7, "wall", None)]]);
        // Without the recipe nothing can say what is made: the first kind.
        assert_eq!(unheld_of(&whole, &piece), elsewhere(vec![face(7, "wall", None)]));
        assert_eq!(unheld_of(&whole, &whole), Unheld::default());
        let still = named([vec![side(4), side(5), face(2, "top", None)], vec![side(4), side(5), face(7, "wall", None)]]);
        assert_eq!(unheld_of(&still, &piece), Unheld::default());
        // An end that named only the edge's own faces tells nothing.
        assert_eq!(unheld_of(&whole, &named([vec![side(4)], vec![face(2, "bottom", None)]])), Unheld::default());
        // N-180: the next side of the edge's own profile, curve 6, drawn again as curve 9 (or
        // its neighbour, review AG's F1): no longer made, and a face of the same feature stands
        // at the edge. Nothing stored tells the two apart: said, its end face gone.
        let next_side = named([vec![face(2, "top", None)], vec![side(6)]]);
        let redrawn = named([vec![side(4), side(5), face(2, "top", None)], vec![side(4), side(5), side(9)]]);
        let made = Makers::from_profiles([(2, vec![vec![4, 5, 9, 1]]), (7, vec![])]);
        assert_eq!(unheld_by(&redrawn, &next_side, Some(&made)), gone(vec![side(6)]));
        assert_eq!(unheld_of(&redrawn, &next_side), elsewhere(vec![side(6)]));
        // Still made (the web's side, which the edge's own feature or another makes) and no
        // longer at the edge: it ends elsewhere, whoever made it.
        let still_made = Makers::from_profiles([(2, vec![vec![4, 5, 6, 9]])]);
        assert_eq!(unheld_by(&redrawn, &next_side, Some(&still_made)), elsewhere(vec![side(6)]));
        // Its feature gone (a hole deleted): its end face gone.
        let at_hole = named([vec![face(2, "top", None)], vec![face(7, "wall", None)]]);
        assert_eq!(unheld_by(&redrawn, &at_hole, Some(&Makers::from_profiles([(2, vec![vec![4, 5, 9]])]))), gone(vec![face(7, "wall", None)]));
        // Its feature standing, its face still made, at no end of the edge: elsewhere.
        let hole_stands_elsewhere = named([vec![face(2, "top", None)], vec![face(8, "wall", None)]]);
        assert_eq!(unheld_by(&redrawn, &hole_stands_elsewhere, Some(&Makers::from_profiles([(2, vec![vec![4, 5, 9]]), (8, vec![vec![3]])]))), elsewhere(vec![face(8, "wall", None)]));
        // Both ends, one of each kind: each in its own.
        let own_only = named([vec![side(4)], vec![side(5)]]);
        let two = Makers::from_profiles([(2, vec![vec![4, 5, 9, 1]])]);
        assert_eq!(unheld_by(&own_only, &next_side, Some(&two)), Unheld { elsewhere: vec![face(2, "top", None)], gone: vec![side(6)], split: false });
    }

    #[test]
    fn a_name_found_today_is_found_on_the_same_edge_first() {
        let a = edge([vec![], vec![face(2, "side", Some(4))]]);
        let b = edge([vec![], vec![face(2, "side", Some(5))]]);
        for (i, n) in [&a, &b].into_iter().enumerate() {
            assert_eq!(run(&[a.clone(), b.clone()], n, Some(&makers(&[1, 4, 5])), &[]), EdgeMatch::Found(i));
        }
    }

    #[test]
    fn of_two_pieces_the_one_another_reference_of_the_row_holds_is_not_taken() {
        let mut stored = edge([vec![], vec![]]);
        stored.ends.clear();
        let a = edge([vec![], vec![face(2, "side", Some(4))]]);
        let b = edge([vec![], vec![face(2, "side", Some(5))]]);
        let edges = [a.clone(), b.clone()];
        assert_eq!(run(&edges, &stored, Some(&makers(&[1, 4, 5])), &[]), EdgeMatch::Split);
        assert_eq!(run(&edges, &stored, Some(&makers(&[1, 4, 5])), &[&stored, &a]), EdgeMatch::Found(1));
        assert_eq!(run(&edges, &stored, Some(&makers(&[1, 4, 5])), &[&stored, &b]), EdgeMatch::Found(0));
    }

    /// Decision N-472 R(d) (T4): `same_ends` passes `(body, saved)` to `Context::same`, matching
    /// `find_with`'s `(body, saved)` calls so an asymmetric `same_saved_faces` resolves an absent
    /// repeat's `instance 0` on a stored end without matching an unqualified end to a present repeat.
    #[test]
    fn same_ends_passes_body_before_saved_for_asymmetric_equality() {
        let mut end_saved = face(2, "side", Some(4));
        end_saved.add_instance(99, 0);
        let stored = edge([vec![end_saved], vec![face(2, "side", Some(5))]]);
        let now = edge([vec![face(2, "side", Some(4))], vec![face(2, "side", Some(5))]]);
        let edges = [now.clone()];
        let m = makers(&[1, 4, 5]); // repeat 99 does not mark the body
        let same = |body: &[SurfaceName], saved: &[SurfaceName]| SurfaceName::same_saved_faces(body, saved, Some(&m));
        let at_end = |_: usize, _: &SurfaceName| false;
        let cx = Context { same: &same, makers: None, at_end: &at_end, others: &[], near: None, whole: &|_| false, end_faces: &|_, _| vec![] };
        assert_eq!(find(edges.iter().enumerate(), &stored, &cx), EdgeMatch::Found(0));
        // Asymmetric direction: unqualified saved end must NOT match a body carrying `instance 0` of a present repeat.
        let mut present = makers(&[1, 4, 5]);
        present.marked_repeats.insert(99);
        let same_present = |body: &[SurfaceName], saved: &[SurfaceName]| SurfaceName::same_saved_faces(body, saved, Some(&present));
        let cx_present = Context { same: &same_present, makers: None, at_end: &at_end, others: &[], near: None, whole: &|_| false, end_faces: &|_, _| vec![] };
        assert_eq!(find([stored].iter().enumerate(), &now, &cx_present), EdgeMatch::Gone);
    }
}
