# dimvalue1 · Round 8 · 18 December 2026

**Head `c79188c7` on `dimvalue1`.** All 1,260 sender cases, eight Save reproductions, requested test groups and 34 demos passed. The eight hidden 200-curve windows saved **[44, 2]** on the first write and again on the later Save. No second diameter ask opened.

## Changes by commit

- `cf27ffd8` added the tests first. Under `app/src/`, `dimensions/ask_ends/wait/press/input/senders.rs` contains the sender table, Save reproductions, reachability checks and held-digit reading. `input.rs` registers it. `dimensions/ask_ends/wait.rs` lets the table reuse settled readings, and `deferred_input.rs` exposes the queue length to tests. `tests/sources.rs` and `tests/sources/senders.rs` share the caller list with the table, count calls through the worker entry points and guard the private pending ask.
- `c79188c7` made `dimension_edit.rs` decide ownership when constructing `Pending`. It checks the submitted owner and field against the open ask before Save or blur can end it. `ask_input.rs` reads the private result. `commands.rs` no longer attaches an ask. `panel_text.rs`, `save_hand.rs`, `deferred_input.rs`, `field_choices.rs` and `replies.rs` pass the required completion behavior. `dimensions/ask.rs` keeps Return’s focus and selection, blur’s receipt and the independent completion paths separate. The isolated receipt test in `dimensions/ask_ends/wait.rs` now reads a copy and clears the delivered receipt before testing the callback. No round 7 expectation changed.
- `CHANGELOG.md` explains that the protection applies however the value is sent. It lists the two remaining limitations. A refused Save shortcut is described as typing, and an unsupported accessibility action on Fit can clear the note. The note wording and ordinary solve queue are unchanged.

## Senders and red tables

`git grep` found the following five field-entry calls on the final head. Each reachable sender was crossed with 19 window inputs and 16 accessibility actions, 12 or 44, with or without an earlier Fit press. Each cell checks the queue against its pre-input length, the ask and worker, both fields, selections, focus, picks, note, answer and saved bytes against a settled control with hand-written numbers. Those numbers are 42.059482 for 12 and 44 for 44.

| Caller | What reaches it | Red on d4650ac1 / cases |
|---|---|---:|
| `commands.rs:117` · `commit_fields` | Return, Tab, a press that blurs Value, and the Close request before its prompt | 0/560 |
| `save_hand.rs:83` · `enter_save_field` | Save button, Cmd-S and the Save command used for menu dispatch | 420/420 |
| `deferred_input.rs:877` · `apply_deferred_field` | A held field exit replayed after an ordinary solve and a queued double-click | 140/140 |
| `field_choices.rs:176` · `choose_field_value` | No driving Value has a choice control | Exclusion passed |
| `replies.rs:66` · `commit_reply_field` | A reply can take a dirty ask field. The close prompt’s Save has no ask text left to send | 140/140 |
| Reviewer’s separate Save rows | Both Save routes × both fields × second Cmd-S during the wait or omitted | 8/8 |

The boundary test used both fields and both values. It checked the choice lookup and attempted the choice, checked that a raw macOS `save` menu ID starts no edit, and showed that Close takes the text before offering Save. The menu rows exercise `Command::Save` directly. The held row supplies a captured field exit to the real queue. The reply row calls the field-commit path directly.

The calls converge at `panel_text.rs:230,242` and `dimension_edit.rs:147,162`. The other two worker calls, `deferred_input.rs:195` and `sketch_ui.rs:706`, submit drawings without a field. The caller inventory passed on the old head. The private-ownership guard failed there.

Early test development had two compile failures and a missing accessibility node. I registered the real Size widget in the harness’s accessibility tree before counting file failures. The complete red run had four passing and five failing tests. The focused repaired run, including receipt isolation, passed ten.

## Independent take-outs

Each ran alone with a clean restoration afterward.

- I tagged Save separately for the probe and excluded only that route from the ownership decision. All eight rows failed on saved numbers and bytes. `r8-no-save.out` includes `RED Value Save second=false: wait disk was [(4, 44.0), (5, 16.0)], expected [(4, 44.0), (5, 2.0)]` and `same file was false, expected true`. With the second Cmd-S, `Size Shortcut second=true: first file was [(4, 44.0), (5, 16.0)], expected [(4, 44.0), (5, 2.0)]`.
- A sixth caller compiled and failed the inventory at `tests/sources/senders.rs:104` with `unlisted senders ["save_hand.rs sixth_sender calls enter_field"], missing calls []`. Both diffs and outputs are beside the report.

## Window and held-key readings

All eight private windows returned an error for Size’s accessibility `set_value` to 16. The bar said “Solving sketch — click and typing not taken, please try again.” After delivery it began “Your click and typing while the sketch was solving were not taken. Distance 1 = 44 mm.” and included the Save receipt. Distance stayed selected, Value showed 44 and Size was empty. In every case the first file, later snapshot and final file matched byte for byte.

For the held key I used the window harness’s actual repeat flag and separate text events. From either field, the initial 5 during the solve was refused. The answer selected 12 and showed the typing note. The first repeated key-down after delivery cleared the note and left the refusal sentence and 12 in place. Its text event replaced 12 with 5. The next repeat’s text made both fields 55. Save wrote **55**. I made no change to repeat handling.

## Runs

Both thread limits were four. Seconds come from `date`. `T` means `cargo test --release --offline -p solid --`. The complete commands and timestamps are in `times` under `r8-`.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| `T input::senders:: tests::sources::senders --nocapture` before repair | 101 | 4 | 5 | 0 | 111 |
| Same filters plus `an_ended_ask_owns_only_its_receipt` after repair | 0 | 10 | 0 | 0 | 140 |
| `T input::senders::bn_seven_save --nocapture` with Save protection removed | 101 | 0 | 1 | 0 | 11 |
| `T tests::sources::senders::every_dimension_sender --nocapture` with sixth caller | 101 | 0 | 1 | 0 | 11 |
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | — | — | — | 8 |
| `python3 -u r8-windows.py r8` | 0 | 8 | 0 | 0 | 16 |
| `T tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 42 | 0 | 0 | 112 |
| `T dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate:: editor_entry:: deferred_input::` | 0 | 545 | 0 | 0 | 2209 |
| `T replies:: visit:: worker_failures:: working_files:: save_hand:: close_prompt:: panel_text::` | 0 | 79 | 0 | 0 | 716 |
| `T actions::tests:: refresh::tests::drafts:: sections::tests::` | 0 | 32 | 0 | 0 | 18 |
| `cargo test --release --offline -p solid-viewport` | 0 | 141 | 0 | 0 | 2 |
| `tools/gate/demos.sh` | 0 | 34 | 0 | 0 | 1220 |

No demo changed. I did not run the whole app crate, the merged head, round 7’s long group or volumes. The repeat reading was in the harness because the remote does not set the repeat flag.

## End state

All eight private windows received remote `quit`, exited zero and were confirmed gone by `pgrep`. Nothing of mine is running. `git status --short` was empty and `git diff --check d4650ac1..dimvalue1` passed.

`git log --oneline d4650ac1..dimvalue1`

```text
c79188c7 Capture an ask’s ownership when creating the pending sketch edit
cf27ffd8 Cross ask wait inputs with the field senders and reproduce the second saved diameter
```
