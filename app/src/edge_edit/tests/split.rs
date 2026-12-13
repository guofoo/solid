//! refgone2 round 5, Part B (N-238, N-243): a click in Edges on a piece of a pick that has
//! split takes that pick's place; nothing picked in Edges finds a lost pick again.
use super::*;

/// The Fillet's or Chamfer's top front edge (100 mm, the only edge between its two faces, so
/// saved without ends), then split by circles of radius 5 added on the front line to Sketch 2.
/// The pieces, left to right: (x from, x to, ends at a circle's wall).
fn pieces_of(n: usize) -> (Vec<[f64; 2]>, Vec<(f64, f64, usize)>) {
    match n {
        2 => (vec![[10., -20.]], vec![(-50., 5., 1), (15., 50., 1)]),
        _ => (vec![[-20., -20.], [20., -20.]], vec![(-50., -25., 1), (-15., 15., 2), (25., 50., 1)]),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Exit { Return, Escape, Undo, Redo, Reopen }

/// N-238's rulings on a pick that has split, generated from the lists: Fillet, Chamfer; 2 and 3
/// pieces; which piece is clicked; a second click on another piece or none; the exits Return,
/// Escape, Undo after Return, Redo after that, and Return then the file reopened. Each cell:
/// the row fails with "has split" before; the click's status says the piece takes the pick's
/// place, with one edge and none lost; then after the exit, the saved picks (the pieces
/// clicked, by their own names; or the pick as saved) and the volume against the hand figure.
/// By hand: 100 x 40 x 20, less a circle of radius 5 wholly inside (500 pi) and half of each
/// circle on the front line (250 pi each); less each finished piece's length times 1 - pi / 4
/// (round) or 1 / 2 (bevel) a mm, and where it ends at a circle's wall, what the wall adds
/// (review AL's `outer-hand.py`: 0.0018305 for the round, 0.008367 for the bevel, each end). A
/// row that fails passes its body on.
#[test]
fn a_click_on_a_piece_of_a_split_pick_takes_its_place_by_every_exit() {
    let mut faults = vec![];
    let mut cells = 0;
    for round in [true, false] {
        let (per_mm, wall) = if round { (1. - PI / 4., 0.0018305) } else { (0.5, 0.008367) };
        for n in [2, 3] {
            let (circles, pieces) = pieces_of(n);
            let base = 80000. - 500. * PI - circles.len() as f64 * 250. * PI;
            for first in 0..n {
                for second in std::iter::once(None).chain((0..n).filter(|&k| k != first).take(1).map(Some)) {
                    for exit in [Exit::Return, Exit::Escape, Exit::Undo, Exit::Redo, Exit::Reopen] {
                        let cell = format!("{}, {n} pieces, piece {first}{}, {exit:?}", if round { "Fillet" } else { "Chamfer" },
                            second.map_or(String::new(), |k| format!(" then {k}")));
                        let clicked: Vec<usize> = std::iter::once(first).chain(second).collect();
                        let finished: f64 = clicked.iter().map(|&k| { let (a, b, w) = pieces[k]; (b - a) * per_mm + w as f64 * wall }).sum();
                        split_cell(&cell, round, &circles, &pieces, &clicked, exit, base, base - finished, &mut faults);
                        cells += 1;
                    }
                }
            }
        }
    }
    assert_eq!(cells, 100);
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

#[allow(clippy::too_many_arguments)]
fn split_cell(cell: &str, round: bool, circles: &[[f64; 2]], pieces: &[(f64, f64, usize)], clicked: &[usize], exit: Exit,
    failed: f64, kept: f64, faults: &mut Vec<String>) {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (cut, s2, f) = kinds_block(&mut app, &[[0., 12.]], &[[0., -20., 20.]], round);
    let saved = app.s.doc.item(f).unwrap().pick_names.clone();
    if saved[0].as_ref().is_none_or(|n| !n.ends.is_empty()) { faults.push(format!("{cell}: saved {saved:?}, not a name without ends")); return; }
    for &center in circles { app.s.doc.sketch_add(s2, solid_engine::Outline::Circle { center, radius: 5. }).unwrap(); }
    let mesh = exact_input(&mut app, cut);
    let row = app.s.doc.item(f).unwrap().name.clone();
    match MeshEngine::new().build(&app.s.doc.tagged_solid_of(f).unwrap()) {
        Ok(part) => { faults.push(format!("{cell}: {row} builds before the click, {}", part.volume)); return; }
        Err(e) if !e.message.contains("has split") => { faults.push(format!("{cell}: {row} fails with {:?}", e.message)); return; }
        Err(e) => { app.s.accept_body(f, Err(e)); }
    }
    // The row's failure, and the status on selecting it, each under the guard (N-254).
    said_once(cell, "the row's failure", &app.s.failure_text(f).unwrap_or_default(), faults);
    let picked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        app.command(&mut cx, Command::Pick(Some(f), false));
        status(&app, &cx)
    }));
    match picked {
        Ok(selected) => said_once(cell, "the selection's status", &selected, faults),
        Err(_) => faults.push(format!("{cell}: selected, the status repeats a sentence")),
    }
    let before = app.s.doc.to_json();
    let piece_at = |k: usize| { let (a, b, _) = pieces[k]; [(a + b) / 2., -20., 20.] };
    let names: Vec<_> = clicked.iter().map(|&k| mesh.edge_name(mesh.edge_at(piece_at(k)).unwrap() as usize)).collect();
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    let entered = status(&app, &cx);
    said_once(cell, "Edges", &entered, faults);
    // Before the click, what a click will do, and no button that will refuse (N-259): Take
    // Away Lost keeps the last edge.
    if !entered.contains(&format!("{row}: 1 edge, 1 lost. ")) || !entered.contains(" has split; a click on one of its pieces takes its place. Click an edge")
        || entered.contains("Take Away Lost") {
        faults.push(format!("{cell}: Edges says {entered:?}"));
    }
    let said = click(&mut app, &mut cx, cut, piece_at(clicked[0]));
    said_once(cell, "the click's status", &said, faults);
    let expected = format!(". It takes the place of the edge that had split in {row}. {row}: 1 edge. Click an edge");
    if !said.starts_with("Picked: ") || !said.contains(&expected) { faults.push(format!("{cell}: the click says {said:?}, not {expected:?}")); }
    if count(&app, &cx) != "1 edge" { faults.push(format!("{cell}: counts {:?}", count(&app, &cx))); }
    if let Some(&k) = clicked.get(1) {
        let said = click(&mut app, &mut cx, cut, piece_at(k));
        said_once(cell, "the second click's status", &said, faults);
        if !said.contains(&format!("Added to {row}. {row}: 2 edges. ")) { faults.push(format!("{cell}: the second click says {said:?}")); }
    }
    let lit = app.s.inputs().parts().len();
    if lit != clicked.len() { faults.push(format!("{cell}: {lit} edges lit, not {}", clicked.len())); }
    if exit == Exit::Escape {
        app.handle_event(&mut cx, &Event::KeyDown(KeyEvent { key_code: KeyCode::Escape, modifiers: Default::default(), is_repeat: false, time: 0. }));
        if app.s.doc.to_json() != before { faults.push(format!("{cell}: Escape changed the document")); }
        let v = volume_or_failed(&app.s.doc, f, cut);
        if (v - failed).abs() > 1e-3 { faults.push(format!("{cell}: after Escape {v}, by hand {failed}")); }
        eprintln!("{cell}: {said:?}; {v:.3}");
        return;
    }
    finish_with_round(&mut app, &mut cx);
    answered(&mut app, &mut cx);
    if failed_in_round(&mut app, &mut cx, f) { faults.push(format!("{cell}: {row} fails after Return")); }
    let written = app.s.doc.finish_edges(f).unwrap().names;
    let same = written.len() == names.len() && written.iter().zip(&names).all(|(a, b)| solid_engine::same_edge_name(a.as_ref(), b.as_ref()));
    if !same { faults.push(format!("{cell}: Return saves {written:?}, not the pieces clicked {names:?}")); }
    let after = app.s.doc.to_json();
    let (doc, by_hand) = match exit {
        Exit::Undo => {
            app.command(&mut cx, Command::Undo);
            if app.s.doc.to_json() != before { faults.push(format!("{cell}: Undo does not bring the saved pick back")); }
            (reopened(&app.s.doc), failed)
        }
        Exit::Redo => {
            app.command(&mut cx, Command::Undo);
            app.command(&mut cx, Command::Redo);
            if app.s.doc.to_json() != after { faults.push(format!("{cell}: Redo differs from Return")); }
            (reopened(&app.s.doc), kept)
        }
        Exit::Reopen => {
            let again = reopened(&app.s.doc);
            if again.to_json() != after { faults.push(format!("{cell}: reopened, it differs")); }
            (again, kept)
        }
        _ => (reopened(&app.s.doc), kept),
    };
    let v = volume_or_failed(&doc, f, cut);
    if (v - by_hand).abs() > 1e-3 { faults.push(format!("{cell}: {v}, by hand {by_hand}")); }
    eprintln!("{cell}: {said:?}; {v:.3}");
}

/// The row's body, or its input's where the row fails (a failed row passes its body on).
fn volume_or_failed(doc: &solid_model::Document, f: ItemId, input: ItemId) -> f64 {
    match MeshEngine::new().build(&doc.tagged_solid_of(f).unwrap()) {
        Ok(mesh) => mesh.volume,
        Err(_) => volume(doc, input),
    }
}

/// A click elsewhere changes nothing about a pick that has split: it stays lost, and with
/// another edge in the set Edges names Take Away Lost, which then takes it out (N-238, 3;
/// N-259). The 2-piece Fillet, a click on the block's top back edge.
#[test]
fn a_click_elsewhere_leaves_a_split_pick_lost_until_take_away_lost() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (cut, s2, f) = kinds_block(&mut app, &[[0., 12.]], &[[0., -20., 20.]], true);
    app.s.doc.sketch_add(s2, solid_engine::Outline::Circle { center: [10., -20.], radius: 5. }).unwrap();
    exact_input(&mut app, cut);
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    let said = click(&mut app, &mut cx, cut, [0., 20., 20.]);
    assert!(said.contains("Added to Fillet 1. Fillet 1: 2 edges, 1 lost. ") && said.contains(" has split; a click on one of its pieces takes its place, or Take Away Lost takes it out"), "{said}");
    app.command(&mut cx, Command::TakeAwayLostEdge);
    let taken = status(&app, &cx);
    assert!(taken.starts_with("Took away the lost edge, ") && taken.contains("Fillet 1: 1 edge. "), "{taken}");
    assert_eq!(app.s.inputs().parts().len(), 1);
}

/// Where a whole name stands beside a piece (N-259).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Beside { Nearer, Farther, Tie, ThreeOneHeld, ThreeTwoHeld }

/// The root rule of N-243 withdrawn (review AL's sixth read, N-259): a Fillet's or a Chamfer's
/// pick saved without ends (the whole top front edge, the one edge between its two faces when
/// picked) beside a pick of the same row on one of its pieces, as v0.34.2's and v0.34.3's
/// window saved it (`tag42.solid`: a click on a piece added it beside the whole pick), builds as
/// the tag builds it: the whole pick is found as the piece the other does not hold. Generated
/// from the states, for a Fillet and a Chamfer, each a file written by the test and opened:
/// - two pieces (a circle of radius 5 at x 10 on the front line; -50 to 5 and 15 to 50), the
///   left held, the whole pick's stored point on the held piece (`Nearer`) or on the other
///   (`Farther`); the circle at x 0 and the point in the gap between the pieces (`Tie`): both
///   pieces finished, "2 edges", none lost;
/// - three pieces (circles at x -20 and 20), the right held: the whole pick has split between
///   the other two, as on the tag ("2 edges, 1 lost"; the row fails and passes its body on);
/// - three pieces, the left and right held: the whole pick is the middle, "3 edges".
///
/// By hand: 80000 - 500 pi (a circle wholly inside) - 250 pi for each circle on the front line,
/// less each finished piece's length times 1 - pi / 4 (round) or 1 / 2 (bevel) a mm, and what a
/// circle's wall adds where a piece ends at it (0.0018305 or 0.008367 each). Before this round,
/// every cell but the three-piece split failed with "has split".
#[test]
fn a_whole_pick_beside_a_pick_on_one_of_its_pieces_builds_as_the_tag() {
    let place = crate::tests::temp_place::TempPlace::new("beside");
    let mut faults = vec![];
    let mut cells = 0;
    for round in [true, false] {
        let (per_mm, wall) = if round { (1. - PI / 4., 0.0018305) } else { (0.5, 0.008367) };
        for state in [Beside::Nearer, Beside::Farther, Beside::Tie, Beside::ThreeOneHeld, Beside::ThreeTwoHeld] {
            let cell = format!("{}, {state:?}", if round { "Fillet" } else { "Chamfer" });
            cells += 1;
            // The circles on the front line, the pieces (from, to, walls), the pieces held, where
            // the whole pick's point is, and the pieces finished (none where it has split).
            let (circles, pieces, held, at, finished): (Vec<[f64; 2]>, Vec<(f64, f64, f64)>, Vec<usize>, f64, Vec<usize>) = match state {
                Beside::Nearer => (vec![[10., -20.]], vec![(-50., 5., 1.), (15., 50., 1.)], vec![0], -22.5, vec![0, 1]),
                Beside::Farther => (vec![[10., -20.]], vec![(-50., 5., 1.), (15., 50., 1.)], vec![0], 32.5, vec![0, 1]),
                Beside::Tie => (vec![[0., -20.]], vec![(-50., -5., 1.), (5., 50., 1.)], vec![0], 0., vec![0, 1]),
                Beside::ThreeOneHeld => (vec![[-20., -20.], [20., -20.]], vec![(-50., -25., 1.), (-15., 15., 2.), (25., 50., 1.)], vec![2], 0., vec![]),
                Beside::ThreeTwoHeld => (vec![[-20., -20.], [20., -20.]], vec![(-50., -25., 1.), (-15., 15., 2.), (25., 50., 1.)], vec![0, 2], 0., vec![0, 1, 2]),
            };
            let (_, mut app) = widget_tree_without_a_window();
            let (cut, s2, f) = kinds_block(&mut app, &[[0., 12.]], &[[0., -20., 20.]], round);
            let whole = app.s.doc.item(f).unwrap().pick_names[0].clone().unwrap();
            if !whole.ends.is_empty() { faults.push(format!("{cell}: the whole pick is saved with ends")); continue; }
            for &center in &circles { app.s.doc.sketch_add(s2, solid_engine::Outline::Circle { center, radius: 5. }).unwrap(); }
            let mesh = exact_input(&mut app, cut);
            let middle = |k: usize| { let (a, b, _) = pieces[k]; [(a + b) / 2., -20., 20.] };
            let mut points = vec![[at, -20., 20.]];
            let mut names = vec![Some(whole)];
            for &k in &held { points.push(middle(k)); names.push(mesh.edge_name(mesh.edge_at(middle(k)).unwrap() as usize)); }
            app.s.doc.delete_rows(&[f], &std::collections::HashSet::new()).unwrap();
            let g = if round { app.s.doc.fillet(cut, 1., points) } else { app.s.doc.chamfer(cut, 1., points) }.unwrap();
            app.s.doc.set_pick_names(g, names);
            let path = place.join(&format!("{cell}.solid").replace([',', ' '], "-"));
            app.s.doc.save(&path).unwrap();
            let (mut cx, mut app) = widget_tree_without_a_window();
            app.s.doc = solid_model::Document::open(&path).unwrap();
            let row = app.s.doc.item(g).unwrap().name.clone();
            let base = 80000. - 500. * PI - circles.len() as f64 * 250. * PI;
            let by_hand = base - finished.iter().map(|&k| { let (a, b, w) = pieces[k]; (b - a) * per_mm + w * wall }).sum::<f64>();
            exact_input(&mut app, cut);
            match MeshEngine::new().build(&app.s.doc.tagged_solid_of(g).unwrap()) {
                Ok(part) if finished.is_empty() => faults.push(format!("{cell}: {row} builds, {}, where it has split on the tag", part.volume)),
                Ok(part) => { app.s.accept_body(g, Ok(part)); }
                Err(e) if finished.is_empty() && e.message.contains("has split") => { app.s.accept_body(g, Err(e)); }
                Err(e) => { faults.push(format!("{cell}: {row} fails: {}", e.message)); continue; }
            }
            let v = volume_or_failed(&app.s.doc, g, cut);
            if (v - by_hand).abs() > 1e-3 { faults.push(format!("{cell}: {v}, by hand {by_hand}")); }
            app.s.set_input_rows(vec![g]);
            app.command(&mut cx, Command::EditEdges);
            let expected = if finished.is_empty() { "2 edges, 1 lost".to_owned() } else { format!("{} edges", finished.len()) };
            if count(&app, &cx) != expected { faults.push(format!("{cell}: Edges counts {:?}, not {expected:?}", count(&app, &cx))); }
            said_once(&cell, "Edges", &status(&app, &cx), &mut faults);
            eprintln!("{cell}: {v:.3}; {}", count(&app, &cx));
        }
    }
    assert_eq!(cells, 10);
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

/// The click's rule gives way to putting back (N-259): on a whole pick beside a pick on one of
/// its two pieces (as the tag saved it, `tag42.solid`), the lit piece clicked is taken away, and
/// the whole pick, alone, has split, and Edges says what each piece's click does (N-267); a
/// click on that same piece again puts it back as it was stored ("Put back", "2 edges", none
/// lost), where a click on the other piece takes the whole pick's place. For a Fillet and a
/// Chamfer.
#[test]
fn a_piece_taken_away_and_clicked_again_is_put_back_before_it_takes_a_split_picks_place() {
    for round in [true, false] {
        for again in [true, false] {
            let (mut cx, mut app) = widget_tree_without_a_window();
            let (cut, s2, f) = kinds_block(&mut app, &[[0., 12.]], &[[0., -20., 20.]], round);
            let whole = app.s.doc.item(f).unwrap().pick_names[0].clone().unwrap();
            app.s.doc.sketch_add(s2, solid_engine::Outline::Circle { center: [10., -20.], radius: 5. }).unwrap();
            let mesh = exact_input(&mut app, cut);
            let left = mesh.edge_name(mesh.edge_at([-22.5, -20., 20.]).unwrap() as usize);
            app.s.doc.delete_rows(&[f], &std::collections::HashSet::new()).unwrap();
            let g = if round { app.s.doc.fillet(cut, 1., vec![[0., -20., 20.], [-22.5, -20., 20.]]) } else { app.s.doc.chamfer(cut, 1., vec![[0., -20., 20.], [-22.5, -20., 20.]]) }.unwrap();
            app.s.doc.set_pick_names(g, vec![Some(whole), left]);
            let row = app.s.doc.item(g).unwrap().name.clone();
            app.s.set_input_rows(vec![g]);
            app.command(&mut cx, Command::EditEdges);
            assert_eq!(count(&app, &cx), "2 edges", "{row}");
            let taken = click(&mut app, &mut cx, cut, [-22.5, -20., 20.]);
            assert!(taken.starts_with("Took away ") && taken.contains(" has split; a click on the piece taken away puts it back; a click on another of its pieces takes its place. Click an edge")
                && !taken.contains("Take Away Lost"), "{taken}");
            assert_eq!(count(&app, &cx), "1 edge, 1 lost");
            if again {
                let said = click(&mut app, &mut cx, cut, [-30., -20., 20.]);
                // Put back, the piece's own name lets the whole pick find the other piece again,
                // and the receipt says so (N-275, c).
                assert!(said.contains(&format!("Put back in {row} as it was stored. Lit now as well: Extrude 1 edge (Line 1 / end), 35 mm. {row}: 2 edges. ")), "{said}");
                assert_eq!(count(&app, &cx), "2 edges");
            } else {
                let said = click(&mut app, &mut cx, cut, [30., -20., 20.]);
                assert!(said.contains(&format!("It takes the place of the edge that had split in {row}. {row}: 1 edge. ")), "{said}");
                assert_eq!(count(&app, &cx), "1 edge");
            }
        }
    }
}

/// "Put back as it was stored" is true of a name that finds the clicked piece by itself (review
/// AL's seventh read, finding 4, N-267): on a whole pick beside a pick on one of its two pieces
/// (`tag42`'s kind), the piece picked by its ends taken away and clicked again is put back,
/// and Return saves the two names as they were; the piece the set lit through the whole name,
/// taken away and clicked again, is picked anew by its own ends, as on the tag, and Return
/// saves the other piece's name and the clicked piece's, both with ends. The body is the same:
/// both pieces finished. For a Fillet and a Chamfer.
#[test]
fn a_piece_out_and_back_is_saved_by_the_name_that_finds_it() {
    for round in [true, false] {
        for whole_piece in [false, true] {
            let (mut cx, mut app) = widget_tree_without_a_window();
            let (cut, s2, f) = kinds_block(&mut app, &[[0., 12.]], &[[0., -20., 20.]], round);
            let whole = app.s.doc.item(f).unwrap().pick_names[0].clone().unwrap();
            app.s.doc.sketch_add(s2, solid_engine::Outline::Circle { center: [10., -20.], radius: 5. }).unwrap();
            let mesh = exact_input(&mut app, cut);
            let name = |at: [f64; 3]| mesh.edge_name(mesh.edge_at(at).unwrap() as usize);
            let (lower, upper) = (name([-22.5, -20., 20.]), name([32.5, -20., 20.]));
            app.s.doc.delete_rows(&[f], &std::collections::HashSet::new()).unwrap();
            let points = vec![[0., -20., 20.], [-22.5, -20., 20.]];
            let g = if round { app.s.doc.fillet(cut, 1., points) } else { app.s.doc.chamfer(cut, 1., points) }.unwrap();
            app.s.doc.set_pick_names(g, vec![Some(whole.clone()), lower.clone()]);
            let before = volume(&app.s.doc, g);
            let row = app.s.doc.item(g).unwrap().name.clone();
            app.s.set_input_rows(vec![g]);
            app.command(&mut cx, Command::EditEdges);
            let (at, again) = if whole_piece { ([32.5, -20., 20.], [40., -20., 20.]) } else { ([-22.5, -20., 20.], [-30., -20., 20.]) };
            click(&mut app, &mut cx, cut, at);
            let said = click(&mut app, &mut cx, cut, again);
            let expected = if whole_piece { format!("Added to {row}. {row}: 2 edges. ") } else { format!("Put back in {row} as it was stored. Lit now as well: Extrude 1 edge (Line 1 / end), 35 mm. {row}: 2 edges. ") };
            assert!(said.contains(&expected), "{row}, the {} piece: {said}", if whole_piece { "whole's" } else { "named" });
            finish_with_round(&mut app, &mut cx);
            answered(&mut app, &mut cx);
            answer_taken(&mut app, &mut cx);
            let saved = app.s.doc.item(g).unwrap().pick_names.clone();
            let expected = if whole_piece { vec![lower.clone(), upper.clone()] } else { vec![Some(whole.clone()), lower.clone()] };
            assert_eq!(saved, expected, "{row}, the {} piece out and back", if whole_piece { "whole's" } else { "named" });
            assert!(saved.iter().flatten().all(|n| !n.ends.is_empty()) == whole_piece);
            let after = volume(&app.s.doc, g);
            assert!(close(after, before), "{row}: {after}, before {before}");
        }
    }
}

/// What a click in Edges can do (the outcomes of `edge_edit_click`).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Outcome { Added, TakenOut, PutBack, TakesPlace, Refused }

/// After any click in Edges, the length the hint gives is the length of the edge it names: the
/// edge picked last (N-263). The hint read the last edge of the set in the set's own order,
/// so a stored edge taken out and clicked again (put back) was named by the hint with the
/// length of an edge after it in the set, on the v0.34.3 tag too (`tag42.solid`, the left
/// edge added, the lower piece taken out and clicked again: "Picked: ... (Line 2 / end)"
/// beside a hint of 30 mm, the left edge's, for the 15 mm piece). Generated from the outcomes
/// of a click, for a Fillet and a Chamfer, on a row as the tag saved it (the whole top front
/// edge saved without ends, split by a circle at x 10 into pieces of 55 and 35 mm, beside a
/// pick of one piece, `A`; the whole found as the other, `B`), each piece in its turn as `A`,
/// with the 20 mm left front edge: a click on the left edge (added), on `A` (taken out: the
/// whole has split), on `A` again (put back), on `A` (taken out), on `B` (it takes the place
/// of the whole), on the left edge (taken out), on `B` (refused: the last edge). After each,
/// the hint's edge is the edge last picked that is in the set, and its length is that edge's
/// on the mesh.
#[test]
fn after_any_click_in_edges_the_hint_gives_the_length_of_the_edge_it_names() {
    use crate::fields::show_number;
    let mut faults = vec![];
    let mut cells = 0;
    let mut seen = std::collections::HashSet::new();
    for round in [true, false] {
        for (a, b) in [([-22.5, -20., 20.], [32.5, -20., 20.]), ([32.5, -20., 20.], [-22.5, -20., 20.])] {
            let (mut cx, mut app) = widget_tree_without_a_window();
            let (cut, s2, f) = kinds_block(&mut app, &[[0., 12.]], &[[0., -20., 20.]], round);
            let whole = app.s.doc.item(f).unwrap().pick_names[0].clone().unwrap();
            app.s.doc.sketch_add(s2, solid_engine::Outline::Circle { center: [10., -20.], radius: 5. }).unwrap();
            let mesh = exact_input(&mut app, cut);
            let a_name = mesh.edge_name(mesh.edge_at(a).unwrap() as usize);
            app.s.doc.delete_rows(&[f], &std::collections::HashSet::new()).unwrap();
            let g = if round { app.s.doc.fillet(cut, 1., vec![[0., -20., 20.], a]) } else { app.s.doc.chamfer(cut, 1., vec![[0., -20., 20.], a]) }.unwrap();
            app.s.doc.set_pick_names(g, vec![Some(whole), a_name]);
            app.s.set_input_rows(vec![g]);
            app.command(&mut cx, Command::EditEdges);
            let left = [-50., -20., 10.];
            let near = |p: [f64; 3]| [p[0] + 3., p[1], p[2]];
            let length = |p: [f64; 3]| match mesh.picked_part(PickedPart { body: cut, part: Part::Edge(mesh.edge_at(p).unwrap()), point: p, normal: [0., 1., 0.] }.mesh_hit()).unwrap().geometry {
                solid_engine::PartGeometry::Edge(e) => e.length,
                _ => unreachable!(),
            };
            for (outcome, click_at, names, says) in [
                (Outcome::Added, left, left, "Added to"),
                (Outcome::TakenOut, a, left, "Took away"),
                (Outcome::PutBack, near(a), a, "Put back in"),
                (Outcome::TakenOut, a, left, "Took away"),
                (Outcome::TakesPlace, b, b, "It takes the place of the edge that had split"),
                (Outcome::TakenOut, [-50., -20., 13.], b, "Took away"),
                (Outcome::Refused, near(b), b, "keeps this one"),
            ] {
                let cell = format!("{}, A at x {}, {outcome:?}", if round { "Fillet" } else { "Chamfer" }, a[0]);
                cells += 1;
                seen.insert(format!("{outcome:?}"));
                let said = click(&mut app, &mut cx, cut, click_at);
                if !said.contains(says) { faults.push(format!("{cell}: the click says {said:?}")); continue; }
                let named = app.s.inputs().last_part().map(|p| p.part);
                if named != Some(edge(&app, cut, names).part) {
                    faults.push(format!("{cell}: the last edge picked is {named:?}, not the edge at {names:?}"));
                }
                let hint = app.ui.label(&cx, ids!(hint)).text();
                let len = format!(", {} mm.", show_number(length(names)));
                if !hint.starts_with("Edge of Extrude 1") || !hint.contains(&len) || app.s.picked_hint().as_deref() != Some(hint.as_str()) {
                    faults.push(format!("{cell}: the hint says {hint:?}; the edge at {names:?} is{len}"));
                }
                eprintln!("{cell}: {hint}");
            }
        }
    }
    assert_eq!((cells, seen.len()), (28, 5));
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}
