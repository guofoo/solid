# dimvalue1: the second merge of main into the branch, after the ruling: the Codex engineer's report

Handed back on 2026-12-19; saved here at once. Kept as it came.

---

Merged, nothing dropped

Local commit `6271e18f` on `dimvalue1` merges `main` at `645cb51c` into `69e10a22`. **All 28 untouched exits saved the full stored number.** Explicitly retyping the displayed number saved the typed value on both paths. Both sides’ final test groups, all 34 demos and all eight hidden windows passed.

## The 14 conflict resolutions

| Place | Rule | What stands |
|---|---|---|
| 1. `commands.rs`, field exit | i | `PanelText::edited(key)` decides whether to submit. Untouched Return and Tab accept the stored value. Untouched blur submits nothing. |
| 2. `commands.rs`, dispatch | i, ii | Pass the Return source, click or command blur, or independent response through `WorkerExit`. Immediate completion and `ask_answered` need no comparison with `shown`. |
| 3. `deferred_input.rs` | i, ii | The captured field exit carries an independent response. Both paths omit `shown`. |
| 4. `dimension_edit.rs`, path | i, ii | Sketch size selects immediate or worker execution. The edit gate still applies. |
| 5. `dimension_edit.rs`, submission and reply | ii | Check `already_solved` before submission. Carry the response into `spawn_sketch_edit`, the sole place that assigns ask ownership. Borrow the submitted text to remember the outline and keep it available for the answer. |
| 6. `dimensions.rs` | iii, N-487 | The Value row and ask sentences share `ask::value_text`, a single call to `solid_model::field_number`. Removed `full_number`. |
| 7. `field_choices.rs` | i, ii | A choice sends an independent response and finishes without `shown`. |
| 8. `panel_text.rs`, `start_field_edit` | i | End the visit except on Escape and pass the response onward. |
| 9. `panel_text.rs`, `enter_field` | i | Consume the panel record once. Preserve extrusion end picking and deferred hole coordinates. |
| 10. `panel_text.rs`, dimension dispatch | i, ii | Forward the required response without another reset or text comparison. |
| 11. `replies.rs` | i, ii | A recorded field blur on reply carries an independent response and finishes without `shown`. |
| 12. `save_hand.rs`, untouched | i | Save ends the untouched ask as `TakenBySave` without submitting displayed digits. Keep `shown` for the retention message. |
| 13. `save_hand.rs`, edited | i, ii | Save enters the field before ending the ask, so the worker sees its owner. Save preserves the visit. |
| 14. `tests/sources.rs` | v | Kept the finger-state, ask-filter, sender and single widget-dispatch checks whole. No guard failed or inventory needed extending. |

**Automatic merges.** Of the nine named files I changed only `CHANGELOG.md`. I kept both entries, described the display rule and added “If a hand-edited file contains a positive length below 0.000001 mm, the bar says ‘Escape to keep 0’ even though typing 0 is refused.” I kept Git’s results in `actions.rs`, `fields.rs`, `main.rs`, `picks.rs`, `refresh.rs`, `dimensions/tests.rs`, `refresh/tests/bar_fit.rs` and `visit/tests/savehand/cells.txt`.

Under (iv), `entry_press.observe` sees the original event first. The ask filter stops refusals immediately. Replacements continue through entry-message retirement, `ask_check`, toolbar and window holds, then the input scope with Escape handling before `dispatch_window_event`. Widget delivery goes through `dispatch_panel_event`.

## Numbers and changed expectations

The [original merge2_numbers.tsv](/private/tmp/claude-501/s/283008210176/scratchpad/codex/dimvalue1-r6/merge2_numbers.tsv) is unchanged. At 00:27:48–00:27:50 PST on December 19, I compared the two formatter bodies over 2,159 distinct finite inputs from both app trees, fixtures and explicit cases. The scan did not trace runtime-only values. The measured `main` revision `65385d4a` and merged parent `645cb51c` have identical `app/`, `crates/` and `tools/` trees.

**1,592 agreed. All 567 differences follow N-396, N-401 and N-487.** The original stop under (iii) is resolved. Six of the 20 distinct signed inputs in the brief differed.

| Input | Old ask | Merged display |
|---|---|---|
| `0.000000001` | `0.000000001` | `0` |
| `12.3456789` | `12.3456789` | `12.345679` |
| `±1e-7` | `±0.0000001` | `0` |
| `±(0.1 + 0.2)` | `±0.30000000000000004` | `±0.3` |
| `±12.5000001` | `±12.5000001` | `±12.5` |

- Under C2 and N-487, `ask_ends.rs` now gives the following eight hand-written expectations. The Value field follows the same two conversions for Ask, Reached and Kept. Refused typed zero stays selected.

| Sentence | Stored `0.000000001` | Stored `12.3456789` |
|---|---|---|
| Ask | Length 1 = 0 mm. Type its value and press Return, or Escape to keep 0. | Length 1 = 12.345679 mm. Type its value and press Return, or Escape to keep 12.345679. |
| Reached | Length 1 = 0 mm. | Length 1 = 12.345679 mm. |
| Kept | Length 1 kept at 0 mm. | Length 1 kept at 12.345679 mm. |
| Stays | Length 1 stays 0 mm. | Length 1 stays 12.345679 mm. |

- The two `ask_ends/product.rs` field and receipt rows use those same conversions. The drawn length changed from `12.346` to `12.345679`, with zero unchanged. The drawn angle in `ask_table.rs` changed from `36.87` to `36.869898`.
- In `fields/tests.rs` I kept `main`’s six-place assertions, including `19.98765432109 → 19.987654` and `0.0000004 → 0`. I retained the historical `a_measure_loses_only_the_solvers_noise_and_the_edit_field_shows_every_stored_digit` alongside `a_measure_loses_only_the_solvers_noise_and_the_edit_field_uses_six_places`. The former now checks the displayed field and the full number after reopening.
- `untouched_ask_preserves_the_stored_digits_on_disk` read back both stored numbers for Return, Tab, click, Save button, Cmd-S, Close followed by Cancel, and Escape on immediate and worker-sized sketches. All 28 preserved the original number with no edit or worker submission. `retyping_the_displayed_value_changes_the_saved_number` replaced the selected text with identical `12.345679` and read `12.345679` from disk on both paths.

**N-463.** Only `(label, same)` in `two_presses_in_the_document_view` changed from “Length 1 = 12 mm” to the ask table’s “Length 1 = 12 mm. Type its value and press Return, or Escape to keep 12. Sketch 3 has 6 degrees of freedom left. Point 1 can still move”. The first click opens no ask. The second opens one for sketch 6, label 6, with no intervening end, edit or pending submission. All 12 cells passed.

## Tests and runs

The inventories under `app/`, `crates/` and `tools/` counted **3,031** test names on `645cb51c`, **3,086** on `69e10a22` and **3,122** on `6271e18f`. No name from either parent is missing. The two additions are the disk tests above. The three `merge2-tests-*.tsv` lists are beside this report.

Two early probes failed. The numbers table had one red cell in eight, the old drawn length `12.346`. The six-place expectation fixed it. All 96 equal-standing-draft cells initially failed because I counted an inherited Size draft as a new insertion in Value. Blur ended the ask early, saving 10 instead of 14 in the first Return case. I changed draft adoption to use the panel’s existing change record without inventing an insertion. Actual Size edits, retries and canvas typing update the record. Clearing Size restores the displayed value and clears the record. All 96 then passed with unchanged expectations. No conflict between the two laws remains.

`T` means `cargo test --release --offline -p solid --`. Runs were sequential with both thread limits set to four. Seconds come from `date`. The four probe names identify their exact commands in the adjacent `times` file. A dash means the command did not report that count.

| Command or probe | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| `m2-first` numbers | 101 | 0 | 1 | 0 | 49 |
| `m2-precision` numbers, disk, entry, fields | 0 | 6 | 0 | 0 | 19 |
| `m2-sample` sources, drafts, ends, angle, openings | 101 | 24 | 1 | 0 | 48 |
| `m2-recheck` drafts, openings, gestures, corrections, BN waits and Save | 0 | 6 | 0 | 0 | 130 |
| `T tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 46 | 0 | 0 | 84 |
| `T dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: deferred_input::` | 0 | 533 | 0 | 0 | 1099 |
| `T replies:: visit:: worker_failures:: working_files:: save_hand:: close_prompt:: panel_text::` | 0 | 79 | 0 | 0 | 746 |
| `T actions::tests:: refresh::tests::drafts:: sections::tests::` | 0 | 32 | 0 | 0 | 14 |
| `T bar_answers:: bar_fit:: bar_history:: finish::reach_table:: tests::toolbar_wrap::` | 0 | 62 | 0 | 0 | 1072 |
| `cargo test --release --offline -p solid-viewport` | 0 | 143 | 0 | 0 | 9 |
| `T editor_entry:: edit_gate::` | 0 | 54 | 0 | 0 | 2705 |
| `T refresh:: finish:: visit:: fields:: replies:: commands:: dimensions:: deferred_input::` | 0 | 643 | 0 | 0 | 14560 |
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | — | — | — | 4 |
| `tools/gate/demos.sh` | 0 | 34 | 0 | — | 1662 |
| `python3 -u r8-windows.py merge2` | 0 | 8 | 0 | — | 11 |

## Eight hidden windows

Each 200-curve file held the following Distance and Diameter values on the first Save and again on the next Save. The bytes matched in each pair.

| Sending field | Save route | No extra key | Extra Cmd-S during solve |
|---|---|---|---|
| Value | Button | [44, 2] | [44, 2] |
| Value | Cmd-S | [44, 2] | [44, 2] |
| Size | Button | [44, 2] | [44, 2] |
| Size | Cmd-S | [44, 2] | [44, 2] |

The Diameter double-click and accessibility replacement with 16 were refused. The bar read “Solving sketch — click and typing not taken, please try again.” The answer began “Your click and typing while the sketch was solving were not taken. Distance 1 = 44 mm.” Value showed 44, Size was empty and Distance stayed selected.

All eight private windows answered remote `quit`, exited zero and were confirmed gone by `pgrep`. The last run finished at 06:44:30 PST on December 19. I did not run the whole app crate or the volumes, assigned to the node. `git status --short` was empty. Nothing was pushed and nothing of mine is running.
