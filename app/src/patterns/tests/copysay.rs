//! copysay1: every sentence the program says about a row's entry names it as a pick's words do
//! (decision N-367's law, extended by the copysay1 brief). The table: every kind of repeat (a
//! Linear Pattern in one direction, one in two, a Circular Pattern, a Mirror, a Hole at a
//! sketch's points alone, and that Hole under a repeat) by every notice the row can say about
//! an entry (left out as too close to another, as landing where another has cut, as off the
//! part) by the readings (the row's caption in the tree, the row's Properties and the status
//! notice). Each document is made by the tools on a plate 100 x 100 x 20 (an Extrude) drilled
//! from its top; every expected sentence is typed here, from where each entry stands: a copy by
//! the number a person counts along its row or around its circle, a grid's copy by its row and
//! column, a bore by its sketch point's id, the seed by its own name.
use super::*;
use solid_engine::{FacePick, Outline, Plane};
use solid_model::{HoleSpec, PatternDirection};

const CLOSE: &str = "closer than two bores can be told apart: it is left out";
const INSIDE: &str = "and its drill fits entirely within that cut";
const OFF: &str = "lands off the part and removes nothing: check the pattern's spacing, count or plane";

/// The plate, an Extrude 100 x 100 x 20 from a sketch at z 0: its top is at z 20.
fn plate(s: &mut State) -> ItemId {
    let k = s.doc.add_sketch_placed(Plane::Xy, [0.; 3], [0.; 3]).unwrap();
    s.doc.try_sketch_add(k, Outline::Rect { center: [0.; 2], size: [100., 100.] }).unwrap();
    s.doc.extrude(k, 20.).unwrap()
}

/// Hole 1: one bore 4 across at (-10, 0), through.
fn one_hole(s: &mut State) -> ItemId {
    let stock = plate(s);
    s.doc.hole(stock, 4., None, FacePick { point: [-10., 0., 20.], normal: [0., 0., 1.] }).unwrap()
}

/// Hole 1 at the points of a sketch on the top: points 1 at (-10, 0) and 4 at (10, 0) (2 and 3
/// made and deleted first), and a point 5 at `fifth` when given.
fn sketch_hole(s: &mut State, fifth: Option<[f64; 2]>) -> ItemId {
    let stock = plate(s);
    let k = s.doc.add_sketch_placed(Plane::Xy, [0., 0., 20.], [0.; 3]).unwrap();
    let ids: Vec<u32> = [[-10., 0.], [0., 5.], [5., 5.], [10., 0.]].iter()
        .map(|&at| s.doc.sketch_add_point(k, at, &[]).unwrap()).collect();
    assert_eq!(ids, [1, 2, 3, 4]);
    s.doc.sketch_remove_points(k, &[2, 3]).unwrap();
    if let Some(at) = fifth { assert_eq!(s.doc.sketch_add_point(k, at, &[]).unwrap(), 5); }
    s.doc.hole_at_sketch_points(stock, k, HoleSpec::default(), 4., None).unwrap()
}

fn grid(first: (Axis, f64, u32), second: (Axis, f64, u32)) -> PatternKind {
    PatternKind::LinearGrid { axis: Some(first.0), spacing: first.1, count: first.2,
        second: PatternDirection { axis: second.0, spacing: second.1, count: second.2 } }
}

/// The turn about an axis 100 from the bore that moves it 0.0001.
fn tiny_turn() -> f64 { 2. * (0.00005_f64 / 100.).asin().to_degrees() }

/// One arrangement: its kind, its notice, the row it makes and what the row says, typed.
struct Case { kind: &'static str, notice: &'static str, make: fn(&mut State) -> ItemId, caption: &'static str, words: Vec<String> }

fn cases() -> Vec<Case> {
    let close = |who: &str, from: &str| format!("{who} is 0.0001 mm from {from}, {CLOSE}");
    let lands = |who: &str, on: &str| format!("{who} lands where {on} has already cut, {INSIDE}");
    let off = |who: &str| format!("{who} {OFF}");
    vec![
        Case { kind: "Linear Pattern", notice: "too close", caption: "1 of 2 cut", words: vec![close("Copy 2", "Hole 1")],
            make: |s| { let h = one_hole(s); s.doc.pattern(h, PatternKind::Linear { axis: Axis::X, spacing: 0.0001, count: 2 }).unwrap() } },
        Case { kind: "Linear Pattern", notice: "where another cut", caption: "1 of 2 cut", words: vec![lands("Copy 2", "Hole 1")],
            make: |s| { let h = one_hole(s); s.doc.pattern(h, PatternKind::Linear { axis: Axis::Z, spacing: 30., count: 2 }).unwrap() } },
        Case { kind: "Linear Pattern", notice: "off the part", caption: "1 of 2 cut", words: vec![off("Copy 2")],
            make: |s| { let h = one_hole(s); s.doc.pattern(h, PatternKind::Linear { axis: Axis::X, spacing: 200., count: 2 }).unwrap() } },
        Case { kind: "Linear Pattern in two directions", notice: "too close", caption: "2 of 4 cut",
            words: vec![close("The copy in row 1, column 2,", "Hole 1"), close("The copy in row 2, column 2,", "the copy in row 2, column 1")],
            make: |s| { let h = one_hole(s); s.doc.pattern(h, grid((Axis::X, 0.0001, 2), (Axis::Y, 30., 2))).unwrap() } },
        // Column 2 is 0.0001 from column 1 and left out; column 3 is 0.0002 from column 1, which
        // is told apart, and is cut (review BE's drawing: "from copy 401" on `main`).
        Case { kind: "Linear Pattern in two directions (3 by 3)", notice: "too close", caption: "6 of 9 cut",
            words: vec![close("The copy in row 1, column 2,", "Hole 1"), close("The copy in row 2, column 2,", "the copy in row 2, column 1"),
                close("The copy in row 3, column 2,", "the copy in row 3, column 1")],
            make: |s| { let h = one_hole(s); s.doc.pattern(h, grid((Axis::X, 0.0001, 3), (Axis::Y, 20., 3))).unwrap() } },
        Case { kind: "Linear Pattern in two directions", notice: "where another cut", caption: "2 of 4 cut",
            words: vec![lands("The copy in row 2, column 1,", "Hole 1"), lands("The copy in row 2, column 2,", "the copy in row 1, column 2")],
            make: |s| { let h = one_hole(s); s.doc.pattern(h, grid((Axis::X, 30., 2), (Axis::Z, 30., 2))).unwrap() } },
        Case { kind: "Linear Pattern in two directions", notice: "off the part", caption: "2 of 4 cut",
            words: vec![off("The copy in row 1, column 2,"), off("The copy in row 2, column 2,")],
            make: |s| { let h = one_hole(s); s.doc.pattern(h, grid((Axis::X, 200., 2), (Axis::Y, 30., 2))).unwrap() } },
        Case { kind: "Circular Pattern", notice: "too close", caption: "1 of 2 cut", words: vec![close("Copy 2", "Hole 1")],
            make: |s| { let h = one_hole(s); s.doc.pattern(h, PatternKind::Circular { axis: Axis::Z, center: [-110., 0., 0.], angle: tiny_turn(), count: 2 }).unwrap() } },
        Case { kind: "Circular Pattern", notice: "where another cut", caption: "1 of 4 cut",
            words: vec![lands("Copy 2", "Hole 1"), lands("Copy 3", "Hole 1"), lands("Copy 4", "Hole 1")],
            make: |s| { let h = one_hole(s); s.doc.pattern(h, PatternKind::Circular { axis: Axis::Z, center: [-10., 0., 0.], angle: 360., count: 4 }).unwrap() } },
        Case { kind: "Circular Pattern", notice: "off the part", caption: "1 of 2 cut", words: vec![off("Copy 2")],
            make: |s| { let h = one_hole(s); s.doc.pattern(h, PatternKind::Circular { axis: Axis::Z, center: [-110., 0., 0.], angle: 180., count: 2 }).unwrap() } },
        Case { kind: "Mirror", notice: "too close", caption: "1 of 2 cut", words: vec![close("The mirrored copy", "Hole 1")],
            make: |s| { let h = one_hole(s); s.doc.mirror_with_mode(h, Plane3::Yz, -10. + 0.00005, true, false).unwrap() } },
        // A through bore mirrored across the plate's middle lands in itself: what it removes is
        // measured, and the words give the tolerance.
        Case { kind: "Mirror", notice: "where another cut", caption: "1 of 2 cut",
            words: vec!["The mirrored copy lands where Hole 1 has already cut, and removes nothing more (under 0.0005 mm3, measured with the drill that cuts)".into()],
            make: |s| { let h = one_hole(s); s.doc.mirror_with_mode(h, Plane3::Xy, 10., true, false).unwrap() } },
        Case { kind: "Mirror", notice: "off the part", caption: "1 of 2 cut", words: vec![off("The mirrored copy")],
            make: |s| { let h = one_hole(s); s.doc.mirror_with_mode(h, Plane3::Yz, 100., true, false).unwrap() } },
        Case { kind: "Hole at a sketch's points", notice: "too close", caption: "2 of 3 cut",
            words: vec![close("The hole at Point 5", "the hole at Point 4")], make: |s| sketch_hole(s, Some([10.0001, 0.])) },
        Case { kind: "Hole at a sketch's points", notice: "off the part", caption: "2 of 3 cut",
            words: vec!["The hole at Point 5 lands off the part and removes nothing: move the sketch point onto the part".into()],
            make: |s| sketch_hole(s, Some([80., 0.])) },
        Case { kind: "Hole at a sketch's points in a Linear Pattern in two directions", notice: "too close", caption: "4 of 8 cut",
            words: vec![close("At the copy in row 1, column 2, Hole 1 at Point 1", "Hole 1 at Point 1"),
                close("At the copy in row 1, column 2, Hole 1 at Point 4", "Hole 1 at Point 4"),
                close("At the copy in row 2, column 2, Hole 1 at Point 1", "Hole 1 at Point 1 in the copy in row 2, column 1"),
                close("At the copy in row 2, column 2, Hole 1 at Point 4", "Hole 1 at Point 4 in the copy in row 2, column 1")],
            make: |s| { let h = sketch_hole(s, None); s.doc.pattern(h, grid((Axis::X, 0.0001, 2), (Axis::Y, 30., 2))).unwrap() } },
        Case { kind: "Hole at a sketch's points in a Linear Pattern in two directions", notice: "off the part", caption: "4 of 8 cut",
            words: vec![off("At the copy in row 1, column 2, Hole 1 at Point 1"), off("At the copy in row 1, column 2, Hole 1 at Point 4"),
                off("At the copy in row 2, column 2, Hole 1 at Point 1"), off("At the copy in row 2, column 2, Hole 1 at Point 4")],
            make: |s| { let h = sketch_hole(s, None); s.doc.pattern(h, grid((Axis::X, 200., 2), (Axis::Y, 30., 2))).unwrap() } },
        Case { kind: "Hole at a sketch's points in a Mirror", notice: "off the part", caption: "2 of 4 cut",
            words: vec![off("At the mirrored copy, Hole 1 at Point 1"), off("At the mirrored copy, Hole 1 at Point 4")],
            make: |s| { let h = sketch_hole(s, None); s.doc.mirror_with_mode(h, Plane3::Yz, 100., true, false).unwrap() } },
        Case { kind: "Hole at a sketch's points in a Circular Pattern", notice: "too close", caption: "2 of 4 cut",
            // Each point is 100.499 from the axis (10 across, 100 along): the turn moves it
            // 100.499 x 0.0001 / 100 = 0.000100499.
            words: vec![format!("At copy 2, Hole 1 at Point 1 is 0.000100499 mm from Hole 1 at Point 1, {CLOSE}"),
                format!("At copy 2, Hole 1 at Point 4 is 0.000100499 mm from Hole 1 at Point 4, {CLOSE}")],
            make: |s| { let h = sketch_hole(s, None); s.doc.pattern(h, PatternKind::Circular { axis: Axis::Z, center: [0., -100., 0.], angle: tiny_turn(), count: 2 }).unwrap() } },
        // Round 2 (N-397): what the first brief asked for that the 19 did not hold.
        Case { kind: "Hole at a sketch's points in a Mirror", notice: "too close", caption: "2 of 4 cut",
            // Mirrored across x = 0.00005, Point 1 (x -10) lands at 10.0001 and Point 4 (x 10) at -9.9999.
            words: vec![close("At the mirrored copy, Hole 1 at Point 1", "Hole 1 at Point 4"),
                close("At the mirrored copy, Hole 1 at Point 4", "Hole 1 at Point 1")],
            make: |s| { let h = sketch_hole(s, None); s.doc.mirror_with_mode(h, Plane3::Yz, 0.00005, true, false).unwrap() } },
        Case { kind: "Hole at a sketch's points in a Circular Pattern", notice: "off the part", caption: "2 of 4 cut",
            words: vec![off("At copy 2, Hole 1 at Point 1"), off("At copy 2, Hole 1 at Point 4")],
            make: |s| { let h = sketch_hole(s, None); s.doc.pattern(h, PatternKind::Circular { axis: Axis::Z, center: [0., -100., 0.], angle: 180., count: 2 }).unwrap() } },
        Case { kind: "Hole at a sketch's points in a Linear Pattern", notice: "too close", caption: "2 of 4 cut",
            words: vec![close("At copy 2, Hole 1 at Point 1", "Hole 1 at Point 1"), close("At copy 2, Hole 1 at Point 4", "Hole 1 at Point 4")],
            make: |s| { let h = sketch_hole(s, None); s.doc.pattern(h, PatternKind::Linear { axis: Axis::X, spacing: 0.0001, count: 2 }).unwrap() } },
        Case { kind: "Hole at a sketch's points in a Linear Pattern", notice: "where another cut", caption: "2 of 4 cut",
            words: vec![lands("At copy 2, Hole 1 at Point 1", "Hole 1 at Point 1"), lands("At copy 2, Hole 1 at Point 4", "Hole 1 at Point 4")],
            make: |s| { let h = sketch_hole(s, None); s.doc.pattern(h, PatternKind::Linear { axis: Axis::Z, spacing: 30., count: 2 }).unwrap() } },
        Case { kind: "Hole at a sketch's points in a Linear Pattern", notice: "off the part", caption: "2 of 4 cut",
            words: vec![off("At copy 2, Hole 1 at Point 1"), off("At copy 2, Hole 1 at Point 4")],
            make: |s| { let h = sketch_hole(s, None); s.doc.pattern(h, PatternKind::Linear { axis: Axis::X, spacing: 200., count: 2 }).unwrap() } },
        // Points that coincide under a repeat: a step of 20 puts copy 2's Point 1 (x -10 + 20)
        // on the seed's Point 4 (x 10).
        Case { kind: "Hole at a sketch's points in a Linear Pattern, points coinciding", notice: "where another cut", caption: "3 of 4 cut",
            words: vec![lands("At copy 2, Hole 1 at Point 1", "Hole 1 at Point 4")],
            make: |s| { let h = sketch_hole(s, None); s.doc.pattern(h, PatternKind::Linear { axis: Axis::X, spacing: 20., count: 2 }).unwrap() } },
    ]
}

/// The table: 25 arrangements by three readings (the caption, Properties' words, the status
/// notice), 75 cells, each against the sentences typed above. A Hole's own row has no cell where
/// an entry lands in another's cut: two points at one place are drilled once.
#[test]
fn every_notice_about_an_entry_names_it_as_a_picks_words_do() {
    let mut cells = 0;
    let mut faults = vec![];
    for case in cases() {
        let mut s = State::default();
        let row = (case.make)(&mut s);
        let mut engine = MeshEngine::new();
        while let Some(job) = s.next_job() {
            for (id, result) in evaluate(&mut engine, job).bodies { s.accept_body(id, result); }
        }
        let at = format!("{}, {}", case.kind, case.notice);
        let words = format!("{} holes cut. {}", case.caption.trim_end_matches(" cut"), case.words.join(". "));
        let (caption, said) = s.copies_cut(row).unwrap_or_default();
        cells += 3;
        if caption != case.caption { faults.push(format!("{at}, the caption: {caption:?}, typed {:?}", case.caption)); }
        if said != words { faults.push(format!("{at}, Properties: {said:?}, typed {words:?}")); }
        let notice = s.change_notice(row).unwrap_or_default();
        if !notice.starts_with(&words) { faults.push(format!("{at}, the status: {notice:?}, typed {words:?}")); }
    }
    assert_eq!(cells, 75, "the table's size");
    assert!(faults.is_empty(), "{} of {cells} cells say otherwise:\n{}", faults.len(), faults.join("\n"));
}
