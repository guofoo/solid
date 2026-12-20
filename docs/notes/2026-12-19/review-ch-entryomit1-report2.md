# Review CH, second read of entryomit1 on the trial f8af345b: not clean (the reviewer's hand-back, the only copy)

Saved by the architect from the reviewer's last message (an Opus 5.5 subagent, the same
reviewer as the first read, with windows), 2026-12-19. The text below is the reviewer's.

---

Not clean — the class named in N-524's timebox has come back: a sketch no feature uses still reads otherwise than one a feature uses, in two states. (A) Before the history answers, the free sketch reads "(waiting for <failed finish>)" (Fillet 1 / Shell 1 / Chamfer 1 / Intersect 1) where the used one reads "(checking)". (B) At rest, after a failed row below a failing Intersect is selected, the free sketch's sentence quotes that row's reason as the Intersect's. The used sketch keeps the Intersect's own reason. The final readings of findings 1a, 1b and 2 are right on the trial. No feature builds on main and fails on the trial. Under N-524 the work goes to a fresh engineer.

(The harness refused report2.md: "Subagents should return findings as text". I did not work around it, so this message is the only copy.)

Review CH, second read of trial/entryomit1-main2 = f8af345b (parents main f9182407 and entryomit1 e403bc58). Private copies are under R = /private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ch.

## 0. Does it build

Yes. `cargo build --release --offline -p solid` and the remote client on R/trial2 (an archive of f8af345b): exit 0, 13:32:00–13:36:34 PST, 3 warnings. main2 (an archive of f9182407) was built for comparison: exit 0, finished 13:41:51.

## 1. The replay of the three findings, by my own steps

In hidden windows (`MAKEPAD_HIDE_WINDOWS=1 --remote`, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, every window ended by `quit`, every run exit 0):
- **win_final.py**: 2 openings per cell; the Sketch row is clicked, watched 25 s at rest, then Edit Sketch is pressed and watched 12 s. 24 windows (R/win2_final.out).
- **win_findings2.sh**: 3 openings per cell, 36 windows, all exits=[0,0,0] (R/win2_findings.out).
- **A rerun of 1b**: 12 windows (R/win2_1b.out).

Final readings (the same at rest and in Edit Sketch, free and used alike):

| cell | trial2 | main2 |
| --- | --- | --- |
| 1a (a cut removes the edge under a failing Fillet that is left out) | "Sketch 1 (failed) … Box 1 edge … is gone" with the Delete advice | "is gone" (right) |
| 1b (Fillet 1 rounds the edge under a failing Chamfer) | "is gone" with the Delete advice | "is gone" (right) |
| 2 (failing Fillet below a disjoint Intersect) | "(waiting for Intersect 1) … which failed: The intersection is empty because the bodies share no volume." | "is gone" (wrong) |

The walk-up document (a failing Fillet, edge present): 4 windows, around 18:2x PST. Free and used both read "Selected Sketch 1. Fillet 1 failed. The face of Box 1 is 20 mm wide…". The sketch is not failed.

The 120 random orders (`ch_orders_random`; chains two_parts, chain3, two_failed; used and free; 20 seeds each):
- trial2: **0/120 wrong**.
- main2: 120/120 wrong (all "gone").

### New finding A: interim reading (deterministic, free only)

**The harness (`ch2_interim`).** It delivers the display and nested answers and holds the history. On 8 of the 8 routes with a failure, free and used differ:
- free reads "(waiting for X)" and names the failed finish;
- used reads "(checking) Checking feature history".

Table: R/out2/interim-trial2.tsv. On main2, both read "gone" (R/out2-main/interim-main2.tsv), so free and used do not differ there.

**Windows.** On trial2's 1b free cell, "(waiting for Chamfer 1)" stays on screen for 2.44 s, 2.52 s and 1.6 s in three windows while the window's `settled` already reports true. The used cell shows "(checking)" over the same span. In those seconds the free sketch names Chamfer 1, which is left out and is not what the sketch waits for.

**Cause.** `checking_input_history` only covers rows whose part root is in the history request. A free sketch has no parent, so it never gets "checking". `failed_input` then answers from the display's failures before the history answers.

### New finding B: at rest after selecting another row (deterministic, free only)

**Routes.** fillet200_intersect_disjoint, shell50_intersect_disjoint and hole_off_intersect_disjoint.

**What happens.** After the failed Fillet 1 / Shell 1 / Hole 1 row is selected, the free sketch reads, for example:
- "Sketch 1 waits for Intersect 1, which failed: The face of Box 1 is 20 mm wide beside this edge. Two 200 mm fillets need 400 mm."
- "… which failed: The wall is too thick to leave a cavity…"
- "… which failed: The hole axis no longer meets the body."

It stays so after Intersect 1 itself is then selected. The used sketch keeps "The intersection is empty because the bodies share no volume." throughout.

**Evidence.**
- Harness `ch2_select_other` on trial2: 3 of 6 routes CHANGED, all free. Run 14:29:47–14:30:07, exit 0, 1 passed, 10.54 s; R/out2/select_other-trial2.tsv.
- Window `win_clickorder.py` reproduced it on trial2, free only (2 windows, exit 0).
- On main2 the same 3 routes read "is gone" before and after, so they do not change (R/out2-main/select_other-main2.tsv; 18:31:13–18:31:34, exit 0, 1 passed, 8.91 s).

**Cause.** `failure_note` (app/src/combine.rs, about line 350) builds the Waiting form with `error: &self.failures[&cause.id]`. That is the app's display failure for the cause row, which changes with what the display last built, rather than the history row's own failure.

## 2. Take-outs, each put back alone and restored

Both were run on R/probe-trial2. Each was restored from R/orig2/combine.rs, and combine.rs was compared equal after each.

**(h) out** (the app's own walk back in `failed_input`). 14:30:16–14:31:05, exit 101, restored = True. Result: 3 failed, 1 passed (my `ch2_routes`, which records rather than asserts), 28.36 s.
- `finding2_failing_fillet_below_disjoint_intersect` panicked at app/src/editor_entry/tests/law_v.rs:885:5: "PassBelowNonPassFillet200Intersect free … left: "waits for Fillet 1" right: "waits for Intersect 1"".
- `finding1_cut_removes_edge_under_failing_fillet` at law_v.rs:885:5: left "waits for Fillet 1", right "is gone".
- `finding1_fillet1_rounds_edge_under_failing_chamfer` at law_v.rs:885:5: left "waits for Chamfer 1", right "is gone".
- My routes under (h): 7 wrong, and free ≠ used on 7 routes.

**`pending_failure` out** (`|_| false`). 14:31:14–14:43:22, exit 101, restored = True. Result: 10 failed, 7 passed, 709.03 s.

On the trial, 10 `refresh::tests::orders` tests go red, not the engineer's 2: main added `orders` tests since. All panicked at app/src/refresh/tests.rs:104:13:
- `a_first_solid_that_cannot_build_in_every_order`: "Plane 1 reads failed: Plane 1 failed. Plane 1: could not verify the end of Extrude 1…" (6 faults in 11 orders)
- `a_part_with_two_causes_in_every_order`: "Sketch 4 reads failed: Size 15 mm. Chamfer 1 and Sketch 4 failed…" (9 in 11)
- `a_receipt_that_holds_the_parts_words_stands_in_every_order` (4 in 11)
- `a_failing_part_that_is_not_shown_is_named_in_every_order` (9 in 14)
- `a_name_with_a_full_stop_is_said_whole_in_every_order` (9 in 14)
- `the_part_not_rolled_back_names_its_failure_once_in_every_order` (9 in 11)
- `a_first_solid_beside_another_failing_part_in_every_order` (5 in 14)
- `the_status_counts_the_waiting_rows_in_every_order` (4 in 14)
- `three_parts_that_fail_in_one_edit_are_all_named_in_every_order` (9 in 16)
- `two_parts_that_fail_in_one_edit_are_both_named_in_every_order` (9 in 14)

My own `ch2_pending_stale` did not catch this take-out (0/5 wrong each way).

## 3. The readers, listed from the code (trial2)

The model's one helper is `Document::failed_support_in` (crates/model/src/document/history.rs:75).

Readers that ask the helper (good):
- `State::failed_input` (app/src/combine.rs:272) for a sketch or a plane.
- For other features, the same function's `evaluated_inputs` loop hands off to `failed_input` at the first sketch or plane. Otherwise it returns the history row's `waiting_for`, which `build_history` computes with `failed_support` → `failed_support_in` (with an empty rolled set and `|_| false`).
- The callers of `failed_input`: `waits_for`, tree.rs:81-84, export.rs:248, state.rs:273, edge_edit.rs:294.
- At rest, attachment.rs:355-367 passes an empty rolled set (main's `rollwalk1`, still open).
- In Edit Sketch, combine.rs:781/812/832 pass the real rolled set.

Readers with their own route:
- **`failure_note`** takes the cause from the helper but its reason text from `self.failures[&cause.id]`, the display map. **This is finding B.**
- **`input_being_built`** has its own `evaluated_inputs` walk but decides "checking" only, so it is no finding of itself.
- **`checking_input_history`** decides "checking" from the history request's part roots, and a free sketch has none there. **This is the source of finding A.**
- **`restored_support`** (app/src/replies.rs:183, part g) uses `evaluated_support_ids(i.id, &rolled)`. It answers which support came back, not what is waited for, so I count it as no finding.
- **`projection_stock`** (projection.rs:33) sits inside the helper, through `history_support_ids`.
- delete_plan.rs:816 is a test only.

## 4. My routes, with counts

**`ch2_routes`.** 21 routes × 3 modes (free; used as an Extrude; used_cut as an Extrude cut from a third box) = 63 cells.

The routes:
- none, fillet200, shell50, hole_off, fillet200_shell50, shell50_fillet200;
- cut_removes_edge, and that route with shell50, hole_off, or fillet200_chamfer200 on top;
- intersect_disjoint, shell50_intersect_disjoint, hole_off_intersect_disjoint, intersect_disjoint_fillet200;
- the two-stock routes: two_stocks_none, _fillet200_second, _shell50_both, _cut_second, _cut_second_fillet200_second, _intersect_second, _fillet200_first_intersect_second.

Results:
- **trial2: 0 wrong of 63, free = used on all 21.** The two-stock cells name Box 2's edge where it is Box 2's.
- main2: 39 of 63 wrong, 57 read "gone", free = used.
- No feature builds on main and fails on the trial. Extrude builds 300.000 on trial2 for none, fillet200, shell50, hole_off, fillet200_shell50, shell50_fillet200, two_stocks_none, two_stocks_fillet200_second and two_stocks_shell50_both. main2 builds it only for none and two_stocks_none.
- used_cut's "Cut 1 removes no material" is my document's fault (my cut misses the third box). It appears on main2's "none" route too, so I count it as nothing.

Other probes:
- **Shell and Hole as the failing feature**: right.
- **Draft**: not run; no Draft feature exists. The kinds are Imported, Shape, Sketch, Plane, Extrude, Rib, Sweep, Loft, Revolve, Fillet, Chamfer, Shell, Hole, Pattern, Mirror and Combine.
- **Two failing features above, the lower one left out** (cut_removes_edge_fillet200_chamfer200, fillet200_shell50, shell50_fillet200): right, free = used.
- **The old `ch_routes`**: right. The one mismatch is my own mislabel of fillet1_chamfer200, where "is gone" is right.
- **`ch_gone_free`**: Release and Delete work, and the saves are byte-identical to the old main's.
- **`pending_failure` stale (`ch2_pending_stale`)**: a support fails then is repaired, and the reverse, free and used, 20 seeds each: 0/20 wrong in all four. The limit is that only display/nested orders with the history last were reached; history before the last nested answer was not. main2 also 0/20.
- **Undo/Redo across a failure made and repaired, Save and a cold open in each state (`ch2_undo_save`)**: 20 states (fillet200 and intersect_disjoint, free and used; opened, repaired, undo, redo, undo again), all "same" as the cold open. main2 also all same.
- **Sketch on Face and the bar's notices** (`win_face.py`, one window each on main2 and trial2, exit 0): the notices read alike beside a failed row. Sketch on Face says "Click a flat face or a plane…". My face click missed ("No face here"), and the script did not find Rectangle or Finish Sketch, so **the Sketch on Face flow was not completed**.

## 5. The changelog against the build

The trial adds +14 −0 against main: one entry and one still-open bullet.

**Entry, sentence 1.** "A sketch that follows an edge no longer says the edge is gone when the feature that failed after it is left out, whether or not a feature uses the sketch, nor do the features built on that sketch fail." **True**: the sketch reads clean, free and used, on fillet200, shell50, hole_off, fillet200_shell50, shell50_fillet200 and the two-stock fillet/shell routes, and the Extrude builds 300.000. The walk-up windows agree.

**Entry, sentence 2a.** "A sketch no feature uses reads as one a feature uses" **does not hold in two states**: before the history answers (A), and after another failed row is selected (B). The final rest readings agree.

**Entry, sentence 2b.** "…removed the edge under a failing finish that is left out, it says the edge is gone with the Delete advice" **is true**: 1a and 1b in the windows and on the cut_removes_edge routes.

**Entry, sentence 2c.** "…waits for that feature rather than saying its edge is gone or naming an omitted feature below it" **is true at rest** for the cause named. But in B the reason quoted after "which failed:" is the omitted feature's own. In A the free sketch names the omitted feature for about 2 s.

**Still-open bullet (`rollwalk1`).** It matches the code: attachment.rs:355-367 uses an empty rolled set at rest, and Edit Sketch uses the real one. **Not tried by my own steps.**

## 6. Main has it too (kept apart)

- main2 reads "is gone" in every cell of findings 1a, 1b and 2 and on 57 of my 63 cells. Finding 2 and 39 of the 63 cells are wrong there. This is what the branch repairs.
- **main2 has its own free-only change after selecting a row.** On two_stocks_fillet200_first_intersect_second, the free sketch goes from "Box 1 edge … is gone" to "Box 2 edge … is gone" after Fillet 1 is selected, while the used sketch keeps Box 1 (R/out2-main/select_other-main2.tsv). On trial2 that route stays the same. This is the same class as B, so B looks like an older display-map dependence that the branch now shows on other routes.
- The window's `settled` reports true while the history worker is still computing, on both trees. A script's "at rest" read must watch for a while.
- The six rolled-back cells are main's. I did not measure them by my own steps.

## 7. Runs on R/trial2

All runs: `export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time. Times are from `date`, PST.

| run | start–end | exit | passed | failed | ignored | seconds |
| --- | --- | --- | --- | --- | --- | --- |
| seven guards (`tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`) | 14:43:39–14:45:43 | 0 | 43 | 0 | 0 | 69.22 |
| `editor_entry::` | 14:45:43–15:01:27 | 0 | 41 | 0 | 0 | 942.76 |
| `refresh::` | 15:01:27–16:42:01 | 0 | 212 | 0 | 0 | 6032.31 |
| model's whole crate (`-p solid-model --no-fail-fast`, 103 binaries) | 16:42:01–18:30:34 | 101 | 922 | 1 | 4 | 6327.7 summed over binaries (6513 wall) |
| `sketch_file_roundtrip` rerun | 18:30:49–18:31:05 | 0 | 7 | 0 | 0 | 14.79 |

**The model crate's one failure comes from my copy, not the trial.** `every_tracked_part_round_trips` (crates/model/tests/sketch_file_roundtrip.rs:173:5) panicked with "git ls-files failed: fatal: not a git repository", because R/trial2 is a `git archive`.

For the rerun I gave R/trial2 a private git index of the trial's 1,345 tracked `.solid` paths (from `git ls-tree -r --name-only f8af345b`). The rerun passed 7/7, and I removed that `.git` afterwards.

Not mine and not run: the engine's and app's whole crates, the volumes and all demos.

## 8. Probes not run

- Draft: no such feature.
- History-before-last-nested orders in the stale probe.
- The six rolled-back cells by my own steps. They are covered only by the branch's table test, which passed inside `editor_entry::`, and the engineer's tsv.
- A completed Sketch on Face flow: the face click missed.
- A window check of finding A on routes other than 1b. It is covered on 8 routes in the harness.
- Finding B: only Fillet / Shell / Hole selected below Intersect, then Intersect re-selected, were tried. Other selections and other features were not tried.
- The engine's and app's whole crates, the volumes and the demos: not mine.

## 9. Housekeeping

- About 80 hidden windows in all, every one ended by `quit`, all exit 0. No kill was used, and nothing of mine is running (checked 18:33:11).
- Nothing in the repository or under .worktrees/ was written.
- Parts I wrote are named `.solid.unchecked`, under R/out2 and R/out2-main.
- Probe sources: R/probe-src/review_ch_v2.rs and R/probe-src/review_ch2.rs. Scripts: R/scripts. Logs: R/owed2-*.log and R/owed2.out.
