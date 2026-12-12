# Review AR (Codex, `gpt-6.3-astra`, a fresh session), `seed1`, 2026-12-12: not clean

The reviewer's final message, word for word, as its run ended at 14:45, and below it its
whole report. Started at 13:38 on `review-ar-seed1-prompt.txt`, on the trial merge
`ea796de0` (`main` and `seed1` at `4ca50850`). Its probe `mixed.rs` is kept beside this
note as `review-ar-seed1-mixed.rs.txt`. What followed: decision N-242.

---

**Not clean.** No lost work or wrong volume found. Three receipt faults remain.

1. **Code — false creation receipts.** Suppress Hole 1 on an 80 × 20 × 40 box. Create Mirror, Linear Pattern or Circular Pattern. All immediately mark themselves idle but claim one, two or five repetitions respectively. Exact volume remains 64000 mm³. Mirroring a suppressed Cut incorrectly recommends changing the plane.
2. **Code — Duplicate.** Duplicate an idle Pattern/Mirror chain. Both new repeats are marked, but the bar says only “Duplicated”. Redo names both.
3. **Ruling 3 — enabling.** Enable a Pattern while its Hole remains suppressed. The bar says only “enabled”. Redo explains the idle state.
4. **Code — ruling 4 coverage.** Injecting the idle sentence after rename fails `a_repeat_with_nothing…` and `a_failed_row_beside…`. Removing the oracle change passes all eight. Reserving an idle notice slot also escapes all eight, but fails my mixed-notice probe.

**Window checks**
- Link 20318.584/21323.893, shaft 28279.78/29374.939, flange 103329.314/113745.579. All byte comparisons passed.
- Nearest suppression, self-suppression, rollback, failure, deletion/Undo, rename and whole-body repetition held.
- Zero through four receipts held. Multi-selection offers no batch suppression.
- Fixed-width tree clips “Circular Pattern 1 (Hole…”. Horizontal scrolling reveals the suffix. The panel clips after “makes”.

**Runs** — model 23 passed (174.37s), app 118 passed, one ignored (155.94s), notices five passed (77.39s), four individual status tests and two meanings tests passed. All requested rule-outs reproduced.

Skipped whole crates, whole status modules, demos, volume gate and ignored timing test.

[Full report and timings](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-seed1/report.md>). Finished 14:45 PST. All 47 windows gone, worktree clean, no commits.

---

# Not clean — independent review of seed1

No lost work or incorrect volume found. Three creation commands report copies they did not make. Duplicate and enabling a repeat over a suppressed seed expose two more gaps in the promise that every newly idle repeat is named. The panel clips the explanation. Ruling 4 holds in the product, but the shipped cells can miss a lost notice slot.

Reviewed the detached trial merge ea796de0 (parents 6f1b0a00 and seed1 4ca50850). Started Sat Dec 12 13:39:03 PST 2026. Frozen comparison build 2f9648c6. The source under review stayed unchanged. Evidence files and the private archive are beside this report. All Cargo runs were release, offline, with four build jobs and four test threads. Times are from date and /usr/bin/time -p.

## Findings

1. **Code, false creation receipt.** On an 80 × 20 × 40 box, place a 4 mm diameter, 6 mm deep Hole 1 at (20,10,10), suppress it and leave it selected. Press Mirror then Right plane, Linear Pattern, or Circular Pattern then Y axis on separate copies. Each creates an enabled feature repeat with suppressed input and marks it at once, but the bar says “Hole 1 repeated once”, “Hole 1 repeated 2 times” or “Hole 1 repeated 5 times”. Actual volume is 64000 mm³ and no copy cut. Redo after Undo correctly says the repeat makes nothing. See create.txt (3.90 s), win/create-*-receipt.png, saved parts and UI captures. In app/src/patterns.rs:1072 advance_pattern constructs success words without checking repeats_nothing_for. This contradicts the absolute creation claim in the entry. The receipt branch should handle idle creation before success or coincidence wording.

Frozen main gives the same false Linear Pattern creation receipt (win/old-new-receipt.txt), so it predates this repair. Mirror of an idle Linear Pattern still claims a repetition. On an already suppressed Cut 1, Mirror gives “The copies remove no additional material. Change the mirror plane or offset to move the copy” instead of the suppression cause. Changing plane cannot enable Cut 1. This probe used a copy of the off link without the Mirror, since a bare enabled Cut without a repeat has no Suppressed box. The first attempt on that bare Cut failed on the missing control (nearby.txt), then the off file probe succeeded (suppcut.txt, 1.80 s).

The final check (settled.txt, 5.59 s) waited for the exact volume without changing selection. The same false receipts remained on all five paths. To reproduce the Cut case from the unmodified session part, suppress Cut 1, delete only Mirror 1, select Cut 1 again, press Mirror and choose Right plane. Volume remains 21323.893. See win/final-*-settled.png and matching text captures.

2. **Code, Duplicate** (commands.rs:423). Select the idle root Mirror after suppressing the Hole of the chain and press Duplicate. The new Linear Pattern 2 and Mirror 1 copy both name Hole 2 as suppressed, saved in win/dup.solid. The bar says only “Duplicated”. Undo then Redo names both as repeating nothing while Hole 2 is suppressed (win/dup-receipt.txt and dup-redo.txt). This is another exception to “wherever”.

3. **Ruling 3, silence on enabling.** Suppress Hole 1 then Linear Pattern 1 in a Mirror of that Pattern. Untick only the Pattern. The new mark and panel say idle, but the bar says only “Linear Pattern 1 enabled”. Undo then Redo says “Linear Pattern 1 repeats nothing while Hole 1 is suppressed”. See win/chain-enable-idle.txt versus chain-redo-idle.txt. The brief's instruction to keep enabling unchanged conflicts with “wherever an act leaves a repeat idle” in round two. finish.rs filters out every enable. Keep the old words for enables that really restore work.

4. **Code, tests.** Reserving one notice slot for an idle row escaped all eight shipped cases. The oracle independently lets the exact comma-bearing panel sentence through.

## What the designer sees

**Code, layout, for the architect.** On the 1320 × 820 default window (width.txt, 7.29 s), the tree reads “Circular Pattern 1 (Hole ” and a sliver of the next digit. Hole 12 itself reads “Hole 12 (suppressed)”. Dragging the divider from x=230 to 415 left the canvas at x=231, width 838. The tree is fixed at 230 (layout.rs:271). Horizontal scroll on that row shows “(Hole 12 is suppressed)” while the name scrolls out (object_list.rs ScrollXView). See win/long-panel.png and long-away.png.
The selected panel reads “The repeated feature, Hole 12, is” then “suppressed: Circular Pattern 1 makes”. The rest, including “nothing”, is invisible. The link stops at “suppressed: Mirror 1 makes nothing” without the enabling clause (c-link-panel.png). Makepad supplies the entire string to the tests. The label is 227 × 39 inside a 42-high note_row (layout.rs:330–332). The tree has a workaround. The clipped label is more serious. N-204 assigns general panel wrapping to smalls2.

## Window and hand figures

The three source files match the new tracked fixtures by cmp. Independent arithmetic in figures.py and figures.txt. Link blank = (70 × 24 + π × 12²) × 10 = 21323.893421. Deduct 2 × π × 4² × 10 for 20318.583772. Shaft = π × (35 × 14² + 25 × 10² − 10 + 1/3) = 29374.938509 less two cross holes of 547.578490 each (product of chords integrated across a 5 mm drill) = 28279.781528. Flange before fillet = 36300π minus six counterbores of 552.6π with Hole on. Fillet removes 294.234799 by the centroid of the square minus quadrant at the rim.

The hidden release window, 14:01:24–14:01:57, parts.txt (33.86 s). All three gave the full row and panel strings through Makepad, the receipt on suppression, Redo of suppression and Undo of enabling, and no addition on selection, unrelated rename, its Undo or enabling. Restored counts and dimensions, save, quit, reopen, save without edit. All six comparisons passed, against the saved copy and against the original. Screen clipping is separate below.

| Part | Enabled | Off | Repeat |
|---|---:|---:|---|
| c-link | 20318.584 | 21323.893 | Mirror 1 |
| a-shaft | 28279.78 | 29374.939 | Linear Pattern 1, 2 of 2 restored |
| b-flange, final Fillet 1 | 103329.314 | 113745.579 | Circular Pattern 1, 6 of 6 restored |
| b-flange, Pattern alone | 103623.549 | 114039.813 | before fillet |

## Side steps

- chain.txt (8.09 s). Hole → Linear Pattern → Mirror gives 63698.407 full, 64000 with Hole off (both name Hole), 63924.602 with Pattern off (Mirror names Pattern), 63849.204 with Mirror off (Pattern still 2 of 2). With Hole and Pattern off, Pattern has only “(suppressed)” and Mirror names Pattern. Renaming the disabled Hole to “bore” immediately changes both marks and the selected panel, case intact.
- Roll back before the active Hole marks all three rolled back. Roll Forward over two idle rows names both. Moving the drill to x=50 past the stock leaves the three failed, Mirror explains its input failed, stock 64000. Deleting the suppressed Hole takes all three. Undo restores both marks and names both, Redo removes them without the idle addition.
- extra.txt (7.92 s). A whole-body Pattern spaced 100 mm is unmarked. Two blocks give 127849.204 then 128000 with the Hole off, unticking Whole body says why and leaves 64000. Four-repeat chain starts at 16 of 16 and 62793.628. Suppressing from the top down with history between edits gave no addition, one name, two names, three names and “4 rows repeat nothing while it is”. Suppressing below an already off first repeat said only “Hole 1 suppressed”.
- Multi-selection. With Hole 1 and Linear Pattern 1 selected the panel has no Suppressed box. The context menu on the Pattern offers Suppress but applies it to that row only. The Hole stays enabled, Mirror names the Pattern. No batch suppression was reachable (context.txt, 1.48 s, tree_menu.rs:375 and finish.rs:257).
- exchange.txt (43.77 s). On frozen main 2f9648c6 all three suppressions reproduced the original silence at the correct volumes. Each part with the seed suppressed saved in both directions, main to branch to Save and branch to main to Save. Six cross-build cmp checks and three comparisons of the independent first saves all returned 0. The mark is computed at open on the branch.
- A failed 50 mm Fillet below Hole and Mirror in an 80 × 20 × 40 box gave the same final “Every other feature of Part 1 that is not suppressed is built” on both builds, with the addition on the branch only and the same sentence after renaming (claim.txt, 2.73 s). This statement is consistent with the idle row building unchanged stock.
- First edit of the generated four-repeat part. Both binaries add a permanent face pick for Hole 1 and can say “Redo edit to Hole 1 and Mirror 2” for a Mirror edit. The saved pick and “Redo edit to Mirror 2” after reopening were identical in both builds. The initial probe missed a button as its caption acquired a count (picks.txt). The retry waited for “16 of 16 cut” first (picks2.txt, 26.81 s).

## Rulings and fault checks

Mark removed, notices.rs:76 rejected the empty caption for every cell. Panel removed, the three by-hand cases and the generated chain case saw an empty sentence. Direct receipt removed, six saw just the suppression or missed its addition. Removing Idle from the part summary lost the final “Every other feature…” clause in the failed Fillet cell. Omitting the Undo addition lost both the count and the restored Mirror 2 sentence.

**Ruling 4.** The oracle eligibility exclusion alone came out clean because main's panel_warning already filters repeats through repeat_notice. Injecting the actual idle panel words into health only after an unrelated rename to Elsewhere failed two cells both ways (bare sentence and prefixed by the row name). In refresh/tests/seed_off.rs, a_repeat_with_nothing_to_repeat_names_the_row_off_and_claims_no_cut at line 100 caught “Mirror 1 makes” or “Mirror 1:”, and a_failed_row_beside_an_idle_repeat_keeps_the_parts_sentence at line 370 compared the whole later bar. The notices oracle's named matcher looks for “The repeated feature ” with a space, while this sentence has a comma.

Disabling Redo's addition lost “4 rows repeat nothing while Hole 1 is suppressed”. Roll Forward and Whole body independently lost the suffix in rolling_forward_and_unticking_whole_body_say_what_they_leave_idle. Naming the deepest instead of nearest row failed all nine model routes and the enclosure. Example from circular chosen axis with rows 0 and 1 off, row 2 returned ID 3 instead of 4. Extra ruling 5 controls removed live repeat counts (shaft lost “2 of 2 cut”), altered the re-enabled row's saved colour (file comparison failed), or built Hole 1 despite suppression (enclosure 78091.584 instead of 78209.394). These were content failures.

**Test gap against the code.** The private mixed.rs case placed an idle link Mirror ahead of three and four disjoint Unions. Healthy code showed three real notices, plus “1 more row has a notice” only for four. Feeding check() that correct string plus the spurious prefixed panel sentence passed both times. I then reserved a notice slot when Idle was present. All eight shipped seed_off tests still passed. Only the added mixed cell failed, at notices.rs:93, missing Union 3, now counted. This cell is needed to pin down the count independently of speech. One initial Cargo invocation gave two positional filters before -- and ran no tests. The corrected run is the 99.50 s one. Release build of the untouched trial merge and remote client succeeded in 11.75 s, with the unused row_notes warning.

The entire pre-branch oracle substituted for the branch's oracle also let all eight cases pass. Removing both mark and sentence with the new oracle in place failed all eight on the mark. All fault checks were serial, each source restored before the next, in the private archive with its own target. Scripts faults.py, mixed.py, also.py and probe.py are beside the results. The initial argument error is recorded in mixed-cli-error.txt.

## Status table scope

Diff of notices.rs against the starting main and the merge parent keeps panel_warning unchanged. The new assertion checks the exact nearest-off caption where the model gives a reason, except for a row's own state. Eligibility now excludes a suffix “ is suppressed)”. No different expectation for any actual non-idle row found in these tables. A failure or wait already excluded remains excluded. Other repeat warnings still come through repeat_notice and short counts through count_in. The eligibility condition uses text, so a spurious idle suffix on a live row is not independently rejected by the new assertion.

The fixture scan is in status-fixtures.txt. Only ENCLOSURE with Hole 1 off has idle repeats (Mirror 1, Mirror 2). In health_table this is setup for NOTICES[0] in a_full_count… and …pending_mirrors, plus all QUICK B (rename, suppress Mirror 2, failing size), C (selection, cancel), D (sketch, Delete, New via enclosure_modified_hole_off). The first act enables Hole 1. A opens the live part. The generic table switches finishing or last rows, the point plate and twofail have no repeats. orders switches a Chamfer, never the Union or Hole beneath a repeat in the bracket and hinge. meanings exercises Mirror's own controls on the bracket and Linear Pattern on a separate Box, never the disabled seed state. The notices module itself has no idle seed. Its Mirror on Union and bracket still have real notices.

- Status results in tables.txt. Notices 5/5 (77.39 s including compile), B suppress 1/1 (502.42 s), C selection 1/1 (304.72 s).

- Full count in every order 1/1 (466.09 s), pending mirrors 1/1 (446.44 s), meanings Mirror and Linear Pattern 2/2 (21.77 s). No full status module run.

## Changelog check

The change itself is 56 insertions, zero removals. Both git diff HEAD^1 HEAD and git diff main...seed1 give that for CHANGELOG.md. At opening, main was 3a56a903 and the direct diff agreed. While I worked, main changed its v0.34.3 account of the split edge. At 3a382334 the direct git diff main -- CHANGELOG.md gives 62 additions and 13 removals, including that later main-only change. Preserve it when integrating. The trial merge did not change its parent's v0.34.3 entry.

| Lines | Evidence and verdict |
|---|---|
| 5–14 | Original silence replayed in exchange.txt. The on/off figures and rule for unchanged stock agree. |
| 15–21 | Full captions correct in parts.txt, chain.txt and the app table. Breaking Sketch 1 of the link, then suppressing Cut 1 produced “Mirror 1 (checking)” then “Mirror 1 (waiting for Extrude 1)” with its own selection explanation, as required. See fault-review-states.txt. The panel's quoted string is present but clipped on screen. |
| 22–35 | Counts and names verified in extra.txt and chain.txt. The two-Mirror enclosure's literal receipt and Undo words are in fault-review-states.txt. The shipped app cases check the exact deletion, Roll Forward and Whole body examples. “Wherever” is false for creation, Duplicate and enabling over another suppressed row. The two instructions on enabling need reconciling. |
| 36–46 | Selection alone on a healthy link, later silence, the three-notice limit, whole-body behaviour, and the correction narrowing v0.34.2 all hold in the runs above. |
| 47–60 | The stated tables and hand figures agree with the runs. “Every row's caption” describes the affected chain. The generator checks idle and suppressed captions each take and the whole tree after restoration. The oracle catches a missing mark, with the notice limitations above. |

## Unmodified trial merge runs

| Run | Passed | Ignored | Real / user / system seconds |
|---|---:|---:|---|
| opens_as_main, seed_off, sketch_file_roundtrip | 3 + 13 + 7 | 0 | 174.37 / 466.83 / 12.11 |
| App seed_off, patterns, combine, tests::seam, tests::sources | 118 | 1 | 155.94 / 655.21 / 30.22 |
| health_table::notices | 5 | 0 | 77.39 / 196.55 / 16.30 |
| B suppress | 1 | 0 | 502.42 / 944.38 / 72.16 |
| C selection | 1 | 0 | 304.72 / 647.60 / 30.12 |
| Full count | 1 | 0 | 466.09 / 893.15 / 33.59 |
| Pending mirrors | 1 | 0 | 446.44 / 948.63 / 28.16 |
| meanings Mirror and Linear Pattern | 2 | 0 | 21.77 / 67.65 / 1.20 |

See run-*.txt. The model checked nine routes at 231 cells each and 46 review AB files, zero wrong. every_tracked_part_round_trips includes the three fixtures. It reports 380 product and 889 old files, zero failures. Each requested app seed_off cell passed. The ignored test is combine::time_row_selection_and_one_box_edit.

## Private runs

Times include compilation. Failed cells here are expected content mismatches in deliberately faulty code. The two review-states probes passed. The first mixed-cap invocation failed before starting any test.

| Probe | From | To | Pass | Fail | Real / user / system seconds |
|---|---|---|---:|---:|---|
| mark | 13:43:35 | 13:48:12 | 0 | 8 | 276.90 / 996.83 / 28.22 |
| panel | 13:48:12 | 13:48:30 | 4 | 4 | 18.28 / 65.05 / 3.70 |
| receipt | 13:48:30 | 13:48:48 | 2 | 6 | 17.80 / 71.08 / 3.37 |
| part | 13:48:48 | 13:49:54 | 7 | 1 | 66.36 / 153.55 / 6.78 |
| oracle | 13:49:54 | 13:50:58 | 8 | 0 | 63.78 / 157.47 / 7.38 |
| later | 13:50:58 | 13:51:17 | 6 | 2 | 19.14 / 82.91 / 6.78 |
| later-plain | 13:51:17 | 13:51:35 | 6 | 2 | 17.56 / 71.81 / 5.28 |
| undo | 13:51:35 | 13:52:39 | 6 | 2 | 64.22 / 151.60 / 7.16 |
| redo | 13:52:39 | 13:53:44 | 7 | 1 | 65.07 / 155.52 / 8.85 |
| roll | 13:53:44 | 13:54:48 | 7 | 1 | 63.28 / 150.97 / 8.93 |
| whole | 13:54:48 | 13:55:52 | 7 | 1 | 64.40 / 155.89 / 9.34 |
| deepest | 13:55:52 | 13:58:21 | 3 | 10 | 148.87 / 414.71 / 13.93 |
| live-count | 13:58:21 | 13:58:31 | 0 | 1 | 10.10 / 11.19 / 1.10 |
| bytes | 13:58:31 | 13:58:48 | 0 | 1 | 17.05 / 32.31 / 1.14 |
| volume | 13:58:48 | 13:59:07 | 0 | 1 | 18.38 / 19.67 / 0.77 |
| mixed-control | 13:59:11 | 13:59:21 | 1 | 0 | 9.96 / 15.62 / 1.24 |
| mixed-cap | 13:59:21 | 13:59:21 | — | CLI | 0.14 / 0.00 / 0.00 |
| mixed-cap | 13:59:39 | 14:01:19 | 8 | 1 | 99.50 / 226.48 / 17.41 |
| review-states | 14:40:40 | 14:41:10 | 2 | 0 | 30.01 / 61.67 / 1.78 |
| baseline-oracle | 14:41:37 | 14:43:01 | 8 | 0 | 83.77 / 215.15 / 6.65 |
| both-out | 14:43:01 | 14:43:40 | 0 | 8 | 38.41 / 106.82 / 5.58 |

## Exclusions and cleanup

No whole crates, whole health_table, orders or meanings runs, demos, volume gate or ignored timing test. No simultaneous multi-row suppression was available. The whole-body window case used Linear Pattern. No requested narrow test remains outstanding. Each app launch used its own document copy or generated part under win with private data and locks. Each was quit via solid-remote, waited for and checked with pgrep.

At 14:45:29 PST all 47 reviewed window PIDs were gone. All test processes finished, private source mutations restored, HEAD ea796de0 unchanged, git status --short empty and git diff --check clean. No commits.
