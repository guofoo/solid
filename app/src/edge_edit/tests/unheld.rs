//! refgone2 round 5 (N-238): a sketch's lines found as one edge are one record (A1), and two
//! different edges whose words are the same are said once, with how many more (A2).
use super::*;

/// The block of review AL's kinds of end (100 x 40 x 20, less Extrude 2's circles of radius 5
/// at `circles`, as Cut 1), with Sketch 3 on its top face holding, as construction lines, the
/// pieces of the top front edge whose middles are at the x of `lines`, and a circle of radius 2
/// at the face's middle cut through the block (Cut 2, a body built on Sketch 3). Returns Cut 1,
/// Sketch 2, Sketch 3 and Cut 2.
fn lines_block(app: &mut App, circles: &[[f64; 2]], lines: &[f64], later: bool) -> (ItemId, ItemId, ItemId, ItemId) {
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
    let front = mesh.edge_name(mesh.edge_at([-48., -20., 20.]).unwrap() as usize).unwrap();
    let (h, v, _) = frame.axes();
    let middle_x = |e: &solid_engine::ProjectedEdge| match e.curve {
        Some(solid_engine::ProjectedCurve::Line { a, b }) => frame.position[0] + (a[0] + b[0]) / 2. * h[0] + (a[1] + b[1]) / 2. * v[0],
        _ => f64::NAN,
    };
    let sources: Vec<_> = lines.iter().map(|&x| {
        edges.iter().find(|e| e.unique && e.name.faces == front.faces && (middle_x(e) - x).abs() < 0.5)
            .unwrap_or_else(|| panic!("no piece of the top front edge with its middle at x = {x}")).clone()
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
    sketch_cell_on("three lines, both, under a later sketch", &[left, right, inside], &[-37.5, 0., 37.5], &[right], &[left],
        &format!("{both}{door}"), 80000. - 80. * PI - 1000. * PI - 20. * PI, true, &mut faults);
    assert_eq!(cells, 9);
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// One cell: the part made and changed, then the sketch's words in its row's notice, its panel
/// and the status on selecting it, each whole against `said`.
#[allow(clippy::too_many_arguments)]
fn sketch_cell(cell: &str, circles: &[[f64; 2]], lines: &[f64], moved: &[[f64; 2]], deleted: &[[f64; 2]], said: &str, by_hand: f64,
    faults: &mut Vec<String>) {
    sketch_cell_on(cell, circles, lines, moved, deleted, said, by_hand, false, faults);
}

/// [`sketch_cell`], with a later sketch on Cut 2 cut into it where `later`; then the body
/// built and judged is Cut 3's.
#[allow(clippy::too_many_arguments)]
fn sketch_cell_on(cell: &str, circles: &[[f64; 2]], lines: &[f64], moved: &[[f64; 2]], deleted: &[[f64; 2]], said: &str, by_hand: f64,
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
    let panel = app.s.combination_notice(sk).unwrap_or_default();
    if panel != said { faults.push(format!("{cell}: the panel says {panel:?}")); }
    // The application's own guard against a repeated sentence (`tests::status`) panics on the
    // selection's status: taken as this cell's fault, so the table says every cell.
    let picked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        app.command(&mut cx, Command::Pick(Some(sk), false));
        status(&app, &cx)
    }));
    match picked {
        Ok(selected) => if selected.matches(said).count() != 1 { faults.push(format!("{cell}: selected, the status says {selected:?}")); },
        Err(e) => faults.push(format!("{cell}: selected, the status repeats a sentence: {:?}",
            e.downcast_ref::<String>().map(String::as_str).unwrap_or("(no message)").chars().take(160).collect::<String>())),
    }
    eprintln!("{cell}: {notice:?}");
}

/// Two different edges that read alike (refgone2 round 5, A2; review AL's fourth read,
/// `outer.solid`, `outer-c.solid`; ruled N-238): three half openings of radius 5 on the top
/// front edge, the outer pieces finished at 1 mm, the outer circles deleted. Two edges of 45 mm,
/// each ending where its deleted circle was: two records, the counts by edge ("2 edges, 2 whose
/// end face is gone"), and their one sentence said once, followed by "The same is true of 1
/// more edge that reads the same", in the row's notice, its panel and Edges. Beside it the
/// middle circle at x 5: two edges of 50 and 40 mm, two sentences, each once, nothing folded.
/// By hand (review AL): 80000 - 250 pi, less 90 mm of 1 - pi / 4 (round) or 1 / 2 (bevel) a
/// mm, less what the middle opening's wall adds to the finish where it ends there, 0.003661
/// (round) or 0.016734 (bevel): 79195.284 and 79169.585 mm3, the same for 50 + 40 mm.
#[test]
fn two_edges_that_read_alike_are_said_once_with_how_many_more() {
    let gone = |done: &str, len: u32| format!("The edge Extrude 1 edge (Line 1 / end) ended at the side of Extrude 2 along a curve no longer in its sketch where it was picked, and that face is gone; it is {done} from end to end, {len} mm now");
    let mut faults = vec![];
    for round in [true, false] {
        let (done, by_hand) = if round { ("rounded", 79195.284) } else { ("bevelled", 79169.585) };
        for (cell, middle, sentences) in [
            ("alike", 0., vec![format!("{}. The same is true of 1 more edge that reads the same", gone(done, 45))]),
            ("different lengths", 5., vec![gone(done, 50), gone(done, 40)]),
        ] {
            let cell = format!("{}, {cell}", if round { "Fillet" } else { "Chamfer" });
            edges_cell(&cell, &[[-30., -20.], [middle, -20.], [30., -20.]], &[[-45., -20., 20.], [45., -20., 20.]], round,
                &[[-30., -20.], [30., -20.]], &[], &sentences, "2 edges, 2 whose end face is gone", 2, by_hand, 1e-3, &mut faults);
        }
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// A saved pick with no description, through the real caller (refgone2 round 5, A3; review
/// AL's fourth read, finding 2, `empty.solid`; N-223's ruling): the reviewer's old file
/// `old-after.solid` (a 1 mm Chamfer on the rim of a Hole that was released, the Hole's id
/// recorded nowhere) with the Chamfer's stored description emptied through the model, saved,
/// opened again. The Chamfer fails and passes the block on (128000 mm3). The failure, the
/// status when the row is selected and Edges' status each say "the edge saved with no
/// description (owner removed)", whole. Before, `Document::finish_edges` described the pick
/// before its emptiness was tested, and Edges quoted `The edge saved as " (owner removed)"`;
/// and the failure read "Chamfer 1:  (owner removed) is gone." (on `main` too).
#[test]
fn a_pick_saved_with_no_description_is_said_so_on_open_on_selection_and_in_edges() {
    let fixture = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../crates/model/tests/refgone/old-after.solid");
    let mut d = solid_model::Document::open(&fixture).unwrap();
    let f = d.items().iter().find(|i| i.name == "Chamfer 1").unwrap().id;
    let mut name = d.item(f).unwrap().pick_names[0].clone().unwrap();
    name.description.clear();
    d.set_pick_names(f, vec![Some(name)]);
    let place = crate::tests::temp_place::TempPlace::new("no-description");
    let path = place.join("empty.solid");
    d.save(&path).unwrap();
    let (mut cx, mut app) = widget_tree_without_a_window();
    app.s.doc = solid_model::Document::open(&path).unwrap();
    assert_eq!(app.s.doc.item(f).unwrap().pick_names[0].as_ref().unwrap().description, "", "the file keeps no description");
    let input = app.s.doc.finish_edges(f).unwrap().input;
    let block = exact_input(&mut app, input);
    assert!((block.volume - 128000.).abs() < 1e-3, "{}", block.volume);
    let failure = "Chamfer 1: the edge saved with no description (owner removed) is gone. The saved pick needs a replacement.";
    match MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap()) {
        Ok(part) => panic!("Chamfer 1 builds: {}", part.volume),
        Err(e) => {
            assert!(e.message.starts_with(failure) || format!("Chamfer 1: {}", e.message).starts_with(failure), "the failure says {:?}", e.message);
            app.s.accept_body(f, Err(e));
        }
    }
    let said = app.s.failure_text(f).unwrap_or_default();
    assert!(said.starts_with(failure), "the row's failure says {said:?}, not {failure:?}");
    app.command(&mut cx, Command::Pick(Some(f), false));
    let selected = status(&app, &cx);
    assert!(selected.contains(failure), "selected, the status says {selected:?}");
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    let entered = status(&app, &cx);
    let expected = "Chamfer 1: 1 edge, 1 lost. The edge saved with no description (owner removed) is gone; it stays as saved until Take Away Lost takes it out. Click an edge to add it, a lit edge to take it away; Return applies";
    assert!(entered.starts_with(expected), "Edges says {entered:?}, not {expected:?}");
    // Take Away Lost, once another edge is in the set (the last edge stays): its receipt names
    // the pick by the same words, whole.
    let other = (0..block.edge_info.len()).find(|&e| !block.edge_info[e].closed).expect("a straight edge of the block");
    let hit = PickedPart { body: input, part: Part::Edge(other as u32), point: block.edge_info[other].middle, normal: [0., 1., 0.] };
    app.command(&mut cx, Command::Part(Some(hit), false));
    assert!(status(&app, &cx).starts_with("Picked: "), "{}", status(&app, &cx));
    app.command(&mut cx, Command::TakeAwayLostEdge);
    let taken = status(&app, &cx);
    let expected = "Took away the lost edge, the edge saved with no description (owner removed). Chamfer 1: 1 edge. ";
    assert!(taken.starts_with(expected), "Take Away Lost says {taken:?}, not {expected:?}");
}
