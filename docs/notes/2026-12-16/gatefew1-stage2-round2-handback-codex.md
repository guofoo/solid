# gatefew1, stage 2, round 2 (N-403, N-402): the Codex engineer's hand-back, 2026-12-15 21:40 to 2026-12-16 01:23

The engineer's last message, kept as it came. Its report, run ledger, take-out diffs and windows are in
`/private/tmp/claude-501/s/283008210176/scratchpad/gatefew1/stage2/round2/`.

---

# gatefew1 · Stage 2, round 2

**Head `546a56112515435c77414e02b248aaef59068173`** on `gatefew1`, from the architect’s merge `05aa8818`. All requested final runs passed. One manual timing test was ignored. The demo diff is empty.

## Commits

| Commit | Change |
|---|---|
| `5e5528a4` | Red test for the cylinder editor before its first click |
| `ac4800bb` | Red tables for second presses, waiting words and Escape |
| `24c1904d` | Expand entry orders, including recovery |
| `2e321f60` | Add document-view cells and check the final Hole answer from either worker |
| `2b53adf7` | Deliver cylinder support before Size clicks |
| `7fe954fa` | Check pending projections against recovered stock |
| `546a5611` | Hold T, W and E, add the source tripwire and update the changelog |

## The two red tests

I reproduced all 52 failures at `app/src/fields/tests/size/tools.rs:238`. `Window::on_cylinder` called the ordinary Edit command, which already runs in the outer input scope. It supplied a local face mesh but had no display worker to answer the request. The first click found no editor.

In `fields/tests/size/tools/poses.rs` the helper now starts the worker, requests the build, presses Edit, delivers the answers and dispatches a signal. `the_rim_window_is_editing_the_checked_cylinder_before_its_first_click` checks the editor ID, final answer, checked support, visible sketch bar and absence of a pending request. The original 294 and 70 cases passed with every expectation intact.

The first search missed a command caller in a field fixture. Its word-boundary expression was unreliable here and the earlier module run omitted `fields::`. I repeated `git grep -l -E` under `app/src` with literal `SketchCommand::Edit` and `New`, the entry and test constructors, face, plane and Hole helpers, button IDs and double-row calls. The 84 paths are in `round2/final-sites.txt`. I found no missing public route or second unsupported setup of this kind. The bar tests’ double-row helper now sends the first click too. Stage 3’s test-only door is unchanged.

## Laws and tables

Red counts use the production behavior of `05aa8818`. I reran the completed app tables in a private archive of the tests-only head `2e321f60`. Expected words and figures are hand-written.

| Table | Cells | Red before | Red at head |
|---|---:|---:|---:|
| T, row and name | 14 | 12 | 0 |
| T, document view | 12 | 4 | 0 |
| T, viewport label and outline | 10 | 2 | 0 |
| T, viewport inspection | 5 | 2 | 0 |
| W, whole bar | 27 | 4 | 0 |
| E, Escape | 10 | 8 | 0 |
| Entry orders exercised | 276 | 6 | 0 |

**T.** `Press::second_on` in `app/src/editor_entry.rs` compares row or name, item and heading. `visit/notice.rs::input_scope` forgets the target when the mode changes. The viewport keeps its count and compares labels, snapped points or placement within pick reach, and tool, body and picked part in `view/drag.rs::Target::same`. Entry and exit clear its clicks. `tests/sources.rs::every_reader_of_a_tap_count_is_known` is a source tripwire.

Row and name each cross a genuine pair, opening on the same or a shifted row, leaving, W for Move, a row removed above the target, and crossing between row and name. The second carries count 2. The document view crosses label, Line and stock with unchanged, key, boundary and moved target. These tests check the action, editor, selection, whole bar and saved snapshot. Windowless tests supply the native tree count and place the label plate. The viewport’s own tests cross label and outline with same, moved, tool, enter and return, and inspection with same, different face, different body, tool and return.

On the merged baseline, W between the two presses still opened Sketch 1 for both row and name. I checked the same unconditional count-2 readers in the `main` parent `5586928b`, at `actions.rs:497` and `object_list.rs:163`. I did not separately build that parent.

**W.** `refresh.rs::bar_content` adds the waiting words only while a request exists. Receipts retain the action alone. `State::entry_ended` checks the new tool before its selection changes. The table covers four `Tool::ALL` entries, 14 distinct pickers from `TOOLBAR_COMMANDS`, the five `End::ALL` cases through file, edit, Plane, selection and Escape, plus Fit, orbit, Save and answer. Four picker cases press the toolbar. The other ten start the picker directly because a selected operand can submit a build.

**E.** `App::escape_entry` gives Escape to the menu, an active dialog or field, or the request. The table crosses menu, typed Name, focused unchanged Name, Delete and bare request with one and two presses. It delivers late answers and checks that cancelled requests stay closed.

**Entry.** Toolbar, row, name, sketch menu, consuming feature menu and Hole points × Free, Waiting, Solved, Lost and Rolled × Before, During, After, Preview, OldAnswer, Recovery, Selection, File, Escape and Twice give 300 cells. I made 150 of the 174 formerly excluded cells, including held free entries, stale mail, input during recovery and loss after recovery. The remaining 24 are Free or Rolled × Preview or Recovery × six routes. Free has no support job. Rollback removes the row from the current build. Each exclusion prints its reason.

All six Solved × Recovery routes initially showed −5 mm instead of 22.5 mm. In `replies.rs`, when history omits failed stock and supplies no row for a pending projected sketch, Solid now asks for the projection again. The table checks 22.5 mm, a saved 75 mm diameter and 3,600 mm³ where the extrusion exists. A development run also caught a Hole assertion that required the nested job even when final history supplied the row. The test now requires a final source and the expected answer while the press is held.

**Separate limitation.** With a failed Fillet on one specified edge, the corrected opening showed 22.5 mm, but Release Reference said “The edit changed more than this sketch, and was not made.” The file stayed unchanged. I used a failed all-edge Fillet to isolate recovery and verified the original six failures again. The specified-edge refusal remains open. I left the inside gate and stage 3 work alone.

## Take-outs

Each ran alone in the private archive with its own target. I restored the file after each run and compared all 14 restored paths against the worktree. Each app run had 0 passed, 1 failed, 0 ignored. The viewport run had 0, 2, 0. All failed on content. Lines below are from the failing builds. T, W and E refer to `app/src/editor_entry/tests/transition.rs`.

| Change removed or fault added | Failing line and observation | Seconds |
|---|---|---:|
| Cylinder delivery | `poses.rs:637` None instead of editor 2 | 56 |
| Tree mode reset | T 133, 6 red, second press survived opening | 14 |
| Tree identity | T 133, 4 red, moved row opened editor 3 | 14 |
| All genuine doubles swallowed | T 133, 2 red, Sketch 1 only selected | 9 |
| Extra tap reader | `sources.rs:347` object list 3 tokens instead of 1 | 8 |
| View identity, viewport | `sketch/tests.rs:1009` 4 red, `parts/tests.rs:814` 3 red | 6 |
| View identity, document | T 471, 3 red, changed face opened dimensions | 41 |
| Keep waiting words in tool receipt | W 341, 4 red, “Checking” survived | 12 |
| Selection before tool | W 341, 3 red, “The selection changed” | 12 |
| Omit wait prefix | `editor_entry/tests.rs:491` wait missing on request | 11 |
| Drop prefix from action text alone | `bar_fit.rs:27` fitted Plane text disagreed at 640 | 12 |
| Drop prefix after Fit | W 341, 1 red, live request showed only Fit | 13 |
| Restore joint Escape dispatch | E 201, 8 red, menu also cancelled request | 14 |
| Remove projection recheck | `editor_entry/tests.rs:399` −5 instead of 22.5 | 12 |

## Hidden windows

I used BR’s stair copy and events at 1000.00/1000.05 and 1000.20/1000.25. The first press left “Checking support edges for Sketch 4. Esc cancels. Selected Sketch 4”. The opening showed Name “Sketch 4” and “Pick: click an outline to edit it”.

| Width | Top + 1 at x 163 | Center at x 163 |
|---|---|---|
| 760 | y 545, part, Sketch 3 selected | y 556, part, Cut 2 selected |
| 1000 | y 511, part, Sketch 3 selected | y 522, part, Cut 2 selected |
| 1320 | y 477, editing Sketch 4 | y 488, editing Sketch 4 |

At the narrow widths the Name field matched the selected row. The bar read “Sketch 4: 1 closed outline. Its feature uses this sketch. Selected Sketch 3” or ended “Selected Cut 2”, with “Sketch 4 is fully constrained” alongside. Neither opened another editor or dimensions. At 1320 the opening words remained. A genuine 760 double click opened Sketch 4. [760 end picture](/private/tmp/claude-501/s/283008210176/scratchpad/gatefew1/stage2/round2/w/final-760-doubleat1/after.png)

At 760 each tool’s whole bar began with the following sentence and ended once with “Edit Sketch cancelled. Another tool is active”. The result held after the worker quieted.

- “Fillet: click the edges. Return takes every edge of Part 1.”
- “Chamfer: click the edges. Return takes every edge of Part 1.”
- “Pick flat faces to leave open on one body. Press Return or Apply.”
- “Click a flat face or a plane to start a sketch on it.”
- “Pick the first point to measure.”

Escape kept “Checking support edges for Sketch 4. Esc cancels.” followed by “Menu closed”, “Edit cancelled” for either Name case, or “Delete cancelled. Nothing was deleted”. I read “Sketch 4b” back in full and saw “Sketch 4” restored. A second Escape, or the first on the bare request, said “Edit Sketch cancelled”. No late opening followed. Closing the menu with the answer ready let Sketch 4 open.

All 18 final and four rehearsal saves matched the original 54,715 bytes. Sketch 4 retained eight points, six curves, ten constraints and point 1 at (30, 100) mm. All 22 directly driven windows exited through remote `quit` with status 0 and were confirmed gone by `pgrep`. The demo gate managed its own windows.

## Runs

Both thread limits were 4. Seconds came from `date`. Counts are passed/failed/ignored and overlapping filters are not additive. A means `cargo test --release --offline -p solid --`, B means `cargo test --release --offline -p solid --bin solid --`, V means `cargo test --release --offline -p solid-viewport`.

| Final command | Result | Seconds |
|---|---|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` | exit 0 | 12 |
| B `editor_entry:: --nocapture` | 16/0/0 | 249 |
| B `edit_gate:: --nocapture` | 21/0/0 | 982 |
| A `fields::` | 53/0/0 | 120 |
| A with the module filters below | 1094/0/1 | 7213 |
| A `bar_answers:: bar_fit:: bar_history:: finish::reach_table:: tests::toolbar_wrap::` | 43/0/0 | 708 |
| A `tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 40/0/0 | 86 |
| V | 142/0/0 | 2 |
| `python3 windows.py final` with the 18 cases above | 18/0/0 | 521 |
| `tools/gate/demos.sh "$demo"` for each unchanged `demos/*.sh`, stopping on failure | 34/0/0 | 877 |

Module filters were `actions:: commands:: deferred_input:: dimension_edit:: dimensions:: features:: finish:: history:: inspect_view:: measurement:: part_sketch:: parts:: patterns:: picks:: planes:: refresh:: revolve_axis:: sections:: sketch_copies:: sketch_tools:: sketch_trim:: sketch_ui:: tree_menu:: visit:: working_files::`. The separate runs cover entry, gate, fields, window and toolbar tests. The ignored test was `parts::replacements::time_bracket_replacement_with_a_picked_face_and_edge_and_section`.

The red runs used B with `--nocapture`. The two original Offset tests went 0/2/0 in 26 s, `the_rim_window` 0/1/0 in 12 s, `editor_entry::tests::transition` 0/3/0 in 15 s and `entry_by_answer_by_input_order` 0/1/0 in 301 s. V `-- two_presses --nocapture` went 0/2/0 in 3 s. The private B replay of `editor_entry::tests::transition entry_by_answer_by_input_order a_recovered_projection` went 0/6/0 in 510 s.

[Run ledger](/private/tmp/claude-501/s/283008210176/scratchpad/gatefew1/stage2/round2/runs.tsv) includes the development runs, including two compile failures, initial fixture and wording corrections, the specified-edge refusal and the intermediate 14/1/0 entry run. Beside it are `final.sh`, `out.py` with every take-out filter, the individual diffs, outputs and `windows.log`.

I did not run the whole app crate or volumes. No model or engine files changed. `git diff --check` passed, `git status --short` was empty, nothing was pushed and nothing of mine remains running.