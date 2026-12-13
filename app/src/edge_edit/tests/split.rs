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
    if !entered.contains(&format!("{row}: 1 edge, 1 lost. ")) || !entered.contains(" has split; it stays as saved until Take Away Lost takes it out") {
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

/// A click elsewhere changes nothing about a pick that has split: it stays lost "until Take
/// Away Lost takes it out", which is then true (N-238, 3; N-243), and Take Away Lost does take
/// it out. The 2-piece Fillet, a click on the block's top back edge.
#[test]
fn a_click_elsewhere_leaves_a_split_pick_lost_until_take_away_lost() {
    let (mut cx, mut app) = widget_tree_without_a_window();
    let (cut, s2, f) = kinds_block(&mut app, &[[0., 12.]], &[[0., -20., 20.]], true);
    app.s.doc.sketch_add(s2, solid_engine::Outline::Circle { center: [10., -20.], radius: 5. }).unwrap();
    exact_input(&mut app, cut);
    app.s.set_input_rows(vec![f]);
    app.command(&mut cx, Command::EditEdges);
    let said = click(&mut app, &mut cx, cut, [0., 20., 20.]);
    assert!(said.contains("Added to Fillet 1. Fillet 1: 2 edges, 1 lost. ") && said.contains(" has split; it stays as saved until Take Away Lost takes it out"), "{said}");
    app.command(&mut cx, Command::TakeAwayLostEdge);
    let taken = status(&app, &cx);
    assert!(taken.starts_with("Took away the lost edge, ") && taken.contains("Fillet 1: 1 edge. "), "{taken}");
    assert_eq!(app.s.inputs().parts().len(), 1);
}

/// N-243: a name stored without ends takes nothing from another pick of its row between the
/// same two faces, which can only have been made after its edge split, on a piece of it. A
/// Fillet holding the 2-piece edge's saved pick (without ends) beside its left piece's own
/// name: the row fails with "has split" (before, the left piece took itself and the saved pick
/// was found as the right piece by elimination, N-135 point 5: both rounded), and Edges says
/// "2 edges, 1 lost". By hand, the row failed passes its body on: 80000 - 500 pi - 250 pi.
#[test]
fn a_pick_without_ends_takes_nothing_from_a_piece_beside_it() {
    for round in [true, false] {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let (cut, s2, f) = kinds_block(&mut app, &[[0., 12.]], &[[0., -20., 20.]], round);
        let saved = app.s.doc.item(f).unwrap().pick_names[0].clone().unwrap();
        assert!(saved.ends.is_empty(), "{saved:?}");
        app.s.doc.sketch_add(s2, solid_engine::Outline::Circle { center: [10., -20.], radius: 5. }).unwrap();
        let mesh = exact_input(&mut app, cut);
        let left = mesh.edge_name(mesh.edge_at([-22.5, -20., 20.]).unwrap() as usize).unwrap();
        assert!(!left.ends.is_empty() && left.faces == saved.faces, "{left:?}");
        app.s.doc.delete_rows(&[f], &std::collections::HashSet::new()).unwrap();
        let g = if round { app.s.doc.fillet(cut, 1., vec![[0., -20., 20.], [-22.5, -20., 20.]]) } else { app.s.doc.chamfer(cut, 1., vec![[0., -20., 20.], [-22.5, -20., 20.]]) }.unwrap();
        app.s.doc.set_pick_names(g, vec![Some(saved), Some(left)]);
        let row = app.s.doc.item(g).unwrap().name.clone();
        match MeshEngine::new().build(&app.s.doc.tagged_solid_of(g).unwrap()) {
            Ok(part) => panic!("{row} builds, {} mm3: the saved pick was taken as the other piece", part.volume),
            Err(e) => assert!(e.message.contains("has split"), "{}", e.message),
        }
        let v = volume_or_failed(&app.s.doc, g, cut);
        assert!((v - (80000. - 750. * PI)).abs() < 1e-3, "{v}");
        app.s.set_input_rows(vec![g]);
        app.command(&mut cx, Command::EditEdges);
        assert_eq!(count(&app, &cx), "2 edges, 1 lost");
        assert!(status(&app, &cx).contains(" has split; it stays as saved until Take Away Lost takes it out"), "{}", status(&app, &cx));
    }
}
