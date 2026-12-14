//! Which edge a Chamfer's failure names when the face is equally narrow beside two edges
//! (N-324, N-332). A strip's place among the picks is the pick of its own edge; else the first
//! pick whose run holds its edge; else the first pick of whose curve its edge is a piece. Of
//! strips as narrow as the narrowest to within the measure (1e-9 mm), the first place is named;
//! within the measure a wall comes before a face. Each document is built after it is saved to
//! JSON and read back, as a file is opened.
use solid_engine::{MeshEngine, Outline, P3, Plane, Segment};
use solid_model::{CombineMode, Document, ItemId, Shape, ShapeKind};

/// A plate 80 x 50 with a notch 10 x 10 in its lower side: Lines 1 and 5 are the two pieces of
/// the lower side either side of the notch, one straight line and not joined; Line 7 is the top.
const NOTCHED: [[f64; 2]; 8] =
    [[-40., -25.], [-5., -25.], [-5., -15.], [5., -15.], [5., -25.], [40., -25.], [40., 25.], [-40., 25.]];

/// The lines picked and a point on each, on the plate's end face at height `h`.
fn point(line: u32, h: f64) -> P3 {
    match line {
        5 => [20., -25., h],
        7 => [0., 25., h],
        1 => [-20., -25., h],
        _ => unreachable!(),
    }
}

/// The notched plate extruded `h`, with a hole of radius 4 standing `gaps` (mm, beside Lines 5,
/// 7 and 1) from each of the three lines, if any.
fn plate(h: f64, gaps: Option<[f64; 3]>) -> (Document, ItemId) {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    d.sketch_add(s, Outline::Path {
        start: NOTCHED[0],
        segments: NOTCHED[1..].iter().map(|&to| Segment::Line { to }).collect(),
    })
    .unwrap();
    if let Some([g5, g7, g1]) = gaps {
        for center in [[20., -21. + g5], [0., 21. - g7], [-20., -21. + g1]] {
            d.sketch_add(s, Outline::Circle { center, radius: 4. }).unwrap();
        }
    }
    let id = d.extrude(s, h).unwrap();
    (d, id)
}

/// A Chamfer of `size` on `id` at the points, its picks named as the Edges panel names them;
/// the document saved to JSON, read back, and the Chamfer's failure as its row says it.
fn chamfered(mut d: Document, id: ItemId, size: f64, points: Vec<P3>) -> String {
    let history = d.build_history(id, &mut MeshEngine::new(), &|| false).unwrap();
    let stock = history.rows[&id].mesh.as_ref().unwrap();
    assert!(stock.exact, "the stock is exact");
    let names = points
        .iter()
        .map(|&p| stock.edge_name(stock.edge_at(p).unwrap_or_else(|| panic!("no edge at {p:?}")) as usize))
        .collect();
    let f = d.chamfer(id, size, points).unwrap();
    d.set_pick_names(f, names);
    let reopened = Document::from_json(&d.to_json()).unwrap();
    let history = reopened.build_history(f, &mut MeshEngine::new(), &|| false).unwrap();
    history.rows[&f].reason().unwrap_or("built").to_owned()
}

/// Review BD's part: a 7 mm Chamfer on Lines 5, 7 and 1 of the notched plate, 15 thick, with
/// two of the three equally narrow (5 mm) and the third 6 mm. Every order of the three picks,
/// for each of the three pairs that can tie: the tied line picked first is named. Across the
/// notch Lines 5 and 1 are one curve; neither takes the other's place.
#[test]
fn of_two_equally_narrow_picked_lines_the_one_picked_first_is_named() {
    let ties: [([f64; 3], [u32; 2]); 3] = [([6., 5., 5.], [7, 1]), ([5., 5., 6.], [5, 7]), ([5., 6., 5.], [5, 1])];
    let orders: [[u32; 3]; 6] = [[5, 7, 1], [5, 1, 7], [7, 5, 1], [7, 1, 5], [1, 5, 7], [1, 7, 5]];
    let mut wrong = Vec::new();
    for (gaps, tied) in ties {
        for order in orders {
            let first = *order.iter().find(|n| tied.contains(n)).unwrap();
            let (d, id) = plate(15., Some(gaps));
            let said = chamfered(d, id, 7., order.iter().map(|&n| point(n, 15.)).collect());
            let expect = format!(
                "The face of Extrude 1 is 5 mm wide beside this edge, Extrude 1 edge (Line {first} / end). A 7 mm chamfer needs 7 mm."
            );
            if said != expect {
                wrong.push(format!("gaps {gaps:?}, picks {order:?}: {said:?}, not {expect:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} of 18:\n{}", wrong.len(), wrong.join("\n"));
}

/// Lines 5 and 1 alone, on the notched plate 2 thick, a 3 mm Chamfer: the flat side below each
/// is 2 mm wide. The first pick is named, in either order.
#[test]
fn of_two_pieces_of_one_line_the_one_picked_first_is_named() {
    let mut wrong = Vec::new();
    for order in [[5, 1], [1, 5]] {
        let (d, id) = plate(2., None);
        let said = chamfered(d, id, 3., order.iter().map(|&n| point(n, 2.)).collect());
        let expect = format!(
            "The face of Extrude 1 is 2 mm wide beside this edge, Extrude 1 edge (Line {} / end). A 3 mm chamfer needs 3 mm.",
            order[0]
        );
        if said != expect {
            wrong.push(format!("picks {order:?}: {said:?}, not {expect:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// An annulus (radii 10 and 8) of height `h`, every edge chamfered 1.5 mm: the face across the
/// top is 2 mm wide and the walls are `h` high. Within the measure a wall comes before a face
/// (N-332): at 2 and at 2 + 5e-10 the wall is named; at 2 + 2e-9 the face is the narrower by more
/// than the measure, and is named.
#[test]
fn within_the_measure_a_wall_comes_before_a_face() {
    const WALL: &str = "The wall of Extrude 1 is 2 mm high beside this edge, Extrude 1 edge (start / Circle 1). Two 1.5 mm chamfers need 3 mm.";
    const FACE: &str = "The face of Extrude 1 is 2 mm wide beside this edge, Extrude 1 edge (start / Circle 1). Two 1.5 mm chamfers need 3 mm.";
    let mut wrong = Vec::new();
    for (h, expect) in [
        (2., WALL),
        (2. + 5e-10, WALL),
        (2. + 2e-9, FACE),
    ] {
        let mut d = Document::new();
        let s = d.add_sketch(Plane::Xy);
        for radius in [10., 8.] {
            d.sketch_add(s, Outline::Circle { center: [0., 0.], radius }).unwrap();
        }
        let id = d.extrude(s, h).unwrap();
        let said = chamfered(d, id, 1.5, vec![]);
        if said != expect {
            wrong.push(format!("height {h:.12}: {said:?}, not {expect:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A plate 80 x 50 whose four corners are rounded 10 mm, so that its top (z = 15, "end") and its
/// bottom (z = 0, "start") are each one tangent run of eight edges: Line 1 is the lower side,
/// Line 3 the upper. A hole of radius 4 through it at each of `holes`.
fn rounded(holes: &[[f64; 2]]) -> (Document, ItemId) {
    let mut d = Document::new();
    let s = d.add_sketch(Plane::Xy);
    d.sketch_add(s, Outline::Path {
        start: [-40., -25.],
        segments: [[40., -25.], [40., 25.], [-40., 25.]].map(|to| Segment::Line { to }).to_vec(),
    })
    .unwrap();
    d.sketch_fillet_corners(s, &[1, 2, 3, 4], 10.).unwrap();
    for &center in holes {
        d.sketch_add(s, Outline::Circle { center, radius: 4. }).unwrap();
    }
    let id = d.extrude(s, 15.).unwrap();
    (d, id)
}

/// Clause (a) (review BD's second read): Line 1 on top (6 mm beside it), Line 3 below and Line 3
/// on top (5 mm beside each), a 7 mm Chamfer. Line 3 on top is on the run of the first pick, but
/// it was picked itself: its place is its own pick's, and of the two tied the one picked first
/// is named, in either order.
#[test]
fn an_edge_picked_on_another_picks_run_keeps_its_own_place() {
    let below = "The face of Extrude 1 is 5 mm wide beside this edge, Extrude 1 edge (start / Line 3). A 7 mm chamfer needs 7 mm.";
    let top = "The face of Extrude 1 is 5 mm wide beside this edge, Extrude 1 edge (Line 3 / end). A 7 mm chamfer needs 7 mm.";
    let mut wrong = Vec::new();
    for (points, expect) in [
        (vec![[0., -25., 15.], [0., 25., 0.], [0., 25., 15.]], below),
        (vec![[0., -25., 15.], [0., 25., 15.], [0., 25., 0.]], top),
    ] {
        let (d, id) = rounded(&[[0., -15.], [0., 16.]]);
        let said = chamfered(d, id, 7., points.clone());
        if said != expect {
            wrong.push(format!("picks {points:?}: {said:?}, not {expect:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Clause (b): Line 1 picked on top and on the bottom, Line 3 not picked, 5 mm beside it above
/// and below; nothing else short. Line 3 on top is on the first pick's run and Line 3 below on
/// the second's: the one on the run of the pick made first is named, in either order.
#[test]
fn of_two_edges_run_on_to_the_one_on_the_first_picks_run_is_named() {
    let words = |side: &str| format!(
        "The face of Extrude 1 is 5 mm wide beside Extrude 1 edge ({side}), which this chamfer runs on to from the edge picked. A 7 mm chamfer needs 7 mm."
    );
    let mut wrong = Vec::new();
    for (points, expect) in [
        (vec![[0., -25., 15.], [0., -25., 0.]], words("Line 3 / end")),
        (vec![[0., -25., 0.], [0., -25., 15.]], words("start / Line 3")),
    ] {
        let (d, id) = rounded(&[[0., 16.]]);
        let said = chamfered(d, id, 7., points.clone());
        if said != expect {
            wrong.push(format!("picks {points:?}: {said:?}, not {expect:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Clause (b) on pieces (review BD's second read): the rounded plate with a slot 10 mm wide cut
/// through its lower side, so that Line 1 is two pieces on top and two below; a hole 6 mm from
/// the left pieces and one 5 mm from the right. A 7 mm Chamfer on the left piece on top and the
/// right piece below. The right piece on top is on the first pick's run (and a piece of its
/// curve): it takes that pick's place, and beats the right piece below when that is picked
/// second; picked first, the right piece below is named. (The two pieces on top read alike in
/// words; the width tells them apart.)
#[test]
fn a_piece_on_a_picks_run_takes_that_picks_place() {
    let top = "The face of Extrude 1 is 5 mm wide beside this edge, Extrude 1 edge (Line 1 / end). A 7 mm chamfer needs 7 mm.";
    let below = "The face of Extrude 1 is 5 mm wide beside this edge, Extrude 1 edge (start / Line 1). A 7 mm chamfer needs 7 mm.";
    let mut wrong = Vec::new();
    for (points, expect) in [
        (vec![[-20., -25., 15.], [20., -25., 0.]], top),
        (vec![[20., -25., 0.], [-20., -25., 15.]], below),
    ] {
        let (mut d, plate) = rounded(&[[-20., -15.], [20., -16.]]);
        let slot = d.add(ShapeKind::Box);
        d.set_shape(slot, Shape::Box { width: 10., height: 20., depth: 20. });
        d.set_position(slot, [0., -25., 7.5]);
        let id = d.combine(CombineMode::Cut, &[plate, slot]).unwrap();
        let said = chamfered(d, id, 7., points.clone());
        if said != expect {
            wrong.push(format!("picks {points:?}: {said:?}, not {expect:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
