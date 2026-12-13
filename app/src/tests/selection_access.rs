//! The public input view is read-only. Check new accessors inside its defining module too.
use std::path::Path;

pub(super) fn private_field(code: &str) {
    let fields = code.split_once("struct State {").unwrap().1.split_once('}').unwrap().0;
    let field = fields.split(',').find(|f| f.split(':').next().unwrap().split_whitespace().last() == Some("chosen")).unwrap();
    assert_eq!(field.split(':').next().unwrap().trim(), "chosen", "State::chosen must be private");
}

pub(super) fn check(code: &str, path: &Path) {
    for name in ["Selection", "Visit"] {
        if let Some((_, tail)) = code.split_once(&format!("struct {name} {{")) {
            let fields = tail.split_once('}').unwrap().0;
            assert!(!fields.split(|c: char| !c.is_alphanumeric() && c != '_').any(|word| word == "pub"),
                "{name} members must be private");
        }
    }
    let mut start = 0;
    while let Some(index) = code[start..].find("fn ") {
        let function = start + index;
        let rest = &code[function + 3..];
        let Some((header, body)) = rest.split_once('{') else { break };
        let name = header.split(['(', '<']).next().unwrap().trim();
        let result = header.split_once("->").map(|(_, text)| text.split_whitespace().collect::<String>()).unwrap_or_default();
        let before = &code[..function];
        let prefix = before.rsplit(['{', '}', ';']).next().unwrap_or("");
        {
            let exported = prefix.contains("pub(") || prefix.contains("pub ");
            let receiver = before.rsplit("impl ").next().unwrap().split('{').next().unwrap().trim();
            let member = matches!((name, result.as_str()), ("rows", "&[ItemId]") | ("parts", "&[PickedPart]")
                | ("last_part", "Option<&PickedPart>")
                | ("heading_ids" | "subpart_owners", "&HashSet<ItemId>"));
            let input = name == "inputs" && result == "&Selection";
            let test_copy = name == "selected_value" && prefix.contains("#[cfg(test)]") && result == "Selection";
            let borrowed = result.contains('&') || result.contains("Selection");
            let unknown_member = receiver == "Selection" && !member && !matches!(name, "pick_row" | "sync_order" | "rebind_order");
            assert!(!exported || !unknown_member && (!borrowed || input || member || test_copy), "{} exposes {name} -> {result}", path.display());
            // An accessor can also return a clone or an iterator. Check the body up to its matching brace.
            let mut depth = 1;
            let end = body.char_indices().find(|&(_, c)| {
                match c { '{' => depth += 1, '}' => depth -= 1, _ => {} }
                depth == 0
            }).map_or(body.len(), |(i, _)| i);
            let body = body[..end].split_whitespace().collect::<String>();
            let copies_inputs = body.contains(".inputs()") &&
                [".select_result(", ".select_row("].iter().any(|writer| body.contains(writer));
            if body.contains(".chosen") || body.contains(".operands") || copies_inputs {
                let projection = matches!(name, "delete_selected" | "tree_selection" | "selection_status" | "delete_targets"
                    | "tool_rows" | "picked_status" | "body_picks");
                let gesture = matches!(name, "select_part" | "take_tool_part" | "update_body_picks" | "delete_alone");
                let owned_write = result.is_empty() && matches!(name, "select_result" | "select_all" | "select_row"
                    | "select_history_rows" | "remember_selection" | "retain_visible_selection" | "clear_selection_topology"
                    | "start_on_row" | "refuse" | "take_tool_row" | "set_tool_rows" | "set_tool_parts" | "record_surface"
                    | "clear_tool_topology" | "set_edge_operands" | "view_pick" | "set_input_rows" | "set_input_parts");
                assert!(input || test_copy || projection || gesture || owned_write, "{} exposes {name} from selection or tool operands", path.display());
            }
        }
        start = function + 3 + header.len();
    }
}

#[cfg(test)]
#[path = "selection_access/attempts.rs"] mod attempts;
