//! N-450. The wait table and this guard use the same field-entry routes.
use super::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Sender {
    Return,
    Tab,
    Blur,
    Close,
    Button,
    Shortcut,
    Menu,
    PromptSave,
    Held,
    Choice,
    Reply,
}
use Sender::*;

pub(crate) const SENDERS: &[(&str, &str, &str, &[Sender])] = &[
    (
        "commands.rs",
        "commit_fields",
        "start_field_edit",
        &[Return, Tab, Blur, Close],
    ),
    (
        "save_hand.rs",
        "enter_save_field",
        "enter_field",
        &[Button, Shortcut, Menu],
    ),
    (
        "deferred_input.rs",
        "apply_deferred_field",
        "start_field_edit",
        &[Held],
    ),
    (
        "field_choices.rs",
        "choose_field_value",
        "start_field_edit",
        &[Choice],
    ),
    (
        "replies.rs",
        "commit_reply_field",
        "start_field_edit",
        &[Reply, PromptSave],
    ),
];

#[test]
fn every_dimension_sender_is_in_the_wait_table() {
    let mut expected: Vec<_> = SENDERS
        .iter()
        .map(|&(f, func, call, _)| (f, func, call))
        .collect();
    // Include the common path and both drawing-only calls. Count call sites,
    // even a second call from a function already in the table.
    expected.extend([
        ("panel_text.rs", "start_field_edit", "enter_field"),
        ("panel_text.rs", "enter_field", "start_dimension_edit"),
        (
            "dimension_edit.rs",
            "start_dimension_edit",
            "spawn_sketch_edit",
        ),
        ("deferred_input.rs", "defer_chain", "spawn_sketch_edit"),
        ("sketch_ui.rs", "apply_drawing_effect", "spawn_sketch_edit"),
    ]);
    let dir = root().join("app/src");
    let mut extra = vec![];
    for file in rust_files().into_iter().filter(|p| p.starts_with(&dir)) {
        let path = file.strip_prefix(&dir).unwrap().to_str().unwrap();
        let s = code_alone(&std::fs::read_to_string(&file).unwrap());
        let code = s.split_whitespace().collect::<String>();
        for name in [
            "start_field_edit",
            "enter_field",
            "start_dimension_edit",
            "spawn_sketch_edit",
        ] {
            for (i, _) in code.match_indices(&format!("{name}(")) {
                let before = &code[..i];
                if !before.ends_with('.') && !before.ends_with("::") {
                    continue;
                }
                let func = before
                    .rsplit_once("fn")
                    .unwrap()
                    .1
                    .split('(')
                    .next()
                    .unwrap();
                if let Some(pos) = expected.iter().position(|&site| site == (path, func, name)) {
                    expected.remove(pos);
                } else {
                    extra.push(format!("{path} {func} calls {name}"));
                }
            }
        }
    }
    assert!(
        extra.is_empty() && expected.is_empty(),
        "unlisted senders {extra:?}, missing calls {expected:?}"
    );
}

#[test]
fn only_the_worker_start_sets_pending_ask() {
    let s = code_alone(&std::fs::read_to_string(root().join("app/src/dimension_edit.rs")).unwrap());
    let body = s.split_whitespace().collect::<String>();
    // Private to dimension_edit. Destructive reads and assignments in
    // callers therefore cannot compile.
    let pending = body
        .split_once("structPending{")
        .unwrap()
        .1
        .split_once('}')
        .unwrap()
        .0;
    assert!(
        pending.contains(",ask:Option<"),
        "Pending.ask must be private"
    );
    assert_eq!(body.matches("Some(Pending{").count(), 1);
    assert!(body
        .split_once("fnspawn_sketch_edit(")
        .unwrap()
        .1
        .split_once("fnfinish_dimension_edit(")
        .unwrap()
        .0
        .contains("Some(Pending{"));
    assert!(!body.contains(".ask=") && !body.contains(".ask.take("));
}
