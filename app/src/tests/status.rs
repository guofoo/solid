//! Invariants on the actual status text at the window, including every visit-table gesture.
use std::cell::Cell;

#[derive(Default)]
struct Count(Cell<usize>);

impl Drop for Count {
    fn drop(&mut self) {
        if std::env::var_os("SOLID_COUNT_STATUSES").is_some() {
            eprintln!("status audit: {}", self.0.get());
        }
    }
}

thread_local! { static COUNT: Count = Count::default(); }

thread_local! { static PIECES: std::cell::RefCell<Option<(Vec<String>, Vec<String>)>> = const { std::cell::RefCell::new(None) }; }

/// The status about to be written, as its pieces (status1, N-137): each part's sentence of the
/// health, and the rest (the receipt, the notices, what workers reported). Two parts may say
/// the same words (two boxes made alike, failing alike): each piece is checked alone, with
/// nothing cut out of the joined text.
pub(crate) fn composed<'a>(health: &[crate::health::RowPiece], rest: impl Iterator<Item = &'a str>) {
    PIECES.with(|p| *p.borrow_mut() = Some((health.iter().map(|p| p.words.clone()).collect(), rest.map(str::to_owned).collect())));
}

thread_local! { static WRITTEN: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) }; }

/// Every status written on this thread since the last call, in order (review AS, 4: a click
/// away writes the selection's words over the rename's).
pub(crate) fn written() -> Vec<String> {
    WRITTEN.with(|w| std::mem::take(&mut *w.borrow_mut()))
}

pub(crate) fn check(text: &str) {
    COUNT.with(|n| n.0.set(n.0.get() + 1));
    WRITTEN.with(|w| w.borrow_mut().push(text.to_owned()));
    let mut seen = std::collections::HashSet::new();
    match PIECES.with(|p| p.borrow_mut().take()) {
        Some((health, rest)) => {
            // Each piece repeats nothing of itself. Two rows can say the same words of
            // themselves (a seed's omission and its repeat's); which row a piece speaks of is a
            // value (`Holds`, the tree's order), not text.
            for piece in &rest { sentences(piece, text, &mut Default::default()); }
            // A part's sentence repeats nothing of itself. Two parts, or the receipt and a part,
            // can say the same words of different rows (two alike parts; Fillet 1 selected beside
            // Fillet 2 failing alike): which row each speaks of is a value (`Holds`), not text.
            for part in health.iter().filter(|p| !p.is_empty()) { sentences(part, text, &mut Default::default()); }
        }
        None => sentences(text, text, &mut seen),
    }
}

fn sentences<'a>(piece: &'a str, text: &str, seen: &mut std::collections::HashSet<&'a str>) {
    if let Some(sentence) = repeated(piece, seen) { panic!("duplicate sentence {sentence:?} in {text:?}"); }
}

/// The first sentence of `piece` that `seen` holds already, or that `piece` says twice.
fn repeated<'a>(piece: &'a str, seen: &mut std::collections::HashSet<&'a str>) -> Option<&'a str> {
    let mut start = 0;
    for (index, end) in piece.match_indices(['.', '?', '!']).chain(std::iter::once((piece.len(), ""))) {
        let after = index + end.len();
        if after < piece.len() && !piece[after..].starts_with(char::is_whitespace) { continue; }
        let sentence = piece[start..index].trim();
        if !sentence.is_empty() && !seen.insert(sentence) { return Some(sentence); }
        start = after;
    }
    None
}

/// The guard's own test of one text, which a table asserts over any place (a row's notice, its
/// panel, a status; N-254): the first sentence it says twice.
pub(crate) fn said_twice(text: &str) -> Option<String> {
    repeated(text, &mut Default::default()).map(str::to_owned)
}

/// Check boundaries using the individual workers' messages, so digits, feature
/// names, and quoted instructions inside a message do not look like boundaries.
pub(crate) fn check_stops(parts: &[impl AsRef<str>], text: &str) {
    let mut remaining = text;
    let mut parts = parts.iter().map(AsRef::as_ref).filter(|p| !p.is_empty()).peekable();
    while let Some(part) = parts.next() {
        remaining = remaining.strip_prefix(part).expect("the status retains the complete message");
        if parts.peek().is_none() { break; }
        if !part.ends_with(['.', '!', '?']) {
            remaining = remaining.strip_prefix('.').unwrap_or_else(|| panic!("missing stop after {part:?} in {text:?}"));
        }
        remaining = remaining.strip_prefix(' ').expect("space between messages");
    }
    assert!(remaining.is_empty(), "unexpected text after the last message in {text:?}");
}

thread_local! { static RECEIPTS: Cell<usize> = const { Cell::new(0) }; }

/// How many settled statuses this thread has checked against their receipt.
pub(crate) fn receipts_checked() -> usize {
    RECEIPTS.with(Cell::get)
}

pub(crate) fn receipt(answer: &str, settled: &str) {
    RECEIPTS.with(|n| n.set(n.get() + 1));
    assert!(settled == answer || settled.strip_prefix(answer).is_some_and(|rest|
        rest.starts_with(". ") || (answer.ends_with(['.', '!', '?']) && rest.starts_with(' '))),
        "settled status lost the command receipt {answer:?}: {settled:?}");
}
