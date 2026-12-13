//! refgone2 round 8 (N-267): what Edges says before a click is asked of the click's own
//! decision, and every promise it makes is carried out on real documents. Round 9 (N-275): a
//! click is a statement about the edge clicked, and every click the table makes is checked on
//! the drawing, not on the answer: a lit edge clicked is dark afterwards and an unlit one lit
//! (unless the click is refused, and says so); every other edge whose light changed is named in
//! the receipt; the panel's total is the lit edges' lengths by hand; and the closing sentence of
//! the status is asserted whole against one the table builds from what the clicks did.
use super::*;
use crate::fields::{show_number, show_within};
use std::collections::BTreeSet;

/// The kinds of stored pick the blocks give: the whole top front edge (saved without ends, the
/// one edge between its two faces when picked), each of its pieces by its ends, the rims of
/// holes since deleted (gone: `Rim`, and the four more of six losses, `Hole`); a second edge that has split (N-270), the whole bottom front
/// edge, cut by the same circles, with its left piece by its ends; and `Other`, an edge that has
/// nothing to do with the loss (the block's top left edge), which a state adds by a click.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Kind { Whole, Left, Middle, Right, Fourth, Rim, Hole(u8), Bottom, BottomLeft, Other }

impl Kind {
    /// A whole edge saved without ends, which the block splits.
    fn whole(self) -> bool { matches!(self, Kind::Whole | Kind::Bottom) }
}

/// The blocks: `tag42`'s kind (the front edge in two pieces), review AL's seventh read's (three
/// pieces, and the bottom front edge split as well), a fourth piece, and six losses (the three
/// pieces' block with five holes whose rims are picked and deleted).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape { Two, Three, Four, Six }

/// The block, its body before the feature drawn exactly, each kind of pick it gives with the
/// point it is stored at (`Other` by the point a click hits), and the hand length of each edge
/// a state can light.
struct Block {
    cut: ItemId,
    mesh: Arc<Mesh>,
    saved: Vec<(Kind, P3, Option<PickName>)>,
    hand: Vec<(P3, f64)>,
    /// The edges that are pieces of a whole edge that has split.
    pieces: Vec<u32>,
}

impl Block {
    fn at(&self, kind: Kind) -> P3 { self.saved.iter().find(|p| p.0 == kind).unwrap().1 }

    /// An edge's length by hand, where the table knows it.
    fn by_hand(&self, e: u32) -> Option<f64> {
        self.hand.iter().find(|(at, _)| self.mesh.edge_at(*at) == Some(e)).map(|(_, l)| *l)
    }
}

/// A 100 x 40 x 20 block. `Three`: review AL's seventh read's block, a hole at (0, 8) whose rim
/// is picked and then deleted, the front edge cut by circles of radius 5 at x -27 and 10 into
/// pieces of 18, 27 and 35 mm (left, middle, right), each named by its ends once it is made.
/// `Four`: the same with a circle at x 30, so the right piece is 15 to 25 (10 mm) and a fourth
/// 35 to 50 (15 mm). `Six`: the three pieces' block with four more holes (radius 3 at x -40,
/// -20, 20, 40), each rim picked and its hole deleted. `Two`: `tag42`'s kind, one circle at x
/// 10, pieces of 55 and 35 mm (left, right).
fn block_of(app: &mut App, shape: Shape) -> Block {
    use solid_model::CombineMode;
    let d = &mut app.s.doc;
    let s1 = d.add_sketch(solid_engine::Plane::Xy);
    d.sketch_add(s1, solid_engine::Outline::Rect { center: [0., 0.], size: [100., 40.] }).unwrap();
    let e1 = d.extrude(s1, 20.).unwrap();
    let s2 = d.add_sketch(solid_engine::Plane::Xy);
    let holes: Vec<([f64; 2], f64)> = match shape {
        Shape::Two => vec![([0., 12.], 5.)],
        Shape::Three | Shape::Four => vec![([0., 8.], 5.)],
        Shape::Six => vec![([0., 8.], 5.), ([-40., 8.], 3.), ([-20., 8.], 3.), ([20., 8.], 3.), ([40., 8.], 3.)],
    };
    for &(center, radius) in &holes { d.sketch_add(s2, solid_engine::Outline::Circle { center, radius }).unwrap(); }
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
    let other_at = [-50., 0., 20.];
    let mut hand = vec![(other_at, 40.)];
    let circle = |app: &mut App, x: f64| app.s.doc.sketch_add(s2, solid_engine::Outline::Circle { center: [x, -20.], radius: 5. }).unwrap();
    if shape == Shape::Two {
        circle(app, 10.);
        let (left_at, right_at) = ([-22.5, -20., 20.], [32.5, -20., 20.]);
        picks.push((Kind::Left, left_at, name_at(app, left_at)));
        picks.push((Kind::Right, right_at, name_at(app, right_at)));
        hand.extend([(left_at, 55.), (right_at, 35.)]);
    } else {
        for (k, &(center, radius)) in holes.iter().enumerate() {
            let rim_at = [center[0] + radius, center[1], 20.];
            picks.push((if k == 0 { Kind::Rim } else { Kind::Hole(k as u8) }, rim_at, name_at(app, rim_at)));
        }
        let bottom_at = [0., -20., 0.];
        let bottom = name_at(app, bottom_at);
        assert!(bottom.ends.is_empty(), "the whole bottom edge is saved without ends");
        picks.push((Kind::Bottom, bottom_at, bottom));
        circle(app, -27.);
        let left_at = [-41., -20., 20.];
        picks.push((Kind::Left, left_at, name_at(app, left_at)));
        let bottom_left_at = [-41., -20., 0.];
        picks.push((Kind::BottomLeft, bottom_left_at, name_at(app, bottom_left_at)));
        circle(app, 10.);
        let middle_at = [-8.5, -20., 20.];
        picks.push((Kind::Middle, middle_at, name_at(app, middle_at)));
        hand.extend([(left_at, 18.), (middle_at, 27.), (bottom_left_at, 18.), ([-8.5, -20., 0.], 27.)]);
        if shape == Shape::Four {
            circle(app, 30.);
            let (right_at, fourth_at) = ([20., -20., 20.], [42.5, -20., 20.]);
            picks.push((Kind::Right, right_at, name_at(app, right_at)));
            picks.push((Kind::Fourth, fourth_at, name_at(app, fourth_at)));
            hand.extend([(right_at, 10.), (fourth_at, 15.), ([20., -20., 0.], 10.), ([42.5, -20., 0.], 15.)]);
        } else {
            let right_at = [32.5, -20., 20.];
            picks.push((Kind::Right, right_at, name_at(app, right_at)));
            hand.extend([(right_at, 35.), ([32.5, -20., 0.], 35.)]);
        }
        for &(center, _) in &holes {
            let (hole, _) = circle_of(&app.s.doc, s2, center);
            app.s.doc.sketch_remove_curve(s2, hole).unwrap();
        }
    }
    let mut saved: Vec<(Kind, P3, Option<PickName>)> = picks.into_iter().map(|(k, p, n)| (k, p, Some(n))).collect();
    saved.push((Kind::Other, other_at, None));
    let mesh = exact_input(app, cut);
    for &(at, length) in &hand {
        let e = mesh.edge_at(at).unwrap() as usize;
        assert!((mesh.edge_info[e].length - length).abs() < 1e-9, "the edge at {at:?} is {} mm, by hand {length}", mesh.edge_info[e].length);
    }
    // The pieces: every edge of the front lines (top and bottom) but the block's own, by hand.
    let pieces = hand.iter().filter(|(at, _)| at[1] == -20.).map(|(at, _)| mesh.edge_at(*at).unwrap()).collect();
    Block { cut, mesh, saved, hand, pieces }
}

/// One state of the table: the stored set, in its order; the edges a click adds after Edges
/// starts (an edge that has nothing to do with the loss); the places (in the stored set, then
/// the added) of the picks taken away, in the order they are taken; and whether the first split
/// pick has then been answered by a click on its first piece (N-270).
#[derive(Clone, Debug)]
struct State { set: Vec<Kind>, add: Vec<Kind>, away: Vec<usize>, answered: bool }

/// Every ordered set of `sizes` of `kinds`, each with nothing taken away, each one, and each two
/// in either order; and the first split pick answered by a click; the edges in `add` added
/// first.
fn states(kinds: &[Kind], sizes: &[usize], add: &[Kind]) -> Vec<State> {
    fn sets(kinds: &[Kind], k: usize, prefix: &mut Vec<Kind>, out: &mut Vec<Vec<Kind>>) {
        if prefix.len() == k { out.push(prefix.clone()); return; }
        for &kind in kinds {
            if prefix.contains(&kind) { continue; }
            prefix.push(kind);
            sets(kinds, k, prefix, out);
            prefix.pop();
        }
    }
    let mut out = vec![];
    for &k in sizes { sets(kinds, k, &mut vec![], &mut out); }
    out.into_iter().flat_map(|set| aways(set, add)).collect()
}

/// A set's states: nothing taken away, each place, each two places in either order, and the
/// first split pick answered.
fn aways(set: Vec<Kind>, add: &[Kind]) -> Vec<State> {
    let places = set.len() + add.len();
    let mut aways = vec![vec![]];
    aways.extend((0..places).map(|i| vec![i]));
    for i in 0..places { for j in 0..places { if i != j { aways.push(vec![i, j]); } } }
    let state = |away: Vec<usize>, answered| State { set: set.clone(), add: add.to_vec(), away, answered };
    let mut all: Vec<State> = aways.into_iter().map(|away| state(away, false)).collect();
    all.push(state(vec![], true));
    all
}

/// The ordinal words a sentence names a lost edge by: the first five by word, then by number.
fn ordinal(k: usize) -> String {
    match k { 0 => "first".into(), 1 => "second".into(), 2 => "third".into(), 3 => "fourth".into(), 4 => "fifth".into(), _ => format!("lost edge {}", k + 1) }
}

/// "the first", "the first and third", "the first, second and third".
fn which(ks: &[usize]) -> String {
    let words: Vec<String> = ks.iter().map(|&k| ordinal(k)).collect();
    match words.split_last() {
        None => String::new(),
        Some((last, [])) => format!("the {last}"),
        Some((last, rest)) => format!("the {} and {last}", rest.join(", ")),
    }
}

/// What the clicks and presses did to the lost picks of a state, carried out on copies.
#[derive(Default)]
struct Facts {
    /// Per lost pick, in the set's order: a click on one of its pieces took its place; put back
    /// a pick taken away; a click on a lit piece took it out with that piece.
    takes: Vec<bool>,
    puts: Vec<bool>,
    going: Vec<bool>,
    /// How many pieces' clicks put back a pick taken away.
    put_pieces: usize,
    /// How many presses of Take Away Lost in a row each took one out.
    presses: usize,
}

/// The closing clause of the status, built by the table from what the clicks did (finding 5:
/// asserted whole, never by a fragment): one lost edge or several, "the piece" or "a piece",
/// "it" or "them".
fn closing(f: &Facts) -> String {
    let n = f.takes.len();
    let single = n == 1;
    let of = |p: &dyn Fn(usize) -> bool| -> Vec<usize> { (0..n).filter(|&k| p(k)).collect() };
    let put = f.puts.iter().any(|p| *p);
    let takes = of(&|k| f.takes[k]);
    let going = of(&|k| f.going[k]);
    let stays = of(&|k| !f.takes[k] && !f.puts[k] && !f.going[k]);
    let mut said: Vec<String> = vec![];
    if put {
        let piece = if f.put_pieces == 1 { "the piece" } else { "a piece" };
        said.push(format!("a click on {piece} taken away puts it back"));
    }
    if !takes.is_empty() {
        let one = if put { "another" } else { "one" };
        said.push(if single {
            format!("a click on {one} of its pieces takes its place")
        } else if takes.len() == n {
            format!("a click on {one} of the pieces of a lost edge takes that edge's place")
        } else {
            format!("a click on {one} of the pieces of {} takes its place", which(&takes))
        });
    }
    if !going.is_empty() {
        said.push(if single {
            "a click on a lit piece takes it out with that piece".to_string()
        } else if going.len() == n {
            "a click on a lit piece of a lost edge takes that edge out with it".to_string()
        } else {
            format!("a click on a lit piece of {} takes that edge out with it", which(&going))
        });
    }
    let press = match f.presses {
        0 => None,
        _ if single => Some("Take Away Lost takes it out".to_string()),
        p if p >= n => Some("Take Away Lost takes them out, one a press".to_string()),
        p if p + 1 == n => Some("Take Away Lost takes out all but the last, one a press".to_string()),
        p => Some(format!("Take Away Lost takes out the first {p}, one a press")),
    };
    if stays.is_empty() {
        let words = said.join("; ");
        return match press {
            Some(p) if single => format!("{words}, or {p}"),
            Some(p) => format!("{words}; {p}"),
            None => words,
        };
    }
    if single {
        said.push(match press {
            Some(_) => "it stays as saved until Take Away Lost takes it out".to_string(),
            None => "it stays as saved until another edge is added and Take Away Lost takes it out".to_string(),
        });
    } else {
        let subject = if stays.len() == n { "they stay".to_string() } else { format!("{} {}", which(&stays), if stays.len() == 1 { "stays" } else { "stay" }) };
        said.push(format!("{subject} as saved"));
        said.extend(press);
    }
    said.join("; ")
}

/// A click on a copy of a state, as the drawing showed it before and after.
struct Click {
    receipt: String,
    after: BTreeSet<u32>,
    names_before: Vec<Option<PickName>>,
    names_after: Vec<Option<PickName>>,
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
    /// The states not made by one act or two from entry, each with why.
    unmade: Vec<String>,
    /// The picks this copy took away by a click, with the edge each was lit as.
    taken: Vec<(Kind, u32)>,
    /// The piece whose click answered the first split pick in this state, if one did.
    answered: Option<u32>,
    /// Whether the last entry took a lost pick away by two clicks, and how many states were made so.
    by_two: bool,
    twice: usize,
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
    fn lit(&self) -> BTreeSet<u32> {
        self.app.s.inputs().parts().iter().filter_map(|p| match p.part { Part::Edge(e) => Some(e), _ => None }).collect()
    }

    fn length(&self, e: u32) -> f64 { self.block.by_hand(e).unwrap_or(self.block.mesh.edge_info[e as usize].length) }

    fn click_edge(&mut self, e: u32) -> String {
        let hit = self.hit(e);
        self.app.command(&mut self.cx, Command::Part(Some(hit), false));
        self.status()
    }

    /// Edges entered on a copy of the state: the row as the state stores it, the edges it adds
    /// clicked, and each pick it takes away clicked on its lit edge (a lost one pressed away
    /// when it is the first lost, else by two clicks on its first piece). A state not made so is
    /// said as what it is.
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
        self.by_two = false;
        let mut added = vec![];
        for &kind in &state.add {
            let e = self.block.mesh.edge_at(self.block.at(kind)).unwrap();
            let said = self.click_edge(e);
            if !said.contains(" Added to ") { return Err(format!("adding {kind:?} says {said:?}")); }
            added.push((kind, self.names().last().cloned().unwrap()));
        }
        for &place in &state.away {
            let (kind, name) = match state.set.get(place) {
                Some(&kind) => (kind, self.block.saved.iter().find(|p| p.0 == kind).unwrap().2.clone()),
                None => added[place - state.set.len()].clone(),
            };
            let set = self.names();
            let Some(at) = set.iter().position(|n| *n == name) else { return Err(format!("{kind:?} went out of the set with an earlier click")) };
            let Some((e, _)) = self.edit().found.get(at).and_then(|f| f.lit()) else {
                // A lost pick is taken away by Take Away Lost, which takes the first lost one.
                let first = self.edit().found.iter().position(|f| matches!(f, StoredEdge::Lost(_)));
                if first != Some(at) {
                    // Two clicks take a lost pick that has split away when it is the first that
                    // has: a piece takes its place, and a second click on that piece takes it out.
                    self.two_clicks(kind, at)?;
                    continue;
                }
                self.app.command(&mut self.cx, Command::TakeAwayLostEdge);
                let said = self.status();
                if !said.starts_with("Took away the lost edge") { return Err(format!("taking {kind:?} away is refused: {said:?}")); }
                continue;
            };
            let said = self.click_edge(e);
            if !said.starts_with("Took away ") { return Err(format!("taking {kind:?} away is refused: {said:?}")); }
            self.taken.push((kind, e));
        }
        if state.answered {
            let Some((_, pieces)) = self.edit().lost_places().into_iter().find(|(_, p)| !p.is_empty()) else {
                return Err("no pick has split, so none is answered by a click".into());
            };
            self.answered = Some(pieces[0]);
            let said = self.click_edge(pieces[0]);
            if !said.contains("It takes the place of the edge that had split") { return Err(format!("the first split pick's first piece: {said:?}")); }
        }
        Ok(())
    }

    /// A lost pick at `at` of the set, not the first lost, taken away by two clicks (review AL's
    /// ninth read: `new-mix`, `new-mixrear`): its first piece clicked takes its place, and a
    /// second click on that piece takes the piece out; the set afterwards is the set before
    /// without that pick, and nothing else changed. Where those two clicks do not do that, the
    /// state is not made by one act or two from entry, and the error says why.
    fn two_clicks(&mut self, kind: Kind, at: usize) -> Result<(), String> {
        let not_made = |why: String| Err(format!("{kind:?} is lost and not the first lost, and not made by one act or two from entry: {why}"));
        let before = self.names();
        let Some((_, pieces)) = self.edit().lost_places().into_iter().find(|(p, _)| *p == at) else { return not_made("it is not lost".into()) };
        let Some(&piece) = pieces.first() else { return not_made("it has not split, so no piece takes its place".into()) };
        let said = self.click_edge(piece);
        if !said.contains("It takes the place of the edge that had split") || self.names().contains(&before[at]) {
            return not_made(format!("a click on its first piece says {said:?}"));
        }
        let said = self.click_edge(piece);
        let mut expected = before.clone();
        expected.remove(at);
        if !said.starts_with("Took away ") || self.names() != expected {
            return not_made(format!("a second click on that piece says {said:?}"));
        }
        self.by_two = true;
        Ok(())
    }

    /// A click on `e` on a copy of the state, checked on the drawing (N-275): a lit edge clicked
    /// is dark afterwards, an unlit one lit, unless the click is refused and says so; every
    /// other edge whose light changed is named in the receipt with its length; a lit edge taken
    /// away with lost picks says each; the panel's count and total; the hint.
    fn click(&mut self, cell: &str, state: &State, e: u32) -> Option<Click> {
        if let Err(what) = self.enter(state) { self.faults.push(format!("{cell}: the copy: {what}")); return None; }
        let (before, names_before) = (self.lit(), self.names());
        let words_before: Vec<String> = self.edit().set().iter().map(|s| s.words.clone()).collect();
        let lit_as: Vec<bool> = (0..names_before.len()).map(|i| self.edit().found.get(i).and_then(|f| f.lit()).is_some_and(|(x, _)| x == e)).collect();
        let receipt = self.click_edge(e);
        let (after, names_after) = (self.lit(), self.names());
        self.promises += 1;
        let refused = receipt.contains(" keeps this one. ") || receipt.starts_with("Click an edge: ") || receipt.contains(" is already one of the edges of ");
        let cell = format!("{cell}, a click on edge {e} ({} mm, {})", show_number(self.length(e)), if before.contains(&e) { "lit" } else { "unlit" });
        if refused {
            if after != before || names_after != names_before { self.faults.push(format!("{cell}: refused, and the set changed: {receipt:?}")); }
        } else if before.contains(&e) {
            if after.contains(&e) { self.faults.push(format!("{cell}: says {receipt:?}, and the edge clicked is still lit")); }
            // The picks that went with it, beyond those lit as it, are each said by their words:
            // the places of the set before that the set after no longer holds.
            let mut kept = names_after.iter().peekable();
            let gone: Vec<usize> = (0..names_before.len()).filter(|&i| if kept.peek() == Some(&&names_before[i]) { kept.next(); false } else { true }).collect();
            let went: Vec<String> = if kept.peek().is_none() { gone.iter().filter(|&&i| !lit_as[i]).map(|&i| words_before[i].clone()).collect() } else { Vec::new() };
            let said = went_said(&receipt);
            if !same_words(&said, &went) { self.faults.push(format!("{cell}: the lost picks {went:?} went with the edge; the receipt says {receipt:?}")); }
        } else if !after.contains(&e) {
            self.faults.push(format!("{cell}: says {receipt:?}, and the edge clicked is not lit"));
        }
        // Every other edge whose light changed is named, by the words of that edge and its
        // length by hand, and no other.
        let lengths = |set: Vec<u32>| -> Vec<String> { set.into_iter().map(|x| {
            let words = self.app.s.part_words(&self.hit(x)).unwrap_or_else(|why| format!("edge {x} has no words: {why}"));
            format!("{words}, {} mm", show_number(self.length(x)))
        }).collect() };
        let now = lengths(after.difference(&before).copied().filter(|x| *x != e).collect());
        let dark = lengths(before.difference(&after).copied().filter(|x| *x != e).collect());
        let named = |label: &str| -> Vec<String> {
            receipt.split_once(label).map(|(_, rest)| rest.split(". ").next().unwrap_or("").split("; ").map(str::to_string).collect()).unwrap_or_default()
        };
        if named("Lit now as well: ") != now { self.faults.push(format!("{cell}: lit now as well {now:?}; the receipt says {receipt:?}")); }
        if named("No longer lit: ") != dark { self.faults.push(format!("{cell}: no longer lit {dark:?}; the receipt says {receipt:?}")); }
        self.panel_holds(&cell);
        if !refused && after.contains(&e) { self.hint_names(&cell, e); } else { self.hint_lit(&cell); }
        Some(Click { receipt, after, names_before, names_after })
    }

    /// The hint after a click that left its edge lit: that edge, its length the mesh's and the
    /// hand's.
    fn hint_names(&mut self, cell: &str, e: u32) {
        let length = self.block.mesh.edge_info[e as usize].length;
        let hint = self.app.ui.label(&self.cx, ids!(hint)).text();
        if !hint.starts_with("Edge ") || !hint.contains(&format!(", {} mm.", show_number(length))) {
            self.faults.push(format!("{cell}: the hint says {hint:?} after a click on the {} mm edge", show_number(length)));
        }
        if let Some(by_hand) = self.block.by_hand(e) {
            if !hint.contains(&format!(", {} mm.", show_number(by_hand))) { self.faults.push(format!("{cell}: the hint says {hint:?}, the piece is {by_hand} mm by hand")); }
        }
    }

    /// The hint after a click that did not leave its edge lit: an edge that is lit, or none.
    fn hint_lit(&mut self, cell: &str) {
        let hint = self.app.ui.label(&self.cx, ids!(hint)).text();
        if !hint.starts_with("Edge ") { return; }
        let lit = self.lit();
        if !lit.iter().any(|&x| hint.contains(&format!(", {} mm.", show_number(self.block.mesh.edge_info[x as usize].length)))) {
            self.faults.push(format!("{cell}: the hint says {hint:?}, of no lit edge"));
        }
    }

    /// The panel: its count is the set's, by the drawing (each lit edge once, each lost pick),
    /// its total the lit edges' lengths by hand.
    fn panel_holds(&mut self, cell: &str) {
        let lit = self.lit();
        let lost = self.edit().lost_count();
        let edges = |n: usize| if n == 1 { "1 edge".to_string() } else { format!("{n} edges") };
        let expected = if lost == 0 { edges(lit.len()) } else { format!("{}, {lost} lost", edges(lit.len() + lost)) };
        let counted = count(&self.app, &self.cx);
        if counted != expected { self.faults.push(format!("{cell}: the panel counts {counted:?}, the drawing {expected:?}")); }
        let total: f64 = lit.iter().map(|&e| self.length(e)).sum();
        let note = self.app.ui.label(&self.cx, ids!(selection_note)).text();
        let n = lit.len();
        let words = format!("{}, {} mm in all", edges(n), show_within(total, None));
        if n > 0 && !note.contains(&words) { self.faults.push(format!("{cell}: the panel says {note:?}, the lit edges by hand {words:?}")); }
    }

    /// One state: what the status says, every promise it makes carried out on copies, and every
    /// click on a lit edge, on a piece and on an edge that has nothing to do with the loss checked
    /// on the drawing.
    fn state(&mut self, state: &State) {
        let tool = if self.round { "Fillet" } else { "Chamfer" };
        let away: Vec<Kind> = state.away.iter().map(|&i| state.set.get(i).copied().unwrap_or_else(|| state.add[i - state.set.len()])).collect();
        let cell = format!("{tool}, {:?}{}, {away:?} taken away{}", state.set,
            if state.add.is_empty() { String::new() } else { format!(", {:?} added", state.add) },
            if state.answered { ", the first split pick answered by a click" } else { "" });
        if let Err(what) = self.enter(state) {
            eprintln!("{cell}: not made by one act or two from entry: {what}");
            self.unmade.push(what);
            return;
        }
        if self.by_two {
            eprintln!("{cell}: made by two clicks on a piece");
            self.twice += 1;
        }
        if state.answered {
            // The click that answered the first split pick left its piece lit: the hint names it.
            if let Some(e) = self.answered { self.hint_names(&cell, e); }
        }
        let line = self.app.s.edges_line();
        eprintln!("{cell}: {line}");
        let edit = self.edit();
        let lost = edit.lost_places();
        let sentences = edit.lost(&self.app.s.doc);
        let lit_now = self.lit();
        let lost_names: Vec<Option<PickName>> = lost.iter().map(|(at, _)| self.names()[*at].clone()).collect();
        let n = lost.len();
        let mut facts = Facts { takes: vec![false; n], puts: vec![false; n], going: vec![false; n], ..Default::default() };
        // A click on each piece of each lost pick.
        let mut clicked = BTreeSet::new();
        for (k, (_, pieces)) in lost.iter().enumerate() {
            for &piece in pieces {
                // A lit piece is clicked with the lit edges below.
                if lit_now.contains(&piece) { continue; }
                clicked.insert(piece);
                let cell = format!("{cell}, a click on piece {piece} of lost edge {}", k + 1);
                if self.enter(state).is_err() { continue; }
                let edges = self.app.s.edited_edges().unwrap();
                let answer = self.app.s.click_answer(&edges, &self.block.mesh, piece, self.block.mesh.edge_info[piece as usize].middle);
                let Some(c) = self.click(&cell, state, piece) else { continue };
                // A piece this edit took away, picked by its own ends, is put back as it was
                // stored (the behaviour, not the answer: N-238's exception).
                if self.taken.iter().any(|&(k, e)| e == piece && !k.whole()) && !c.receipt.contains(" Put back in ") {
                    self.faults.push(format!("{cell}: the piece taken away by its own name is not put back: {:?}", c.receipt));
                }
                match &answer {
                    ClickAnswer::TakesPlace(i, _) => {
                        let t = lost.iter().position(|(at, _)| at == i);
                        // It takes the place: the lost pick's name is out, the piece lit by its own.
                        let out = t.is_some_and(|t| !c.names_after.contains(&lost_names[t]));
                        if !c.receipt.contains("It takes the place of the edge that had split") || !out { self.faults.push(format!("{cell}: takes a place, and says {:?}", c.receipt)); }
                        if let Some(t) = t { facts.takes[t] = true; }
                    }
                    ClickAnswer::PutBack(_) => {
                        facts.puts[k] = true;
                        facts.put_pieces += 1;
                        if !c.receipt.contains(" Put back in ") { self.faults.push(format!("{cell}: puts back, and says {:?}", c.receipt)); }
                    }
                    ClickAnswer::Added(_) if c.after.contains(&piece) => {}
                    other => self.faults.push(format!("{cell}: BRING BACK: a piece of a lost pick answers {:?}: {:?}", answer_kind(other), c.receipt)),
                }
            }
        }
        // A click on each lit edge: the lost picks it takes out with it are each pieces of it.
        for &e in &lit_now {
            clicked.insert(e);
            let Some(c) = self.click(&cell, state, e) else { continue };
            if !c.receipt.starts_with("Took away ") { continue; }
            for (k, name) in lost_names.iter().enumerate() {
                if c.names_before.contains(name) && !c.names_after.contains(name) {
                    facts.going[k] = true;
                    if !lost[k].1.contains(&e) { self.faults.push(format!("{cell}: BRING BACK: lost edge {} goes with a click on edge {e}, which is not one of its pieces: {:?}", k + 1, c.receipt)); }
                }
            }
        }
        // A click on every other piece and on the edge that has nothing to do with the loss.
        let other = self.block.mesh.edge_at(self.block.at(Kind::Other)).unwrap();
        for e in self.block.pieces.clone().into_iter().chain([other]) {
            if clicked.insert(e) { self.click(&cell, state, e); }
        }
        // Take Away Lost pressed until it takes none.
        if self.enter(state).is_ok() {
            loop {
                let (count, lost_n) = (self.edit().edge_count(), self.edit().lost_count());
                self.app.command(&mut self.cx, Command::TakeAwayLostEdge);
                let receipt = self.status();
                if receipt.starts_with("Took away the lost edge") {
                    facts.presses += 1;
                    self.promises += 1;
                    let (c, l) = (self.edit().edge_count(), self.edit().lost_count());
                    if (c, l) != (count - 1, lost_n - 1) { self.faults.push(format!("{cell}: press {} leaves {c} edges, {l} lost, from {count} and {lost_n}", facts.presses)); }
                } else {
                    if !receipt.contains("needs an edge") && !receipt.contains("is lost") { self.faults.push(format!("{cell}: a press says {receipt:?}")); }
                    break;
                }
                if facts.presses > 6 { self.faults.push(format!("{cell}: Take Away Lost does not stop")); break; }
            }
        }
        // The status whole, against the sentence the table builds from what was done.
        let row = self.app.s.doc.item(self.row).unwrap().name.clone();
        let edges = |k: usize| if k == 1 { "1 edge".to_string() } else { format!("{k} edges") };
        let expected = if n == 0 {
            format!("{row}: {}. Click an edge to add it, a lit edge to take it away. Return or Finish applies; Escape keeps it as it was", edges(lit_now.len()))
        } else {
            let more = match n { 1 => String::new(), 2 => ", and 1 more is lost".into(), _ => format!(", and {} more are lost", n - 1) };
            format!("{row}: {}, {n} lost. {}{more}; {}. Click an edge to add it, a lit edge to take it away; Return applies", edges(lit_now.len() + n), sentences[0], closing(&facts))
        };
        if line != expected { self.faults.push(format!("{cell}: Edges says {line:?}, not {expected:?}")); }
        if n == 0 { return; }
        let stays: Vec<usize> = (0..n).filter(|&k| !facts.takes[k] && !facts.puts[k] && !facts.going[k]).collect();
        // "Until another edge is added": an edge added, then a press takes the lost one.
        if facts.presses == 0 && !stays.is_empty() && n == 1 && self.enter(state).is_ok() {
            let other = (0..self.block.mesh.edge_info.len() as u32).find(|&e| {
                let edges = self.app.s.edited_edges().unwrap();
                matches!(self.app.s.click_answer(&edges, &self.block.mesh, e, self.block.mesh.edge_info[e as usize].middle), ClickAnswer::Added(_))
            }).unwrap();
            self.click_edge(other);
            self.hint_names(&cell, other);
            self.app.command(&mut self.cx, Command::TakeAwayLostEdge);
            self.promises += 1;
            if !self.status().starts_with("Took away the lost edge") { self.faults.push(format!("{cell}: an edge added, Take Away Lost says {:?}", self.status())); }
        }
        // "Stays as saved": a click on every edge of the body, each on a copy, leaves the pick
        // in the set and lost, and holds on the drawing.
        for &k in &stays {
            for e in 0..self.block.mesh.edge_info.len() as u32 {
                let Some(c) = self.click(&cell, state, e) else { continue };
                let held = c.names_after.iter().position(|x| *x == lost_names[k]);
                let lost_still = held.is_some_and(|at| matches!(self.edit().found.get(at), Some(StoredEdge::Lost(_))));
                if !lost_still { self.faults.push(format!("{cell}: lost edge {} stays as saved, and a click on edge {e} changes it ({:?})", k + 1, c.receipt)); }
            }
        }
    }
}

/// What a receipt says of the lost picks that went with the edge clicked: whether it says
/// "the lost edges" (several), and its list of their words; none where it says none went.
fn went_said(receipt: &str) -> Option<(bool, String)> {
    let (_, rest) = receipt.split_once(", and with it ")?;
    let (several, rest) = match rest.strip_prefix("the lost edges ") {
        Some(rest) => (true, rest),
        None => (false, rest.strip_prefix("the lost edge ")?),
    };
    Some((several, rest.split_once(", which would have been found as that edge.").map_or(rest, |(list, _)| list).to_string()))
}

/// Whether a receipt names exactly the lost picks `went`, by their words: one after "the lost
/// edge", several after "the lost edges" in some order, joined by commas and a last "and".
fn same_words(said: &Option<(bool, String)>, went: &[String]) -> bool {
    let Some((several, said)) = said else { return went.is_empty() };
    if went.is_empty() || *several != (went.len() > 1) { return false; }
    // The order the receipt gives them in: each one's place in its list, found in turn.
    let mut order: Vec<(usize, &String)> = vec![];
    for w in went {
        let mut start = 0;
        let place = loop {
            let Some(p) = said.get(start..).and_then(|rest| rest.find(w.as_str())).map(|p| p + start) else { return false };
            if !order.iter().any(|(q, _)| *q == p) { break p; }
            start = p + 1;
        };
        order.push((place, w));
    }
    order.sort();
    let list: Vec<&str> = order.into_iter().map(|(_, w)| w.as_str()).collect();
    let expected = match list.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => list[0].to_string(),
    };
    *said == expected
}

fn answer_kind(a: &ClickAnswer) -> &'static str {
    match a {
        ClickAnswer::Refused => "Refused", ClickAnswer::TakenOut { .. } => "TakenOut", ClickAnswer::Every => "Every",
        ClickAnswer::PutBack(_) => "PutBack", ClickAnswer::TakesPlace(..) => "TakesPlace", ClickAnswer::Added(_) => "Added",
        ClickAnswer::AlreadyIn => "AlreadyIn", ClickAnswer::NotAnEdge => "NotAnEdge",
    }
}

/// What a run of the table gives: how many states it made, how many promises and clicks it
/// carried out, its faults, the states not made by one act or two from entry with why, and
/// how many were made by two clicks on a piece.
struct Run { states: usize, promises: usize, faults: Vec<String>, unmade: Vec<String>, twice: usize }

/// The table over one tool, one block and these states.
fn run(round: bool, shape: Shape, states: &[State]) -> Run {
    let (cx, mut app) = widget_tree_without_a_window();
    let block = block_of(&mut app, shape);
    let mut t = Table { cx, app, block: &block, row: ItemId::default(), round, faults: vec![], promises: 0, unmade: vec![], taken: vec![], answered: None, by_two: false, twice: 0 };
    let mut made = 0;
    for state in states {
        // The row as the state stores it, made anew by the model.
        let old = t.row;
        if t.app.s.edge_edit.is_some() {
            t.app.handle_event(&mut t.cx, &Event::KeyDown(KeyEvent { key_code: KeyCode::Escape, modifiers: Default::default(), is_repeat: false, time: 0. }));
        }
        if t.app.s.doc.item(old).is_some() { t.app.s.doc.delete_rows(&[old], &std::collections::HashSet::new()).unwrap(); }
        let picks: Vec<_> = state.set.iter().map(|k| block.saved.iter().find(|p| p.0 == *k).unwrap().clone()).collect();
        let points = picks.iter().map(|p| p.1).collect();
        let f = if round { t.app.s.doc.fillet(block.cut, 1., points) } else { t.app.s.doc.chamfer(block.cut, 1., points) }.unwrap();
        t.app.s.doc.set_pick_names(f, picks.into_iter().map(|p| p.2).collect());
        t.app.s.accept_body(block.cut, Ok(block.mesh.clone()));
        t.row = f;
        t.state(state);
        made += 1;
    }
    Run { states: made, promises: t.promises, faults: t.faults, unmade: t.unmade, twice: t.twice }
}

/// The table over one tool and some of the states of one block, as round 8 called it: `three`,
/// the three pieces' block, else `tag42`'s; ordered sets of `sizes` of `kinds` (those whose
/// first is in `first`, where given).
fn table(round: bool, three: bool, kinds: &[Kind], sizes: &[usize], first: Option<&[Kind]>) -> Run {
    let mut all = states(kinds, sizes, &[]);
    if let Some(first) = first { all.retain(|s| first.contains(&s.set[0])); }
    run(round, if three { Shape::Three } else { Shape::Two }, &all)
}

/// One table's line: its states, how many not made by one act or two and why, its promises and clicks,
/// its faults.
fn said(name: &str, run: &Run) {
    let mut why: std::collections::BTreeMap<&str, usize> = Default::default();
    for w in &run.unmade {
        // The reason, by its kind.
        let kind = if w.contains("needs an edge") { "the set's last edge, kept"
        } else if w.contains("is lost and not the first lost") { "a lost pick not the first lost, and no two clicks on a piece take it away"
        } else if w.contains("no pick has split") { "no pick has split to answer"
        } else if w.contains("went out of the set with an earlier click") { "gone with an earlier click"
        } else if w.contains("the first split pick's first piece") { "the first piece is lit, not a place to take"
        } else { w.as_str() };
        *why.entry(kind).or_default() += 1;
    }
    eprintln!("{name}: {} states, {} made ({} of them by two clicks on a piece) and {} not made by one act or two from entry ({why:?}), {} promises and clicks carried out, {} faults",
        run.states, run.states - run.unmade.len(), run.twice, run.unmade.len(), run.promises, run.faults.len());
}

fn holds(name: &str, run: Run) { all_hold(vec![(name.to_string(), run)]); }

/// The counts each table prints, pinned (decision N-289, review AL's tenth read: with the two
/// clicks on a piece taken out of `Table::enter`, 524 states were no longer made and every test
/// passed): its states, those made, those made by two clicks on a piece, and the promises and
/// clicks carried out. A state that stops being made, or a promise that stops being carried
/// out, fails the table; a change of the generator is a change of these lines.
const COUNTS: [(&str, usize, usize, usize, usize); 24] = [
    ("one and two, Fillet", 273, 155, 4, 1830),
    ("one and two, Chamfer", 273, 155, 4, 1830),
    ("tag42's kind, Fillet", 12, 6, 0, 18),
    ("tag42's kind, Fillet, right", 12, 6, 0, 18),
    ("tag42's kind, Chamfer", 12, 6, 0, 18),
    ("tag42's kind, Chamfer, right", 12, 6, 0, 18),
    ("the whole beside both pieces, Fillet", 66, 36, 0, 114),
    ("the whole beside all three, Fillet", 432, 336, 0, 2376),
    ("the whole beside both pieces, Chamfer", 66, 36, 0, 114),
    ("the whole beside all three, Chamfer", 432, 336, 0, 2376),
    ("tag42's kind, Left, an edge added, Fillet", 34, 27, 0, 84),
    ("tag42's kind, Right, an edge added, Fillet", 34, 27, 0, 84),
    ("three pieces, an edge added, Fillet", 504, 457, 16, 4917),
    ("tag42's kind, Left, an edge added, Chamfer", 34, 27, 0, 84),
    ("tag42's kind, Right, an edge added, Chamfer", 34, 27, 0, 84),
    ("three pieces, an edge added, Chamfer", 504, 457, 16, 4917),
    ("a fourth piece, Fillet", 930, 820, 0, 7501),
    ("a fourth piece, Chamfer", 930, 820, 0, 7501),
    ("six losses, Fillet", 534, 104, 38, 12264),
    ("six losses, Chamfer", 534, 104, 38, 12264),
    ("three, Fillet, a", 990, 872, 84, 10665),
    ("three, Fillet, b", 1320, 1234, 120, 16955),
    ("three, Chamfer, a", 990, 872, 84, 10665),
    ("three, Chamfer, b", 1320, 1234, 120, 16955),
];

/// The pinned counts over every table: review AL's tenth read's figures (10,282 states, 8,160
/// made, 524 of them by two clicks, 113,652 promises and clicks).
#[test]
fn the_pinned_counts_are_the_tenth_reads_figures() {
    let sum = |k: usize| COUNTS.iter().map(|c| [c.1, c.2, c.3, c.4][k]).sum::<usize>();
    assert_eq!((sum(0), sum(1), sum(2), sum(3)), (10_282, 8_160, 524, 113_652));
    let mut names: Vec<&str> = COUNTS.iter().map(|c| c.0).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), COUNTS.len(), "a table pinned twice");
}

/// Every table of a test run to its end, then their faults together, and each table's counts
/// against `COUNTS`.
fn all_hold(runs: Vec<(String, Run)>) {
    let mut faults = vec![];
    for (name, run) in &runs {
        said(name, run);
        faults.extend(run.faults.iter().map(|f| format!("{name}: {f}")));
        let made = (run.states, run.states - run.unmade.len(), run.twice, run.promises);
        match COUNTS.iter().find(|c| c.0 == name) {
            Some(&(_, states, made_, twice, promises)) if (states, made_, twice, promises) == made => {}
            Some(&(_, states, made_, twice, promises)) => faults.push(format!(
                "{name}: {} states, {} made, {} by two clicks, {} promises; pinned {states}, {made_}, {twice}, {promises}", made.0, made.1, made.2, made.3)),
            None => faults.push(format!("{name}: no counts pinned")),
        }
    }
    assert!(faults.is_empty(), "{} faults:\nFAULT {}", faults.len(), faults.join("\nFAULT "));
}

const THREE: [Kind; 7] = [Kind::Whole, Kind::Left, Kind::Middle, Kind::Right, Kind::Rim, Kind::Bottom, Kind::BottomLeft];

/// What Edges says before a click, asked of the click's own decision (N-267), held by every
/// state of review AL's block (a 100 mm front edge cut into 18, 27 and 35 mm, the whole name
/// without ends, each piece by its ends, a rim whose hole is deleted; and the bottom front
/// edge, cut by the same circles, its whole name and its left piece: N-270), stored sets of one,
/// two and three of them in every order, with nothing, each one and each two (in either order)
/// taken away, for a Fillet and a Chamfer; and `tag42`'s two pieces (a whole name beside a
/// piece) in both stored orders. Each state: the status whole, against the sentence the table
/// builds from what the clicks did; each piece of each lost pick clicked (the receipt of its
/// kind); each lit edge clicked (a lost pick it takes with it is one of its pieces); every
/// piece and an edge that has nothing to do with the loss clicked; every click checked on the
/// drawing (N-275: the edge clicked dark if it was lit, lit if it was not, unless refused; every
/// other edge whose light changed named in the receipt; the panel's count and its total by
/// hand; the hint); Take Away Lost pressed until it takes none; for a pick said to stay as
/// saved, a click on every edge of the body leaves it in the set and lost; for "until another
/// edge is added", an edge added and a press. A state not made by one act or two from entry is printed as
/// what it is, with why, and counted.
#[test]
fn every_promise_edges_makes_before_a_click_is_carried_out_one_and_two_picks() {
    all_hold(vec![
        ("one and two, Fillet".into(), table(true, true, &THREE, &[1, 2], None)),
        ("one and two, Chamfer".into(), table(false, true, &THREE, &[1, 2], None)),
        ("tag42's kind, Fillet".into(), table(true, false, &[Kind::Whole, Kind::Left], &[2], None)),
        ("tag42's kind, Fillet, right".into(), table(true, false, &[Kind::Whole, Kind::Right], &[2], None)),
        ("tag42's kind, Chamfer".into(), table(false, false, &[Kind::Whole, Kind::Left], &[2], None)),
        ("tag42's kind, Chamfer, right".into(), table(false, false, &[Kind::Whole, Kind::Right], &[2], None)),
    ]);
}

/// The kinds of state review AL's eighth read lists as absent (N-275), by the same generator:
/// the whole name beside both of its pieces (`tag42`'s block, `coverboth`) and beside all three
/// (`coverall`), in every order, with nothing, each one and each two taken away.
#[test]
fn every_promise_edges_makes_before_a_click_is_carried_out_the_whole_beside_every_piece() {
    let mut runs = vec![];
    for round in [true, false] {
        let tool = if round { "Fillet" } else { "Chamfer" };
        runs.push((format!("the whole beside both pieces, {tool}"), run(round, Shape::Two, &states(&[Kind::Whole, Kind::Left, Kind::Right], &[3], &[]))));
        runs.push((format!("the whole beside all three, {tool}"), run(round, Shape::Three, &states(&[Kind::Whole, Kind::Left, Kind::Middle, Kind::Right], &[4], &[]))));
    }
    all_hold(runs);
}

/// An edge added that has nothing to do with the loss (the block's top left edge), then picks
/// taken away (each one, each two in either order, the added edge among them), then a click on
/// every piece, lit or not, while no pick may be lost (`tag42`'s `zulu` and `zltu`; review AL's
/// eighth read, finding 2): `tag42`'s kind in both stored orders and both pieces, and the three
/// pieces' block with sets of one and two.
#[test]
fn every_promise_edges_makes_before_a_click_is_carried_out_an_edge_added_then_taken_away() {
    let mut runs = vec![];
    for round in [true, false] {
        let tool = if round { "Fillet" } else { "Chamfer" };
        for piece in [Kind::Left, Kind::Right] {
            runs.push((format!("tag42's kind, {piece:?}, an edge added, {tool}"), run(round, Shape::Two, &states(&[Kind::Whole, piece], &[1, 2], &[Kind::Other]))));
        }
        runs.push((format!("three pieces, an edge added, {tool}"), run(round, Shape::Three, &states(&THREE, &[1, 2], &[Kind::Other]))));
    }
    all_hold(runs);
}

/// A fourth piece (circles at x -27, 10 and 30: 18, 27, 10 and 15 mm): sets of one to three of
/// the whole and the four pieces in every order, and the whole beside all four with the whole
/// at each place.
#[test]
fn every_promise_edges_makes_before_a_click_is_carried_out_a_fourth_piece() {
    let pieces = [Kind::Left, Kind::Middle, Kind::Right, Kind::Fourth];
    let mut all = states(&[Kind::Whole, Kind::Left, Kind::Middle, Kind::Right, Kind::Fourth], &[1, 2, 3], &[]);
    for at in 0..=pieces.len() {
        let mut set = pieces.to_vec();
        set.insert(at, Kind::Whole);
        all.extend(aways(set, &[]));
    }
    all_hold([true, false].into_iter().map(|round| (format!("a fourth piece, {}", if round { "Fillet" } else { "Chamfer" }), run(round, Shape::Four, &all))).collect());
}

/// Six losses: five rims whose holes are deleted and the whole name that has split, at each
/// place, alone and with an edge added (so presses can take five).
#[test]
fn every_promise_edges_makes_before_a_click_is_carried_out_six_losses() {
    let rims: Vec<Kind> = [Kind::Rim].into_iter().chain((1..5).map(Kind::Hole)).collect();
    let mut all = vec![];
    for at in 0..=rims.len() {
        let mut set = rims.clone();
        set.insert(at, Kind::Whole);
        all.extend(aways(set.clone(), &[]));
        all.extend(aways(set, &[Kind::Other]));
    }
    all_hold([true, false].into_iter().map(|round| (format!("six losses, {}", if round { "Fillet" } else { "Chamfer" }), run(round, Shape::Six, &all))).collect());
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
