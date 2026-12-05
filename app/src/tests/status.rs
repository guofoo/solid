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

pub(crate) fn check(text: &str) {
    COUNT.with(|n| n.0.set(n.0.get() + 1));
    let mut seen = std::collections::HashSet::new();
    let mut start = 0;
    for (index, end) in text.match_indices(['.', '?', '!']).chain(std::iter::once((text.len(), ""))) {
        let after = index + end.len();
        if after < text.len() && !text[after..].starts_with(char::is_whitespace) { continue; }
        let sentence = text[start..index].trim();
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
