# fieldundo1, round 8: the engineer's report (Opus), 2026-12-20

The hand-back as it came (its only copy), saved by the architect on receipt.

---

fieldundo1 round 8: report (only copy)

Times (from `date`): started 15:19:33, red run 15:21:30, commit 15:31:52, handed back about 15:32 PST, 2026-12-20.

**Result:** the record is fixed, one entry in one file, committed as 200f7fc1. No product code changed. The failing guard was red before the change and green after. All 277 tests of `sketch_tools::` passed, and all 87 tests of the list in question 3 passed, the seven guards included.

**A finding of my own:** none that needs product code. The guard has no real hole here. One thing to know (I did not change it): the record watches a little deeper than its comment says in one place. `finish_sketch_for_feature` is two levels from the original five, but it is a callee in the record, so its callers `start_sections` and `make_feature_at_depth` are recorded too, one level past "direct callers and one level above them".

## 1. The record now, and why at that depth

In `app/src/sketch_tools/chain_exit_tests.rs`, `CALLERS`, this entry
`("sketch_ui.rs", "sketch_command", "finish_sketch", &[])`
is replaced by
`("sketch_ui.rs", "sketch_command_result", "finish_sketch", &[])`
with one comment line: "sketch_command only answers Size for this body; it is the level above." Nothing else changed: 7 lines added, 1 removed.

**Would a new caller of `sketch_command_result` that skips `sketch_command` be seen? No.**
- The scan sees two kinds of call:
  - calls of the five original functions (`commit_receipt`, `commit_path`, `save_chain`, `finish_chain`, `finish_for_command`), anywhere;
  - in production code, calls of any name in the record's third column (the condition is `CALLERS.iter().any(|r| r.2 == pair[1])`).
- `sketch_command_result` is not in that third column, so a call of it is not seen.

**The record's own rule does not ask for it.**
- Count the levels: `finish_chain` (one of the five) ← `finish_sketch` (direct caller) ← `sketch_command_result` (one level above).
- `sketch_command`, and any other caller of `sketch_command_result`, is two levels above.
- Before the branch, `sketch_command` sat where `sketch_command_result` sits now, and its callers were never recorded. For example, `commands.rs` `execute_command` calls `self.sketch_command(...)` and is not in the record.
- So a new caller of `sketch_command_result` is exactly as visible now as a new caller of `sketch_command` was before: not at all.
- The set of watched names is unchanged.
- `sketch_command_result` is private to `sketch_ui` (and its child `picking`), so a new caller could only be added there.

## 2. Does the wrapper keep the guard's meaning? Yes.

The early returns, the old body against `sketch_command_result`:
- **`begin_sketch_picks` true:** returned, and returns now (`Some(Refused)` only for Fillet and Copy while they gather picks). The branch did not change `begin_sketch_picks`. `apply_sketch_picks`, which it calls for ApplyPattern, still returns true whenever a pick session existed and false otherwise. That return is unchanged even though the branch rewrote the function.
- **`ends_chain && defer_chain`:** returned, returns `None` now. Both deferred closures (here and in `picking.rs:185`) still call `app.sketch_command`, the wrapper, so a replayed Finish both finishes and answers.
- **`ask_for_section_sketches`:** returned, returns `None`.
- **Dimension with nothing picked:** it was `return self.sketch_command(Tool(Dimension))`. Now it calls `sketch_command` and returns `None`, so the outer call does not answer a second time.
- **`Edit`:** `request_editor`, then `None`.
- **Arc and Tool with no editor or no sketch:** `None`.
- **Unchanged revision after a Constrain, Fillet, Copy or ApplyPattern:** returned. It still returns at the same point, now with `uses_size.then_some(Refused)`.
- **The end of the body:** it fell off the end. It now returns `(!placing).then_some(Took)`.

Every path leaves at the same point as before, and `finish_sketch` is called in the same match arm. Only return values were added. The only thing the wrapper adds after the body is `answer_fields(SIZE, …)`.

The file's tests of exits passed in run 4: `arc63`, `outline63`, `equal63`, `ninety`, `twenty`, and in `held_exits` `at_the_work_bound`, `at_the_old_floor` and the rest of the module.

## 3. The class: tests in the app's crate that read the app's sources or are generated from its lists

Every test below passed: the chain-exit ones in run 4, all others in run 5.

**A. Read the sources through `sources::rust_files`, `root`, `code_alone` or `read_to_string` under `src`**
- `tests::sources::` (27 tests): this includes `tests::sources::senders`, and `copy_words.rs` and `selection_fields.rs`, which are mounted inside it.
- `tests::seam::` (6), `tests::clocks::` (2), `tests::temp_places::` (7, of which the guard test reads the sources).
- `sketch_tools::relations::close_tests::worker::exits::chain_commit_callers`

**B. `include_str!` of an app source file**
- `refresh::tests::approx1::routes_come_from_the_code_s_list` (state.rs)
- `edit_gate::tests::the_table_holds_every_input` (dimensions.rs, sketch_copies.rs, part_sketch.rs, sketch_tools.rs, features.rs, edit_gate.rs, fields.rs, sketch_ui.rs)
- `refresh::tests::seed_off::table::the_table_holds_every_entry` (state.rs, actions.rs, fields.rs)
- `refresh::tests::meanings::every_panel_of_the_table_is_run` (meanings.rs, its own file)
- `refresh::tests::meanings::every_check_box_of_the_properties_panel_is_a_control_of_its_rows` (layout.rs)
- `refresh::tests::meanings::` the 11 tests `a_typed_value_belongs_to_the_{extrude_cut,extrude,sketch_hole,cylinder_hole,pattern,pattern_in_two_directions,revolve,mirror,fillet,chamfer,axis_dimension}_as_it_was` (layout.rs, through `table`, `shown`, `shown_panel` and `props_check_boxes`). `a_typed_value_is_kept_through_what_does_not_change_its_meaning` ran too, with the module; I did not trace whether it reads a source.
- `tests::toolbar_wrap::` these four (refresh.rs, through `whole_from_least`):
  - `every_toolbar_button_is_whole_on_the_window_from_the_least_width`
  - `…_with_the_recovery_offer`
  - `…_with_recent`
  - `…_with_the_offer_and_recent`
- `visit::tests::savehand::{save_with_work_in_hand, first_save_without_a_path, size_of_the_inventory}` (actions.rs, through `inventory::cases`)
- `editor_entry::tests::transition::support_replies_keep_the_tool_ending` (finish/support.rs)
- `editor_entry::tests::endings::{every_end_as_shown, every_end_with_every_bar_reply}` (state.rs and refresh.rs, through `replies()`)
- `tests::seam::replace_reference_asks_the_document_which_part_a_face_belongs_to` (finish/face_sketch.rs; already in `tests::seam::`)

**C. Reads the platform's source**
- `refresh::tests::field_numbers::intent::operations::text_input_operations_stay_in_the_table` reads Makepad's `core/src/text_input.rs` at the path given in Cargo.toml. A platform update can turn it red.

**D. Rows generated from a record that a source guard holds equal to the code**
- `dimensions::ask_ends::wait::press::input::senders::{field_exits, saves, held, replies}`: rows from `tests::sources::senders::SENDERS`. `held_digit_across_answer` also matched the filter and passed.
- `sketch_tools::relations::close_tests::worker::exits::{arc63, outline63, equal63, ninety, twenty}` and `…::held_exits::{at_the_work_bound, at_the_old_floor}`: rows from the acts in `CALLERS`.

**Left out, on purpose:**
- `edit_gate::tests::doors::`: its rows are a hand-written table that says it follows the `commit_fields` callers held in `tests::sources::`. It is not generated, and I did not run it.
- `app/tests/*.rs` (sketch_latency, sketch_parity, step_exchange): they read samples and demos, not sources.
- `tests::new_features::`, `tests::window::` and `tests::demo_lines::` are among the seven and ran. I did not check which of them read sources (new_features reads a fixtures folder; demo_lines reads demos/*.sh).

## Runs

All from the worktree, release and offline, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time in the foreground. "Count" is the process count I read just before each run.

| # | When | Command | Exit | Passed | Failed | Ignored | Seconds | Count |
|---|---|---|---|---|---|---|---|---|
| 1 | 15:21:30, before the change | `-p solid chain_commit_callers` | 101 | 0 | 1 | 0 | 2 | 1 |
| 2 | 15:21:45, after | `-p solid chain_commit_callers` | 0 | 1 | 0 | 0 | 17 (rebuild included) | 1 |
| 3 | about 15:22:10 | `-p solid --bin solid -- --list` (lists 1,683 tests, runs none) | n/a | n/a | n/a | n/a | n/a | 1 |
| 4 | 15:24:00 | `-p solid --bin solid -- sketch_tools::` | 0 | 277 | 0 | 0 | 169 | 0 |
| 5 | 15:27:07 | `-p solid --bin solid --` with the filters of the list and the seven guards | 0 | 87 | 0 | 0 | 275 | 0 |

- **Run 1's panic:** `panicked at app/src/sketch_tools/chain_exit_tests.rs:218:5: assertion left == right failed`. The left (code) list has `"sketch_ui.rs sketch_command_result finish_sketch"`; the right (record) list has `"sketch_ui.rs sketch_command finish_sketch"`. The other 33 entries are equal.
- **Run 5** covered 54 tests of the seven guards and 33 others.
- Logs are in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/fieldundo1-r8/`: run1-red.log, run2-green.log, run3-sketch_tools.log, run4-list.log.

## Not run

- A probe putting a throwaway caller of `sketch_command_result` into product code to watch it go unseen. My answer to question 1 comes from reading the scan code.
- `edit_gate::tests::doors::`.
- The app's integration tests; the whole app crate; `model` and `engine`.
- The demos and volumes.
- Any search for source-reading tests in the `model` and `engine` crates (the brief asked for the app's crate).

## git

`git log --oneline 6336528c..HEAD`:
`200f7fc1 fieldundo1 round 8: the chain guard's record names sketch_command_result as finish_sketch's caller (N-641)`

`git status --short`: empty. No cargo command or test binary of mine is still running.
