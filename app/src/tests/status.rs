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

thread_local! { static PARTS: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) }; }

/// The failing parts' sentences about to be written, one value a part (refreshflake2): two
/// parts may say the same words (two boxes made alike, failing alike), each once.
pub(crate) fn parts_said(parts: &[String]) {
    PARTS.with(|p| *p.borrow_mut() = parts.to_vec());
}

pub(crate) fn check(text: &str) {
    COUNT.with(|n| n.0.set(n.0.get() + 1));
    let parts = PARTS.with(|p| p.borrow().clone());
    // Each part's sentence is checked alone, and the rest of the status alone.
    let mut rest = text.to_owned();
    for part in parts.iter().filter(|p| !p.is_empty()) {
        no_sentence_twice(part, text);
        rest = rest.replacen(part.as_str(), "\u{1}", 1);
    }
    let mut seen = std::collections::HashSet::new();
    for piece in rest.split('\u{1}') { sentences(piece, text, &mut seen); }
}

fn no_sentence_twice(piece: &str, text: &str) {
    sentences(piece, text, &mut std::collections::HashSet::new());
}

fn sentences<'a>(piece: &'a str, text: &str, seen: &mut std::collections::HashSet<&'a str>) {
    let mut start = 0;
    for (index, end) in piece.match_indices(['.', '?', '!']).chain(std::iter::once((piece.len(), ""))) {
        let after = index + end.len();
        if after < piece.len() && !piece[after..].starts_with(char::is_whitespace) { continue; }
        let sentence = piece[start..index].trim();
        assert!(sentence.is_empty() || seen.insert(sentence), "duplicate sentence {sentence:?} in {text:?}");
        start = after;
    }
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
