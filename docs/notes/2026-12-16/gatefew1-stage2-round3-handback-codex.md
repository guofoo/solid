# gatefew1, stage 2, round 3: the Codex engineer's hand-back, 2026-12-16 (12:16)

The engineer's last message, kept as it came (head `57b146fa`, four commits on `546a5611`). Its evidence (runs, take-out diffs, whole bars, screenshots, saved files) stays in
`/private/tmp/claude-501/s/283008210176/scratchpad/gatefew1/stage2/round3/`, which a reboot clears.

---

# gatefew1 · Stage 2, round 3

**Head `57b146fa768788c46e7c3918df0f7aacbd38dfa8` on `gatefew1`.** Both BS reproductions now pass. All requested final runs passed, including 34 unchanged demos. The broad module run passed 1,094 tests with one manual timing test ignored.

Local commits from `546a5611` were `7a36a246` for the two red BS tests, `09293f6b` for the red tables, `3bf67096` for the repairs, guard and changelog, and `57b146fa` for the queued Save expectation. The last commit changed only a test.

## Law E · A reply keeps the cancellation

On the old head I saw “Checking support edges for Sketch 3. Esc cancels. Saving ...”, then “Saving ...” on both Escape down and up, then “Saved <path>”. The file existed and the request was gone. The file operation had substituted its message for the cancellation in `show_status_keeping`. The reply then replaced that message.

`editor_entry.rs::cancel_entry` now records the end separately. `refresh.rs:367`, `bar_content`, puts its words after the current message and in the bar’s fitted pieces. The file substitution happens before that composition. New input in `main.rs` or a direct widget activation in `actions.rs` retires the end. Key release, focus changes and worker signals leave it in place.

`editor_entry/tests/endings.rs` crosses Document, Edited, Tool, Selection and Escape with 19 cases in both delivery orders. The cases come from the three worker mailboxes, three file operations, two Rebuild commands and eleven bar writers read from the source. This includes the busy file substitution. **80 of 190 were red** on the old behavior, 77 with the reply after the end and three with history first. All 190 pass. The table uses real worker deliveries, scripted read failures for Open and Import, and injected notices for stopped workers. It also exercises writers directly. It does not open system panels or stop real workers.

## Law P · Check the stock at opening

After cancellation and recovery I measured an existing projection, no pending job, a final answer and an unchecked flag of false. Point 2 was nevertheless at (−5, −6) mm. Release saved −5 and built 1,620 mm³. Dimension saved Ø20 even though the volume was 3,600 mm³.

The old history handler asked again only while a request was live. Later, the presence of an earlier plane projection was enough to reuse it. Recovery can omit a failed feature without changing the document revision.

`editor_entry.rs::settle_entry` now calls `combine.rs:862`, `entry_projection_changed`, immediately before deciding whether to open. It compares the submitted recipe with the current projection recipe, including the stock sources and omitted features. A mismatch goes through the existing build planner and checked-answer path. History retains authority over rows it solved. I removed the live-request condition from `replies.rs`. The test helper drains the extra job when the final dispatch requests a fresh projection.

`editor_entry/tests/reentry.rs` covers the following cases.

| Table | Red on old behavior | Final red |
| --- | ---: | ---: |
| End before any delivery | 60/300 | 0 |
| End after nested delivery, before recovery | 60/300 | 0 |
| End after delivery with J held | 12/300 | 0 |
| Two changes, no prior request, Undo, Redo, fail again | 24/30 | 0 |
| Stair before and after changing the size | 0/12 | 0 |

The 900 cells cross toolbar, row, name, sketch menu, consuming feature menu and Hole Edit points with Free, Waiting, Solved, Lost and Rolled, the five ends, three delivery orders and two retries. All 132 failures were Solved. The 12 late failures followed document replacement. The extra 24 were all six routes for the first four changes. Rebuild and fail again already passed.

The same route uses Release Reference. The alternate uses Dimension, via the row from the toolbar and via the toolbar from the other routes. This samples one alternate per route. The guide checks the opening point and 100 mm reference, the first edit in a saved snapshot, and 3,600 mm³ where Extrude 3 exists. The Hole fixture replaces that extrusion. Stair checks 150 and 151 mm for Sketch 4 and 125 and 126 mm for the Hole sketch. Free and Rolled exercise held entry without a recoverable projection. Lost checks the lost-reference result. The original entry table still reports 276 applicable of 300, all green.

## Take-outs

Each ran alone in an archived copy with its own target. I restored and compared the files. Each command exited 101 with zero passed, one failed and zero ignored.

| Change | Failing assertion | Seconds |
| --- | --- | ---: |
| Hide the end during a file operation | `transition.rs:499` got “Saving ...” instead of “Saving ... Edit Sketch cancelled” | 222 |
| Clear the end on a build report | `endings.rs:234` got “New document. The display worker stopped” without “Edit Sketch cancelled. The document changed”, 25 red | 27 |
| Skip the opening check | `editor_entry/tests.rs:686` saved −4.9999999999999964 instead of 22.5 | 7 |
| Replace the opening check with the former `entry.is_some()` recovery policy | Same saved-point assertion at line 686 | 9 |
| Add a viewport tap reader | `tests/sources.rs:349` counted 33 occurrences in `drag.rs` instead of 31 | 10 |

The source tripwire now reads both `app/src` and `crates/viewport/src`.

## Hidden windows

I ran 30 private release windows on `3bf67096`. The final test-only commit left the application unchanged. All 30 start and quit PIDs matched, all exited 0 through remote `quit`, and each was absent from `pgrep`.

For the fast Cmd-S then Escape order I used four stair windows and four guide windows with J held. In the following whole-bar readings, `<path>` is the individual file under `stage2/round3/w/{stair1…4,guide1…4}/part.solid`.

* Stair, four of four. “Checking support edges for Sketch 4. Esc cancels” → “Saving ... Edit Sketch cancelled” → “Saved <path>. Edit Sketch cancelled”. All four files matched the source byte for byte, with height 300 mm.
* Guide, four of four. “Checking support edges for Sketch 3. Esc cancels” → “Saved <path>. Edit Sketch cancelled”. The first read already had the save result. Height was 22 mm. After J came up, all four showed the following full bar.

> Saved <path>. Sketch 3: The edge Extrude 1 edge (Line 1 / end) no longer ends at the side of Extrude 2 along Circle 1 where it was picked; the edge is 100 mm now. Edit Sketch, click its line, press Replace Reference and click the same edge to keep it as it is now. The edge Extrude 1 edge (Line 3 / end) has split; the line follows the piece nearer where it was, 55 mm now. Edit Sketch, click its line, press Replace Reference and click the piece it should follow. Edit Sketch cancelled

For all-edge Fillet recovery, both Escape and selecting Sketch 1 ended the first wait. The bar reported “Fillet 1 failed. The triangle model could not verify the 200 mm fillet. Showing Cut 1”, the edge notices above and “Edit Sketch cancelled”, with “The selection changed” for selection. Asking again showed “Checking support edges for Sketch 3. Esc cancels”, then “Pick: click an outline to edit it”. All four showed “Length 2 = 100 mm (reference)” and area 1,200 mm².

| End | First edit | Saved Point 2 in mm | Saved figure | Extrude 3 |
| --- | --- | --- | --- | ---: |
| Escape | Release | (22.5, −6) | Line 5 released, 100 mm | 3,600 mm³ |
| Selection | Release | (22.5, −6) | Line 5 released, 100 mm | 3,600 mm³ |
| Escape | Dimension | (22.5, −6) | Ø75 mm | 3,600 mm³ |
| Selection | Dimension | (22.5, −6) | Ø75 mm | 3,600 mm³ |

All 18 round 2 replays saved byte-identical files. At 760 and 1000 points the second press selected Sketch 3 or Cut 2 in the part. At 1320 both stayed in Sketch 4. A genuine double click opened Sketch 4. Fillet, Chamfer, Shell, Sketch on Face and Measure all ended with “Edit Sketch cancelled. Another tool is active”. Typed text, focus, menu and Delete took one Escape before the request’s own Escape. Closing a menu over a ready answer opened Sketch 4. Escape alone cancelled.

## Runs

I exported `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Seconds are differences from `date`. A means `cargo test --release --offline -p solid --` and B means `cargo test --release --offline -p solid --bin solid --`.

| Final command | Exit | Passed | Failed | Ignored | Seconds |
| --- | ---: | ---: | ---: | ---: | ---: |
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | — | — | — | 3 |
| B `editor_entry:: --nocapture` | 0 | 24 | 0 | 0 | 847 |
| B `edit_gate:: --nocapture` | 0 | 21 | 0 | 0 | 845 |
| A `fields::` | 0 | 53 | 0 | 0 | 106 |
| A with the entry modules below | 0 | 1094 | 0 | 1 | 9082 |
| A `bar_answers:: bar_fit:: bar_history:: finish::reach_table:: tests::toolbar_wrap::` | 0 | 43 | 0 | 0 | 930 |
| A `tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 40 | 0 | 0 | 64 |
| `cargo test --release --offline -p solid-viewport` | 0 | 142 | 0 | 0 | 2 |
| `tools/gate/demos.sh "$demo"` for every unchanged demo, stopping on failure | 0 | 34 | 0 | — | 1174 |

The entry search with `git grep -l -E` returned the same 84 paths as round 2. The module filters were `actions:: commands:: deferred_input:: dimension_edit:: dimensions:: features:: finish:: history:: inspect_view:: measurement:: part_sketch:: parts:: patterns:: picks:: planes:: refresh:: revolve_axis:: sections:: sketch_copies:: sketch_tools:: sketch_trim:: sketch_ui:: tree_menu:: visit:: working_files::`. The ignored test was the manual bracket replacement timing.

| Evidence run | Exit | Passed | Failed | Ignored | Seconds |
| --- | ---: | ---: | ---: | ---: | ---: |
| B `bs_escape_while_save bs_reenter_after --nocapture` before repair | 101 | 0 | 2 | 0 | 14 |
| B `every_end_with_every_bar_reply --nocapture` before repair | 101 | 0 | 1 | 0 | 26 |
| B `editor_entry::tests::reentry:: --nocapture` before repair | 101 | 1 | 4 | 0 | 729 |
| `python3 bs.py` with the 12 BS cases | 0 | 12 | 0 | 0 | 253 |
| `python3 windows.py final` with the 18 replays | 0 | 18 | 0 | 0 | 2319 |
| A with the entry modules on `3bf67096` | 101 | 1092 | 2 | 1 | 12621 |

The two broad-run failures were the held-exit tests at 20 and 64, both `EditRow two`. Undo and Save had already been queued when Undo ended entry. N-414 puts “Saved <file>” before “Edit Sketch cancelled. The part was edited”. I changed that one expected sentence and retained the saved-byte, history and document assertions. Earlier development runs also caught the extra projection delivery and a direct viewport pick retaining cancellation. Both were corrected before the final runs.

## Limits and handoff

The changelog records the remaining refusal after a named-edge Fillet or Shell recovers. Release Reference can leave the reference in place. Changing the part’s size first lets it through. I did not change behavior inside an open editor, run the whole app crate or run volumes. The demos’ diff is empty.

Evidence is in `/private/tmp/claude-501/s/283008210176/scratchpad/gatefew1/stage2/round3/`, including `runs.tsv`, `final-sites.txt`, the take-out diffs, whole bars, screenshots and saved files. `git status --short` and `git diff --check 546a5611 HEAD` were empty. Nothing was pushed. No window or run of mine remains active.