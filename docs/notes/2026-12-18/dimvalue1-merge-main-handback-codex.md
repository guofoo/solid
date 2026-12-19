# dimvalue1 with main in it (`69e10a22`): the Codex engineer's hand-back, stopped on one cell

Handed back on 2026-12-18 at 20:51; saved here at 20:53. The engineer's report, kept as it came. Its lists are in `dimvalue1-merge-main-evidence/` beside this note.

---

Stopped: one of 12 document-view cells on `main` expects the old bar text for a double-clicked driving dimension.

**Merged head `69e10a22` on `dimvalue1`** includes `main` at `333c75d8` and stage 2 at `d17e3259`. No tests were dropped. I left the N-453 order and both tables’ expectations intact.

## The failing cell

`editor_entry::tests::transition::two_presses_in_the_document_view` failed at `app/src/editor_entry/tests/transition.rs:471`. In `label same`, two presses on label 6 at 1000.0 and 1000.2 gave the expected single then double click. The saved snapshot, editor, row and pick matched. Lines 443 and 462 require the entire bar to equal `Length 1 = 12 mm`. The run printed

```text
T document view 12, 1 red
label same Some(false) Some(true) saved true editor Some(6) rows [6] picked [Label(6)] "Length 1 = 12 mm. Type its value and press Return, or Escape to keep 12. Sketch 3 has 6 degrees of freedom left. Point 1 can still move"
```

**No ordering of the wait handlers can satisfy both expectations.** Entry has finished and no value has been sent. The test delivers viewport actions directly. The second click calls `open_ask` at `actions.rs:794`, which writes the prompt and sketch state. The passing ask test at `dimensions/ask_table.rs:1484` requires the prompt on this guide’s Length 1. The decision needed is whether to give `("label", "same")` its own full expected sentence while keeping the other label cells unchanged. I made no change after the failure.

## Conflicts

- `app/src/main.rs` keeps both modules. The press record sees the original event first. A refusal returns immediately. A replacement goes through cancellation retirement, the ask check, toolbar and solve holds, then Escape handling and dispatch. Both direct and deferred dispatch use `dispatch_window_event`, including the call in `deferred_input.rs`.
- `app/src/tests/sources.rs` keeps both sides’ checks and the senders module. Only `every_reader_of_a_tap_count_is_known` went red. I added one hit for `dimensions/ask_table.rs`, where `Win::click` calls the viewport’s `last_press_second()` test helper after a synthetic press. The checked-entry, finger-state, ask-filter and sender checks passed unchanged. No new sender appeared.
- `CHANGELOG.md` keeps both entries and lists the held key. Holding 5 through the answer can replace selected 12 with 5, then 55. Save writes 55. Behavior is unchanged.

`app/src/main.rs:265–297`

```rust
    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        self.entry_press.observe(event);
        let filtered = match self.filter_ask_input(cx, event) {
            Ok(filtered) => filtered,
            Err(()) => return,
        };
        let event = filtered.as_ref().unwrap_or(event);
        // Replies, focus changes and the release of the cancelling press
        // all belong to the same answer. Only new input retires it.
        if self.entry_end.is_some() && match event {
            Event::MouseUp(_) => false,
            Event::KeyDown(k) => !k.is_repeat,
            Event::TouchUpdate(t) => t.touches.iter().any(|p| matches!(p.state, TouchState::Start)),
            _ => self.input_interaction(cx, event).is_some(),
        } {
            self.clear_entry_end(cx);
        }
        // N-393, law A: an ask whose dimension is gone, unselected or out of the edited sketch
        // ends before anything typed can reach it, and again once the event has done its work.
        self.ask_check(cx, dimensions::ask::AskEnd::Deleted);
        self.hold_toolbar_rows(cx, event);
        if self.hold_window_event(cx, event) { return; }
        self.input_scope(cx, |app, cx| {
            let escape = app.s.entry.is_some() && matches!(event, Event::KeyDown(k) if k.key_code == KeyCode::Escape);
            if !escape || !app.escape_entry(cx, event) {
                app.dispatch_window_event(cx, event);
            }
        });
        // Escape, Cancel, a refusal, a worker's reply: whichever ended the tool, the visit
        // ends here when nothing of it is left (`visit.rs`).
        self.settle_visit(cx);
        self.ask_check(cx, dimensions::ask::AskEnd::Deleted);
    }
```

## The two waits

All three new tests in `dimensions/ask_ends/wait/entry.rs` passed. No overlap was observed.

- **8 tree cases.** Row and name double clicks, the sketch menu and the consuming feature’s menu crossed with 12 and 44. No request or menu opened. The refusal appeared, the queue gained nothing and drained after the answer. Fields, selections, focus, picks and saved bytes matched the settled controls. The saved distance was 42.059482 for 12 and 44 for 44. The Edit Sketch toolbar and Hole points controls were hidden.
- **19 window inputs.** With checked entry pending in the part, there was no ask, `waiting_for_ask()` was false and every event passed unchanged through the filter, including releases and intermediate composition text.
- **1 cancellation sequence.** “Edit Sketch cancelled” survived Escape’s release and the worker replies. The new press to enter the sketch retired it before the ask sent 16. The sentence cannot persist through that re-entry and send.

My first probe assumed an empty queue immediately after Return. All eight measurements showed one item already present before the gesture. The corrected test checks the length before and after each press and zero after completion.

## Test inventory

The three `merge-tests-*.tsv` files beside this report list every function by path and name under `app/`, `crates/` and `tools/`. Counts include seven generated root tests and, where present, 21 generated ask tests.

| Revision | Names |
|---|---:|
| `main` at `333c75d8` | 2,998 |
| Round 8 at `c79188c7` | 3,040 |
| Merged `69e10a22` | 3,086 |

Missing names from either parent **none**. The three additions are the tests above.

## Runs

`T` means `cargo test --release --offline -p solid --`. Both thread limits were 4. Seconds are differences from `date +%s`.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| T guards below, before inventory update | 101 | 43 | 1 | 0 | 140 |
| T `dimensions::ask_ends::wait::entry:: --nocapture` first probe | 101 | 2 | 1 | 0 | 29 |
| T `dimensions::ask_ends::wait::entry:: --nocapture` corrected probe | 0 | 3 | 0 | 0 | 12 |
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | — | — | — | 1 |
| T `tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 44 | 0 | 0 | 76 |
| T `dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: deferred_input::` | 0 | 528 | 0 | 0 | 995 |
| T `replies:: visit:: worker_failures:: working_files:: save_hand:: close_prompt:: panel_text::` | 0 | 79 | 0 | 0 | 650 |
| T `actions::tests:: refresh::tests::drafts:: sections::tests::` | 0 | 32 | 0 | 0 | 15 |
| T `bar_answers:: bar_fit:: bar_history:: finish::reach_table:: tests::toolbar_wrap::` | 0 | 44 | 0 | 0 | 691 |
| `cargo test --release --offline -p solid-viewport` | 0 | 143 | 0 | 0 | 6 |
| `python3 -u r8-windows.py merge8` | 0 | 8 | 0 | — | 9 |
| T `editor_entry:: edit_gate::` once, last | 101 | 52 | 1 | 0 | 2,259 |

All eight hidden 200-curve windows saved **[44, 2]** on both writes, byte for byte, across Value or Size, button or Cmd-S, with or without a second Cmd-S. Each refused the attempted change to Diameter 1. Each exited through remote `quit` with exit 0 and was confirmed gone by `pgrep`. Nothing of mine remains running.

I did not run the whole app crate, volumes or demos. No alternative event order was tried.

## Tree and commits

`git status --short` produced no output. Nothing was pushed. The [full 107-line output of `git log --oneline c79188c7..dimvalue1`](/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r6/merge-history.txt) is beside this report. The four first-parent commits are

```text
69e10a22 List what a key held past the sketch answer can type
a5ad0274 Exercise the ask filter on both sides of checked sketch entry (N-453)
ccb42df0 Count the ask table’s call to the viewport double-click test helper
36a2ce43 Merge main into dimvalue1: Edit Sketch opens once, on a checked answer (gatefew1 stage 2, N-452)
```
