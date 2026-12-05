//! A command reads its operands through State::inputs. Check tests as well as the window.
use std::path::{Path, PathBuf};

pub(super) fn check(root: &Path, files: &[PathBuf]) {
    for file in files.iter().filter(|f| f.starts_with(root.join("app/src"))) {
        let path = file.strip_prefix(root).unwrap();
        if path == Path::new("app/src/selection.rs") { continue; }
        let code = super::code_alone(&std::fs::read_to_string(file).unwrap());
        for (offset, _) in code.match_indices('.') {
            let rest = code[offset + 1..].trim_start();
            let field = rest.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or("");
            // TextInput::selection() and the engine's NodeTag::picks are separate APIs.
            if rest[field.len()..].trim_start().starts_with('(') { continue; }
            if field == "picks" && code[..offset].ends_with("tag")
                && matches!(path.to_str(), Some("app/src/finish.rs" | "app/src/finish/tests.rs")) { continue; }
            assert!(!matches!(field, "selection" | "picks" | "headings" | "part_owners"),
                "{}:{} reads .{field} outside selection.rs", path.display(), code[..offset].lines().count());
        }
    }
}
