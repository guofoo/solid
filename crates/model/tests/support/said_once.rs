//! The guard that no sentence of one text stands twice (review AL's fifth read, N-254), as the
//! application's status guard (`app/src/tests/status.rs`) splits sentences: at a stop followed
//! by a space or the end. A table asserts it over every text it reads.

/// The first sentence `text` says twice.
pub fn said_twice(text: &str) -> Option<&str> {
    let mut seen = std::collections::HashSet::new();
    let mut start = 0;
    for (index, end) in text.match_indices(['.', '?', '!']).chain(std::iter::once((text.len(), ""))) {
        let after = index + end.len();
        if after < text.len() && !text[after..].starts_with(char::is_whitespace) { continue; }
        let sentence = text[start..index].trim();
        if !sentence.is_empty() && !seen.insert(sentence) { return Some(sentence); }
        start = after;
    }
    None
}

/// `text`, after asserting that it says no sentence twice; each text read is counted on
/// standard error, "said once: {place}", so a run counts what the guard ran over.
pub fn said_once<'a>(place: &str, text: &'a str) -> &'a str {
    eprintln!("said once: {place}");
    if let Some(twice) = said_twice(text) { panic!("{place}: {twice:?} said twice in {text:?}"); }
    text
}
