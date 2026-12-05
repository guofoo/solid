//! The public input view is read-only. Check new accessors inside its defining module too.
use std::path::Path;

pub(super) fn private_field(code: &str) {
    let fields = code.split_once("struct State {").unwrap().1.split_once('}').unwrap().0;
    let field = fields.split(',').find(|f| f.split(':').next().unwrap().split_whitespace().last() == Some("chosen")).unwrap();
    assert_eq!(field.split(':').next().unwrap().trim(), "chosen", "State::chosen must be private");
}

pub(super) fn check(code: &str, path: &Path) {
    let mut start = 0;
    while let Some(index) = code[start..].find("fn ") {
        let function = start + index;
        let rest = &code[function + 3..];
        let Some((header, body)) = rest.split_once('{') else { break };
        let name = header.split(['(', '<']).next().unwrap().trim();
        let result = header.split_once("->").map(|(_, text)| text.split_whitespace().collect::<String>()).unwrap_or_default();
        let before = &code[..function];
        let prefix = before.rsplit(['{', '}', ';']).next().unwrap_or("");
        if prefix.contains("pub(") || prefix.contains("pub ") {
            let receiver = before.rsplit("impl ").next().unwrap().split('{').next().unwrap().trim();
            let member = matches!((name, result.as_str()), ("rows", "&[ItemId]") | ("parts", "&[PickedPart]")
                | ("heading_ids" | "subpart_owners", "&HashSet<ItemId>"));
            let input = name == "inputs" && result == "&Selection";
            let test_copy = name == "selected_value" && prefix.contains("#[cfg(test)]") && result == "Selection";
            let borrowed = result.contains('&') || result.contains("Selection");
            let unknown_member = receiver == "Selection" && !member && !matches!(name, "pick_row" | "sync_order" | "rebind_order");
            assert!(!unknown_member && (!borrowed || input || member || test_copy), "{} exposes {name} -> {result}", path.display());
            // An accessor can also return a clone or an iterator. Check the body up to its matching brace.
            let mut depth = 1;
            let end = body.char_indices().find(|&(_, c)| {
                match c { '{' => depth += 1, '}' => depth -= 1, _ => {} }
                depth == 0
            }).map_or(body.len(), |(i, _)| i);
            let body = body[..end].split_whitespace().collect::<String>();
            if !result.is_empty() && (body.contains(".chosen") || body.contains(".operands")) {
                let projection = matches!(name, "tree_selection" | "selection_status" | "delete_targets"
                    | "tool_rows" | "picked_status" | "body_picks");
                let gesture = matches!(name, "select_part" | "take_tool_part" | "update_body_picks" | "delete_alone");
                assert!(input || test_copy || projection || gesture, "{} exposes {name} from selection or tool operands", path.display());
            }
        }
        start = function + 3 + header.len();
    }
}

#[test]
#[should_panic(expected = "exposes sneak")]
fn a_new_public_mutable_accessor_in_the_module_is_refused() {
    check("impl Selection { pub(crate) fn sneak(&mut self) -> &mut Vec<ItemId> { &mut self.selection } }", Path::new("selection.rs"));
}

#[test]
#[should_panic(expected = "exposes copy")]
fn copying_the_persons_rows_past_inputs_is_refused() {
    check("impl State { pub(crate) fn copy(&mut self) -> Vec<ItemId> { self.chosen.rows().to_vec() } }", Path::new("selection.rs"));
}

#[test]
#[should_panic(expected = "exposes copy")]
fn copying_a_visits_operands_past_inputs_is_refused() {
    check("impl Visit { pub(crate) fn copy(&self) -> Vec<ItemId> { self.operands.rows().to_vec() } }", Path::new("selection.rs"));
}
