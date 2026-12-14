# Review AL's eleventh read: `refsay1` at `8a24ac29` (Codex), 2026-12-13, 20:27 to 21:23: clean by N-101

The reviewer's report-11.md, word for word. Its prompt: `review-al-refsay1-prompt.txt`. It
worked in `.worktrees/audit` (its session's own folder, the branch's worktree at the same
head) and left it and `.worktrees/refgone2` clean. What followed: decision N-316 and
`refsay1-closing-round-message.md`.

---

Clean by N-101

I found no lost work, wrong part, wrong number or red test on the unmodified branch. This verdict covers the builds and edits below. The split warning still misses a real route. There is also an inherited Hole instruction that steers the designer to replace both distances with a fixed centre. I treat the explicit face replacement as an edit, with a misleading instruction, because the result is the documented Use Pick action and Undo restores the original references. It matters if the designer meant to keep those ties. Findings and steps below.

20:27:34 PST. Detached at 8a24ac299ed9c93c34ad017c3e0ee396e88cb0d9, clean. This read uses the main merged into refsay1, 3cf1beb3, and the pre-repair inventory at b4802438. The later main is out of scope. Evidence in read11. Four threads, one heavy run at a time, offline. Read N-294, stage 1 inventory and both hand-backs and the stage 2 brief.

## Recorded figures

compare.py strips only the notice column in refgone, and the result text and classification columns in refsay. It compares the remaining text byte for byte. No refsay table exists on the main parent. Against stage 1 the 49 cells and both external controls keep 399 decimal numbers and two additional integer hand volumes, 401 figures. Line 20 changes the Hole loss wording. Lines 38, 43, 45 and 50 add the two sketch split reports, free-plane longer and driven-0. The summary changes from 36/7/6 to 39/4/6 (said, silent with a move, silent without a move). No change to tools/gate/volumes.txt.

All 96 refgone lines keep the same figures and failures. Lines 2, 4, 8, 9 and 12 of link add only Sketch 2 and 3 reporting their prior ends gone on Arc 1 and Arc 2, 83.189 and 35.467 mm. Old notices retained. See lines.txt.

## Builds and matcher

20:27:40–20:31:10 PST release and requested test binaries compiled before execution. tools/gate/volumes.sh 20:31:10–20:33:07, 39 bodies all as recorded, zero skipped. The corpus probe and compilation occupied 20:33:08–20:59:13. Same 1,271 tracked parts at the two revisions. No open failures, build errors or lost results. No volume or row failure differed.

I adapted read7/corpus-head-ran.rs in separate archives with private targets. trace.rs wraps find_with to record the file, stored faces and ends, other picks, candidates of the pair and their distances, and answer including the chosen index. The corpus probe's original final printer counts the added trace lines as files. Use corpus_compare.py for the separated counts. All 38,254 calls on the main parent, 1,047 distinct input/answer records across 271 files, were reproduced on the branch. Of 39,332 branch calls, 1,078 extra calls include four new records returning Gone on plates (see corpus-diff.txt). These come from the additional read for the notice. Nothing on the common inputs chose differently. The code keeps the candidate checks, distance sort and tie tolerance, returning the same index and also the pool from which it chose. find_pieces still withholds a pool for a successful match.

Seven files have notice differences. Three link files add sketch notices, four bracket files differ only by Mirror wording. Files with notices go from 10 to 12. Corpus checks are scoped to the files and queries reached. No later main changes were compared.

## Window replay

20:59:32–21:00:23. On private copies of driven-0, Edit Sketch 2, drag the centre from (20, −20) to (20, 0), Finish. Part 3 goes from 65 × 60 × 3 to 100 × 60 × 3, 11700 to 18000 mm³. Frozen v0.34.4 says nothing. The branch prints “Sketch 5 (ends elsewhere)” and gives the new 100 mm sentence and door on selection and after Finish. Saved bytes match across builds.

On the branch, Edit Sketch 5, click its bottom projected line beyond the rectangle, Replace Reference, click that projected edge, Finish. The status says “Reference updated to Extrude 1 edge (Line 1 / end)”. The row is plain and Part 3 stays 18000. Undo restores the notice and original save bytes, Redo restores the updated bytes. Both reopened. Qualification to “the same edge” in the door — the bottom edge (start / Line 1) and top edge project on top of each other. The click selected top. It is identified in the receipt, but this is a different saved name from the bottom one. Evidence in checks/head-driven.txt, checks/tag-driven.txt and driven-back-1/2.

The private test made real files from the 49 builders and checked they reopen. On both programs, split whole on a face and on a free plane gives 55 × 12 × 3 = 1980, and free-plane longer 100 × 12 × 3 = 3600. Only the head announces them. Both programs keep quiet on the four Loft changes. Both finishes show 100 mm in Edges and both sketches build 3600. The exact table checks the change in removal, 9.657 to 21.460 and 22.500 to 50.000 mm³, and sketch extrusions 1620 to 3600. These remain documented silences under N-294.

## Faults restored in review11-src

The table failed on its recorded contents in every_kind_of_edge_reference_by_every_change_of_its_edge_says_what_the_table_records. Ignoring the free-plane ends lost lines 43, 45 and 50 (longer, whole split, driven-0). Clearing the nearest-piece flag lost lines 38 and 45 (face and plane). Each also changed the summary. Reinstating “missing from the part” changed only Hole gone, line 20. Reinstating numbered Mirror labels failed finish::a_surface_names_the_copies_it_lies_in_and_leaves_the_original_plain and lasting_faces::a_second_copy_of_the_mirrored_ear_keeps_both_repeat_names_through_a_resize. Commands and diffs in undo.py, reverse.txt and the individual diff files.

## Both doors on the split

21:04:00–21:04:23. From before-FaceSketch-SplitWhole, Edit Sketch 2, drag (707,490) to (707,603) giving centre (10,−20), Finish. The r5 cut removes [5,15] from [−50,50]. Extrude 3 goes from 3600 to 1980. “Sketch 3 (edge split)” is an accurate caption, distinguishable from failure and from an end moving. Its sentence correctly gives 55 mm. On selection the bar shows the full instruction. Edit Sketch 3, click the centreline at (500,614), Replace Reference, click (510,614) or (830,614), Finish. Both clear the row. Extrude 3 is respectively 55 × 12 × 3 = 1980 and 35 × 12 × 3 = 1260 mm³. The receipt names the right face pair but does not distinguish the pieces. The drawn choice, saved ends and dimensions do. Undo restores the pre-choice file byte for byte, Redo and reopened saves reproduce the chosen file, both sides. Evidence fs2, face-510, face-830, face-back-*.

Readability at 1320 × 900 is a separate matter. In fs2/first/08pic.png the Properties text ends visibly at “the line follows the” even though its accessible label carries the whole sentence. During editing it is similarly cut off. This measure distinguishes the full labels below from readable pixels.

Disabling the preview's Mirror flag gave 9 failures of 68 patterns tests, matching the separate Mirror preview repair. All nine are assertions on application state, including the tag in the built recipe. Names and exact assertion output in preview0.txt. Plane, split, Hole, two Mirror label checks and preview took 26, 23, 27, 6, 3 and 270 s respectively with builds, 21:00:36–21:06:31 PST. The first preparatory attempt stopped on a non-unique source anchor before changing any file. I narrowed it to the free-plane block. All five mutated files were restored in the private archive and compared equal to the worktree.

## Findings and limits

1. A split followed by elimination still moves a number in silence. This limits the new warning and the changelog's claim about a whole edge. From read6/parts/pp-true-1.solid, change Extrude 2 X to 20. The new row correctly says edge split, 75 mm. Edit Sketch 3, pick the other 15 mm piece (908,614), Dimension, Escape, Finish Sketch. Adding that reference dimension clears the split notice on the first line without replacing it. Set Extrude 2 X to −40. The bar says only “Position X -40 mm”. Extrude 3 changes from 75 × 12 × 3 = 2700 to 15 × 12 × 3 = 540 mm³. Undo and Redo confirm both numbers. The tag writes identical before and after files. The same omission occurs for free-plane pp-false-3 and face pp-true-3, both 1260. Picking the already projected centreline itself and dimensioning that instead leaves the warning in place. See realfar.py, samefar.py and checks/far-head.txt.
   
   The whole reference now resolves to the only piece its sibling leaves available. In edge_match.rs the single free candidate returns Found with an empty list. Only the later distance sort returns Found with several candidates, which find_nearest uses as the split flag. The choice agrees with the rule and the tag. It would be misleading to call this the nearer piece. A split resolved by the other reference needs different words. The scope gap belongs to this warning, not to geometry.

2. Conflicting repair instructions on the Hole, inherited. Open parts/HoleEdges-Gone.solid, Front, select Hole 1. “Pick two edges again” is immediately followed by “Press Use Pick, then click the new flat face”. Use Pick and a click on that same top face at (610,444) accept no edges. The receipt says the centre was kept. The panel changes to X and Y. Saving and reopening confirms only the face remains, both the bad 12 mm and still valid 20 mm ties have been replaced. The centre (−30,−8,20) and volume 79214.602 − 80π = 78963.274 are right. Undo restores both references and Redo restores the new placement. All four saves agree with v0.34.4. Use Pick is the documented face replacement command. I count the defect as directions to a different edit, with a real risk to intent if the designer saves that edit. To actually restore both distances, Use X and Y, From two edges, (466,610) then (350,420) saves both 12 and 20 at that centre. See holewatch/first/02pic.png under windows, head-gone, tag-gone, gone-back, hole-right and validation.txt.

3. Twenty Properties panels repeat repair instructions. Select the failed Fillet, Chamfer, Hole or Circular Pattern in each of Shorter, SplitWhole, SplitPiece, Merged or Gone. “Press Use Pick…” appears under Name and again in the failure label. On the finishes “Shift-click…” repeats too. All four Gone controls reproduce on v0.34.4. The actual failure reason is present only once. Layout clipping described above can hide some of the second copy.

4. A mixed free-plane sketch gives the correct two lengths but only the keep-same-edge instruction. In mixed.solid the front line grows to 100 and the rear splits to 55. Select Sketch 3. Its “ends elsewhere” caption takes precedence and it says “click the same edge” after the split sentence. The whole rear edge no longer exists. The instruction to choose a piece appears only when the other warning clears. See app/src/patterns.rs, unheld_notice, and checks/mx2.txt. The projection ambiguity on driven-0 is a separate qualification to the same-edge advice above.

## All 49 through the window

Private inspect11.rs used the real builders before and after each edit, then saved and reopened actual documents. The seven earlier head replays plus 42 further windows (21:05:09–21:05:54) cover the 49 edited states. For the 39 speaking rows, all 39 captions matched, each recorded reason occurred once on selection in both the bar and panel, and each full panel notice including its remedy appeared once in the bar. No repeated bar sentences. Ten silent as expected. The duplicated directions are in separate panel labels, counted across each whole panel. At open 31 give the specific reason and 8 give a summary, e.g. “Sketch 3 failed. 1 feature waits for it”. Selecting the sketch gives the reason, selecting Extrude 3 gives the dependency and reason. The opening summary does not purport to give a partial diagnosis. Evidence in matrix-report.txt, validate.py, validation.txt, checks/matrix-* and windows/matrix-*. I read the complete widget strings in each window, not all 49 rendered layouts.

## Additional windows and saves

- Free-plane mixed.solid. Replace the lower line at (570,590) with (580,590) and only “edge split” remains. Replacing the rear instead, (570,389) with (880,389), leaves only the longer warning. Only the lower controls the rectangle, 3600 throughout. On the single free-plane split the right click gives 1260 as on the face.
- PlaneSketch-Gone and FaceSketch-Gone both say “is gone” on selection, with the extrusion waiting. Edit the free-plane sketch, Replace Reference at (810,615) with (830,615). Line 5 replaces Line 1 and 45 × 12 × 3 = 1620 returns.
- linear-start and mirror-start. Edit Sketch 2, move the circle from (0,−20) to (0,0). The sketch warning names 100 mm in each. Three copies total 4860 to 10800 and two total 3240 to 7200. Front and click (510,490) after reopen. “Selected the end of Extrude 3, copy 3 of Linear Pattern 1” and “Selected the start of Extrude 3, the copy of Mirror 1”.
- In both mixed choices, the gone repair and both repeats, Undo and Redo put the right warnings and dimensions back. Both states in each of five cases reopened with matching sketch notices and byte-identical resaves. The repeat Undo files differ from their pre-drag saves only in Sketch 2 next_ids [2,2,1] becoming [3,2,3]. The allocator does not reuse issued IDs. See side.py, side-results.txt, validation.txt and windows/{mx2,mx3,gn2,lin2,mir2}*. No sketch geometry or pick difference there.

## Recorded words and release notes

- validate.py verifies all 10 changed Mirror literals across six source files by an exact single substitution per line. Measurement, patterns, the two health sources, lasting_faces and refgone have 2, 2, 2, 1, 1 and 2 respectively. “Six” describes files. An engine control still exercises an untyped string label and therefore the generic copy number. The typed case checks the nested pattern keeps its number and Mirror loses its number. The product supplies the kind. The actual face labels after reopen confirm it. No file format or vendor change.
- Only the ten added free-plane sentences on the five link rows change the refgone recording. The H1 assertion adds Sketch 2 and 3, keeps Sketch 4 at 39.931 mm, and checks replacing that one leaves the others and 58163.4913. The extra split:false values initialize the new field. There is no geometry allowance in these changes.
- The v0.34.5 free-plane example and exact numbers reproduce, with the coincident-pick qualification. The 55 mm example and instruction reproduce on either support. The general split claim needs the elimination exception in finding 1. The changed Hole error string is exact but the appended advice conflicts. Mirror and pattern wording match. No recorded length or volume moved.
- The four Loft silences and numbers reproduce. My original loft-start and loft-moved give Chamfer 1 at 78228.771 and 76450, Edges 42.5 and 100, both plain (loft1/2). The six deliberately quiet table cases compare driven quantities. For both kinds of lengthening, one bore at (−30,−8), three at x −30,−22,−14 and y −8, and the circular copy's combined bounds (−50,−20,0) to (50,20,60) stay fixed. The circular volume itself changes with the seed. The table guards that box to three decimals, not every possible motion inside it.
- The three stage 3 symptoms are present. Front, Fillet-SplitPiece, Edges, (737,610), (901,610) gives “has changed its ends”, then “Added” twice, 2 then 3 edges with 1 lost, both “Extrude 1 edge (Line 1 / end)”. Escape. See fil2.
- Against the scoped main parent the older entries have exactly three substitutions. The two free-plane cross-references correctly identify the unheld-end fix and the third correctly identifies the one Mirror copy. This comparison does not count the architect's subsequent edits on main.

## Tests on 8a24ac29

All requested runs green. Elapsed seconds from date, PST. Release app and client 160 s, then test builds with --no-run 3, 23, 24 s. Volumes 39/39 in 117 s. Instrumented main and branch corpus passes 651 and 628 s excluding builds, 1 test each. Three private fixture and side-case builders passed in 4 s after compilation.

- 21:07:34–21:14:10, 396 s, 48 model tests. finish_edges 4, lasting_faces 11, refgone 32, refsay 1. refsay.out matches the file byte for byte. refgone.out contains the 96 recorded lines byte for byte followed by 8 diagnostic lines. Comparing the whole file to just the recording gives EOF, as expected from the writer at refgone.rs:485. The extra eight match read7/head-cells.txt's tail, including six already known losses.
- 21:14:10–21:19:26, 316 s, all 459 engine tests.
- 21:19:26–21:22:15, 169 s, 81 app tests. One health test with six named cells and 66 order cases, 10 promises tests, 68 patterns controls for the preview reversal and two measurement controls. Zero failed or ignored in the requested runs. All 24 promise tables printed. 10282 states, 8160 made including 524 by two clicks, 2122 unmade, 113652 actions, zero faults. Counts unchanged from read 10.

I also removed the two-click setup in the private archive, reusing read10/route.diff's edit. 21:22:43–21:23:21, 38 s including build. All 24 tables finished with 7636 states made, zero by two clicks, 96780 actions and no ordinary action fault. The pins caught the missing 524 states, with 10 count discrepancies across seven failing tests (one/two, added then removed, six losses, four three-pick groups). Three passed. Restored and compared promises.rs.

## Scope and close

Did not run the whole app or model, demos, all older health modules, or a later main integration. No requested probe omitted. I did not mutate the deferred Loft behaviour or invent a change to the deliberately quiet six. I checked those by their live cells and the recorded hand figures. No claim that every possible file, sub-display precision motion or projection ambiguity is covered. The panel comparison used remote labels at every cell and spot checks of rendered text.

21:23:26 PST. Detached at 8a24ac29, git status --short empty. No branch source edits, no commit. All 111 hidden processes quit via remote, 111 confirmed gone, zero matching live PIDs. All foreground commands finished. Evidence and scripts are in read11 beside this report.
