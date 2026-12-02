//! Original spelling of v13 Hole records. The JSON parser has already validated
//! this input. We only locate byte ranges because its Value discards spelling.
use super::{Document, Kind, Json};

pub(super) fn remember(doc: &mut Document, bytes: &[u8]) {
    let has_offset = |item: &crate::Item| {
        matches!(item.kind, Kind::Hole { .. })
            && item
                .pick_names
                .first()
                .and_then(Option::as_ref)
                .is_some_and(|n| n.offset().is_some())
    };
    if doc.unknown_fields().is_some() || !doc.open_notes.is_empty() || !doc.items.iter().any(has_offset) {
        return;
    }
    let mut depth = 0;
    let mut items = false;
    let mut row = 0;
    let mut start = 0;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => {
                let key = i;
                i += 1;
                while bytes[i] != b'"' {
                    if bytes[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
                if depth == 1 {
                    let after = bytes[i + 1..]
                        .iter()
                        .copied()
                        .find(|b| !b.is_ascii_whitespace());
                    if after == Some(b':') {
                        let name = &bytes[key..=i];
                        items = name == br#""items""#
                            || (name.contains(&b'\\')
                                && makepad_strict_json::parse(name)
                                    .ok()
                                    .as_ref()
                                    .and_then(Json::as_str)
                                    == Some("items"));
                    }
                }
            }
            b'{' | b'[' => {
                if items && depth == 2 {
                    start = i;
                }
                depth += 1;
            }
            b'}' | b']' => {
                depth -= 1;
                if items && depth == 2 {
                    let item = &doc.items[row];
                    if has_offset(item) {
                        let record =
                            std::str::from_utf8(&bytes[start..=i]).expect("validated JSON");
                        doc.original_hole_rows.insert(item.id, record.to_owned());
                    }
                    row += 1;
                }
                if depth == 1 {
                    items = false;
                }
            }
            _ => {}
        }
        i += 1;
    }
}
