# Review BH of `editwait1` (Codex, gpt-6.3-astra, session 01a27579), 2026-12-14 08:55 to 12:01, on the trial merge `849fdbf1`

Saved by the architect from the reviewer's last message and its report file, unchanged. The scripts, outputs and the two parts named are kept in `review-bh-evidence/` (parts named `.solid.unchecked`).

## Last message

Not clean — refusing Escape or Return after Undo or Redo loses an unfinished Line or Path. Roll Back also permits a wrong 5 mm distance.

[Review BH report and evidence](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-editwait1/report.md>)

**The loss is new on this branch.** After three corners, Undo and an immediate Return, the editor refuses the command but consumes the draft. Retrying cannot recover it. The saved sketch has six curves instead of nine, giving 3600 instead of 3675 mm³. Redo gives 4200 instead of 4275. Main and the tag preserve the work.

**Roll Back** permits 5 instead of 22.5 mm, changing the cut from 75269.425 to 76023.806 mm³. Main and the tag reproduce it. This route passes through the branch’s guarded Dimension command.

The ordinary seven-line replay passed all three starts, including 15 byte-identical refused saves. The tag reproduced 5, 20 and 1620. Older worker answers stayed refused. Ten consecutive lines incurred zero refusals. Undo, Redo and a later depth edit each awaited one current final answer. No permanent refusal was found.

**Put-backs:** whole gate 82 failing cells, law 3 eight, law 4 six. The nine doors in brief order failed 42, 2, 2, 2, 2, 2, 2, 10 and **zero** cells. Removing `start_dimension_edit` admitted stale stored coordinates on the large sketch. Its repair lacks a holding test.

**Runs**

- App crate, 9857 seconds — 1357 passed, two failed, four ignored. Both failures reproduce on main, the enclosure-fillet comparison and the source guard.
- Receipt test — all 40 requested repeat runs passed. The earlier missing sentence remains unexplained.
- Demos — 32 complete passes across 1011 and 32 seconds. Two partial scripts completed in 12 and 11 seconds. The unmodified close and crash cases conflicted with the window rules and were skipped.
- Volumes — all 39 matched in 173 seconds.

The changelog omits the lost draft, rollback fault and several exceptions to its refusal claims. The report details those, the side probes and every omission.

No repairs or commits. The worktree is clean, the temporary worktree removed, all 415 recorded window PIDs gone and all runs finished.

## Report

Not clean — refusing Escape or Return after Undo or Redo loses the Line or Path draft. Roll Back also admits a 5 mm distance and changes the cut.

# Review BH of editwait1

I reviewed the clean merge 849fdbf1 of 24f4b5cc into 51471d01. The first finding alone holds the branch by N-101 and N-284. All paths in this report are relative to this folder unless they name source. The saved files, UI trees, Metal frames and process receipts are in windows/ and the corresponding .out files. I made no repair.

## 1. A refusal consumes work

Use windows/loss-trial-Undo-Line-ReturnKey/input.solid. Open Sketch 3 in Edit Sketch, wait for the support hint, pick Length 1 and enter 14 in place of 12. Choose Line and click three corners in free space. I used (440,210), (473,232), (537,220) at 1320 by 900. Press Undo. It takes back the dimension, leaving the three corners visible. Press Return while the reference row reads updating..., let the check finish and press Return again. Finish Sketch, Save and select Extrude 3.

The first Return says the check sentence. At the second, the editor says “A line outline needs at least three corners”. There are six curves in disk.solid, exactly the original count, and the body is 3600 mm³. With just the first Return delayed until the hint, the file has nine curves and two outlines and the body is 3675 mm³. Compare the sibling directory ending in -wait. The new corners (-33,45), (-28,41), (-18,43) enclose 25 mm², extruded 3 mm. The same loss after Redo gives 4200 instead of 4275. For Redo, undo the dimension and let the check finish before beginning the line, then redo with the three corners live.

Line Escape and Path Return lose both open segments. Waiting preserves eight curves. See loss.py, loss.out and chain.out. The .png and .txt pairs named draft, pending, key, arrived, retry and result show both sides of the answer. The tag preserves the work. The file on disk need never have contained the in-progress chain for this to be loss of work.

The order matters. In app/src/sketch_ui.rs, sketch_key calls drawing.escape or close_with before apply_drawing_effect checks the gate at lines 644–652. Line Escape and Path Return call finish_path (sketch_tools/path.rs:136–145). Line Return calls complete. Both move the live gesture to completed and replace it with an empty one (sketch_tools.rs:164–175, 295–298, 331–365). Refusal discards the effect. No retry can recover the corners. The table compares the gesture with REFUSED_WITH captured at refusal, already too late here. Its line and path cells start empty and use clicks. Its typed-size cell starts with just one corner. A regression case needs a live multi-segment draft before history, followed by the keys, a retry and an assertion on the saved curves and built volume.

## 2. A rolled-back sketch takes the stored pose

Open windows/decisive-trial-fast/input.solid. This is marked with Extrude 3 used to cut Cut 1 at z=15. Select Cut 2 at once and Roll Back, leaving Cut 1 and its entire 100 mm front edge available. Select “Sketch 3 (rolled back)” and Edit Sketch. Even when the visible stock is finished, Properties just says to roll forward to measure. The drawing labels the edge (45). Dimension, Point 2, vertical axis adds a driving 5 mm. Save, finish and roll forward. Cut 2 builds to 76023.806 mm³. In decisive-trial-normal the same operation after the check gives Point 2 at (22.5, −6), 22.5 mm and 75269.425 mm³, preserving the initial cut. In decisive-trial-checked, simply entering and checking the sketch once before rolling back also preserves 22.5. Waiting only for the root body is insufficient. The intermediate route can produce either result. The saved constraint id is 10, type distance_to_line, point 2. The fast and checked results reproduce on v0.34.4. See cases.py and cases.out.

This is a pre-existing way into the exact command and figure the branch gates. I count it in scope under N-322. Unlike the external feature inspector, this goes through the changed Dimension door in actions.rs:711 and the branch's decision in combine.rs:756–771, 829–855 and BuildList::mark_pending. Rolled rows never enter the request, the id does not remain unchecked, and support_unchecked returns false. The editor can still take input. With no matching display_pose, display_geometry falls back to the file. No newer answer will arrive for that row while rolled back. The old result on the tag establishes that this particular fault is not a regression.

## Seven lines on the normal path

replay.py, recheck.py and their outputs cover three different starts. The first opens the 100 mm file. The second starts at 45 mm, edits Sketch 1 Width to 100 in the window, finishes and immediately edits Sketch 3. The third undoes and redoes that width change before entering. I used separately saved no-attempt controls for each part and route so input JSON formatting and the upstream edit could not affect a byte comparison.

* On marked the reference row, selected label in the bar and drawing said updating... while closed and 100 after. The drawing used parentheses. Picking the reference row held the selection across the answer. See row0 through row2. On marked and mixed the line and point said updating... and their numeric fields were absent. With no new pick, Line 1 read 100 mm, Width 100, and Point 2 (22.5, −6) with matching fields. Mixed has no Length 2 row.
* The early Dimension click and Release Reference press got “Checking support edges: the sketch can be changed when they are checked”. All 15 matching saved controls agreed byte for byte. On retry, the six distances saved 22.5, the three guide diameters saved 75, and all six releases removed the first part link and built 100 × 12 × 3, 3600 mm³. The tag saved 5, 20 and a released length of 45 with volume 1620.
* The first coordinate probe did not hit the label reliably. I used its Properties row instead. The first Release clicks after width edits missed the short edge. I repeated them at (733,613) and checked selection, saved link removal and volume in retry-marked1/2 and retry-mixed1/2. A correct volume alone would have missed that error. Earlier calibration and incomplete attempts have been retained.

## Other doors and timing

* A click with Line active at the first corner after Undo or Redo was refused without losing the three corners. A second click at that spot as soon as the check finished kept an **open** path (8 curves) both times, whereas one click after the check closed the triangle (9). The bar explicitly said it kept an open path. This is consistent with actions.rs:320 and double_click_line, where a double click finishes the path. I did not instrument the click count. There was no spontaneous commit.
* With a live two-segment chain, Finish Sketch or a tree-row selection during the wait committed the two segments without the gate sentence. finish_sketch calls finish_chain directly. Selecting Pick or Circle dropped the chain on both trial and tag. Selecting Arc preserved the chain for Escape. Pressing Fix during the wait was refused and Escape after the answer preserved both segments. Save during the check warned the outline was unfinished and left it live (paths.out). These routes must be distinguished from entering an empty editor and pressing Finish.
* In the empty editor, Delete from keyboard and toolbar, Fix, Sketch Fillet, Sketch Row, Equal, Convert, Replace Reference, Dimension with a pick and the live drawing clicks I tried refused. Escape cleared picks or cancelled a field, A chose Arc, F fit the view, Q restored Pick, W and E said to finish first. Choosing a drawing tool or Dimension with nothing picked was allowed. Name editing renamed the item (an actual document change, no geometric input). A tree row finished editing and selected the row. Roll Back during editing said to finish first. Finish then immediate re-entry checked and recovered. See side.out, keys and toolbar UI snapshots, paths.out and chain.out. The remote help inventory in windows/probe/help.txt has no separate model-edit commands. I used accessible actions, direct UI text replacement, keys and viewport events.
* A Properties Return of 14 over 12 reset the field to 12 with the sentence, on both small and large. Blurring it onto a line left 12 but the visible receipt was the selection, not the refusal. Typing without submitting, then pressing Return after the answer, correctly committed 14. The Size field kept a refused 17. With a live line, 19 typed during Undo's wait was still the text and cue after the answer. Finish saved just the segment drawn before the refusal (typed2.out). The held-point drag, a drag already over threshold, Point, Line and Trim left identical saves. In replies.rs:137–139 any captured pointer holds model answers until release. I released the remote presses after observing capture, rather than assuming the gate could open under the press. See held.out, release.py, side.out and side-drag/held.txt.
* The initial support hint is on the toolbar. The status bar can simply say “Pick: click an outline to edit it”. Properties has updating... in place of figures. Measure in the editor left sketch picking active and the coordinates masked. In normal unrolled starts I saw no stale figure beyond the listed cue. Point and Line reported (-24, -6), and Arc after Fit reported the old Point 2 at (-5, -6). A driver such as 12 was still valid. This was Metal, not a headless renderer (create2.out). 
* Double-clicking Extrude 3 and editing its 12 label to 14, both before and after settlement, wrote four identical files on the trial and tag (outside.out). The requested driver was 14, point 2 stayed at x ≈ −5 in storage and the existing reference at 45. The checked reference read 100, area 1400 and volume 4200. The outside label accepts authored drivers, excludes reference dimensions and does not adopt a solved pose (feature_dimensions.rs and dimensions/display.rs:436–446). This is a separate route. I saw no incorrect new driving value on it.
* A second width change 45 → 100 → 80 gave 80 and Point 2 x=12.5. Undo before the 100 answer gave 45 and x≈−5. On large I changed 45 → 100 → 80 → 95 → 70 → 110 → 90 → 100 and observed only updating then 100. With two distinct followers I opened each in its own window. Each reached 100. An edit to the later depth 3 → 5 rechecked and reached 100. The action in more.py after the wait released the selected reference dimension, not the entire line. The earlier seven-line replay covers releasing the line itself.
* With the front edge id replaced, the sketch failed, then opened. Release kept the available 45 and removed the line's link, Replace bound to the new 100 edge, Delete removed Line 5, one relation and one dimension (repair-miss*). An empty intersection upstream failed Cut 1. The panel named the failure and Release still worked using 45 (repair-broken). A cylinder instead of the box opened with a failure too, but the two coordinate attempts missed the line. The successful three repairs used the missing-id fixture. Moving the cutting circles away only produced a notice, so that preliminary case was not counted as a failure.
* Deleting Extrude 3 with Sketch 3 or Extrude 1 with all seven rows, then Undo and immediate editing, recovered 100. Roll Back before Cut 1 on the original separate parts ended on switching parts. Roll Back within the same part, before either Cut 1 or Cut 2, gave “Pick: click an outline to edit it” and Fix immediately gave “Click a point or a curve to fix it where it is.” There was no check. This exposed finding 2. Finish and Roll Forward allowed normal editing. Both deletion/Undo probes returned to Pick, updating then 100. Undo without a new edit said “Sketch 3 is as it was opened. Nothing to undo”. Creating Sketch 4, converting a support edge, finishing, undoing past creation, redoing both steps and opening again reached the support hint (create2.out). I found no permanent refusal. In the checked paths Save and Finish remained available, Undo stayed within the visit and remote quit exited. No action after the lost draft revived it.
* Ten Line gestures with Escape after each added ten curves, from six to sixteen, with zero refusals. Undo and Redo each had one visible checking interval, refused a Fix and opened again. Repeated history steps can keep rechecking. I did not see repeated refusals from ordinary drawing alone. See more.out.
* v0.31 waits on w.expect('Pick a support edge or face'), an observed UI hint. My separate demo31.py used the demo steps through the boss edit and submitted 40 at once. The bar gave the refusal, 50 remained after the check, then a fresh 40 took. The stock helper polls the UI with an existing sleep between reads. The changed line itself adds no delay. The manual replay polled without sleeping.

## Answer order

I added a temporary test and a queue reader only to the private archive after all put-backs, and restored both files. See observe.rs, bhfirst.rs, observe and delivery.out. The probe held the complete nested answers, then admitted one worker message at a time. Each of Undo, Redo and a later Extrude depth edit took two deliveries for sketch 6, a preview that left it closed and one current final that opened it. A sketch-only value change took zero answers to allow another edit. For two width changes I queued a complete older request before changing the document again. The old final for sketch 6, the new preview and the new final for row 2 all left the gate closed. Only delivery six, the new final for 6, opened it. Undo of the second sequence's outstanding change did the same. Both read x=12.5 at width 80. The code checks nested request revision before finish in replies.rs and root plus document revision for recovery. This protects an outstanding request. It cannot help an omitted row.

## Independent put-backs

rules.py edited the private git archive and restored the original sources after each run. Every change is isolated in mutants/*.diff, with the full assertion output alongside. cells.txt lists every failing row and which serialized documents changed. The original five tests passed with 41 inputs × 5 states and 12 figure cells. Below, each named edit row failed in **both Opened and Upstream**, and no other state failed. File counts refer to the table's serialized documents, which are separate from the on-disk saves above. None failed by timeout.

| Removal | Failing cells | Changed files | Evidence | Seconds |
|---|---:|---:|---|---:|
| Whole refusal | 82/205 | 62 | Every input. 5, Ø20, 1770.7964473806928 including the extra radius-4 disc extruded 3, hence 1620 for the rectangle | 161 |
| Law 3 | 8/12 | — | Line, Point and Reference while checking plus Reference bar after. Old 45 and −5 | 15 |
| Law 4 opening refresh | 6/12 | — | All three after, still updating or absent | 17 |
| Law 4 solved Width and bar only | 4/12 | — | Line Width and Reference bar after, both 45 | 14 |
| begin_sketch_picks | 42/205 | 30 | All ten relations, Fillet, Copy Mirror/Row/Ring/Offset, ApplyPattern Mirror/Row/Offset, Part Convert/Replace/Release. ApplyPattern Ring did not fail | 163 |
| apply_sketch_picks | 2/205 | 2 | Picks, added Horizontal | 199 |
| View click | 2/205 | 0 | Click(Line), two corners taken | 183 |
| Drag begin | 2/205 | 2 | Drag, Point 11 moved to (25,40) | 177 |
| Dimension click | 2/205 | 2 | Click(Dimension), Ø20 | 166 |
| size_returned | 2/205 | 0 | TypedSize, two corners taken | 186 |
| apply_drawing_effect | 2/205 | 2 | Delete, Line 8 removed | 184 |
| finish_displayed | 10/205 | 8 | Point, Dimension, Outline, AxisMeasure all wrote. RoundMeasure gave a choice prompt | 223 |
| start_dimension_edit | **0/205** | 0 | All five tests passed, including 12/12 figures | 153 |

The last door is unprotected. The table calls finish_displayed directly for its fields. It never reaches the large-sketch handoff. On a hidden release window built with just that check removed, large (64 curves) accepted 12 → 14 via Return and blur. It said “Solving sketch” while checking. Both saved x≈−5 and reference 45, against x=22.5 and 100 when checked. This leaves stale geometric numbers in the file, not an incorrect 14 driver or final volume. Both built 4200. The intact trial refused and kept 12 and 3600. See heavyfield.out and no-worker.out. The table also checks can_undo rather than comparing history contents, and its change expectations for most open rows are Boolean, not geometric.


## Follow-up comparisons

The independent 51471d01 release build retains both segments with Line Escape and Path Return, and adds all three segments with Line Return after both Undo and Redo. The volumes agree with the delayed controls (base-loss.out). It also produces 5 and 76023.806 on the fast roll and 22.5 and 75269.425 when checked first (base-cases.out). Thus the loss is new, and the omission in the roll case is shared with main.

I repeated the chain test with its first corner snapped to Line 2 at (22.5, −5) instead of in free space (snapdraft.py, 38 s). Numpad Enter lost the draft too, six curves against the tag's nine. Delete was refused and kept the draft. Backspace removed one corner, as on the tag. Save with **Path** active, unlike Line, immediately committed the path while checking. Finish did so for either tool. The new coincident point in the file has x≈−5. The checked-first control and tag saved the same bytes (snapdraft-shasums.txt), and the body was 3600. I found no new geometry discrepancy on these exits. A user can change the file during the check even though drawing clicks are refused.

## Changelog audit

* The description of checking at normal entry is right, but the support hint can be on the toolbar alone. Properties masks a value, and the bar can give the current tool's instructions. Neither always says “Checking support edges”.
* The quoted refusal is accurate for the guarded edits I tested. The claim that the editor changes nothing and preserves input is false for the live draft. A blur can immediately replace the refusal with the selection. A rename, committing a Path by Save and committing a chain when leaving are additional exceptions to an absolute freeze. Ordinary picks, view changes, tool changes, history and Finish work.
* The masks, drawing left in place, redraw, all listed checked numbers and all three missing-edge repairs match the normal cases. The roll case needs its own warning. I saw the documented drawing cue. I did not see stale picked figures elsewhere while an actual check was pending.
* Ten uninterrupted lines support the sketch-only sentence. Both history directions and a later depth change rechecked. The wait ended, but “nothing is lost” is false. External dimension editing was outside the original checks and remains allowed. The early and late control now give evidence for one such driver. The other open items describe real behavior.

## Other test evidence

The engineer's earlier receipt failure (prior-receipt.txt) is an equality assertion at app/src/edge_edit/tests.rs:1858:9 in the Mirror 2 case. The sentence ended at “Undo takes the edit back”, missing “Every other feature of Part 1 is built”. The test first waits for Finish in Edges and held input to clear (answered), then for the part round for row 4 and held input to end (failed_in_round), checks that Fillet 1 failed and that no row is marked waiting, and only then compares the bar. It did not hit either wait deadline.

The trial's enclosure-fillet failure repeated alone on the trial (87 s) and main (100 s). Both failed the comparison at app/src/refresh/tests/approx1.rs:180:5. At 35.5 the Open and TypedNear cells name Line 1 / Line 4 instead of Line 1 / Line 2. Both sides of the comparison say failed, 140 × 40 × 70 mm and 78463.417 mm³. This is a separate failure on main under N-322. See trial-approx1.out and base-approx1.out and their table directories.

All 40 requested repeat invocations passed, as did the receipt in the whole trial run. The 53-test module had no other failures. I cannot attribute the earlier failure to load. The independent main worktree was detached at 51471d01, clean and removed after the comparisons. See repeats/, counts.txt and times.

| Head | Alone | Seconds total | With edge_edit::tests | Seconds total |
|---|---:|---:|---:|---:|
| 849fdbf1 | 10/10 | 48 | 530/530, receipt 10/10 | 2918 |
| 51471d01 | 10/10 | 43 | 530/530, receipt 10/10 | 2702 |

The other red test was tests::seam::the_window_asks_the_engine_for_pick_meaning at app/src/tests/seam.rs:339:5. The guard takes the second dot in a string slice, &text[..ends.first().copied().unwrap_or(text.len())], as an access to .ends (app/src/refresh.rs:93). This is status truncation. Both the guard and the flagged file have identical blob ids on both heads (seam-source.txt). The exact trial rerun (2 s) and the same source guard compiled independently with rustc --test on the archived main sources (2 s, seam-main.rs) each report this single occurrence. See trial-seam.out and base-seam.out.

## Runs and scope

All durations are wall seconds from date in times. Release builds and tests were offline with CARGO_BUILD_JOBS and RUST_TEST_THREADS at 4. The trial release build took 17 s, main 191 s. The trial app crate with --no-fail-fast failed in 9857 s (whole.out, exit 101). Unit tests had 1350 passes, two failures as above and two ignored. The three integration binaries had 0, 2 and 5 passes and 1, 1 and 0 ignored respectively. Total 1357 passed, two failed and four ignored. I left the two manual controller timings, hidden-window latency timing and reference solver demo replay ignored as specified by the suite. No separate model or engine suite.

The private original edit_gate tests passed in 405 s including the build. Independent put-backs took 1843 s in the group including the worker-door run. The delivery-order check passed in 18 s. Window scripts, including calibration and mistakes, have per-run dates and durations in times. The main seven-line replay took 55 s and its follow-up 13 s. The changed demo step took 38 s. The decisive cut cases on trial and tag took 20 s, the loss cases 60 s. Main controls took 13 s and 22 s. These are run times only. No verdict uses elapsed time.

## Demo and volume gates

I could not run all 34 stock scripts unmodified under the window rules. No exception was confirmed. I used tools/gate/demos.sh and its demo_verdict with the trial release binaries and private script copies. I replaced unsetting SOLID_DATA_DIR with a private data directory, used pgrep for old signal-based liveness checks, replaced old stop fallbacks with quit, and pointed the v0.27 example build at the trial. The runners record PIDs before the gate removes a passing folder. I retained the stock demo polling and gesture separation and their non-window command-line file conversions. No system file panel was invoked. See demo-changes.diff, prepare-demos.py, remaining-runs, demos-pgrep.txt and the scripts under demo-copy.

* **32 complete scripts passed across two runs**, including v0.31. In 1011 s the gate reported 31 passed, 1 did not. I had omitted demos/fixtures from the private copy. v0.16 stopped with FileNotFoundError before starting a window (gate/). After copying the fixtures I ran just that script through the gate, 1 passed in 32 s. See demos.out and fixture-retry.out. I updated the preparation script to include the fixture copy.
* **Two partials, neither counted as a pass.** v0.1.1-checks ran the other checks, 14 ok lines in 12 s. I omitted the two exits by Do Not Save and by closing an unchanged window. The dirty close prompt with Cancel ran. v0.29 ran named recovery, Recent order and discard guard, missing Recent, recovery storage unavailable and the substitute picker test in 11 s. I preserved a copy of the named recovery folder and restored it after remote quit. It recovered 28274.334 mm³. I gave the missing-file viewer a path. No actual crash, pathless launch, two untitled recoveries, live-owner exclusion and discard, unsaved-close exit, already-running viewer with crashing writer and competing holder, or history-disabled remote. See partial.out, recovery.out and partial-recovery.diff.
* tools/gate/volumes.sh passed in 173 s. All 39 bodies compared as recorded, zero unexamined. The list needing more than the first allowance is in volumes.out.

## Limits and cleanup

I did not invoke native panels or take a real close exit. I used remote quit and checked disappearance. I did not cross every exit with every history, body and tool in a window. The full gate matrix is the crate's test. I did not measure every external driver or every hover location, or prove that no other old number can ever be shown. The alternate cylinder repair clicks missed as described above. The first Size-field probe failed to find the field (typed.out, 1 s). The corrected selector drove the 19 mm probe (typed2.out, 2 s). I did not independently time a timeout or force the display worker to crash. I used delivery counts and checked results. No manual test on the owner's screen, independent full main suite, second full trial suite, model or engine suite, or release check was run.

The trial is clean at 849fdbf1. No repairs or commits. I checked the private rule-out sources against app/src, removed the scratch Cargo build cache after the tests, and kept the worker-door binary, diffs, receipts and frames. The added worktree has been removed. cleanup.txt and demos-pgrep.txt account for 216 manual windows, one immediate demo replay and 198 demo window announcements including partials. None of the 415 PIDs remained in pgrep. All foreground runs finished.
