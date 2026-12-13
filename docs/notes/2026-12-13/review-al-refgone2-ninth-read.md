# Review AL, ninth read of `refgone2` on the trial merge `d4622248` (Codex): not clean, 2026-12-13

The reviewer's final message and its report, word for word, as they reached the architect at 06:41 (the read ran from 05:08). The prompt it answers: `review-al-refgone2-ninth-read-prompt.txt`. What followed: decision N-284. Paths in the report are relative to its folder `read9/` in the session folder `scratchpad/codex/review-refgone2/` (cleared by a reboot); its scripts, its tables and the parts of its findings are copied in `review-al-9-evidence/` (parts under the name `.solid.unchecked`, N-131).

---

## The final message

**Not clean at `d4622248`.** No lost work, wrong part or wrong number found in the repaired clicks.

**Findings, worst first**

1. **New merge blocker.** `tests::seam::the_window_asks_the_engine_for_pick_meaning` fails.  
   Commit `13753f09` reads `mesh.edge_info` directly at `app/src/edge_edit.rs:550`.

2. **Older false sentence.** `sametwo`, Edges, click 55. “The second stays as saved.”  
   Both pieces light, 90 mm, zero lost, 78409.89. Return rewrites both names. Ordinary authoring of this duplicate pair remains unproven.

3. **New coverage gaps.** `new-mix` and `new-mixrear`, click a piece twice.  
   Two excluded states are reachable. Both wrong-name mutations also pass all nine promises tests.

4. **Record error.** Nine differing prefixes are against `13c546de`.  
   Against frozen v0.34.3, 49 differ, including earlier intended repairs.

**Checks**

- Both `tag-switch` directions correct, 73241.69 and 73245.34. Other repaired clicks and six signs correct.
- Drawing masks, counts, hints, Escape, Undo and eight equivalent out-and-back saves checked.
- All five exclusion classes sampled. Both tools and hidden pieces exercised.
- Rule-outs reproduced 1,176 / 16 / 200 / 70 / 144 / 216 / 24 assertion failures.
- All 118 prefixes compared. Six opening controls identical.
- Changelog counts confirmed. Documented older silences remain.

**Runs, PST**

| Run | Result | Time |
|---|---|---|
| Round trips and volumes | 1,271 files, 39 bodies passed | 05:46–05:51 |
| Model | 148 passed | 05:51–06:08 |
| Focused app | 82 passed, 1 ignored | 06:08–06:14 |
| Trial app | 1,158 passed, 1 failed, 2 ignored | 06:15–06:40 |

No wait-limit failure. No requested run omitted. Exclusions and evidence in [report-9.md](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/review-refgone2/report-9.md).

Detached, clean, 436 windows confirmed gone. Nothing running.

---

## The report

Not clean at d4622248 — the trial fails the app seam test and still makes a false promise on sametwo.

## Merge blocker — new in round nine

The final app run reported tests::seam::the_window_asks_the_engine_for_pick_meaning FAILED. The source guard in app/src/tests/seam.rs:63 forbids production access to edge_info. app/src/edge_edit.rs:550 now reads mesh.edge_info directly in lights_changed to get the midpoint and length of another edge. This is a source contract failure. No part or clicks required. An example exercising the new helper is sametwo, click 55. I saw no bad measurement from the access. git blame attributes the line to 13753f09. It is in the branch and the trial, absent from 13c546de and the trial's main parent. All four guards have the same blob 41530963cb665323f2f73bc45f76a63498408dd5. The failure belongs to the branch, independent of the merge and the test wait.
 
Sun Dec 13 05:08:22 PST 2026
d4622248e6e354b3cc08563574fd06b79c938003 9568af466bbec960299c57badef16bd21778e4a7 9d2dfe419db8a76d2705313caf02b4dd561fa27a
 CHANGELOG.md                              |  92 ++--
 app/src/edge_edit.rs                      | 247 +++++++---
 app/src/edge_edit/tests/promises.rs       | 725 +++++++++++++++++++++---------
 app/src/edge_edit/tests/split.rs          |   6 +-
 app/src/edge_edit/tests/unheld.rs         |  13 +-
 crates/model/src/document.rs              |  10 +-
 crates/model/src/document/finish_edges.rs |  37 +-
 7 files changed, 824 insertions(+), 306 deletions(-)

## Basis

Read N-275, round 9 brief, both the engineer's hand-back and comparison, the seven-file diff and the trial merge. 9568af46 is the first parent and 9d2dfe41 the second. The six Rust files match the branch, the round has no engine, vendor, matcher or file-format change. Release build 05:08:22 to 05:08:42. Evidence in read9, paths relative to that folder. Offline release, four threads, one run at a time.

The archived compare9.py says explicitly that it reads read8/windows/step-head (13c546de) as the baseline. It does not read tag output. I am checking both baselines. This matters because the tag adds a piece beside a split where both later heads replace.

## Replay

* tag-switch with Cut 2 enabled and Take Away Lost once, then either lit front piece. The row says “and with it the lost edge … which would have been found as that edge”. 18 out leaves 35, 73241.69. 35 out leaves 18, 73245.34. From the eighth-read construction the bare figure is 80000 − 20(37 × 7 + 25π), then subtract (1 − π/4) per rounded mm. Lit pixels fall from 1272 to 840 on the former.
* coverboth gives 78421.69 and 78417.4. coverall gives 77630.49, 77632.43 and 77634.14. tag42 zulu and zltu say Added, 14 lit beside 30, 36136.92, with the downstream Chamfer explicitly failed. fresh-cham datcb gives 76794.891 and fresh-two datctb 76831.15 with 27 beside 100 (the second t in datctb is absent).
* Restored subjects in all six constructed parts, Fillet and Chamfer. “− 12 mm (owner removed)”, “45 ° (owner removed)” and “Ø10 ± (owner removed)”.
* A qualification to check closely. On constructed sametwo.solid, “the second stays as saved” precedes a single click on the 55. The receipt now correctly names the 35 as lit as well. Both have names with ends after Return where neither did at entry. The test defines stays as still in the set and lost. The second is no longer lost.

The two one-click saves on the head compare byte equal to the two-click saves on v0.34.3. See sw-head-ta vs sw-tag-taa and sw-head-tc vs sw-tag-tcc under windows, first/after.solid. figures.py works out volumes independently. At tag42 the parallel 30 and 14 edges lose 9(1−π/4) per mm, with opposite slope corrections at the shared far end, leaving 36136.9204. For the radius-five dividers the curved wall adds the integral of 5−√(25−y²) times cut height over the unit width per wall. Heights 1−y and 1−√(1−(1−y)²) give 0.00836703 and 0.00183027. With the opposite edge 100 and the middle 27 the predicted volumes are 76794.8906 and 76831.1493, consistent with the drawing. The circle and rectangle calculations for the other replays are in figures.txt.

## Finding — a false promise on overlapping picks, older than round 9

parts/sametwo.solid, Fillet 1, Front, Edges. Two copies of the same whole name. “A click on one of the pieces of the first takes its place; the second stays as saved”. Click 55 once. The newly correct receipt says “Lit now as well: Extrude 1 edge (Line 1 / end), 35 mm.” The panel has 90 and zero lost. Return rounds both at 78409.89 and saves two names with ends. As a control same.solid with three pieces needs two replacements before no loss remains (same-abc then adds the last piece). N-275(c) is violated by the pre-click promise on two pieces. The second name survives the click as a slot but resolves differently, and does not survive Return as saved. No unreported wrong volume. I have not established a window-only path to authoring the duplicate names.

The table itself defines “stays” at promises.rs:567–576 as still in the set and lost. double.diff passes it just [Whole, Whole] without touching production. **Two real stays-lost failures**, one per piece. The other four of the six assertions in double.txt confuse removing one copy with removing all equal names and are not four further product defects. The normal generator rejects repeated kinds. In edge_edit.rs:629–651 the status asks which slot gets replaced, which goes away and which has pieces put back. It misses the other lost slot that will become found by elimination.

05:11:28–05:16:13. All reversals in an archive of the trial with its own target. Restoring the prior six Rust files in that copy and adding the identical own_coverboth test body produced 24 faults. The same test on the trial passed. The old false “ONLY piece” diff produced 216 assertions (all nine test functions completed). See first-run.txt, oldcover.txt, cover.txt and plural.txt.

## Finding — a gap in this round's generated states

The harness lists [Rim, Whole] with Whole away and [Rim, Bottom] with Bottom away under “is lost and not the first lost: no click or press takes it away”. This is true of a single direct removal. It doesn't establish that the state cannot be made. Both are made by two clicks without touching the first pick. See generated.diff and the files it wrote using the table's own block builder.

* parts/new-mix.solid, Front, Fillet 1, Edges. Click 18 twice. The first replaces Whole, the second takes out that piece. The 27 works too. One lost, only the gone rim saved, nothing lit, 78429.204.
* parts/new-mixrear.solid, turn to Back in Edges and click 27 twice. Same result with Bottom. The piece was behind the body in Front. In both cases a press from entry removes the rim instead.

probe-path.diff and probe-path.txt at 05:22:26–05:22:35 prove the exact state on both tools after the original rejection, with out=[false,true], added=0, lit=0, lost=1. The table's enter at promises.rs:348 tries only a press for a lost slot. Treat its exclusion counts as setup paths, not as proofs of unreachable states. This is a test and record gap. The app did the right thing in both examples.

The other exclusions sampled twice each. On new-left and new-right, clicking 27 adds it, there is no split to answer (356). Clicking the sole 18 or 35 is refused (344), “A Fillet needs an edge, so Fillet 1 keeps this one. Delete removes Fillet 1”. On new-pair and new-quartet the first piece is lit, so a click removes, it cannot replace (70). Asking next to remove the whole separately is impossible (208). The first click has already delivered the desired final set, the button is absent. In contrast new-spare still has a lost rim. The press removes it, leaving 62 and 78415.89. On new-justlost one can take out the last lit edge with a lost rim beside it. The light and hint go out, a press to remove the final loss is refused.

## Out and back

120 side sequences, 05:16:48–05:22:26 including construction, see sides.py and side-audit.txt. On new-pair the stored slots have end counts [0,2,2]. Click 55. The whole goes with the piece, leaving 35 at 77636.29. Click 55 again. “Put back in Fillet 1 as it was stored” returns the explicit piece. Both lit, 90, 77624.49. The saved slots are [2,2]. This is not the original failed set. Eight comparisons against the tag's extra-click equivalent match byte for byte (pair on each side, pair-c, quartet on left and middle, quartet-c, tag-switch on each side after a press). Escape before applying, and Return then Save, Undo, re-enter Edges, Escape, Save restore original bytes on the pair and quartet, and Cut 2 enabled bytes on tag-switch. See the ae, aUe, be, bUe, tae and taUe saves. Both tools exercised. Extra probes include a fourth piece, a sixth loss, turning to the back, a later Chamfer on tag42, and removing a piece that extinguishes another on new-dupleft. That receipt names the 35 that goes dark.

## Finding — this round's table can accept a receipt naming the wrong edge

The numbers in the hand-back are right. The stated identity check is weaker than the brief at promises.rs:386–403. One mutation changes every name after “and with it” to “unrelated pick”. Another changes the name of every other newly lit or darkened edge to “a different edge”, leaving each length intact. All nine promises tests passed separately under both mutations, across 24 subtables and 96,780 actions each. See unnamed.diff, wronglit.diff and their transcripts. The checks accept the lost-edge introduction and plural form, and parse each light change from the last comma onward. They never compare those identities. split.rs:285 and 325 have literal coverage of a particular 35 mm put-back. My surviving mutations were run against the generated promises tests. I did not see a wrong name in an unmodified receipt.

## Rule-outs

The table counts are failed assertions, not distinct states. Each promises reversal ran all nine functions and all 24 subtables to completion. No wait failures. Each started from the trial. For covercheck on the earlier code I substituted all six changed source files, so the platform and unrelated trial code remain fixed. Its own summary counted 48 states, 150 promises and 24 faults, the new one 66 attempts, 36 made, 30 declined, 114 actions and zero faults. The 24 are the earlier check's failures, not a new mutation of the large table.

05:22:35–05:30:13, reversal.txt, plus plural in first-run.txt. With the removal loop stopped early, 1,176 faults. That change also changes setup, to 7,868 made and 100,392 actions. Without the relighting check on put-back 16, without the changes in other lights 200, without the status clause for the lost pick that goes too 70. Prior sign filter 144 assertions across 12 sign cells, both tools and six places. The “ONLY piece” mutation 216. The old hand table 1,418, replacement before put-back 1,168, extra press 1,378, plural as singular 112, hint from arrival order 104. See counts.py, first-run.txt, reversal.txt and individual transcripts. All the requested reversals failed on content.

The merge's 27,782-byte changelog passage matches the second parent exactly. Subtracting that passage gives exactly the first parent's changelog including v0.34.3.

## Finding — wrong baseline in this round's hand-back

05:30:13–05:46:36 plus the earlier replays. differ.py ran every prefix on the trial and frozen v0.34.3, using four already completed sequences per build from the initial replays. compare9.py compared both the previous trial records and the real tag, including full saved bytes, edge names and positions, count, lit count and length, complete lit-pixel hash, hint and volume. Both comparisons have 118 complete pairs. No tenth difference against 13c546de.

* comparison8.txt. 109 agree and nine change. tag42 zltu, zulu, zultu and zulut light the upper piece beside 30, for 44 and 36136.92. The final t in zulut is unavailable because the loss is gone. zltuu then removes the upper and leaves 30 at 36163.874. zltul and zulul reach the same three edges, 59 and 36107.949, with the corrected history of the upper saved by its own name. Only names and bytes differ there. fresh-two datctb and fresh-cham datcb light 27 beside 100. All nine are consequences of N-275, seven have different masks and volumes.
* comparisonT.txt. **69 agree, 49 differ** against the tag. All 49 differ in files and picks, 44 in count, 38 in light and total, 43 in volume. The 40 additional prefixes already differ before round nine. See e.g. split.solid, Front, Fillet 1, Edges, lower, Return. The tag adds and rounds both at 36105.889. The trial replaces and rounds 15 only at 36132.843. This is the earlier intended fix. The tag's zulu says “Added” and leaves the edge dark. “Put back” on that bad result is the eighth read's wording. Do not attribute that quote to v0.34.3. The hand-back's “HEAD VS TAG” heading and the changelog's unqualified restriction of tag differences to these two kinds of click overlook the earlier split replacement. No unexpected change to a previously saved part was found by the comparison.

Six independent open controls, 05:46:36–05:46:54, identical row, bar and panel transcripts on both programs (verify.txt). Extrude 3 in pp-far 540, pp-true-3 and pp-false-3 1260, both ties 1620, tag42 36105.889. The tracked round trip 05:46:54–05:47:13 passed, 382 product files byte equal, 889 older files held to main's save, 21 sketches retained their initial pose as recorded, zero failed.

## Remaining record checks

The gate from 05:47:13 to 05:51:01 compared 39 bodies, none skipped, all as recorded. limits.txt and checks/limit-* from 05:51:01 to 05:51:58 verified the older problems separately from this round.

* On the frozen tag and the trial, loft-start to loft-moved silently goes from 42.5 to 100 in Edges and 78228.771 to 76450. For driven-0 to driven-1 the Part 3 extrusion goes from 65 × 60 × 3 and 11700 to 100 × 60 × 3 and 18000. Sketch 5 has no changed-end notice. These two are documented, pre-existing design risks, outside the repair.
* Delete still misses the third divider. On rim-three select Cut 1 and Cut 2, Delete asks only about the two Cuts and their Boxes, then Chamfer 1 fails at 25080.096. On clear-miss it names Chamfer 1 though Cut 2 only leaves a whole bevel at 25070.957. Self-off and pair-suppress correctly ask about only the Cut and Box, 25070.957. Stock names Chamfer 1, which fails after Only. Array-skip and mirror-skip likewise name it and leave it failed. Those parts differ from the generated surviving overcalls. The unchanged Delete table reported 90 cells and 12 overcalls, all five tests passed.
* The trial window also replayed trikind, sk-three, groups, groups-c, groups-sk, partial, outer, prefix-lost, prefix-said and old-after. Displayed volumes include 78407.743, 78390.57, 78339.17, 157078.407 and 79195.28 for trikind, the two finish groups, partial and outer respectively. I used the table assertions for precision beyond displayed digits, the sketch folds and the remaining stored text places. Earlier historical reversals are prior evidence, not fresh executions of every older repair.

## Drawing and saved-state evidence

frames.tsv records 1,231 snapshots from the prefix, side and replay runs. It includes the lit mask size, hash and projected spans, hint, count, lost count, total, receipt and the ending file's slots, saved edge positions, hash and volume. For step prefixes each run ends separately at that prefix. Within a longer run those file and volume columns are the end of the run, not an intervening Save. A t without a visible button records absence. Raw transcripts and grabs are under checks/ and windows/. For drawing.py I tested for orange near points inside the actual edges on the captured drawings, independently of the handler, with fixed geometric lengths, not the word the receipt gave. Keys on the split part are u upper, l lower, z opposite upright, x lower horizontal. Block keys a, b and c are the successive pieces, d the 100 and h the 40. t is Take Away Lost and e Escape.

The per-position check covered 686 head frames including 389 edge-click observations with repeats, 14 refusals. Also inspected the 23 special frames in frames.tsv separately. On three-next removing 32 leaves 22 and 26, 48 total with hint 26. On thrice the chosen 32 spans 192 pixels. On gone and changed the lit lengths are 100 and 45, and on two-lost and second-bevel the 55 spans 330 pixels. The companion clauses and post-click light changes agree where distinct in the projection. All apparent anomalies in drawchecks.txt and observed.txt are the same overlap, on new-both. In Front a rear pick projects over the front one. A lit pixel there does not tell which edge it is. In Back the surviving front edge after rear removal is hidden, so a zero visible mask is consistent with 18 still selected.

Rechecked the overlap in four views, both tools, 06:15:31–06:15:43. occlusion.py, view-masks.txt, checks/view-both*. Front click 18, Back click the rear 18 then rear 27. From Bottom the two depths are separate. At entry, after addition, removal and replacement the masks measure 432, 864, 432 and 1080 pixels respectively, 24 per mm. They confirm 18, 36, 18 and 45 total. Fillet 78419.54 and Chamfer 78406.679. No wrong number, light or lost work seen. The false sentence above is about the pre-click state. The earlier observation of the very same wording is in read8/checks/arm-sametwo-a.txt.

## Trial tests

Model 05:51:58–06:08:32. 107 library + 5 delete_table + 4 finish_edges + 32 refgone, 148 passed. 104 lines in head-cells.txt byte equal to read5/tag-cells.txt. Focused app 06:08:32–06:14:45. 82 passed and one manual release timing ignored across edge_edit, selection, parts and tests::sources. The caught panics in runs.txt are deliberate refusal tests and passed. The promises summaries in head-app.txt and counts.txt confirm 10,282 attempts, 7,636 made, 2,646 rejected, 96,780 promises and clicks, zero reported faults. Rejection totals 1,668 / 356 / 344 / 208 / 70 as printed, subject to the reachability finding above.

06:15:47–06:40:55. Single final trial run, 1,161 selected, 1,158 passed, one failed, two manual timings ignored, 72 filtered out. Exit 101. merged.txt ends with “use an engine or document pick query” and “app/src/edge_edit.rs:550: .edge_info” from app/src/tests/seam.rs:339. This is the only failing test on unmodified code. All 20 tests reported as running beyond 60 seconds eventually passed, including both seed_off command tables and both long visit tables. No wait-limit failure. The two manual timings are combine::time_row_selection_and_one_box_edit and parts::replacements::time_bracket_replacement_with_a_picked_face_and_edge_and_section. The latter was also ignored on the focused run.

## Disposition and limits

I found no loss of work or wrong body or number from the new click behavior. The failing seam is a new engineering defect, the sametwo promise an older false sentence, the two table gaps new coverage defects and the comparison label a record error. N-275 describes the desired behavior. I found no reason to relax it. The two listed silent extensions and the third-divider miss remain real, older limitations. Keep the distinction between saved files opening and a user's next edit changing the result.

No requested run omitted. I did not run engine or kernel tests, demos, the entire model, the three excluded refresh modules, the ignored timings or a separate full corpus rebuild. No engine, vendor or format diff this round. I used the earlier round-eight records for that baseline. I did not rebuild the exact older app for the step comparison, repeat all prior rounds' historical mutations, attempt all 2,646 rejected setup paths or establish how to author duplicate whole names through ordinary clicks. A static read and a finite set of windows cannot certify every possible stored part. The known-issue and older-record checks above are scoped to the listed files, release runs, normal tests and prior evidence.

End checks below. No source edits or commits. Private reversal files match HEAD again. No test, build or review window still running.


Sun Dec 13 06:41:35 PST 2026
## HEAD (no branch)
d4622248e6e354b3cc08563574fd06b79c938003
windows 436 pid lines, 436 confirmed, set() missing confirmations, set() extra confirmations set() matching live pids
