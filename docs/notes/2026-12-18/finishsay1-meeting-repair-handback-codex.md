# finishsay1: the repair of its meeting with gatefew1's tables, the Codex author's hand-back (head `a6c59a5f`)

Handed back on 2026-12-18 at 22:25; saved here at 22:26. The engineer's last message, kept as it came.

---

Repaired, nothing dropped

**Tests only.** Both commits are on `finishsay1` at `a6c59a5f`. No product code changed. All three failures reproduced on `289d4095`.

**Hidden rows.** The missing `hidden_row_answer` driver stopped the fit test and left 10 of 200 reply cases red. The driver now hides a Box under the heading Mount and checks “Show Mount to select its rows” before and after each of the five Edit Sketch endings. All 200 replies and 1,580 fits passed, including the original 1,495 fits. The counts follow the reply list and include both heading lengths. No change to `publish_with_target` was needed.

**Sketch on Face.** The sole changed wording expectation was `Finish(SketchOnFace)`, with the request ended. Law F supplies the first sentence and N-429/N-452 keep the ending. The complete expectation is “Sketch 3 is a sketch. Click a flat face or a plane to start a sketch on it. Edit Sketch cancelled. Another tool is active”.

All 27 transition cells passed. The toolbar list enumerates 14 pickers, so it exercises just one selection for Sketch on Face. The new table starts that picker with all 21 obstacle variants, including both curved-face descriptions, for 22 cases. It supplies each diagnosis at picker entry because changing the selection first would end the request. The original Sketch 3 cell presses the toolbar button. All 115 fits across 483, 600, 760, 1000 and 1320 points kept the reply’s beginning and the complete ending once, within three lines.

**One intermittent failure.** The first bar run missed “Showing Box 4” at `finish/reach_table.rs:481` in `all_three_failures_stay_on_the_bar_after_the_stack_chamfer`. This matches N-394’s known race. `Window::settle` does not wait for the failed parts’ histories. I left that test unchanged. The entire group passed on repeat at the same head.

**Runs** used `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` and `cargo test --release --offline -p solid --`. Seconds came from `date`. The focused runs used `--nocapture`.

| Filters or focused tests | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Three reported failures on `289d4095` | 101 | 0 | 3 | 0 | 22 |
| Both `endings::every_end` tests | 0 | 2 | 0 | 0 | 29 |
| Three original tests plus `support_replies_keep_the_tool_ending` | 0 | 4 | 0 | 0 | 31 |
| Same four on final head | 0 | 4 | 0 | 0 | 32 |
| `editor_entry:: edit_gate::` | 0 | 54 | 0 | 0 | 3089 |
| `bar_answers:: bar_fit:: bar_history:: finish:: tests::toolbar_wrap::` | 101 | 163 | 1 | 0 | 1016 |
| `tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 42 | 0 | 0 | 89 |
| Same bar group, unchanged head | 0 | 164 | 0 | 0 | 1040 |

I did not run the whole crate, a separate build, demos, volumes or app windows. No job remains running. `git diff --check 289d4095..HEAD` passed.

`git log --oneline 289d4095..HEAD`

```text
a6c59a5f Check Sketch on Face diagnoses beside the Edit Sketch ending through the fitted bar
5ca0588a Drive the hidden part reply before and after each Edit Sketch ending
```

`git status --short` was empty.