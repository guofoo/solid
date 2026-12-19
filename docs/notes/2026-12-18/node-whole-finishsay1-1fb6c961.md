# The node's whole run of `trial/finishsay1-main` (`1fb6c961`, finishsay1 `289d4095` with main `9f8136dc` in it): RED in the app's crate

Sent 2026-12-18 19:49, ended 20:44 (3,280 s on the node: Apple M4, rustc 1.100.1, 8 jobs, 8 test threads; the node's figures). Saved at 20:46.

- App's crate: **1,485 passed, 3 failed, 2 ignored** (the two timing tests ignored by attribute).
- Build: ok. Volumes: 39 bodies compared, 0 not compared, all as recorded. Demos: 34 passed, 0 did not.
- `whole: app=101 build=0 volumes=0 demos=0`

The three failures, all in `editor_entry::` (the tests `gatefew1` brought to `main`), as the log has them:

```
failures:

---- editor_entry::tests::endings::every_end_as_shown stdout ----

thread 'editor_entry::tests::endings::every_end_as_shown' (12003946) panicked at app/src/editor_entry/tests/endings.rs:147:22:
new bar writer hidden_row_answer

---- editor_entry::tests::endings::every_end_with_every_bar_reply stdout ----
reply kinds [Model(Display), Model(Nested), Model(History), File("Save"), File("Open"), File("Import"), Rebuild("Rebuild"), Rebuild("RebuildSelected"), Writer("status"), Writer("field_answer"), Writer("hidden_row_answer"), Writer("cue_status"), Writer("replace_receipt"), Writer("hole_status_ready"), Writer("receipt"), Writer("build_status"), Writer("show_edit_status"), Writer("compose_status"), Writer("show_status"), Writer("show_status_keeping")]

thread 'editor_entry::tests::endings::every_end_with_every_bar_reply' (12004388) panicked at app/src/editor_entry/tests/endings.rs:147:22:
new bar writer hidden_row_answer
BAR RED Document Writer("hidden_row_answer") before true

thread 'editor_entry::tests::endings::every_end_with_every_bar_reply' (12004388) panicked at app/src/editor_entry/tests/endings.rs:147:22:
new bar writer hidden_row_answer
BAR RED Document Writer("hidden_row_answer") before false

thread 'editor_entry::tests::endings::every_end_with_every_bar_reply' (12004388) panicked at app/src/editor_entry/tests/endings.rs:147:22:
new bar writer hidden_row_answer
BAR RED Edited Writer("hidden_row_answer") before true

thread 'editor_entry::tests::endings::every_end_with_every_bar_reply' (12004388) panicked at app/src/editor_entry/tests/endings.rs:147:22:
new bar writer hidden_row_answer
BAR RED Edited Writer("hidden_row_answer") before false

thread 'editor_entry::tests::endings::every_end_with_every_bar_reply' (12004388) panicked at app/src/editor_entry/tests/endings.rs:147:22:
new bar writer hidden_row_answer
BAR RED Tool Writer("hidden_row_answer") before true

thread 'editor_entry::tests::endings::every_end_with_every_bar_reply' (12004388) panicked at app/src/editor_entry/tests/endings.rs:147:22:
new bar writer hidden_row_answer
BAR RED Tool Writer("hidden_row_answer") before false

thread 'editor_entry::tests::endings::every_end_with_every_bar_reply' (12004388) panicked at app/src/editor_entry/tests/endings.rs:147:22:
new bar writer hidden_row_answer
BAR RED Selection Writer("hidden_row_answer") before true

thread 'editor_entry::tests::endings::every_end_with_every_bar_reply' (12004388) panicked at app/src/editor_entry/tests/endings.rs:147:22:
new bar writer hidden_row_answer
BAR RED Selection Writer("hidden_row_answer") before false

thread 'editor_entry::tests::endings::every_end_with_every_bar_reply' (12004388) panicked at app/src/editor_entry/tests/endings.rs:147:22:
new bar writer hidden_row_answer
BAR RED Escape Writer("hidden_row_answer") before true

thread 'editor_entry::tests::endings::every_end_with_every_bar_reply' (12004388) panicked at app/src/editor_entry/tests/endings.rs:147:22:
new bar writer hidden_row_answer
BAR RED Escape Writer("hidden_row_answer") before false
E replies 200, 10 red

thread 'editor_entry::tests::endings::every_end_with_every_bar_reply' (12004388) panicked at app/src/editor_entry/tests/endings.rs:260:5:
assertion `left == right` failed
  left: 200
 right: 190

---- editor_entry::tests::transition::waiting_words_last_exactly_as_long_as_the_request stdout ----
W 27, 1 red

thread 'editor_entry::tests::transition::waiting_words_last_exactly_as_long_as_the_request' (12035313) panicked at app/src/editor_entry/tests/transition.rs:341:5:
Finish(SketchOnFace) live false got "Sketch 3 is a sketch. Click a flat face or a plane to start a sketch on it. Edit Sketch cancelled. Another tool is active" expected "Click a flat face or a plane to start a sketch on it. Edit Sketch cancelled. Another tool is active"


failures:
    editor_entry::tests::endings::every_end_as_shown
    editor_entry::tests::endings::every_end_with_every_bar_reply
    editor_entry::tests::transition::waiting_words_last_exactly_as_long_as_the_request

test result: FAILED. 1485 passed; 3 failed; 2 ignored; 0 measured; 0 filtered out; finished in 2532.40s

```
