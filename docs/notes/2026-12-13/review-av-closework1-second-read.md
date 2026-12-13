# Review AV, second read of `closework1` at `27acd8c5` (Opus): not clean, 2026-12-13

The reviewer's report, word for word, as it reached the architect at 02:40. The message it
answers: `review-av-closework1-second-read-message.md`. What followed: decision N-273 and
`closework1-codex-followup-3.txt`. Its third probe is copied in `review-av-evidence/`.

---

Not clean

Review AV, second read of `closework1` at `27acd8c5`, 02:04 to 02:39 on 2026-12-13 (times from `date`). Round 3 does what it set out to do. On the hidden window every chain-ending act now costs the window's thread 8 to 20 ms, against 0.10 to 0.21 s on the tag, and all 16 saved files match the tag's byte for byte. The join cue is fixed, and with the route forced onto the window all 120 exit cells and AM's three closes fail on counts. Two things keep it from clean: a receipt lost behind a held press, and two of the round's repairs held by no cell.

FINDINGS, worst first

1. The chain's receipt is lost when a press is held behind a deferred chain act, and a double press of Finish Sketch acts twice.
   - Steps (hidden window, arcs63-row-pt and comp32-row-pt):
     - Edit Sketch 1, Line, click 0,0, type "30 0", "40 90", "30 180".
     - Press Finish Sketch, then before the answer one of: Finish Sketch again, Save, Cmd+Z, or a second row (Sketch 2 then Sketch 1).
     - Also Hole then Cmd+Z.
   - Seen on head, the bar's words in order:
     - Finish, Finish: "Solving sketch", then "Select a sketch to edit".
     - Finish, Save: "Solving sketch", "Saving ...", "Saved ...".
     - Finish, Undo: "Solving sketch", "Undo Line. Selected Sketch 1".
     - Row, row: "Solving sketch", "Selected Sketch 1".
     - Hole, Undo: "Solving sketch", "Undo Line. Selected Sketch 1".
     - In none of them does "Kept as an open path. An outline must be closed to extrude ..." (or Hole's answer) ever appear.
   - Seen on the tag: that receipt shows at the press. The tag's second Finish finds no button ("no such node"), so it does nothing and the receipt stays as the last words.
   - Expected: as round 2 does for the closing Return, the receipt followed by the held press's answer, and a second Finish that does nothing once the editor has closed.
   - Cause: `finish_dimension_edit` skips `sketch_status` and `before_replay` when `path_ready`, so no `drawing_receipt` is joined. The resumed act writes its words and the next held input overwrites them.
   - The saved files are byte-identical to the tag's in every case, so no work is lost. The changelog's first bullet promises the close's words "followed by" the held press. Its second bullet ("The same check applies when you end a chain with Finish Sketch ...") implies the same for these acts, but it does not hold.

2. Two of round 3's repairs are held by no cell. Each was taken out and 305 tests still passed (`sketch_tools::`, `sketch_ui::`, `deferred_input`, `dimension_edit`, `disk::`; 165.6/483.5/42.0 s):
   - "consumed once": `take_path_answer` made to clone instead of take.
   - "a stale reply must not resume": the `path_ready` check in `After::Chain` removed.
   - In the head as written I found no act that resumes without consuming the answer, so this is a missing cell, not a reproduced fault. Without the take, a second chain drawn with the Path tool and then saved would get the stale receipt, and the new chain would not be committed.

3. The measure has a cliff where one curve flips the route. Commits under 10 ms are sent to the worker other than by the old floor:
   - 40 free lines and a typed rectangle: window, 2.75 ms. Add one arc: worker, 5.54 ms.
   - 50 lines plus an arc: worker, 7.96 ms.
   - 58 lines plus an arc: worker, 10.4 ms.
   - A rectangle started on a vertex of a free 63-point polyline (62 curves, under the floor): worker, 1.48 ms (W 16.1M; 78 calls predicted, 9 made).
   - Cause: the price is divided by 4 only when every curve is a Line.
   - Each of these holds input and shows "Solving sketch" for a commit the window would do in a few ms. They are not wrong parts or numbers.

4. A Finish pressed while the document changes before the answer is dropped (probe `av3_document_changed_before_the_answer`).
   - Seen: the chain is still open, nothing is committed (63 to 63 curves), `path_ready` is false, the input is no longer held, and the bar says "The sketch changed. Draw it again". The drawing was never lost.
   - I could not find a person's input that changes the document while input is held, so this is the mechanism only.

5. The source test `chain_commit_callers` lists only the immediate callers of `finish_chain`, `finish_for_command`, `save_chain`, `commit_path` and `commit_receipt`.
   - A new window-side `self.s.finish_sketch()` plus `self.s.prepare_feature_sketch(..)` in a fresh function in `picks.rs` passed it unseen. A new direct helper calling `finish_chain` would be seen, as would a second call inside a listed function.

ITEMS

1. Head against tag on arcs63-row-pt and comp32-row-pt (UI-thread CPU across the act, head / tag):

| Act | arcs63 | comp32 |
|---|---|---|
| Finish Sketch | 0.020 / 0.207 | 0.014 / 0.137 |
| Row | 0.009 / 0.185 | 0.014 / 0.120 |
| Hole | 0.011 / 0.203 | 0.014 / 0.142 |
| Rib | 0.014 / 0.205 | 0.017 / 0.137 |
| Sweep | 0.011 / 0.190 | 0.011 / 0.111 |
| Save, Path in progress | 0.011 / 0.187 | 0.008 / 0.048 |
| Double click on a row | 0.012 / 0.185 | 0.012 / 0.107 |
| Coincident | 0.013 / 0.209 | 0.011 / 0.009 (tag on the worker) |

   - The final words are identical in every pair except comp32 Coincident.
   - The engineer's claim is confirmed: on comp32 the tag commits on the worker and ends "Kept as an open path ...", never opening the picker. The head ends "Click a point or a curve for the Coincident relation."
   - All 16 saved files are byte-identical to the tag's.
   - A heading was not driven: these files have no heading row.

2. Acts list. No fifteenth window path that solves a chain:
   - A tool change, a dimension-label pick, Undo, New Sketch and Edit Sketch drop or keep the draft without a solve.
   - Extrude, Revolve and Loft refuse an unfinished chain before `finish_for_command`.
   - Rectangle, Slot, Circle, Point, Escape and Return go through `apply_drawing_effect`, which is routed.
   - The source test's blind spot is finding 5.

3. Inputs before the answer: see finding 1. A Rectangle tool press and Coincident followed by Line give the same words as the tag. Saved files are identical in all 14 cases. Nothing was done twice to the document.

4. The measure on commits its grid has not seen.
   - Six new kinds (finding-3 sketches): rectangles with and without one circle and with and without H/V relations; lines with and without one arc; an open path held at one vertex against two; a lone circle tie against an arc tie; a connected group of 27 to 63 points; and finding 3's sketch.
   - The first read's six kinds were run again on the head.

| Commit | W | Route | Calls predicted / made | CPU |
|---|---|---|---|---|
| 40 lines + arc | 14.5M | worker | 22 / 20 | 5.5 ms |
| 40 lines | 3.3M | window | 22 / 9 | 2.8 ms |
| 15 H/V rects + circle | 6.9M | window | 22 / 20 | 14.2 ms |
| Open path, 60-pt polyline, 1 vertex | 2M | window | 4 / 1 | 0.12 ms |
| Open path, 60-pt polyline, 2 vertices | 2M | window | 12 / 5 | 0.45 ms |
| Arc tie, 14 arcs | 7.2M | window | 72 / 71 | 22.5 ms |
| Circle tie, 14 arcs | 10.4M | window | 122 / 67 | 15.6 ms |
| Circle tie, 20 arcs | 27.0M | worker | 122 / 67 | 45 ms |
| Group 31 / 33 / 50 points | 11.1M / 11.2M / 13.3M | window | 78 / 9 | under 1 ms |
| Group 63 points | 16.1M | worker | 78 / 9 | 1.5 ms |
| Finding 3, 8 arcs | 8.8M | window | 136 / 111 | 15.2 ms |
| Finding 3, 14 arcs | 20.9M | worker | 136 / 111 | 51.9 ms |
| Part edge, 20 arcs | 13.9M | window | 66 / 58 | 40.8 ms |
| 30-gon free, 20 arcs | 8.7M | window | 12 / 6 | 39.8 ms |
| Construction close | 65M | worker | 122 / 113 | 12.6 ms |

   - No kept commit is over 0.1 s; the worst kept is 40.8 ms.
   - Made calls never exceed the prediction.
   - Commits under 10 ms sent other than by the floor: finding 3.
   - The measure reads only the sketch and the drawing: `relations()` takes no document and `attached` walks the geometry.

5. Everyday cells.
   - The join cue for 5, 10 and 15 rectangles, with and without H/V, gives the same words on head and tag on the window ("... joins Point N, at (-40, -30) and ends the line"), the same answer, and identical saved files. The unit probe agrees.
   - 25 against 26 arcs is held by `typed_join_pointer_move_obeys_the_bound`, which passed. It was not driven on the window.
   - With round 2's `work()` back, six cells fail: `a_declined_trade_on_eight_equal_circles`, `a_fixed_edge_does_not_connect_eight_other_rectangles`, `a_typed_join_still_says_it_ends_the_line`, `thirty_sides_without_a_square_close`, `close_below_the_bound_answers_here`, `typed_join_pointer_move_obeys_the_bound`. `rectangle_among_forty_lines` passes under round 2.

6. Tests the round changed.
   - `hole_and_dimension_blur` used to hold that Hole with no blur was not held (a window commit). It now holds that Hole defers the costly chain, and the new assertion keeps blur apart through `submitted`.
   - With the deferral out it fails, together with the five exit tables.
   - "An ordinary Hole or Finish answers at once" is still held: forcing every chain act to defer fails 6 tests (`joined_receipts_by_exit`, `consecutive_notes`, `typed_ends_by_target_distance_and_act`, `save_in_a_sketch_keeps_complete_paths…`, `arc_exit`, `a_chain_corner_at_an_off_grid_crossing…`).
   - Moving `settle` out of the branch is needed now that both cases are held.
   - The refused-drag cell was renamed only; its body is unchanged.
   - Test names, 2665 against 2676: none gone except that rename, 11 new.

7. The ceiling.
   - With the route forced to the window, all 120 exit cells fail on "window sketch commit: N calls, W weighted", the lowest at 18,350,080. AM's middle, outline and equal closes fail the same way (71, 76 and 119 calls).
   - Finding 3's sketch is now a test (`a_declined_trade_on_eight_equal_circles`, passing). Forced onto the window it fails on `input_is_held`, not on counts: 111 calls × its per-call price is 17,051,376, under 17.5M, for 51.9 ms.

8. The record.
   - The first bullet holds for the closing Return. The second bullet's acts keep the press, but the words do not follow it (finding 1).
   - The 25/26 sentence is held by a cell.
   - The comment at the ceiling says a count cannot see a solver that is slower per call. It does not say the count uses the route's own per-call price, so a mispriced sketch passes too (finding 3's sketch, above).

RUNS (real/user/sys seconds)
- `sketch_tools::`, `sketch_ui::`, `deferred_input`, `tests::sources` (this includes `chain_exit_tests` and `everyday_tests`): 275 passed, 0 failed. 127.98/380.11/32.14.
- `tools/gate/demos.sh demos/v0.34.sh demos/v0.33.sh`: PASS v0.34, PASS v0.33, "2 passed, 0 did not". 137.58/137.15/7.90.
- Release build of the app and client: 7.89/16.42/0.93.
- Probes: `av3` 28.22/64.40/2.45; first read's six kinds again ≈ 18 s.
- Rule-outs:
  - route forced to the window: 45.67/132.15/1.99;
  - no deferral: 17.63/47.86/2.95;
  - answer not taken: 50.09/176.51/18.61;
  - resume always: 58.50/179.77/18.48;
  - both of those wide: 165.64/483.50/42.04;
  - always defer: 165.90/499.75/38.71;
  - round 2's `work()`: 57.08/197.45/21.61.
- Window runs: 16 item-1 runs, 28 item-3 runs, 8 join runs, all with clean remote quits.
- The engineer's app run: its log supports 1,130 passed and 4 ignored (1,123 + 2 + 5 passed; 2 + 1 + 1 ignored). The main binary shows 70 filtered out, because `whole.sh` skips `refresh::tests::{health_table,orders,meanings}`. The hand-back says so. The log does not record the commit it ran on.

PROBES NOT RUN
- A refusal a designer can reach. I found none; only the engineer's injected-stale-joint cells were exercised, and they passed.
- A heading on the window.
- 25 against 26 arcs on the window.
- The deferred act when the worker fails to spawn.
- A document change between the press and the answer from a real input (finding 4 is mechanism only).
- Rib or Sweep picks through a feature picker on the window.
- New or Open with a costly chain on the window.
- The whole app crate.
- Demos other than v0.34 and v0.33, and the volumes.

STATE
- Worktree /Users/edwardtan/git/solid-new/.worktrees/v017 is detached at `27acd8c5` with `git status --short` empty. Every probe and rule-out was restored; no stash.
- No process of mine is running; one stuck window run was stopped with the remote client's `quit` and TaskStop.
- Everything is in /private/tmp/claude-501/s/283008210176/scratchpad/reviewAV/:
  - the driver: `tools/av.py`
  - the probe: `probes/av_probe3.rs`
  - the logs: `logs/r3i1*.txt`, `logs/h3.txt`, `logs/av3.log`, `logs/forced.log`, `logs/ro-*.log`, `logs/run-required.log`, `logs/demos-r3.log`
  - the head binaries: `bin-r3/`.
