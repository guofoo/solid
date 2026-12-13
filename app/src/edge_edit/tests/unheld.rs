//! refgone2 round 5 (N-238): a sketch's lines found as one edge are one record (A1); and two
//! different edges whose words are the same are said once, with how many more (A2), which
//! round 6 rules per sentence (N-254).
use super::*;

/// The block of review AL's kinds of end (100 x 40 x 20, less Extrude 2's circles of radius 5
/// at `circles`, as Cut 1), with Sketch 3 on its top face holding, as construction lines, the
/// pieces of the top front edge (y -20) or the top back edge (y 20) whose middles are at
/// `lines`, [x, y], and a circle of radius 2
/// at the face's middle cut through the block (Cut 2, a body built on Sketch 3). Returns Cut 1,
/// Sketch 2, Sketch 3 and Cut 2.
fn lines_block(app: &mut App, circles: &[[f64; 2]], lines: &[[f64; 2]], later: bool) -> (ItemId, ItemId, ItemId, ItemId) {
    use solid_model::CombineMode;
    let d = &mut app.s.doc;
    let s1 = d.add_sketch(solid_engine::Plane::Xy);
    d.sketch_add(s1, solid_engine::Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
    let e1 = d.extrude(s1, 20.).unwrap();
    let s2 = d.add_sketch(solid_engine::Plane::Xy);
    for &center in circles { d.sketch_add(s2, solid_engine::Outline::Circle { center, radius: 5. }).unwrap(); }
    let e2 = d.extrude(s2, 40.).unwrap();
    let cut = d.combine(CombineMode::Cut, &[e1, e2]).unwrap();
    let mesh = exact_input(app, cut);
    let top = mesh.face_at([0., 0., 20.], [0., 0., 1.]).unwrap() as usize;
    let (name, grid, plane) = mesh.sketch_support(top).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let edges = mesh.project_edges(&name, frame).unwrap();
    let top_edge = |y: f64| mesh.edge_name(mesh.edge_at([-48., y, 20.]).unwrap() as usize).unwrap();
    let (h, v, _) = frame.axes();
    let middle_x = |e: &solid_engine::ProjectedEdge| match e.curve {
        Some(solid_engine::ProjectedCurve::Line { a, b }) => frame.position[0] + (a[0] + b[0]) / 2. * h[0] + (a[1] + b[1]) / 2. * v[0],
        _ => f64::NAN,
    };
    let sources: Vec<_> = lines.iter().map(|&[x, y]| {
        let along = top_edge(y);
        edges.iter().find(|e| e.unique && e.name.faces == along.faces && (middle_x(e) - x).abs() < 0.5)
            .unwrap_or_else(|| panic!("no piece of the top edge at y = {y} with its middle at x = {x}")).clone()
    }).collect();
    let d = &mut app.s.doc;
    let sk = d.add_sketch(plane);
    d.attach_sketch(sk, cut, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    d.sketch_add(sk, solid_engine::Outline::Circle { center: [0., 0.], radius: 2. }).unwrap();
    d.convert_edges(sk, &sources, true).unwrap();
    let (cut2, _) = d.extrude_on_body(CombineMode::Cut, cut, sk, -20.).unwrap();
    if !later { return (cut, s2, sk, cut2); }
    // A later sketch on Cut 2's top face, with a circle of radius 2 at (-30, 10) cut 5 deep
    // (Cut 3): Cut 2 is then both Cut 3's stock and Sketch 4's support, and Sketch 3 is
    // projected twice in one build of Cut 3.
    let mesh = exact_input(app, cut2);
    let top = mesh.face_at([-30., 10., 20.], [0., 0., 1.]).unwrap() as usize;
    let (name, grid, plane) = mesh.sketch_support(top).unwrap();
    let frame = mesh.resolve_sketch_plane(&name, &grid, plane).unwrap();
    let (h, v, _) = frame.axes();
    let at = [-30. - frame.position[0], 10. - frame.position[1], 20. - frame.position[2]];
    let local = [at[0] * h[0] + at[1] * h[1] + at[2] * h[2], at[0] * v[0] + at[1] * v[1] + at[2] * v[2]];
    let d = &mut app.s.doc;
    let s4 = d.add_sketch(plane);
    d.attach_sketch(s4, cut2, name, grid, plane, (frame.position, frame.rotation)).unwrap();
    d.sketch_add(s4, solid_engine::Outline::Circle { center: local, radius: 2. }).unwrap();
    let (cut3, _) = d.extrude_on_body(CombineMode::Cut, cut2, s4, -5.).unwrap();
    (cut, s2, sk, cut3)
}

/// What happened to the ends of the lines' pieces: the circles they end at moved inside the
/// block (ends elsewhere), deleted (their face gone), or the left deleted and the right moved.
#[derive(Clone, Copy, Debug, PartialEq)]
enum End { Elsewhere, Gone, Both }

/// A sketch's lines found as one edge say each sentence once, in each of the three places: the
/// row's notice, its panel, and the status when the row is selected (refgone2 round 5, A1;
/// review AL's fourth read, finding 3, `sk-same`, `sk-gone`, `sk-three`). Generated from the
/// lists: lines on the edge (1, 2, 3); what happened to their ends (ends elsewhere, its face
/// gone, both); the three places. The top front edge is in three pieces between the circles at
/// x -20 and 20 (left, -50 to -25; middle, -15 to 15; right, 25 to 50); a third circle at
/// (0, 12) lies wholly inside. One line is the right piece (ends elsewhere), the left (gone) or
/// the middle (both: a piece between two circles is found only where one end still says which
/// piece it was, N-151); two are the outer pieces; three are all of them. The circles the lines
/// end at are moved to y 0, inside the block, or deleted, or the left deleted and the right
/// moved. Before the repair each record carried no edge, and two or three lines said their
/// sentence two or three times. The volume by hand: 80000, less 80 pi for Cut 2's circle, 500
/// pi for each circle wholly inside, 250 pi for each half on the front line.
#[test]
fn a_sketchs_lines_found_as_one_edge_say_each_sentence_once_in_every_place() {
    let (left, right, inside) = ([-20., -20.], [20., -20.], [0., 12.]);
    let subject = "The edge Extrude 1 edge (Line 1 / end)";
    let door = ". Edit Sketch, click its line, press Replace Reference and click the same edge to keep it as it is now";
    let mut faults = vec![];
    let mut cells = 0;
    for n in [1, 2, 3] {
        for end in [End::Elsewhere, End::Gone, End::Both] {
            let lines: Vec<f64> = match (n, end) {
                (1, End::Elsewhere) => vec![37.5],
                (1, End::Gone) => vec![-37.5],
                (1, End::Both) => vec![0.],
                (2, _) => vec![-37.5, 37.5],
                _ => vec![-37.5, 0., 37.5],
            };
            // The circles the lines end at: the left by the left or middle piece, the right by
            // the middle or right piece.
            let at_left = lines.iter().any(|&x| x < 20.);
            let at_right = lines.iter().any(|&x| x > -20.);
            let (mut moved, mut deleted) = (vec![], vec![]);
            for (touched, circle, name) in [(at_left, left, 1), (at_right, right, 2)] {
                if !touched { continue; }
                match (end, name) {
                    (End::Elsewhere, _) | (End::Both, 2) => moved.push((circle, name)),
                    _ => deleted.push(circle),
                }
            }
            // The right piece alone, its circle moved: the left circle is deleted too, as in
            // the Fillet's table, or the piece would grow to Circle 1's wall and be refused.
            if (n, end) == (1, End::Elsewhere) { deleted.push(left); }
            // The edge found runs between what still stands on the front line.
            let stands = |c: [f64; 2]| !moved.iter().any(|m| m.0 == c) && !deleted.contains(&c);
            let from = if stands(left) && lines.iter().all(|&x| x > -20.) { -15. } else { -50. };
            let to = if stands(right) && lines.iter().all(|&x| x < 20.) { 15. } else { 50. };
            let len = to - from;
            let mut sentences = vec![];
            if !moved.is_empty() {
                let at: Vec<String> = moved.iter().map(|m| format!("the side of Extrude 2 along Circle {}", m.1)).collect();
                sentences.push(format!("{subject} no longer ends at {} where it was picked; the edge is {len} mm now", at.join(" and ")));
            }
            if deleted.iter().any(|&c| (c == left && at_left) || (c == right && at_right)) {
                sentences.push(format!("{subject} ended at the side of Extrude 2 along a curve no longer in its sketch where it was picked, and that face is gone; the edge is {len} mm now"));
            }
            let cell = format!("{n} line{} on the edge, {end:?}", if n == 1 { "" } else { "s" });
            let half = [left, right].iter().filter(|&&c| stands(c)).count() as f64;
            let whole = 1. + moved.len() as f64;
            let by_hand = 80000. - 80. * PI - whole * 500. * PI - half * 250. * PI;
            sketch_cell(&cell, &[left, right, inside], &lines, &moved.iter().map(|m| m.0).collect::<Vec<_>>(), &deleted,
                &format!("{}{door}", sentences.join(". ")), by_hand, &mut faults);
            cells += 1;
        }
    }
    // Review AL's `sk-same`: one opening on the front line, both its pieces as lines, the
    // opening moved inside: the same sentence of each line, said once.
    let sentence = format!("{subject} no longer ends at the side of Extrude 2 along Circle 1 where it was picked; the edge is 100 mm now");
    sketch_cell("sk-same", &[right, inside], &[-17.5, 37.5], &[right], &[], &format!("{sentence}{door}"),
        80000. - 80. * PI - 1000. * PI, &mut faults);
    // One build projects Sketch 3 twice where a later sketch stands on Cut 2 (Cut 2 is Cut
    // 3's stock and Sketch 4's support): the same edges, so each sentence is still said once.
    // (Records added again from the second projection carry the same edges and merge.)
    let both = format!("{subject} no longer ends at the side of Extrude 2 along Circle 2 where it was picked; the edge is 100 mm now. \
        {subject} ended at the side of Extrude 2 along a curve no longer in its sketch where it was picked, and that face is gone; the edge is 100 mm now");
    sketch_cell_on("three lines, both, under a later sketch", &[left, right, inside], &[[-37.5, -20.], [0., -20.], [37.5, -20.]], &[right], &[left],
        &format!("{both}{door}"), 80000. - 80. * PI - 1000. * PI - 20. * PI, true, &mut faults);
    assert_eq!(cells, 9);
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// One cell: the part made and changed, then the sketch's words in its row's notice, its panel
/// and the status on selecting it, each whole against `said`.
#[allow(clippy::too_many_arguments)]
fn sketch_cell(cell: &str, circles: &[[f64; 2]], lines: &[f64], moved: &[[f64; 2]], deleted: &[[f64; 2]], said: &str, by_hand: f64,
    faults: &mut Vec<String>) {
    sketch_cell_on(cell, circles, &lines.iter().map(|&x| [x, -20.]).collect::<Vec<_>>(), moved, deleted, said, by_hand, false, faults);
}

/// [`sketch_cell`], with a later sketch on Cut 2 cut into it where `later`; then the body
/// built and judged is Cut 3's.
#[allow(clippy::too_many_arguments)]
fn sketch_cell_on(cell: &str, circles: &[[f64; 2]], lines: &[[f64; 2]], moved: &[[f64; 2]], deleted: &[[f64; 2]], said: &str, by_hand: f64,
    later: bool, faults: &mut Vec<String>) {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (cut, s2, sk, cut2) = lines_block(&mut app, circles, lines, later);
    for &from in moved { let (_, centre) = circle_of(&app.s.doc, s2, from); app.s.doc.sketch_move_point(s2, centre, [from[0], 0.]).unwrap(); }
    for &at in deleted { let (id, _) = circle_of(&app.s.doc, s2, at); app.s.doc.sketch_remove_curve(s2, id).unwrap(); }
    exact_input(&mut app, cut);
    let part = match MeshEngine::new().build(&app.s.doc.tagged_solid_of(cut2).unwrap()) {
        Ok(part) => part,
        Err(e) => { faults.push(format!("{cell}: Cut 2 fails: {}", e.message)); return; }
    };
    if (part.volume - by_hand).abs() > 1e-3 { faults.push(format!("{cell}: {}, by hand {by_hand}", part.volume)); }
    app.s.accept_body(cut2, Ok(part));
    let notice = app.s.change_notice(sk).unwrap_or_default();
    if notice != said { faults.push(format!("{cell}: the row's notice says {notice:?}, not {said:?}")); }
    said_once(cell, "the row's notice", &notice, faults);
    let panel = app.s.combination_notice(sk).unwrap_or_default();
    if panel != said { faults.push(format!("{cell}: the panel says {panel:?}")); }
    said_once(cell, "the panel", &panel, faults);
    // The application's own guard against a repeated sentence (`tests::status`) panics on the
    // selection's status: taken as this cell's fault, so the table says every cell.
    let picked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        app.command(&mut cx, Command::Pick(Some(sk), false));
        status(&app, &cx)
    }));
    match picked {
        Ok(selected) => {
            if selected.matches(said).count() != 1 { faults.push(format!("{cell}: selected, the status says {selected:?}")); }
            said_once(cell, "the selection's status", &selected, faults);
        }
        Err(e) => faults.push(format!("{cell}: selected, the status repeats a sentence: {:?}",
            e.downcast_ref::<String>().map(String::as_str).unwrap_or("(no message)").chars().take(160).collect::<String>())),
    }
    eprintln!("{cell}: {notice:?}");
}

/// Two different edges that read alike (refgone2 round 5, A2; review AL's fourth read,
/// `outer.solid`, `outer-c.solid`; ruled N-238, then N-254): three half openings of radius 5
/// on the top front edge, the outer pieces finished at 1 mm, the outer circles deleted. Two
/// edges of 45 mm, each ending where its deleted circle was: two records, the counts by edge
/// ("2 edges, 2 whose end face is gone"), and their one sentence said once with the number
/// inside it ("... and 1 more edge that reads the same ended at ... where they were picked ...;
/// each is rounded ..."), in the row's notice, its panel and Edges. Beside it the middle circle
/// at x 5: two edges of 50 and 40 mm, two sentences, each once, nothing counted together.
/// By hand (review AL): 80000 - 250 pi, less 90 mm of 1 - pi / 4 (round) or 1 / 2 (bevel) a
/// mm, less what the middle opening's wall adds to the finish where it ends there, 0.003661
/// (round) or 0.016734 (bevel): 79195.284 and 79169.585 mm3, the same for 50 + 40 mm.
#[test]
fn two_edges_that_read_alike_are_said_once_with_how_many_more() {
    let mut faults = vec![];
    for round in [true, false] {
        let done = if round { "rounded" } else { "bevelled" };
        let by_hand = if round { 79195.284 } else { 79169.585 };
        for (cell, middle, sentences) in [
            ("alike", 0., vec![gone_of(1, done, 45, 2)]),
            ("different lengths", 5., vec![gone_of(1, done, 50, 1), gone_of(1, done, 40, 1)]),
        ] {
            let cell = format!("{}, {cell}", if round { "Fillet" } else { "Chamfer" });
            edges_cell(&cell, &[[-30., -20.], [middle, -20.], [30., -20.]], &[[-45., -20., 20.], [45., -20., 20.]], round,
                &[[-30., -20.], [30., -20.]], &[], &sentences, "2 edges, 2 whose end face is gone", 2, by_hand, 1e-3, &mut faults);
        }
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// The sentence of `edges` edges of the top edge on Line `line` of Extrude 1 that ended at a
/// deleted circle's wall: of one, "... ended at ... where it was picked, and that face is gone;
/// it is rounded from end to end, 45 mm now"; of more, the number inside it (N-254). `done`:
/// "rounded", "bevelled", or "" for a sketch's line ("the edge is 45 mm now").
fn gone_of(line: u32, done: &str, len: u32, edges: usize) -> String {
    let subject = format!("The edge Extrude 1 edge (Line {line} / end)");
    let (who, they, each) = match edges {
        1 => (subject, "it was", "it is"),
        2 => (format!("{subject} and 1 more edge that reads the same"), "they were", "each is"),
        n => (format!("{subject} and {} more edges that read the same", n - 1), "they were", "each is"),
    };
    let done = match done {
        "" if edges == 1 => format!("the edge is {len} mm now"),
        "" => format!("each edge is {len} mm now"),
        done => format!("{each} {done} from end to end, {len} mm now"),
    };
    format!("{who} ended at the side of Extrude 2 along a curve no longer in its sketch where {they} picked, and that face is gone; {done}")
}

/// Review AL's fifth read, kind 2 (N-254: what is said once is the sentence, not the edge),
/// the reviewer's four parts made by the test from ordinary names:
/// - `groups`, `groups-c`: three half openings of radius 5 on each long top edge (x -30, 0,
///   30), the two outer pieces of each finished at 1 mm, the four outer circles deleted: four
///   edges of 45 mm, two groups that read alike, one on Line 1 and one on Line 3. Before, the
///   notice said "The same is true of 1 more edge that reads the same" twice. Each group's
///   sentence once, with its number. By hand 80000 - 500 pi, less 180 mm of 1 - pi / 4 or 1 / 2
///   a mm, less the middle walls' 4 x 0.0018305 or 4 x 0.008367: 78390.568, 78339.170.
/// - `groups-sk`: the same edges as construction lines of Sketch 3 on the top face, the same
///   circles deleted: each group's sentence once. By hand 80000 - 80 pi - 500 pi: 78177.876.
/// - `partial`: two edges that read alike, one with one sentence and one with two, the first
///   of them shared. Before, that sentence was said twice. It is said once, of 2 edges, then
///   the second edge's other sentence: "2 edges, 1 ending elsewhere, 1 whose end face is
///   gone". No document with the names the window gives holds this: an edge found with an end
///   elsewhere is found only where it is the one edge between its two faces (`edge_match`,
///   N-151), so an edge that reads alike lies between faces of another row, and the window
///   gives no two rows one name. The cell is the reviewer's: two plates 100 x 40 x 20 at y 0
///   and 60, both renamed "Plate" through the model (which the window refuses), joined by a
///   4 x 60 x 4 bar at (30, 30, 8), cut by circles of radius 5 at (0, -20), (0, 40), (20, 40)
///   and one at (0, 0) wholly inside; the left pieces of both front top edges finished, and
///   the piece of the second right of (20, 40); then the circles at (0, -20) and (0, 40)
///   deleted and the one at (20, 40) moved to (20, 60), inside. Two edges of 100 mm. By hand
///   2 x 80000 + 320 - 1000 pi, less 200 mm of 1 - pi / 4 or 1 / 2 a mm (review AL:
///   157078.407 for the bevel).
#[test]
fn two_groups_and_a_shared_sentence_say_each_sentence_once() {
    let mut faults = vec![];
    let six = [[-30., -20.], [0., -20.], [30., -20.], [-30., 20.], [0., 20.], [30., 20.]];
    let outer = [[-30., -20.], [30., -20.], [-30., 20.], [30., 20.]];
    for round in [true, false] {
        let (done, per_mm, wall) = if round { ("rounded", 1. - PI / 4., 0.0018305) } else { ("bevelled", 0.5, 0.008367) };
        let row = if round { "Fillet" } else { "Chamfer" };
        edges_cell(&format!("{row}, groups"), &six, &[[-45., -20., 20.], [45., -20., 20.], [-45., 20., 20.], [45., 20., 20.]], round,
            &outer, &[], &[gone_of(1, done, 45, 2), gone_of(3, done, 45, 2)], "4 edges, 4 whose end face is gone", 4,
            80000. - 500. * PI - 180. * per_mm - 4. * wall, 1e-3, &mut faults);
        partial_cell(&format!("{row}, partial"), round, done, 160320. - 1000. * PI - 200. * per_mm, &mut faults);
    }
    let door = ". Edit Sketch, click its line, press Replace Reference and click the same edge to keep it as it is now";
    sketch_cell_on("groups-sk", &six, &[[-42.5, -20.], [42.5, -20.], [-42.5, 20.], [42.5, 20.]], &[], &outer,
        &format!("{}. {}{door}", gone_of(1, "", 45, 2), gone_of(3, "", 45, 2)), 80000. - 80. * PI - 500. * PI, false, &mut faults);
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// The reviewer's `partial` ([`two_groups_and_a_shared_sentence_say_each_sentence_once`]).
fn partial_cell(cell: &str, round: bool, done: &str, by_hand: f64, faults: &mut Vec<String>) {
    use solid_model::{CombineMode, Shape, ShapeKind};
    let (cx, mut app) = widget_tree_without_a_window();
    let d = &mut app.s.doc;
    let mut plates = vec![];
    for y in [0., 60.] {
        let s = d.add_sketch(solid_engine::Plane::Xy);
        d.sketch_add(s, solid_engine::Outline::Rect { center: [0., y], size: [100., 40.] }).unwrap();
        let plate = d.extrude(s, 20.).unwrap();
        d.rename(plate, "Plate");
        plates.push(plate);
    }
    let bar = d.add(ShapeKind::Box);
    d.set_shape(bar, Shape::Box { width: 4., height: 60., depth: 4. });
    d.set_position(bar, [30., 30., 8.]);
    let mut root = bar;
    for plate in plates { root = d.combine(CombineMode::Union, &[root, plate]).unwrap(); }
    let sk = d.add_sketch(solid_engine::Plane::Xy);
    for center in [[0., -20.], [0., 40.], [20., 40.], [0., 0.]] { d.sketch_add(sk, solid_engine::Outline::Circle { center, radius: 5. }).unwrap(); }
    let tool = d.extrude(sk, 40.).unwrap();
    let tool_name = d.item(tool).unwrap().name.clone();
    let cut = d.combine(CombineMode::Cut, &[root, tool]).unwrap();
    let picks = vec![[-30., -20., 20.], [-30., 40., 20.], [35., 40., 20.]];
    let mesh = exact_input(&mut app, cut);
    let names: Vec<_> = picks.iter().map(|&p| mesh.edge_name(mesh.edge_at(p).unwrap() as usize)).collect();
    let f = if round { app.s.doc.fillet(cut, 1., picks) } else { app.s.doc.chamfer(cut, 1., picks) }.unwrap();
    app.s.doc.set_pick_names(f, names);
    let (deleted, moved) = (circle_of(&app.s.doc, sk, [0., -20.]).0, circle_of(&app.s.doc, sk, [0., 40.]).0);
    let (third, centre) = circle_of(&app.s.doc, sk, [20., 40.]);
    app.s.doc.sketch_move_point(sk, centre, [20., 60.]).unwrap();
    for id in [deleted, moved] { app.s.doc.sketch_remove_curve(sk, id).unwrap(); }
    let subject = "The edge Plate edge (Line 1 / end)";
    let sentences = [
        format!("{subject} and 1 more edge that reads the same ended at the side of {tool_name} along a curve no longer in its sketch where they were picked, and that face is gone; each is {done} from end to end, 100 mm now"),
        format!("{subject} no longer ends at the side of {tool_name} along Circle {third} where it was picked; it is {done} from end to end, 100 mm"),
    ];
    edges_cell_on(cell, cx, app, cut, f, &sentences, "2 edges, 1 ending elsewhere, 1 whose end face is gone", 2, by_hand, 1e-3, faults);
}

/// A saved pick's stored text, said in every place from two facts (review AL's fifth read,
/// kind 3; N-254): its visible text (trimmed, a stored mark "(owner removed)" taken off its
/// end) and whether an owner is removed (from the document). Generated from two lists, for a
/// Fillet and a Chamfer:
/// - stored texts: empty; spaces; a tab; the mark; a space and the mark; words; words and the
///   mark; words, the mark and a space; words beginning "the edge" and "The edge"; words with
///   a quotation mark inside; and (N-259: a text names something only with a letter or a
///   digit) U+200B alone, U+200B before the mark, punctuation alone, a no-break space; and
///   (N-267: the mark wherever it stands) the mark with U+200B after it, alone, twice and
///   after words, the mark in the middle of words, the mark twice after words; and (N-275: the
///   mark taken out and nothing else changed, spaces closed up) a minus sign, a unit, a degree
///   sign, a diameter and a plus-minus sign on each side of the mark;
/// - places: the failure on open, the panel (the failure with its repair), the selection's
///   status, Edges, the notice, Take Away Lost's receipt.
///
/// The document is the reviewer's old file `old-after.solid` (a 1 mm Chamfer on the rim of a
/// Hole that was released, the Hole's id recorded nowhere, written before removed owners were
/// recorded), or the same with a 1 mm Fillet on that rim in the Chamfer's place; the pick's
/// stored text set through the model, the file written by the test and opened. Each row fails
/// and passes the block on (128000 mm3). Each place, whole: its subject is the visible text,
/// every visible character of it, or "the edge saved with no description", with the mark once
/// in each sentence; and no sentence twice. The notice is said of a stored
/// edge found with an end elsewhere, which no file with such a pick can give (the edge is found
/// only on its two faces, and their owners then give its words now): it is the model's one
/// function on the opened file's pick, with an end at the block's top no longer at it. Before,
/// spaces left no subject ("Chamfer 1:      (owner removed) is gone.") and the mark alone was
/// said twice ("(owner removed) (owner removed)").
#[test]
fn a_picks_stored_text_is_said_with_a_subject_and_the_mark_once_in_every_place() {
    let fixture = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../crates/model/tests/refgone/old-after.solid");
    let texts: [(&str, Option<&str>); 26] = [
        ("", None), ("     ", None), ("\t", None), ("(owner removed)", None), (" (owner removed)", None),
        ("Box 1 rim", Some("Box 1 rim")), ("Box 1 rim (owner removed)", Some("Box 1 rim")), ("Box 1 rim (owner removed) ", Some("Box 1 rim")),
        ("the edge between the top of Box 1 and the wall of Hole 1", Some("the edge between the top of Box 1 and the wall of Hole 1")),
        ("The edge of Hole 1", Some("The edge of Hole 1")), ("the \"rim\" of Hole 1", Some("the \"rim\" of Hole 1")),
        // N-259: a text with no letter or digit names nothing.
        ("\u{200B}", None), ("\u{200B} (owner removed)", None), ("-.;\"", None), ("\u{A0}", None),
        // N-267: the mark wherever it stands, every time: after it a zero-width space (review
        // AL's seventh read, `aftermark`, `insidemark`, `realmark`), in the middle, twice.
        ("(owner removed)\u{200B}", None), ("(owner removed)\u{200B}(owner removed)", None),
        ("Old wall (owner removed)\u{200B}", Some("Old wall")), ("Box 1 (owner removed) rim", Some("Box 1 rim")),
        ("Box 1 rim (owner removed) (owner removed)", Some("Box 1 rim")),
        // N-275 (review AL's eighth read, finding 3): the mark taken out and nothing else, so a
        // sign, a unit or a symbol on either side of it stays.
        ("\u{2212} (owner removed) 12 mm", Some("\u{2212} 12 mm")), ("12 mm (owner removed) \u{2212}", Some("12 mm \u{2212}")),
        ("45 (owner removed) \u{B0}", Some("45 \u{B0}")), ("\u{B0} (owner removed) 45", Some("\u{B0} 45")),
        ("\u{D8}10 (owner removed) \u{B1}", Some("\u{D8}10 \u{B1}")), ("\u{B1} (owner removed) \u{D8}10", Some("\u{B1} \u{D8}10")),
    ];
    let place = crate::tests::temp_place::TempPlace::new("stored-text");
    let mut faults = vec![];
    let mut cells = 0;
    for round in [true, false] {
        for (k, &(text, visible)) in texts.iter().enumerate() {
            let cell = format!("{}, {text:?}", if round { "Fillet" } else { "Chamfer" });
            let mut d = solid_model::Document::open(&fixture).unwrap();
            let c = d.items().iter().find(|i| i.name == "Chamfer 1").unwrap().id;
            let edges = d.finish_edges(c).unwrap();
            let mut name = d.item(c).unwrap().pick_names[0].clone().unwrap();
            name.description = text.into();
            let f = if round {
                d.delete_rows(&[c], &std::collections::HashSet::new()).unwrap();
                d.fillet(edges.input, 1., edges.points.clone()).unwrap()
            } else { c };
            d.set_pick_names(f, vec![Some(name)]);
            let path = place.join(&format!("{}-{k}.solid", if round { "fillet" } else { "chamfer" }));
            d.save(&path).unwrap();
            let (mut cx, mut app) = widget_tree_without_a_window();
            app.s.doc = solid_model::Document::open(&path).unwrap();
            let row = app.s.doc.item(f).unwrap().name.clone();
            let saved = app.s.doc.item(f).unwrap().pick_names[0].clone().unwrap();
            if saved.description != text { faults.push(format!("{cell}: the file keeps {:?}", saved.description)); }
            // What each place must say, from the lists, not from the model.
            let words = visible.map_or("the edge saved with no description (owner removed)".to_owned(), |v| format!("{v} (owner removed)"));
            let subject = visible.map_or("The edge saved with no description (owner removed)".to_owned(), |v| format!("The edge saved as \"{v} (owner removed)\""));
            let done = if round { "rounded" } else { "bevelled" };
            let block = exact_input(&mut app, edges.input);
            if (block.volume - 128000.).abs() > 1e-3 { faults.push(format!("{cell}: the block is {}", block.volume)); }
            let failure = format!("{row}: {words} is gone. The saved pick needs a replacement.");
            let mut said: Vec<(&str, String, String)> = vec![];
            match MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap()) {
                Ok(part) => { faults.push(format!("{cell}: {row} builds, {}", part.volume)); continue; }
                Err(e) => {
                    let message = if e.message.starts_with(&row) { e.message.clone() } else { format!("{row}: {}", e.message) };
                    said.push(("the failure on open", message, failure.clone()));
                    app.s.accept_body(f, Err(e));
                }
            }
            said.push(("the panel", app.s.failure_text(f).unwrap_or_default(), failure.clone()));
            app.command(&mut cx, Command::Pick(Some(f), false));
            said.push(("the selection's status", status(&app, &cx), failure.clone()));
            app.s.set_input_rows(vec![f]);
            app.command(&mut cx, Command::EditEdges);
            said.push(("Edges", status(&app, &cx), format!("{row}: 1 edge, 1 lost. {subject} is gone; it stays as saved until another edge is added and Take Away Lost takes it out. Click an edge")));
            let face = |item: u64, role: &str| solid_engine::SurfaceName { item, role: role.into(), curve: None, parents: vec![] };
            let end = solid_engine::UnheldEnd { owner: f, name: saved.clone(), missing: vec![face(edges.input, "top")], gone: vec![], length: 10., edge: Some(0), split: false };
            said.push(("the notice", app.s.doc.unheld_words(&[end], true).text(),
                format!("{subject} no longer ends at the top of Box 1 where it was picked; it is {done} from end to end, 10 mm")));
            // Take Away Lost, once another edge is in the set (the last edge stays).
            let other = (0..block.edge_info.len()).find(|&e| !block.edge_info[e].closed).expect("a straight edge of the block");
            let hit = PickedPart { body: edges.input, part: Part::Edge(other as u32), point: block.edge_info[other].middle, normal: [0., 1., 0.] };
            app.command(&mut cx, Command::Part(Some(hit), false));
            app.command(&mut cx, Command::TakeAwayLostEdge);
            said.push(("Take Away Lost's receipt", status(&app, &cx), format!("Took away the lost edge, {words}. {row}: 1 edge. ")));
            for (at, text, expected) in &said {
                let whole = if *at == "the selection's status" { text.contains(expected.as_str()) } else { text.starts_with(expected.as_str()) };
                if !whole { faults.push(format!("{cell}: {at} says {text:?}, not {expected:?}")); }
                // The mark once in each sentence (a status adds the row's health after the place's
                // own words, which names the pick again).
                if let Some(twice) = text.split(". ").find(|s| s.matches("(owner removed)").count() > 1) {
                    faults.push(format!("{cell}: {at} says the mark twice in {twice:?}"));
                }
                if let Some(v) = visible.filter(|v| !text.contains(v)) { faults.push(format!("{cell}: {at} leaves out {v:?}: {text:?}")); }
                said_once(&cell, at, text, &mut faults);
            }
            cells += 1;
        }
    }
    assert_eq!(cells, 52);
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}
