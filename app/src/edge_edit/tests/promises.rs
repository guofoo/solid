//! refgone2 round 8 (N-267): what Edges says before a click is asked of the click's own
//! decision, and every promise it makes is carried out on real documents.
use super::*;
use crate::fields::{show_number, show_within};

/// The kinds of stored pick the block gives: the whole top front edge (saved without ends, the
/// one edge between its two faces when picked), each of its three pieces by its ends, and the
/// rim of a hole since deleted (gone); and a second edge that has split (N-270), the whole
/// bottom front edge, cut by the same circles, with its left piece by its ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Kind { Whole, Left, Middle, Right, Rim, Bottom, BottomLeft }

impl Kind {
    /// A whole edge saved without ends, which the block splits.
    fn whole(self) -> bool { matches!(self, Kind::Whole | Kind::Bottom) }
}

/// The block, its body before the feature drawn exactly, and each kind of pick it gives with
/// the point it is stored at and the hand length of its edge (none for the whole, which has
/// split, and the rim, which is gone).
struct Block {
    cut: ItemId,
    mesh: Arc<Mesh>,
    saved: Vec<(Kind, P3, PickName)>,
    hand: Vec<(P3, f64)>,
}

/// A 100 x 40 x 20 block. `three`: review AL's seventh read's block, a hole at (0, 8) whose rim
/// is picked and then deleted, the front edge cut by circles of radius 5 at x -27 and 10 into
/// pieces of 18, 27 and 35 mm (left, middle, right), each named by its ends once it is made.
/// Otherwise `tag42`'s kind: one circle at x 10, pieces of 55 and 35 mm (left, right).
fn block(app: &mut App, three: bool) -> Block {
    use solid_model::CombineMode;
    let d = &mut app.s.doc;
    let s1 = d.add_sketch(solid_engine::Plane::Xy);
    d.sketch_add(s1, solid_engine::Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
    let e1 = d.extrude(s1, 20.).unwrap();
    let s2 = d.add_sketch(solid_engine::Plane::Xy);
    if three { d.sketch_add(s2, solid_engine::Outline::Circle { center: [0., 8.], radius: 5. }).unwrap(); }
    else { d.sketch_add(s2, solid_engine::Outline::Circle { center: [0., 12.], radius: 5. }).unwrap(); }
    let e2 = d.extrude(s2, 40.).unwrap();
    let cut = d.combine(CombineMode::Cut, &[e1, e2]).unwrap();
    let name_at = |app: &mut App, p: P3| {
        let m = MeshEngine::new().build(&app.s.doc.tagged_solid_of(cut).unwrap()).unwrap();
        m.edge_name(m.edge_at(p).unwrap() as usize).unwrap()
    };
    let whole_at = [0., -20., 20.];
    let whole = name_at(app, whole_at);
    assert!(whole.ends.is_empty(), "the whole edge is saved without ends");
    let mut picks = vec![(Kind::Whole, whole_at, whole)];
    let hand;
    if three {
        let rim_at = [5., 8., 20.];
        picks.push((Kind::Rim, rim_at, name_at(app, rim_at)));
        let bottom_at = [0., -20., 0.];
        let bottom = name_at(app, bottom_at);
        assert!(bottom.ends.is_empty(), "the whole bottom edge is saved without ends");
        picks.push((Kind::Bottom, bottom_at, bottom));
        app.s.doc.sketch_add(s2, solid_engine::Outline::Circle { center: [-27., -20.], radius: 5. }).unwrap();
        let left_at = [-41., -20., 20.];
        picks.push((Kind::Left, left_at, name_at(app, left_at)));
        let bottom_left_at = [-41., -20., 0.];
        picks.push((Kind::BottomLeft, bottom_left_at, name_at(app, bottom_left_at)));
        app.s.doc.sketch_add(s2, solid_engine::Outline::Circle { center: [10., -20.], radius: 5. }).unwrap();
        let (middle_at, right_at) = ([-8.5, -20., 20.], [32.5, -20., 20.]);
        picks.push((Kind::Middle, middle_at, name_at(app, middle_at)));
        picks.push((Kind::Right, right_at, name_at(app, right_at)));
        let (hole, _) = circle_of(&app.s.doc, s2, [0., 8.]);
        app.s.doc.sketch_remove_curve(s2, hole).unwrap();
        hand = vec![(left_at, 18.), (middle_at, 27.), (right_at, 35.),
            (bottom_left_at, 18.), ([-8.5, -20., 0.], 27.), ([32.5, -20., 0.], 35.)];
    } else {
        app.s.doc.sketch_add(s2, solid_engine::Outline::Circle { center: [10., -20.], radius: 5. }).unwrap();
        let (left_at, right_at) = ([-22.5, -20., 20.], [32.5, -20., 20.]);
        picks.push((Kind::Left, left_at, name_at(app, left_at)));
        picks.push((Kind::Right, right_at, name_at(app, right_at)));
        hand = vec![(left_at, 55.), (right_at, 35.)];
    }
    let mesh = exact_input(app, cut);
    for &(at, length) in &hand {
        let e = mesh.edge_at(at).unwrap() as usize;
        assert!((mesh.edge_info[e].length - length).abs() < 1e-9, "the piece at {at:?} is {} mm, by hand {length}", mesh.edge_info[e].length);
    }
    Block { cut, mesh, saved: picks, hand }
}

/// One state of the table: the stored set, in its order, the places in it (ascending) of the
/// picks this edit has already taken away, and whether the first split pick has already been
/// answered by a click on its first piece (N-270).
#[derive(Clone, Debug)]
struct State { set: Vec<Kind>, away: Vec<usize>, answered: bool }

/// Every ordered set of one, two and three of `kinds`, each with nothing, each one and each two
/// of its picks taken away.
fn states(kinds: &[Kind], sizes: &[usize]) -> Vec<State> {
    fn sets(kinds: &[Kind], k: usize, prefix: &mut Vec<Kind>, out: &mut Vec<Vec<Kind>>) {
        if prefix.len() == k { out.push(prefix.clone()); return; }
        for &kind in kinds {
            if prefix.contains(&kind) { continue; }
            prefix.push(kind);
            sets(kinds, k, prefix, out);
            prefix.pop();
        }
    }
    let mut all = vec![];
    for &k in sizes {
        let mut out = vec![];
        sets(kinds, k, &mut vec![], &mut out);
        for set in out {
            let mut aways = vec![vec![]];
            aways.extend((0..k).map(|i| vec![i]));
            for i in 0..k { for j in i + 1..k { aways.push(vec![i, j]); } }
            all.extend(aways.into_iter().map(|away| State { set: set.clone(), away, answered: false }));
            all.push(State { set: set.clone(), away: vec![], answered: true });
        }
    }
    all
}

/// The ordinal words a sentence names a lost edge by, from the carried-out facts.
fn which(ks: &[usize]) -> String {
    const ORD: [&str; 5] = ["first", "second", "third", "fourth", "fifth"];
    let names: Vec<_> = ks.iter().map(|&k| ORD[k]).collect();
    match &names[..] {
        [a] => format!("the {a}"),
        [rest @ .., last] => format!("the {} and {last}", rest.join(", ")),
        [] => String::new(),
    }
}

/// The table's run over one tool and one part of the states.
struct Table<'a> {
    cx: Cx,
    app: App,
    block: &'a Block,
    row: ItemId,
    round: bool,
    faults: Vec<String>,
    promises: usize,
    /// The picks this copy took away by a click, with the edge each was lit as.
    taken: Vec<(Kind, u32)>,
    /// The piece whose click answered the first split pick in this state, if one did.
    answered: Option<u32>,
}

impl Table<'_> {
    fn hit(&self, e: u32) -> PickedPart {
        PickedPart { body: self.block.cut, part: Part::Edge(e), point: self.block.mesh.edge_info[e as usize].middle, normal: [0., 1., 0.] }
    }

    fn status(&self) -> String { status(&self.app, &self.cx) }

    fn edit(&self) -> &EdgeEdit { self.app.s.edge_edit.as_ref().unwrap() }

    /// The names the set holds, in its order.
    fn names(&self) -> Vec<Option<PickName>> { self.edit().set().iter().map(|s| s.name.clone()).collect() }

    /// The edges of the body lit as the set.
    fn lit(&self) -> Vec<u32> {
        self.app.s.inputs().parts().iter().filter_map(|p| match p.part { Part::Edge(e) => Some(e), _ => None }).collect()
    }

    /// Edges entered on a copy of the state: the row as the state stores it, and each pick it
    /// takes away clicked on its lit edge. A state a click cannot make is said as what it is.
    fn enter(&mut self, state: &State) -> Result<(), String> {
        if self.app.s.edge_edit.is_some() {
            self.app.handle_event(&mut self.cx, &Event::KeyDown(KeyEvent { key_code: KeyCode::Escape, modifiers: Default::default(), is_repeat: false, time: 0. }));
        }
        // The body before the feature, drawn exactly, as the display worker gives it.
        self.app.s.accept_body(self.block.cut, Ok(self.block.mesh.clone()));
        self.app.s.set_input_rows(vec![self.row]);
        self.app.command(&mut self.cx, Command::EditEdges);
        if self.app.s.edge_edit.is_none() { return Err(format!("Edges did not start: {}", self.status())); }
        self.taken.clear();
        self.answered = None;
        for &place in &state.away {
            let kind = state.set[place];
            let name = self.block.saved.iter().find(|p| p.0 == kind).unwrap().2.clone();
            let set = self.names();
            let Some(at) = set.iter().position(|n| n.as_ref() == Some(&name)) else { return Err(format!("{kind:?} is no longer in the set")) };
            let Some((e, _)) = self.edit().found.get(at).and_then(|f| f.lit()) else {
                // A lost pick is taken away by Take Away Lost, which takes the first lost one.
                let first = self.edit().found.iter().position(|f| matches!(f, StoredEdge::Lost(_)));
                if first != Some(at) { return Err(format!("{kind:?} is lost and not the first lost: no click or press takes it away")); }
                self.app.command(&mut self.cx, Command::TakeAwayLostEdge);
                let said = self.status();
                if !said.starts_with("Took away the lost edge") { return Err(format!("taking {kind:?} away is refused: {said:?}")); }
                continue;
            };
            let said = { let hit = self.hit(e); self.app.command(&mut self.cx, Command::Part(Some(hit), false)); self.status() };
            if !said.starts_with("Took away ") { return Err(format!("taking {kind:?} away is refused: {said:?}")); }
            self.taken.push((kind, e));
        }
        if state.answered {
            let Some((_, pieces)) = self.edit().lost_places().into_iter().find(|(_, p)| !p.is_empty()) else {
                return Err("no pick has split, so none is answered by a click".into());
            };
            let hit = self.hit(pieces[0]);
            self.answered = Some(pieces[0]);
            self.app.command(&mut self.cx, Command::Part(Some(hit), false));
            let said = self.status();
            if !said.contains("It takes the place of the edge that had split") { return Err(format!("the first split pick's first piece: {said:?}")); }
        }
        Ok(())
    }

    /// The hint after a click that left its edge lit: that edge, its length the mesh's.
    fn hint_names(&mut self, cell: &str, e: u32) {
        let length = self.block.mesh.edge_info[e as usize].length;
        let hint = self.app.ui.label(&self.cx, ids!(hint)).text();
        if !hint.starts_with("Edge of ") || !hint.contains(&format!(", {} mm.", show_number(length))) {
            self.faults.push(format!("{cell}: the hint says {hint:?} after a click on the {} mm edge", show_number(length)));
        }
        if let Some(&(_, by_hand)) = self.block.hand.iter().find(|(at, _)| self.block.mesh.edge_at(*at) == Some(e)) {
            if !hint.contains(&format!(", {} mm.", show_number(by_hand))) { self.faults.push(format!("{cell}: the hint says {hint:?}, the piece is {by_hand} mm by hand")); }
        }
    }

    /// The panel after a click: its count is the set's, its total the lit edges' lengths.
    fn panel_holds(&mut self, cell: &str) {
        let edit = self.edit();
        let expected = solid_model::FinishEdges::edit_count(edit.edge_count(), edit.lost_count());
        let counted = count(&self.app, &self.cx);
        if counted != expected { self.faults.push(format!("{cell}: the panel counts {counted:?}, the set {expected:?}")); }
        let lit = self.lit();
        let total: f64 = lit.iter().map(|&e| self.block.mesh.edge_info[e as usize].length).sum();
        let note = self.app.ui.label(&self.cx, ids!(selection_note)).text();
        let n = lit.len();
        let words = format!("{n} edge{}, {} mm in all", if n == 1 { "" } else { "s" }, show_within(total, None));
        if n > 0 && !note.contains(&words) { self.faults.push(format!("{cell}: the panel says {note:?}, the lit edges {words:?}")); }
    }

    /// One state: what the status says, and every promise it makes carried out on copies.
    fn state(&mut self, state: &State) {
        let tool = if self.round { "Fillet" } else { "Chamfer" };
        let cell = format!("{tool}, {:?}, {:?} taken away{}", state.set, state.away.iter().map(|&i| state.set[i]).collect::<Vec<_>>(),
            if state.answered { ", the first split pick answered by a click" } else { "" });
        if let Err(what) = self.enter(state) { eprintln!("{cell}: cannot be made by a click: {what}"); return; }
        if state.answered {
            // The click that answered the first split pick left its piece lit: the hint names it.
            if let Some(e) = self.answered { self.hint_names(&cell, e); }
        }
        let said = self.status();
        eprintln!("{cell}: {said}");
        let edit = self.edit();
        let lost = edit.lost_places();
        let count_now = edit.edge_count();
        let n = lost.len();
        // A click on each piece of each lost pick, each on a copy of the state.
        let mut takes = vec![false; n];
        let mut puts = vec![false; n];
        for (k, (_, pieces)) in lost.iter().enumerate() {
            for &piece in pieces {
                let cell = format!("{cell}, a click on piece {piece} of lost edge {}", k + 1);
                if let Err(what) = self.enter(state) { self.faults.push(format!("{cell}: the copy: {what}")); continue; }
                let edges = self.app.s.edited_edges().unwrap();
                let answer = self.app.s.click_answer(&edges, &self.block.mesh, piece, self.block.mesh.edge_info[piece as usize].middle);
                let (before, stored, out) = (self.names(), self.edit().stored.clone(), self.edit().out.clone());
                let added: Vec<Option<PickName>> = self.edit().added.iter().map(|s| s.name.clone()).collect();
                let hit = self.hit(piece);
                self.app.command(&mut self.cx, Command::Part(Some(hit), false));
                let receipt = self.status();
                self.promises += 1;
                // A piece this edit took away, picked by its own ends, is put back as it was
                // stored (the behaviour, not the answer: N-238's exception).
                if self.taken.iter().any(|&(k, e)| e == piece && !k.whole()) && !receipt.contains(" Put back in ") {
                    self.faults.push(format!("{cell}: the piece taken away by its own name is not put back: {receipt:?}"));
                }
                let expected: Vec<Option<PickName>> = match &answer {
                    ClickAnswer::TakesPlace(i, slot) => {
                        if let Some(t) = lost.iter().position(|(at, _)| at == i) { takes[t] = true; }
                        if !receipt.contains("It takes the place of the edge that had split") { self.faults.push(format!("{cell}: takes a place, and says {receipt:?}")); }
                        before.iter().enumerate().filter(|(j, _)| j != i).map(|(_, n)| n.clone()).chain([slot.name.clone()]).collect()
                    }
                    ClickAnswer::PutBack(back) => {
                        puts[k] = true;
                        if !receipt.contains(" Put back in ") { self.faults.push(format!("{cell}: puts back, and says {receipt:?}")); }
                        let mut out = out.clone();
                        for &b in back { out[b] = false; }
                        stored.iter().zip(&out).filter(|(_, o)| !**o).map(|(s, _)| s.name.clone()).chain(added).collect()
                    }
                    other => { self.faults.push(format!("{cell}: BRING BACK: a piece of a lost pick answers {other:?}: {receipt:?}")); continue; }
                };
                let after = self.names();
                if after != expected { self.faults.push(format!("{cell}: the set after {:?} is {} names, not as the answer said ({} names)", answer_kind(&answer), after.len(), expected.len())); }
                if !self.lit().contains(&piece) { self.faults.push(format!("{cell}: BRING BACK: the piece clicked is not lit after {:?}", answer_kind(&answer))); }
                self.panel_holds(&cell);
                self.hint_names(&cell, piece);
            }
        }
        // Take Away Lost pressed until it takes none.
        let mut presses = 0;
        if self.enter(state).is_ok() {
            loop {
                let (count, lost_n) = (self.edit().edge_count(), self.edit().lost_count());
                self.app.command(&mut self.cx, Command::TakeAwayLostEdge);
                let receipt = self.status();
                if receipt.starts_with("Took away the lost edge") {
                    presses += 1;
                    self.promises += 1;
                    let (c, l) = (self.edit().edge_count(), self.edit().lost_count());
                    if (c, l) != (count - 1, lost_n - 1) { self.faults.push(format!("{cell}: press {presses} leaves {c} edges, {l} lost, from {count} and {lost_n}")); }
                } else {
                    if !receipt.contains("needs an edge") && !receipt.contains("is lost") { self.faults.push(format!("{cell}: a press says {receipt:?}")); }
                    break;
                }
                if presses > 4 { self.faults.push(format!("{cell}: Take Away Lost does not stop")); break; }
            }
        }
        let stays: Vec<usize> = (0..n).filter(|&k| !takes[k] && !puts[k]).collect();
        let tp: Vec<usize> = (0..n).filter(|&k| takes[k]).collect();
        // Every clause present exactly when its fact holds.
        let has = |w: &str| said.contains(w);
        if n == 0 {
            if has(" lost. ") || has(" lost;") { self.faults.push(format!("{cell}: none lost, and Edges says {said:?}")); }
            return;
        }
        if (has("takes its place") || has("takes that edge's place")) != !tp.is_empty() { self.faults.push(format!("{cell}: pieces take a place for {tp:?}; Edges says {said:?}")); }
        // One lost pick: its pieces; several, each answered: a lost edge's pieces, that edge's place.
        if n == 1 && !tp.is_empty() && !has("of its pieces takes its place") { self.faults.push(format!("{cell}: the one lost pick's pieces take its place; Edges says {said:?}")); }
        if n > 1 && tp.len() == n && !has("of the pieces of a lost edge takes that edge's place") { self.faults.push(format!("{cell}: each of the {n} lost picks is answered by its own pieces; Edges says {said:?}")); }
        if n > 1 && !tp.is_empty() && tp.len() < n && !has(&format!("pieces of {} takes its place", which(&tp))) { self.faults.push(format!("{cell}: pieces take the place of {}; Edges says {said:?}", which(&tp))); }
        if has("puts it back") != puts.contains(&true) { self.faults.push(format!("{cell}: a piece is put back: {}; Edges says {said:?}", puts.contains(&true))); }
        if has(" as saved") != !stays.is_empty() { self.faults.push(format!("{cell}: no click answers {stays:?}; Edges says {said:?}")); }
        if n > 1 && !stays.is_empty() && stays.len() < n && !has(&format!("{} stay", which(&stays))) { self.faults.push(format!("{cell}: {} stay as saved; Edges says {said:?}", which(&stays))); }
        let take = match (presses, n) {
            (0, _) => None,
            (_, 1) => Some("Take Away Lost takes it out"),
            (p, n) if p == n => Some("Take Away Lost takes them out, one a press"),
            (p, n) if p + 1 == n => Some("Take Away Lost takes out all but the last, one a press"),
            _ => Some("Take Away Lost takes out the first"),
        };
        match take {
            Some(t) => if !has(t) { self.faults.push(format!("{cell}: {presses} presses take one each; Edges says {said:?}")); },
            None if has("until another edge is added and Take Away Lost takes it out") => {
                // Carried out: an edge added, then a press takes the lost one.
                if self.enter(state).is_ok() {
                    let other = (0..self.block.mesh.edge_info.len() as u32).find(|&e| {
                        let edges = self.app.s.edited_edges().unwrap();
                        matches!(self.app.s.click_answer(&edges, &self.block.mesh, e, self.block.mesh.edge_info[e as usize].middle), ClickAnswer::Added(_))
                    }).unwrap();
                    let hit = self.hit(other);
                    self.app.command(&mut self.cx, Command::Part(Some(hit), false));
                    self.hint_names(&cell, other);
                    self.app.command(&mut self.cx, Command::TakeAwayLostEdge);
                    self.promises += 1;
                    if !self.status().starts_with("Took away the lost edge") { self.faults.push(format!("{cell}: an edge added, Take Away Lost says {:?}", self.status())); }
                }
            }
            None => if has("Take Away Lost") { self.faults.push(format!("{cell}: no press takes one; Edges says {said:?}")); },
        }
        if count_now == 0 { self.faults.push(format!("{cell}: an empty set")); }
        // "Stays as saved": a click on every edge of the body, each on a copy, leaves the pick
        // in the set and lost.
        for &k in &stays {
            let (place, _) = lost[k];
            let Some(name) = self.edit_names_at(state, place) else { continue };
            for e in 0..self.block.mesh.edge_info.len() as u32 {
                if self.enter(state).is_err() { continue; }
                let hit = self.hit(e);
                self.app.command(&mut self.cx, Command::Part(Some(hit), false));
                self.promises += 1;
                let names = self.names();
                let held = names.iter().position(|n| *n == name);
                let lost_still = held.is_some_and(|at| matches!(self.edit().found.get(at), Some(StoredEdge::Lost(_))));
                if !lost_still { self.faults.push(format!("{cell}: lost edge {} stays as saved, and a click on edge {e} changes it ({:?})", k + 1, self.status())); }
            }
        }
    }

    /// The name at `place` of the state's set as entered.
    fn edit_names_at(&mut self, state: &State, place: usize) -> Option<Option<PickName>> {
        self.enter(state).ok()?;
        self.names().get(place).cloned()
    }
}


fn answer_kind(a: &ClickAnswer) -> &'static str {
    match a {
        ClickAnswer::Refused => "Refused", ClickAnswer::TakenOut { .. } => "TakenOut", ClickAnswer::Every => "Every",
        ClickAnswer::PutBack(_) => "PutBack", ClickAnswer::TakesPlace(..) => "TakesPlace", ClickAnswer::Added(_) => "Added",
        ClickAnswer::AlreadyIn => "AlreadyIn", ClickAnswer::NotAnEdge => "NotAnEdge",
    }
}

/// The table over one tool and some of the states of one block, with how many states and
/// carried-out promises it ran.
fn table(round: bool, three: bool, kinds: &[Kind], sizes: &[usize], first: Option<&[Kind]>) -> (usize, usize, Vec<String>) {
    let (cx, mut app) = widget_tree_without_a_window();
    let block = block(&mut app, three);
    let mut states = states(kinds, sizes);
    if let Some(first) = first { states.retain(|s| first.contains(&s.set[0])); }
    let mut t = Table { cx, app, block: &block, row: ItemId::default(), round, faults: vec![], promises: 0, taken: vec![], answered: None };
    let mut made = 0;
    for state in &states {
        // The row as the state stores it, made anew.
        let old = t.row;
        if t.app.s.edge_edit.is_some() {
            t.app.handle_event(&mut t.cx, &Event::KeyDown(KeyEvent { key_code: KeyCode::Escape, modifiers: Default::default(), is_repeat: false, time: 0. }));
        }
        if t.app.s.doc.item(old).is_some() { t.app.s.doc.delete_rows(&[old], &std::collections::HashSet::new()).unwrap(); }
        let picks: Vec<_> = state.set.iter().map(|k| block.saved.iter().find(|p| p.0 == *k).unwrap().clone()).collect();
        let points = picks.iter().map(|p| p.1).collect();
        let f = if round { t.app.s.doc.fillet(block.cut, 1., points) } else { t.app.s.doc.chamfer(block.cut, 1., points) }.unwrap();
        t.app.s.doc.set_pick_names(f, picks.into_iter().map(|p| Some(p.2)).collect());
        t.app.s.accept_body(block.cut, Ok(block.mesh.clone()));
        t.row = f;
        t.state(state);
        made += 1;
    }
    (made, t.promises, t.faults)
}

fn holds(name: &str, (states, promises, faults): (usize, usize, Vec<String>)) {
    eprintln!("{name}: {states} states, {promises} promises carried out, {} faults", faults.len());
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}

const THREE: [Kind; 7] = [Kind::Whole, Kind::Left, Kind::Middle, Kind::Right, Kind::Rim, Kind::Bottom, Kind::BottomLeft];

/// What Edges says before a click, asked of the click's own decision (N-267), held by every
/// state of review AL's block (a 100 mm front edge cut into 18, 27 and 35 mm, the whole name
/// without ends, each piece by its ends, a rim whose hole is deleted; and the bottom front
/// edge, cut by the same circles, its whole name and its left piece: N-270), stored sets of one, two
/// and three of them in every order, with nothing, each one and each two taken away, for a
/// Fillet and a Chamfer; and `tag42`'s two pieces (a whole name beside a piece) in both stored
/// orders. Each state: every clause of the closing sentence present exactly when its fact
/// holds, the facts carried out on copies of the state (each piece of each lost pick clicked:
/// the set after it as the answer said, the receipt of its kind, the piece lit, the panel's
/// count and total length, the hint's length the piece's; Take Away Lost pressed until it takes
/// none; for a pick said to stay as saved, a click on every edge of the body leaves it in the
/// set and lost; for "until another edge is added", an edge added and a press). A state a click
/// cannot make (a pick taken away that is lost, or the last edge) is printed as what it is.
#[test]
fn every_promise_edges_makes_before_a_click_is_carried_out_one_and_two_picks() {
    holds("one and two, Fillet", table(true, true, &THREE, &[1, 2], None));
    holds("one and two, Chamfer", table(false, true, &THREE, &[1, 2], None));
    holds("tag42's kind, Fillet", table(true, false, &[Kind::Whole, Kind::Left], &[2], None));
    holds("tag42's kind, Fillet, right", table(true, false, &[Kind::Whole, Kind::Right], &[2], None));
    holds("tag42's kind, Chamfer", table(false, false, &[Kind::Whole, Kind::Left], &[2], None));
    holds("tag42's kind, Chamfer, right", table(false, false, &[Kind::Whole, Kind::Right], &[2], None));
}

#[test]
fn every_promise_edges_makes_before_a_click_is_carried_out_three_picks_fillet_a() {
    holds("three, Fillet, a", table(true, true, &THREE, &[3], Some(&[Kind::Whole, Kind::Left, Kind::Bottom])));
}

#[test]
fn every_promise_edges_makes_before_a_click_is_carried_out_three_picks_fillet_b() {
    holds("three, Fillet, b", table(true, true, &THREE, &[3], Some(&[Kind::Middle, Kind::Right, Kind::Rim, Kind::BottomLeft])));
}

#[test]
fn every_promise_edges_makes_before_a_click_is_carried_out_three_picks_chamfer_a() {
    holds("three, Chamfer, a", table(false, true, &THREE, &[3], Some(&[Kind::Whole, Kind::Left, Kind::Bottom])));
}

#[test]
fn every_promise_edges_makes_before_a_click_is_carried_out_three_picks_chamfer_b() {
    holds("three, Chamfer, b", table(false, true, &THREE, &[3], Some(&[Kind::Middle, Kind::Right, Kind::Rim, Kind::BottomLeft])));
}
