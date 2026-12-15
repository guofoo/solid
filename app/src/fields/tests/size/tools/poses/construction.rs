//! N-379. A held tuple cannot move the construction behind a copy.
use super::*;
use dimensions::Command as Relation;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Support {
    Mirror,
    SlotMirror,
    Ring,
    Row,
    Length,
    Equal,
    Midpoint,
}
use Support::{Equal, Length, Midpoint, Mirror, Ring, Row, SlotMirror};

fn exercise(name: &str, support: Support, seed: bool, pinned: bool, loose: bool) {
    let mut w = Window::new();
    let slot = support == SlotMirror;
    w.prepare(if slot { Shape::FreeSlot } else { Shape::Line }, None, true);
    let mut picks = if slot {
        vec![[30., 14.], [56., 20.], [30., 26.], [4., 20.]]
    } else {
        vec![[30., 10.], [50., 20.], [30., 30.], [10., 20.]]
    };
    let (tool, input, construction) = match support {
        Mirror | SlotMirror => {
            picks.push([-5., 35.]);
            (CopyTool::Mirror, "", vec![[-5., 10.], [-5., 60.]])
        }
        Ring => {
            picks.push([-5., -10.]);
            (CopyTool::Ring, "2", vec![[-5., -10.]])
        }
        Row => {
            // A horizontal or vertical inference would already hold the direction.
            picks.push([-35., 30.]);
            (CopyTool::Row, "2, 50, Line", vec![[-50., 10.], [-20., 50.]])
        }
        Length => (CopyTool::Row, "2, 45, Y", vec![[50., 42.], [66., 54.]]),
        Equal => (CopyTool::Row, "2, 45, Y", vec![[80., 10.], [104., 42.]]),
        Midpoint => (CopyTool::Row, "2, 45, Y", vec![[40., 15.], [60., 45.]]),
    };
    // A free-standing point is a hole. Ring takes a curve point as its pivot.
    if support == Ring {
        w.draw(SketchTool::Circle, &[construction[0], [-2., -10.]]);
    } else if loose {
        // A drawing line tests the list of permitted followers independently
        // of the protection for construction geometry.
        w.draw(SketchTool::Line, &construction);
        let effect = w.app.s.editor.as_mut().unwrap().drawing.escape();
        w.app.drawing_effect(&mut w.cx, effect);
    } else {
        w.draw(SketchTool::Centreline, &construction);
    }
    let mut relate = |at: &[P2], cmd| {
        w.pick(at);
        w.command(SketchCommand::Constrain(cmd));
    };
    match support {
        Length => {
            relate(&[[58., 48.]], Relation::Dimension);
            relate(&[[50., 30.], [50., 42.]], Relation::Vertical);
        }
        Equal => relate(&[[30., 10.], [92., 26.]], Relation::Equal),
        Midpoint => relate(&[[50., 30.], [55., 37.5]], Relation::Midpoint),
        Mirror | SlotMirror | Row | Ring => (),
    }
    if pinned {
        for &p in &construction {
            relate(&[p], Relation::Fix);
        }
    }
    w.pick(&picks);
    w.size(input);
    w.command(SketchCommand::Copy(tool));
    let s = features::sketch(&w.app.s.doc, w.id).unwrap();
    assert_eq!(s.outlines.len(), if support == Ring { 3 } else { 2 }, "{}", w.status());
    assert_eq!(s.is_construction(5), !loose && support != Ring);
    let has = |test: fn(Constraint) -> bool| s.constraints.iter().any(|&(_, c)| test(c));
    let built = match support {
        Mirror | SlotMirror => has(|c| matches!(c, Constraint::Symmetric(..))),
        Row => matches!(
            s.sketch_pattern(1).map(|p| p.layout),
            Some(SketchPatternLayout::Row { direction: SketchRowDirection::Line(5), .. })
        ),
        Ring => matches!(s.sketch_pattern(1).map(|p| p.layout), Some(SketchPatternLayout::Ring { pivot: 5, .. })),
        Length => {
            has(|c| matches!(c, Constraint::Length(5, 20.))) && has(|c| matches!(c, Constraint::VerticalPoints(..)))
        }
        Equal => has(|c| matches!(c, Constraint::Equal(1, 5))),
        Midpoint => has(|c| matches!(c, Constraint::Midpoint(3, 5))),
    };
    assert!(built, "{name}: {:?}", s.constraints);
    assert_eq!(
        s.constraints.iter().filter(|(_, c)| matches!(c, Constraint::Fix(_))).count(),
        if pinned { construction.len() } else { 0 }
    );

    let copy = |[x, y]: P2| match support {
        Mirror | SlotMirror => [-10. - x, y],
        Ring => [-10. - x, -20. - y],
        Row => [x + 30., y + 40.],
        Length | Equal | Midpoint => [x, y + 45.],
    };
    // The auxiliary relations pin either the right end or the width.
    // Exercise the remaining freedom in those three positive controls.
    let mut expected = match (support, pinned) {
        (Length | Midpoint, true) => corners(-10., 10., 50., 30.),
        (Equal, true) => corners(30., 10., 70., 30.),
        (SlotMirror, _) => capsule(10., 70., 20., 6.),
        _ => corners(10., 10., 70., 30.),
    };
    let other = expected.iter().copied().map(copy).collect::<Vec<_>>();
    let text = match (slot, seed) {
        (true, true) => "10,14; 70,14; 76,20 ~ 70,26; 10,26; 4,20 ~ 10,14".into(),
        (true, false) => "-20,14; -80,14; -86,20 ~ -80,26; -20,26; -14,20 ~ -20,14".into(),
        (false, true) => tuple(&expected),
        (false, false) => tuple(&other),
    };
    expected.extend(construction);
    expected.extend(other);
    w.pick(&[if seed { picks[0] } else { copy(picks[0]) }]);
    w.edit(name, Corners, &text, (!pinned).then_some("The sketch cannot take that shape."), |s| {
        check_points(s, &expected)
    });
}

#[test]
fn construction_stays_where_drawn() {
    let mut cases: Cases = vec![];
    for support in [Mirror, SlotMirror, Ring, Row, Length, Equal, Midpoint] {
        for seed in [true, false] {
            for pinned in [false, true] {
                for loose in [false, true] {
                    if loose && matches!(support, Ring | Mirror | SlotMirror) {
                        continue;
                    }
                    cases.push((
                        format!(
                            "{support:?}{}-{}-{}",
                            if loose { "-line" } else { "" },
                            if seed { "seed" } else { "copy" },
                            if pinned { "fixed" } else { "free" }
                        ),
                        Box::new(move |name| exercise(name, support, seed, pinned, loose)),
                    ));
                }
            }
        }
    }
    assert_eq!(cases.len(), 44);
    group(cases);
}

// A circle can change size with every point outside the two slots still at rest.
#[test]
fn equal_radius_is_not_a_copy() {
    let mut cases: Cases = vec![];
    for seed in [true, false] {
        for pinned in [true, false] {
            cases.push((
                format!("equal-radius-{seed}-{pinned}"),
                Box::new(move |name| {
                    let mut w = Window::new();
                    w.prepare(Shape::FreeSlot, Some(CopyTool::Row), seed);
                    w.draw(SketchTool::Circle, &[[95., 20.], [101., 20.]]);
                    w.pick(&[[56., 20.], [101., 20.]]);
                    w.command(SketchCommand::Constrain(Relation::Equal));
                    if pinned {
                        w.pick(&[[101., 20.]]);
                        w.command(SketchCommand::Constrain(Relation::Dimension));
                    }
                    let s = features::sketch(&w.app.s.doc, w.id).unwrap();
                    assert!(
                        s.constraints.iter().any(|&(_, c)| matches!(c, Constraint::Equal(2, 9))),
                        "{:?}",
                        s.constraints
                    );
                    assert_eq!(s.constraints.iter().any(|&(_, c)| matches!(c, Constraint::Diameter(9, 12.))), pinned);
                    let text = match (seed, pinned) {
                        (true, false) => "10,12; 50,12; 58,20 ~ 50,28; 10,28; 2,20 ~ 10,12",
                        (false, false) => "10,57; 50,57; 58,65 ~ 50,73; 10,73; 2,65 ~ 10,57",
                        (true, true) => "10,14; 70,14; 76,20 ~ 70,26; 10,26; 4,20 ~ 10,14",
                        (false, true) => "10,59; 70,59; 76,65 ~ 70,71; 10,71; 4,65 ~ 10,59",
                    };
                    w.pick(&[[30., if seed { 14. } else { 59. }]]);
                    w.edit(name, Corners, text, (!pinned).then_some("The sketch cannot take that shape."), |s| {
                        let mut points = capsule(10., 70., 20., 6.);
                        points.extend(capsule(10., 70., 65., 6.));
                        points.push([95., 20.]);
                        check_points(s, &points);
                        let Curve::Circle { radius, .. } = s.curves[8].1 else { panic!() };
                        close(radius, 6.);
                    });
                }),
            ));
        }
    }
    group(cases);
}
