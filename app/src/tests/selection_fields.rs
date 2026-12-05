//! A command reads its operands through State::inputs. Check tests as well as the window.
use std::path::{Path, PathBuf};
#[path = "selection_access.rs"] mod access;
pub(super) fn check(root: &Path, files: &[PathBuf]) {
    for file in files.iter().filter(|f| f.starts_with(root.join("app/src"))) {
        let path = file.strip_prefix(root).unwrap();
        let code = super::code_alone(&std::fs::read_to_string(file).unwrap()).replace("r#", "");
        if path == Path::new("app/src/selection.rs") || path.starts_with("app/src/selection") { access::check(&code, path); continue; }
        if path == Path::new("app/src/state.rs") { access::private_field(&code); }
        for (offset, _) in code.match_indices('.') {
            let rest = code[offset + 1..].trim_start();
            let field = rest.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or("");
            if field == "selection" && path == Path::new("app/src/refresh/tests/drafts.rs") && code[..offset].ends_with("field") { continue; }
            if field == "picks" && code[..offset].ends_with("tag")
                && matches!(path.to_str(), Some("app/src/finish.rs" | "app/src/finish/tests.rs")) { continue; }
            assert!(!matches!(field, "selection" | "picks" | "headings" | "part_owners" | "chosen" | "operands" | "inputs_mut" | "rows_mut" | "parts_mut"),
                "{}:{} reads .{field} outside selection.rs", path.display(), code[..offset].lines().count());
        }
    }
}
