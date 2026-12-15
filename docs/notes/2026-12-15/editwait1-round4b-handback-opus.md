# editwait1, round 4 finished (the merge with `main`, the guard widened): the hand-back (the same Opus engineer; 2026-12-15 04:38 to 06:10)

The engineer's last message, as received. On the trial, `trial/editwait1-port` in
`.worktrees/new/trialC` (decision N-366).

## editwait1, round 4b: hand-back (Opus engineer)

Everything asked for is done and every run below is green at the final head. Two merged rectsize1 tests failed on my first runs and needed small test-only commits after the merge commit (point 1). The replay of a held exit has no row (point 4).

**Worktree:** `/Users/edwardtan/git/solid-new/.worktrees/new/trialC`, branch `trial/editwait1-port`, head **84242704**.

**Commits, oldest first:**
- **79b42538**: the merge commit (parents 3f7cec31 and main's 55426477). It holds your changelog resolution, the four asserts fixed to the enum, five new rows in the commit_fields guard, and a new table on the size grid's documents.
- **26fd05d6**: point 2. The guard now covers every place that applies a field's exit, with the closings, the new doors rows and one changelog sentence.
- **be64e30d**: the gate's table now expects rectsize1's answer for a Width held by Equal.
- **84242704**: rectsize1's grid now lets the part's edges be checked before it types.

The last two are follow-ups to the merge, test code only. My first runs on the merged tree found:
- **be64e30d**: three open cells of the table's Width row failed (Solved, Failed, SketchAlone). Width 50 on Sketch 3's rectangle, held Equal to the part's front edge, now stays with rectsize1's sentence ("Width stays 100 mm. Related constraints: Equal: Line 1, Line 5 on the part, …"). Before the merge it was taken. The cell now asserts: file unchanged, and rectsize1's sentence naming the Equal rather than the gate's.
- **84242704**: rectsize1's own grid failed in its cells whose sketch follows the part (`fourteen_overlaps_…`, `typed_values_by_hold`). With no display worker those edges were never checked, so editwait1's law 3 (N-323) left the field empty. Those cells now open with the display worker answering, before and after Edit Sketch. The grid's expected outcomes are unchanged.

rectsize1's behaviour is unchanged.

### 1. What a rectsize1 refusal answers: `Taken`, as you read it
- From the code: `commit_fields` answers `Refused` only when `refuse_field` (the gate) refuses.
- A rectsize1 refusal comes back from `finish_displayed` as its sentence: `fields::stays` through `edit_outline` or the Point branch of `apply_field`. Then `ended = true`, `field_answer` and `document_changed` run, and the field shows its value again. The exit was applied and the input goes on.
- The grid enters through `type_value`, which now asserts `Taken` on every cell, its "stays" refusals included. It passes.

**Typed Width, Height, U, V, Diameter or Corners during the check:** my sweep never reached these fields by typing. Its Width and Point X rows call `finish_displayed` directly. On a rectangle that follows the part, these fields can't be typed during the check at all:
- `sketch_panel` shows no fields for a picked point or outline while the edges are unchecked (`[Pick::Point(_)] if unchecked => Vec::new()`, `_ if unchecked && picked_outline => Vec::new()`). This is law 3.
- So there is no text there for the gate to refuse.
- New table `fields::tests::size::while_the_edges_are_checked_no_size_is_shown_and_after_the_answer_a_typed_size_is_mains` covers this. It has 30 cells (all gated sizes × Converted, On, Along), each entered by the window and by `commit_fields`, so 60 rows.
- During the check it asserts: the check runs, the pick is held, the field is absent.
- After the answer it asserts: the typed size gives the same document, bar and field as a control that waited, and `commit_fields` answers `Taken`.
- Result: 0 faults.

### 2. The widened guard
New guard: `tests::sources::every_place_that_applies_a_fields_exit_is_the_door_behind_it_or_asks_it_first`.
- It reads every call outside the tests to `start_field_edit`, `enter_field`, `finish_displayed` or `hold_field_exits`.
- Each enclosing function must be in its table.
- An own route must call `refuse_field_in_hand`, `refuse_typed_exit` or `refuse_field_entry` before each such call.
- `hold_field_exits` must ask `refuse_typed_exit` before it calls `hold_input`.

| file | function | kind |
|---|---|---|
| commands.rs | `commit_fields` | the door (`refuse_field` before each typed exit; held exits through `hold_field_exits`) |
| panel_text.rs | `start_field_edit` | behind the door: every caller is a row of this table |
| save_hand.rs | `enter_save_field` | behind the door: `execute_command`'s Save asks `refuse_field_in_hand` before `save_in_hand`, its only caller |
| field_choices.rs | `choose_field_value` | behind the door: `open_field_choice` asks `commit_fields` first; no field with choices belongs to a sketch |
| replies.rs | `commit_reply_field` | own route: Save via `write_document`, a dialog's answer, a feature's reply |
| deferred_input.rs | `apply_deferred_field` | own route: a held exit replayed |
| deferred_input.rs | `defer_action_batch` | own route: a batch held while input is held |

Two helpers in `edit_gate.rs`:
- **`refuse_field_in_hand`**: asks `field_in_hand`, then `refuse_field`.
- **`refuse_typed_exit`**: for an exit taken out of its field. If the gate refuses, the text goes back into the field with its focus and the bar's sentence.

The `commit_fields` guard also lists the merged callers, five rows (now 22).

### 3. New doors rows (16 rows now)
New rows, each with the 14 typed and the check running:
- Save, clean and unsaved.
- Save with a tool in hand (Dimension), clean and unsaved. The tool is set on the editor directly, because a tool's button drops the label pick.
- Save As's answer, clean and unsaved.
- A feature's reply.
- The field's Return while input is held, clean and unsaved.

Each row asserts: nothing written, the text and focus kept, the bar's sentence, and after the answer the waited control's document and file.

| row | before the closing | closed by |
|---|---|---|
| Save, Save with a tool | green: Save already asked `field_in_hand` | — |
| Save As's answer ×2 | **red**: after the answer the field showed 12 (or 16) where the control has 14. The dialog's path had run `end_panel_input`, marking the 14 as taken. | `commit_reply_field` asks `refuse_field_in_hand` first |
| Reply | green: `ready_for_reply` waits for a focused draft and says nothing (the row expects the bar unchanged) | — |
| Held ×2 | **red**: the exit went into the queue (`held true`); its replay would apply it while the gate is closed | `defer_action_batch` asks `refuse_field_entry`; `hold_field_exits` asks `refuse_typed_exit` and returns `FieldCommit` |

Put-backs, logs in `/private/tmp/claude-501/s/283008210176/scratchpad/editwait3/round4b/`:
- **All closings out:** the doors table had 4 faults (Dialog ×2, Held ×2) and the new guard failed on 6 calls plus the `hold_field_exits` check.
- **The reply closing alone out:** Dialog ×2 red, and the guard flags `commit_reply_field`.
- **The held closing alone out:** Held ×2 red, and the guard flags `defer_action_batch` and `hold_field_exits`.

### 4. Not done, and what wasn't run
- **No row for a held exit's replay.** `apply_deferred_field` is closed, but only the guard holds it.
  - A test window can't settle the focus that replays the queue. Without the closing the first red attempt hung, so the held row now stops at the queue.
  - The route's steps: input held → Undo queued → Length 1 typed with Return, queued while the gate is open → the hold ends → the Undo replays and starts the check → the field's replay is refused.
  - Proving it needs a hidden window, which I didn't run.
- **Not run:**
  - the app's whole crate (your fourth read runs it);
  - volumes and demos;
  - any hidden window;
  - a put-back of `apply_deferred_field`'s closing alone (the guard flags it in the all-out put-back).

### Runs at 84242704
Each run used `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline.

| run | passed / failed / ignored | seconds |
|---|---|---|
| build `-p solid` | ok | 1 |
| `edit_gate::` + `tests::sources::` | 31 / 0 / 0 (doors 16 rows, 0 faults; table 258 cells, 0 faults) | 981 |
| `fields::tests::size` + `dimension_edit::` | 23 / 0 / 0 (sizes table 60, 0 faults) | 113 |
| `sketch_tools:: savehand dimensions:: file_commands::` | 390 / 0 / 0 | 319 |
| `-p solid-viewport` | 140 / 0 / 0 | 2 |
| guards: `tests::clocks demo_lines new_features seam sources temp_places window` | 37 / 0 / 0 | 121 |

The tree is clean (`git status --short` is empty). Nothing of mine is running, and I started no app windows this round. The owner's pid 53890 was not touched.
