# Review AQ, third read: `port1` at `e579e635` against v0.34.3 (Codex), 2026-12-13: not clean, a wrong part

The reviewer's last message and its report, word for word, as they reached the architect at
17:52 (the read ran from 12:06). Its prompt: `review-aq-port1-third-read-prompt.txt`. Evidence kept beside this file in
`review-aq-3-evidence/` (the scripts and logs of the from-blank parts, the body table's
program, and five parts under the name `.solid.unchecked`: they were not run through
`every_tracked_part_round_trips`); the rest (116 MB) is in the session folder
`scratchpad/codex/review-port1/third/`. What followed: decision N-304.

---

## The last message

**Not clean — wrong part under N-101.** No lost file or red repository test found.

**Blocker against the code and N-280’s build ruling.** On v0.34.3, Sketch Front, Line from origin, enter these sizes successively:

```text
10 0
2 90
5 0
0.0000000005 90
5 180
2.9999999995 90
10 180
5 270
```

Finish, Extrude 10, Save. The tag reopens with **about 500 mm³**. Head reports overlap and shows no body. Both preserve identical bytes. A designer can create this entirely through the window. Also reproduced at 6,000 and 15,000 mm³.

An older fault affects both versions. An 8,000 mm³ neck disappears on reopening.

1. Both original slivers open unchanged. Head refuses Extrude as intended. Five reader rows passed, four failed with repair removed (1/10 s).
2. Original lobes opened unchanged. Deleting spikes and reconnecting recovered approximately 500 mm³. Window probes documented.
3. Compare **867 passed**, four ignored, 4,152 s. Five named tests passed, 13 s. All three guard removals failed on content (17/6/6 s).
4. Plain model 867 passed, four ignored, 3,946 s. Engine 466 passed, 352 s.
5. 965/973 identical, eight coordinate-only differences ≤7.753e-8 mm. All saves and edits returned identically. Of 2,064 body comparisons, one raw approximate volume differed by 0.184 mm³, contradicting N-280’s six-place claim. Same displayed number. 5,109/6,091 s.
6. App 276 passed, 160 s. Two demos passed, 171 s. Busy close showed Solving, one receipt, identical save, 4 s.
7. Seven corrections present. Remaining wording errors include the hand-altered exception, 950 versus 957 sketch files, and 377/384 original-byte matches. All four 37° edits succeeded.
8. Volumes 39/39, 164 s.

No requested run outstanding. No dedicated Extend tool. Excluded suites, other demos and ignored measurements omitted as directed.

Both trees clean, detached at `e579e635`/`a088e022`. Nothing running.

[Full report and evidence](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/review-port1/report-3.md)

---

## The report

# Review three, port1 e579e635 against v0.34.3 a088e022

Started Sun Dec 13 12:06:00 PST 2026. Both worktrees clean and detached. No vendor changes.

## Not clean by N-101 — wrong part

**Against the code and N-280's build rule as applied to an entire body.** A tiny feature on a normal-sized part can now suppress the entire part. No alteration of a file, no preexisting sketch and no repeated corner required. This is a change of build result, not damage to the saved document. See third/blank.py, blank.log and windows/old-fromblank5/fromblank5.solid. Paths below are under third/.

1. Start the frozen v0.34.3 at a new named path. Sketch Front, Line, click the origin. Type these entries into Size in order, Return after each.

```text
10 0
2 90
5 0
0.0000000005 90
5 180
2.9999999995 90
10 180
5 270
```

2. It closes with four horizontal and four vertical relations, six lengths and one tie to the origin. Finish Sketch, Save, Extrude 10, Save. The shelf is 5 mm long, 5e-10 mm thick. The plate is approximately 10 × 5 mm. The whole outline spans 15 mm, giving 1.5e-9 mm zero. The tag stores the return side at y = 2.0000000005 and the top at 5.0000000005. The short edge is Length 4, stored 5e-10 even though the list rounds tiny lengths to 0.
3. Reopen on the tag. Extrude 1 shows “about 15 x 5 x 10 mm, about 500 mm3” and “approximate: a sketch detail is smaller than the exact surface tolerance”. It saves byte-identically. Open that very file on the head. Extrude 1 (failed), “Two sides of the outline overlap. Nothing of Part 1 is shown”. Save without editing. The bytes are still identical. Reopen that save on the tag and the 500 figure is back. Same eight entries on head are refused at closure, leaving zero outlines. See old-reopen-fromblank5, new-reopen-fromblank5, old-again-fromblank5, new-fromblank5. The platform change is observable even though the reader accepts exactly the same bytes. The line-pair test at crates/engine/src/sketch.rs:493–503 treats the whole 5 mm run as retraced. It is the two long, parallel sides that trigger it.

**More cases.** An empty sketch, Line at origin, 50 0, 20 90, 10 0, 0.000000005 90, 10 180, 9.999999995 90, 50 180, 30 270. Tag shows about 15000 mm³ with a ten-deep Extrude, head fails the existing body for overlap. The inverse narrow notch also works, 30 0, 10 90, 10 180, 0.000000002 90, 10 0, 9.999999998 90, 30 180, 20 270. Tag about 6000, head no body. See tab.py, tips.log (17 s), windows/old-tab, old-notch. The smaller 500 example was also made here before confirming from an entirely new file. neck.py and neck.log (20 s) cover two necks and an angled return. The separate 8000 mm³ neck 2e-9 wide built on the tag on creation but **the tag itself loses that body on reopen**. Both readers change the save. This last case is older than the port. It is not the evidence for the new regression. blank.log (12 s) repeats it. fresh.log was an incomplete first try with a nonclosing last length and a script check requiring a file to already exist. Repeated with the correct final length and the named path checked by the title bar.

**Against the tag itself and the premise in read_as_tag.rs about a save never moving.** To reproduce the other neck, use the same origin and workflow, with 20 0, 10 90, 10 0, 10 270, 20 0, 20 90, 20 180, 9.999999998 270, 10 180, 9.999999998 90, 20 180, 20 270. The saved dimensions 8 and 10 are 10. Both versions take the top of the neck at Points 9 and 10 from y = 10.000000002 to 10 on reopen. The existing 8,000 mm³ Extrude fails for overlap. A temporary trace (neck-trace.log, 6 s) shows that, on head, these points still have the original coordinates when check_endpoints runs. The movement comes later. This contradicts the broad “opening it moves nothing” explanation, without demonstrating that a saved tag file can trigger the moved-end check. The 500 mm³ regression has different evidence. The saved coordinates match throughout, miss 4.137018546840439e-17, and the tag retains its body.

## 1. Reader regression and 2. What builds

* Hidden release build 28 s. On the original files from the second review, both readers keep identical bytes without an edit. Both tag windows say “Extrude makes a body from it”. The head warns “A path needs at least three different corners: Extrude will refuse this sketch” and the feature fails in those words with no part shown. For 2500 × 2e-7, 200 × 1.5e-8 and the control 1000 × 1.1e-7, the tag actually writes “about 0.005”, “about 0”, “about 0.001” mm³, all approximate. Hand volumes for 10 mm depth are 0.005, 0.00003, 0.0011. The control builds on both. See reread.log, 7 s with the two-lobe fixture too. The initial reader.log required the literal word “volume” even for “about”. I observed the final approximation, closed my app by remote quit and corrected the wait.
* read_as_tag passes (1 test, 5 rows, 1 s). Reversing f7ad9ddd's engine changes alone gives the expected four “damaged” rows (10 s). The two slivers, two lobes and carried short line fail. The 1000 control passes. Sources restored. See read-out.diff and read-out.log.
* The engineer's exact two-lobe fixture opens unchanged, 20 freedoms and all 10 points. Tag shows about 500 with an approximate crossing warning. The head sketch says “The outline crosses itself: Extrude will refuse this sketch”, and Extrude 1 fails with “the outline crosses itself”. No body. New and tag r3 windows. I could not repeat the identical middle corner in an active Line chain on either version. The typed cue was “That corner is already in this chain. Choose a different length or angle.” That restriction does not protect the class of parts above.
* **Repair in the head window.** Pick midway along each spike twice, pressing Delete each time (Lines 3, 4 and 8, 9). Four ends remain open. Remove the two horizontal bases, Lines 2 and 7. Line from (10,0) to the freed end near (0,0), then (10,10) to the one near (0,10). The second join closes, area 50. Finish Sketch and Extrude 10 gives about 500 mm³, still approximate, with crossing warning. See repair.log and windows/new-rejoin/rejoin.solid. Neither simply deleting four lines nor Trim alone did this.
* Picks on the original lobes. Dragging Point 4 to (−5,−3), rounding (10,0) at radius 1, mirroring Line 3 across the upper base and a Sketch Row on Line 3 work on tag and are refused for crossing on head. Coincident of Points 2 and 7 leaves no usable area on either. Trim at each spike asks for a click away from the meeting on both. The tag and head can widen a thin tab to 1 mm. Re-edit Length 4 to 0.0000000005, tag takes it, head refuses “Line 4 needs two different endpoints.” See picks.log (11 s), repair.log (6 s). act.log initially missed the fitted sketch, so I used the private app frame to locate its points and ran them again. No Extend command found in either sketch toolbar or source. I tested extending the open profile by drawing the missing sides. I did not exhaust combinations of gestures.

## 3. Comparison controls

Each negative control failed a content assertion with the other three passing. open 17 s (one bit), edit 6 s (2e-13 beyond 1.32e-13), reopen 6 s (one bit). I also bypassed the settle. Only an_open_is_compared_after_its_settle failed, 2 s. See without-*.diff and logs. The tests exercise the extracted helpers directly. Removing an invocation of a helper from the live comparison is different from defeating its inner guard. With the tree restored and SOLID_SKETCH_COMPARE=1, opening_quietly passed 1 and opens_as_main passed 4 in 13 s.

SOLID_SKETCH_COMPARE=1 cargo test --release --offline --no-fail-fast -p solid-model on e579e635 passed 867, failed 0, ignored 4 in 4152 s. The two previously red tests pass. The four ignored cases are measurements, listed in compare.log. Makepad 57c69fb07, Relax 044548143.

## 4. Plain runs

Plain solid-model passed 867, failed 0, ignored 4 in 3946 s, including every_tracked_part_round_trips. solid-engine passed 466, failed 0, ignored 0 in 352 s. Both at e579e635, no controls in either tree. Kernel and facade not repeated because git diff --stat cdf09fb0 e579e635 -- vendor is empty.

## 5. Same files as the second read

I remade the 1,289 tag files from the same inputs. diff -qr against the previous tag directory printed nothing. The sketch exchange covers 950 tracked files, three designer files and 20 generated parts. Model reader/writer, tag 10 s, head 27 s, tag return 7 s, diff analysis 5 s. Of 973 saves, 965 identical, eight with only point coordinates changed. Maximum Euclidean move 7.752863600870297e-8 mm in channel.solid. No dimension or feature changes. All 973 resave identically on head and on tag. All 973 additional edited saves (461 dimension edits, 351 drags and 161 arc additions) do too. See files.log and tracked-*.tsv. The twenty constructed documents have no raw input file by design.

I also measured the first-save populations (populations.log, 1 s). Of the 537 recorded originals, 83 change bytes on head and 72 move points (425 points). Largest 1.0578224193206893e-7 mm in near-support.solid. Saving the original independently on each gives 49 different saves (288 points), largest 2.1706508728495454e-10 mm there. Opening the 537 tag saves on head gives zero byte changes. These are separate measurements.

**Against N-280's summary of the measurements.** All 2,064 results have matching states and failure text. The six-place volume claim holds for the 1,563 exchanged results wherever a volume exists. It misses one of the 501 original inputs. Load docs/notes/2026-12-02/by-hand-5/channel-touching-slots.solid directly. Item 5 is approximate on both (“the sketch outlines touch or cross”), tag 75788.52404869958, head 75788.70782376449 mm³, difference 0.1837750649137888. This is an approximate mesh difference, not evidence of a wrong exact body.

| Input on both versions | Exact | Approximate | Failed on both | Different volumes before rounding | Different at 6 places |
|---|---:|---:|---:|---:|---:|
| Tag saves |438|12|71|25|0|
| Head resaves |438|12|71|18|0|
| Head edits |406|25|90|21|0|
| Originals |418|12|71|69|1|

See bodies.rs, body-table.log and *-bodies.tsv. I waited for each worker's final answer, reusing it for identical jobs within each run. Head 1,687 distinct jobs in 5,109 s, tag 1,680 in 6,091 s. The separate comparison from tag reading a tag save to head reading its resave has zero state or reason changes, 25 numerical differences and zero different volumes at six places (cross.log). Worst absolute difference over the exchange was 8.472125045955181e-8 mm³ in edited cover-n1. Every job and result line from the head matches my second run after sorting.

Both windows actually show “about 60 x 40 x 200 mm, about 75780 mm3” after the display worker finishes, on the original, the head save and the tag save. Six windows in 11 s, touch.log. That is why the one six-place exception is a finding against the record only.

## 6. Closing on the worker

276 passed in 160 s. 274 sketch_tools:: including all 21 held_exits::, plus 2 deferred_input. v0.34 and v0.33 each PASS, exit 0 in 171 s together. No other demos or whole app run.

busy.log, 4 s for both hidden windows. Copy of reviewAV/parts/arcs63-row-pt.solid, 1300 × 820 at scale 1. Sketch 1, Edit Sketch, Line, click (650,450), enter 30 0, 40 90, 30 180 then Return to close. Head showed “Solving sketch”, then once “Outline added: 2 horizontal, 2 vertical, 1 coincident, 2 length dimension. The length of Line 3, 30 mm, follows from the close and was not added”. Tag showed the same receipt immediately. Finish Sketch gave one closed outline and 63 paths. Save. Identical 15,681 bytes, 194 points with zero movement and one new loop, curves 64–67. This test observes the status transitions and the single saved result. Held inputs were exercised in the filtered suite.

## 7. The changelog

1. The hand-altered refusal is now quoted exactly. The frozen program opens f1c with Point 3 x changed to −69.33333333444446. Head says “This Solid document is damaged: item 1 Outline 1: A path needs at least three different corners.” See windows/{new,old}-handalter/altered.txt. **Against the opening sentence of the piece**, “Every file v0.34.3 opens” still contradicts that explicitly retained exception. The altered input is outside the promise about files the tag saved.
2. Channel corrected. Select item 3, trim Line 1 at its middle (−9,−110). Tag refuses, naming Distance Point 6 to Vertical axis = 12 mm. Head starts fully defined, relation 7 redundant. Line 1 disappears, curves 98 to 97 and relations 291 to 287. Relations 1, 3, 6 and 7 including Parallel(1,3) go. Three freedoms, largest retained movement zero. Undo byte-identical. extra-{new,old}.log, four tests each in 1 and 3 s including the clevis and the tiny line.
3. Removal claim narrowed as requested. Both versions name Horizontal Line 2 in clevis for dimension 6 set to 27, both still refuse with it removed. The removal does let 33 through. Making Point 8's Fix ordinary adds it to the conflict at 27 and removing it alone does not clear the refusal. A separate 1e-10 mm loose line accepts Coincident on both and still has different ends.
4. The equality table matches the previous list exactly, down to the four unequal Coincident pairs. **Against the current population description**, it is now a subset. git ls-files adds four read-as-tag fixtures and three seed_off designer copies. Both readers see 957 sketch files and 1,991 sketches now. Here are both lists, unequal numbers in the order tag / head.

| Kind | Earlier total | Earlier unequal | Current total | Current unequal |
|---|---:|---:|---:|---:|
| Vertical |1865|182 / 218|1874|183 / 219|
| Horizontal |2012|102 / 139|2023|104 / 141|
| Typed arc size |280|113 / 148|281|114 / 149|
| Coincident or zero |487|4 / 4|493|4 / 4|
| Equal circles |377|0 / 0|377|0 / 0|
| Typed circle size |635|0 / 0|637|0 / 0|
| Equal arcs |113|24 / 31|113|24 / 31|
| Equal lines |88|11 / 15|88|11 / 15|

5. All three first-save populations are corrected. See section 5. The two thin rectangles and the original two lobes behave as stated, with the displayed approximations in section 1. **Against the scope of the sliver paragraph**, add the ordinary plate with a thin tab or notch. It loses the entire body on this build.
6. Length edit corrected and removed from the arc list. Replayed AP's app probe using the tangent gesture and a three-point arc with Tangent added, 30 mm at 37°, 200 ahead, 10 off, R 2005. The head took 40 and 30.5 on both routes. The old solver refused all four (“Refused: the constraints cannot all hold.”), leaving length 30. App runs 8 and 27 s respectively. The tag predates the tangent gesture, so angle-old uses arc1's sources temporarily applied to the tag with its own platform. Separately the unmodified tag model refused all four edits and reopened all four of the head saves with the very same bytes. See angle-*.log and counts-*.log, the latter 3 probes per side, 4 and 11 s. Both also reproduced all 41 added lines of e579e635 verbatim from the four new fixtures using the tag's describe function.
7. Both qualifications are present. See comparison.rs allowance and near. The edit floor bound applies only when both reach Floor, otherwise the two allowances are added. Legacy angles bypass the miss guard after no-step convergence fails. Compare mode passed the two legacy angle tests in sketch_review, including an_inconsistent_legacy_angle_is_repaired_on_its_original_directed_branch, and the three individual guards failed their controls. A final temporary trace of sketch_review with comparison on (21 passed, 2 s) counted eight legacy allowances of 1e-6 for kept poses and 91 edit comparisons with both at the floor. To exercise the other branch, I added a separate Ø3.47 circle at (31.2,28.14) to each of the four files named in tracked.log as keeping a first pose. All four additions accepted, eight comparisons outside Floor, six NotConverged and two MovedTooFar pairs. Bounds ranged from 6.6248009809797635e-9 to 1.676000000681129e-8. See compare-trace.log and still2.log (4 s). The first private probe still.rs failed to compile in 6 s because I passed a PathBuf instead of a reference. Corrected in still2.rs. No shipped source or test failed.

All seven requested corrections are present for the stated samples. See also the original versus current counts above.

**Against the changelog and the test's own output.** every_tracked_part_round_trips passes (7 s), with 889 older files and 384 product files. It prints “384 product files saved to their own bytes” but skips original byte equality when the version changes, among other exceptions (sketch_file_roundtrip.rs:201–207). I read all 384 product inputs and compared save_snapshot().into_document().to_json() to the original, then repeated on that save, on each platform. Exactly **377/384** identical at the first save, 384/384 on resave, on both. products-new.log (1 s), products-old.log (5 s). The exceptions are fixtures/nested-save-window and pattern-checkpoint (11→10), seed_off/review_ab/none (29→28), trim_meetings/parts/three-crossing (42→17), and samples/flange, handle-and-funnel, plate (9→10). This is an older reporting error. No different outcome on the port.

## 8. Volumes

tools/gate/volumes.sh exited successfully. 39 bodies compared, 0 skipped, all as recorded. 164 s wall, 252.1 s CPU.

## Scope and hand-back

No loss of stored work or red repository test found on the restored head. Wrong part on the 500 mm³ tab is sufficient for Not clean. Reproduction, files and traces are above. Individual commands, local dates, elapsed seconds and results are in third/times and third/runs.tsv. All Cargo runs were offline release, four build and four test threads. Times are wall seconds from date.

No requested run outstanding. No dedicated Extend command to try. I did not exhaust gesture permutations, reproduce the exact repeated corner through the window, or prove any universal about untested files. By instruction I omitted the rest of the app including the three status modules, the other demos and both kernel and facade tests (empty vendor diff). I did not run the four ignored model measurements, or repeat interval benchmarks or unrelated historical checks from the earlier reads. The fresh-path setup error, the wait for the wrong wording, missed picks, private compile error and expected negative controls are identified above. A status check used zsh's reserved path variable and failed to find git and python3. I repeated it with a different variable.

At 17:51:55 PST both worktrees were clean, detached at e579e635 and a088e022. No commits. All my test commands exited, all my windows were closed by the remote quit command and checked with pgrep. The final process check found nothing of mine running. See third/finish.txt.
