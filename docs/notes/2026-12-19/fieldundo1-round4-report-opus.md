# fieldundo1 round 4: the Opus engineer's report

Handed back on 2026-12-19 at about 07:33 (its last message, the only copy); saved here at once. Kept as it came.

---

fieldundo1 round 4: done. Every check is green, the tree is clean, and none of the message's stop conditions came up. Branch `fieldundo1` in `/Users/edwardtan/git/solid-new/.worktrees/new/runE`, head **cb2f7644**.

Report folder (F): `/private/tmp/claude-501/s/283008210176/scratchpad/opus/fieldundo1/`

## Times (from `date`, PST, 2026-12-19)
- 02:02:48: merge of main.
- 02:09: first table on the merged head, before any repair.
- 02:15–02:22: repair compiled and checked against the old source.
- 02:51: tests run red against 91774552's source.
- 02:52–02:53: take-outs.
- 02:54: windows.
- 02:54–07:05: module run.
- 07:06: the seven guards.
- 07:32: demos.
- 07:32:39: end.

## Commits (`git log --oneline 91774552..fieldundo1`, my own)
- `5e378b7d` Merge branch 'main' into fieldundo1. Main was at 15877f2c; no conflict.
- `9807a089` The repair and the source guard.
- `ef8fcb07` The tests (unheld.rs).
- `cb2f7644` The changelog.

`git status --short` is empty. No test binary or window of mine is still running.

## Table 1: `F/round4_refusals.tsv` (25 cells, 15 columns)
**How the cells were built.** The table is generated from the forms (one per UNHELD field except the six disabled placement fields), times each form's refusing exits (from `round4_returns.tsv`), times each field's kinds of refusal.

**How the cells were sent.** As the window sends them:
- **Return:** by the key; the field lets the focus go.
- **A button:** by `press_with_focus`. It draws the button in a second `UiCheckTarget`, gives the button the key focus with `set_key_focus_from_user`, then sends Clicked. That is what Makepad's `Button` does on a press (`button.rs:2073-2078`). The test asserts the button holds the focus.
- **Back in the field:** by a press.

**Results.**

| Build | Law (e) | Focus after the refusal |
| --- | --- | --- |
| 91774552+main (5e378b7d) | 25 broken | "nowhere" in 9 cells (Return), "elsewhere" in 16 (the button) |
| Repair | 25 hold | the same: the repair does not depend on where the focus went |

- **Go-on condition: held.** Every broken cell is one where the focus left on the refusal.
- **Stop "a form half applied": did not occur.** "Form applied by the refusal" is false in all 50 measurements (document revision unchanged, `copy.solid1` absent).
- **Stop "Undo reaches a text from before the visit": did not occur.** In every cell Cmd+Z brings back exactly the entry before the refused text, never anything older.
- **Written file.** "Written as by hand" is true in all 50. After the repair, the entry before, applied, is what is saved.

Per cell, Cmd+Z back in the field, on 91774552+main and then after the repair:

| Cell | Before | After |
| --- | --- | --- |
| FilletRadius, Return and Apply, × {-1, abc} (entry "2") | the refused text | "2" |
| PatternCount, Return and Apply, × {1, x} (entry "3") | the refused text | "3" |
| PatternSpacing, Apply, × {abc, 0} (entry "90") | the refused text | "90" |
| SketchSize, Return "Q" (entry "7") | "Q" | "7" |
| ConflictName, Return and Save Copy, × {"", taken.solid}; taken.solid is refused by the disk ("taken.solid already exists. Choose its full name to replace it.") | the refused text | `<temp>/copy.solid` |
| RowCount, Apply Row, {1, x} (entry "2") | the refused text | "2" |
| RowSpacing, Apply Row, {abc, 0} (entry "10") | the refused text | "10" |
| RowDirection, Apply Row and Return, "Q" (entry "X") | "Q" | "X" |
| RowSecondCount, Apply Row, {1, x} (entry "2") | the refused text | "2" |
| RowSecondSpacing, Apply Row and Return, "oops" (entry "10") | "oops" | "10" |

**Base column.** The harness was not run on the base build (1fb6c961). The base comes from the hidden windows below (review CD's base binary, copied to `F/base-bin/solid`) and from review CD's logs: the base recovers the entry before in all four of the reviewer's trials.

## Table 2: `F/round4_returns.tsv` (35 rows)
Every return of every apply handler of these forms, with one word each, and whether the visit ended there on 91774552+main.

| Form | Takes the text | Refuses it | Other returns |
| --- | --- | --- | --- |
| Feature form (`apply_feature_pick_with_axis`) | start | nothing picked; start refused | document changed: closes; Sweep: defers; Return in Value goes to Count; Cancel/Escape: closes |
| Row/Ring (`sketch_pattern_actions` → `apply_pattern_fields` → `pattern_fields_answer`) | edit made; creating made | edit gate; second_direction Err; Row parse Err; Ring count Err; "Select a sketch pattern to edit." (twice); edit refused by the document; creating refused | **prior == layout ("already has these settings"): finds nothing to change**; Return in a field but the last: forward; cancel: closes |
| sketch_size (`size_returned`, `apply_sketch_picks`, `sketch_command`) | cleared; Fillet or copy made | edit gate; cannot read; Fillet or copy made nothing | Escape: takes it back |
| conflict_name (`handle_save_choices`, file reply) | written: the form closes | empty name; the disk's "already exists" | Cancel: closes |
| pos/rot | — | — | no handler; disabled fields (finding 3, main's) |
| Any form | — | — | Save or Cmd+S restores ("Entry not applied") |

- **On 91774552+main**, every refusal lost its visit on re-entry (law (e) broken).
- **Finding 2 (law (b)) was confirmed:** after "already has these settings" the bound field stayed edited, and Cmd+Z back in it brought back "4".

## The repair, and where
**`app/src/panel_text.rs`**
- `PanelText.refused: RefCell<HashMap<LiveId, String>>`: a field and the text its form refused.
- `enum Answer { Took, Refused, Unchanged, Closed }`.
- `answer_fields(cx, keys, answer)`, the one place that records a refused draft:
  - Refused: records the field and its text.
  - Took and Closed: forget it and break the history.
  - Unchanged: forgets it and calls `end_panel_input` (law (b)).
- Field lists by form: `SIZE_FIELD`, `PICK_FORM_FIELDS`, `COPY_FIELDS`.
- The door (`open_panel_visit`, UNHELD loop) keeps the visit only while the field still reads the refused text. Otherwise it breaks the history as before.
- `publish_panel_text` forgets the entry when it gives the field a new text.
- The false comment is corrected.

**Where each form answers**
- `commands/picking.rs`: `apply_feature_pick_with_axis`.
- `sketch_copies/panel.rs`:
  - `apply_pattern_fields` answers what `pattern_fields_answer` returns; "already has these settings" is Unchanged.
  - `cancel_sketch_pattern` answers Closed.
- `sketch_ui.rs`: `size_returned`, and `sketch_command` (Fillet/Copy by revision).
- `sketch_ui/picking.rs`: `apply_sketch_picks`.
- `edit_gate.rs`: `refuse_unchecked_edit` answers Refused for the fields of the input it refuses (TypedSize/Picks → size; ApplyPattern → copy fields).
- `disk/recovery.rs`: empty name answers Refused; `close_save_choices` answers Closed.
- `file_commands.rs`: a failed Save while the copy form shows answers Refused (the disk's async refusal).

**The source guard (`app/src/tests/sources.rs`): `every_exit_of_a_field_outside_the_panel_answers_for_its_text`**
- It asserts its field list is UNHELD minus the placement fields.
- It walks every non-test function in `app/src`. A function that names one of these fields and reads its text (`.text()` or `.returned(`) must call `answer_fields(`, or be named with a reason. 23 are named: routers, menus, Save's checks, setters and the drawing cue.
- It fails on a new reader, and on a stale name.
- Not covered by the guard: a refusing exit that reads no field (as the gate does).

## Tests, and red without the repair
New or changed tests in `unheld.rs`:
- `law_u_e_refused_entries_keep_their_visit`: the 25-cell table, asserting on the saved file.
- `law_u_g_a_refused_entry`, made true. It now sends the real press, expects focus lost, and expects Cmd+Z to recover the entry before and to write it.
- `law_u_b_an_apply_with_nothing_to_change`: a row of 23. Count typed 4 then 23, Apply Row ("already has these settings"), Spacing, back in Count, Cmd+Z, Apply Row: Cmd+Z must show "23" and the file must be unchanged.
- `Form::PatternSpacing` added. Across-visits now has 160 cells.

**Red on 91774552.** I checked out 91774552's `app/src` with the two test files kept at HEAD; files main added after it stayed in place. Log: `F/r4-on-91774552.log`. 4 failed, 2 passed:
- `law_u_g_a_refused_entry` panicked at unheld.rs:422: `"FilletRadius: kept false, waiting \"-1\", undone \"-1\" for \"2\", wrote no fillet"`, `"PatternCount: kept false, waiting \"1\", undone \"1\" for \"3\", wrote no pattern"`, `"RowDirection: kept false, waiting \"Q\", undone \"Q\" for \"X\", wrote points (15.000, 10.000)"`.
- `law_u_e_refused_entries_keep_their_visit` panicked at :585: `LAW-U-E refusals: 25 cells, 25 broken`.
- `law_u_b_an_apply_with_nothing_to_change` panicked at :452: `assertion left == right failed: the text the Apply took left: "4" right: "23"`.
- The guard panicked at sources.rs:584, listing `apply_feature_pick_with_axis`, `handle_save_choices`, `apply_pattern_fields`, and the sketch functions as readers that neither answer nor are named.
- The same 4 are red on the merged head 5e378b7d with the repair files restored (`F/r4-before-2.log`).

**Take-outs** (each on HEAD with nothing else running; the tree restored after each, `git status` empty):

| Take-out | Log | What failed |
| --- | --- | --- |
| T1: door's memory dropped (`refused = false && …`) | `F/r4-takeout-1.log` | `LAW-U-E refusals: 25 cells, 25 broken` (:585); `law_u_g_a_refused_entry` (:422), Cmd+Z shows "-1", "1", "Q" |
| T4, in the same build: a new reader `fn peek_size` in sketch_ui.rs | `F/r4-takeout-1.log` | the guard (:584): `these read the text of a field outside the panel and neither answer through answer_fields nor are named: [("app/src/sketch_ui.rs", "peek_size")]` |
| T2: the Row form's Refused answer removed in `apply_pattern_fields` | `F/r4-takeout-2.log` | `LAW-U-E refusals: 25 cells, 10 broken`, exactly the 10 Row cells, e.g. `RowCount | Button(copy_apply) | "1" | "2" | … | "1" | … | broken`; `law_u_g_a_refused_entry`: `RowDirection: kept false, waiting "Q", undone "Q" for "X"` |
| T3, in the same build: Unchanged → Took at "already has these settings" | `F/r4-takeout-2.log` | `law_u_b_an_apply_with_nothing_to_change` (:452): `left: "4" right: "23"` |

## Hidden windows
All private, ended with the remote client's `quit`: 20 windows this round, every one `quit 0 gone` (listed in `F/windows.tsv`).

| Trial | Base (02:09 and 02:54) | Pre-repair head (02:10) | After (02:54) |
| --- | --- | --- | --- |
| Sketch Row spacing 14.271 → oops, real click on Apply Row | focus left; Cmd+Z '14.271'; saved 14.271 | Cmd+Z 'oops' | focus left; Cmd+Z '14.271'; saved 14.271 |
| count 4 → 1, Apply Row | Cmd+Z '4'; saved 4 | '1' | Cmd+Z '4'; saved count [4,1] |
| direction X → Q, Apply Row | Cmd+Z 'X'; saved x | 'Q' | Cmd+Z 'X'; saved x |
| Fillet Radius 2 → -1 by Return | focus left; Cmd+Z '2'; saved radius 2.0 | '-1' | focus left; Cmd+Z '2'; saved radius 2.0 |
| Added: Radius -1 by Return, then Cmd+S | field '2'; "Entry not applied. Kept 2 mm. Saved …" | not measured | the same as base |

The added Cmd+S trial confirms the changelog's new sentence on both builds.

## Changelog (cb2f7644)
- The still-open item about a refused Return losing the text before it is taken out.
- The false claim that a refused Apply Row keeps the focus is taken out.
- The paragraph now says:
  - a refused value keeps its visit: Return lets the focus go, a press on Apply takes it, and Cmd+Z back in the field brings back the text before;
  - an Apply that finds nothing to change has taken the text;
  - unapplied text stays until Save or Cmd+S, which gives the form back its last applied values with "Entry not applied" (a Radius of -1 refused, then Cmd+S, shows 2 again).

## Runs (all with CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4; machine load about 42)

| Run | Exit | Result | Time |
| --- | --- | --- | --- |
| Module run (`field_numbers:: fields:: edit_gate:: bar_answers:: picking:: recovery:: deferred_input:: refresh:: finish:: visit:: sketch_copies::`) | 0 | 514 passed, 0 failed, 0 ignored (other targets 0/0/0) | 15,043 s (about 4 h 10 min, under the load) |
| The seven guards | 0 | 45 passed, 0 failed, 0 ignored | 71 s |
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | built | 11 s, and again before the demos |
| `tools/gate/demos.sh` | 0 | "demos: 34 passed, 0 did not" | about 1,540 s |
| Focused run (`visits:: tests::sources:: edit_gate:: sketch_copies:: recovery::`) | 0 | 87 passed | 1,505 s |

- Warnings: 3, all the existing `makepad_os` cfg warnings at main.rs:121; none are mine.

## Not run, or not covered
- The whole crate on the merged tree, and the volumes (not mine, per the message).
- The harness table on the base build: the base comes from the windows and review CD's logs only.
- No cell for:
  - the edit gate's Refused answer (it needs an unchecked sketch);
  - Closed in `close_save_choices` and `cancel_sketch_pattern`;
  - the sketch_size refusals through `apply_sketch_picks` and `sketch_command` (Fillet/Copy with a size that makes nothing).
  The table's only SketchSize cell is Return with "Q" (`size_returned`). Removing these answers would turn no test red.
- The Cmd+S trial was not run on the pre-repair head.
- Finding 3 (the disabled placement fields take typing) is main's, as the message says, and is not touched.

No bare `patch`, no `kill`, no `timeout` with cargo, no Open/Import/Save As/Export on a window.
