# Review AL's fifth read of `refgone2` (Codex), 2026-12-12, Part A at `ee72fda7`: not clean on words; no lost work, no wrong number

The reviewer's final message, then its whole report, as they reached the architect at 19:45. The prompt: `review-al-refgone2-fifth-read-prompt.txt`. What followed: decision N-254.

---

**Not clean at `ee72fda7`.** No lost work, wrong measured number or changed geometry relative to `a088e022`. All four original findings pass their exact probes.

**1. Silent extension, older fault.** In `driven-0.solid`, move Sketch 2’s opening inward. Sketch 5 follows 65→100 mm without warning. Part 3 grows from 11700 to 18000 mm³.  
`driven.rs` reproduces this on both builds. Free-plane projections collect no end records.

**2. Silent Loft extension, older fault.** Move Loft 1 inward in `loft-start.solid`. Chamfer 1 grows from 42.5 to 100 mm, 78228.771→76450 mm³.  
The new suffix cell uses an invented record. The real Loft supplies no end face.

**3. Repeated sentences, regression.** Select the finish or sketch in `groups.solid`, `groups-c.solid`, `groups-sk.solid`. Two pairs of 45 mm edges repeat the count sentence.  
`partial.solid` repeats the gone-face sentence. All four trip `status.rs:51`.

**4. Stored text.** Spaces lose the subject. A bare `(owner removed)` doubles the mark. Both finishes reproduce this on constructed inputs.

**Rule-outs:** missing index 24 faults, not the changelog’s 21. Fold removed or count omitted 14 each plus model failures. Emptiness, opening, receipt, clause (c) and suffix each fail their assertion.

Repeated projections matched. Three alike, two plus one, opposite kinds and reopened folds passed. Pattern, Mirror and deeper Delete questions held.

**Passed:** engine 459 (6:32), model 92 (20:06), app 119 (4:16), volumes 39 (3:06). All 1268 files checked, 104 lines identical, 36 save sequences identical.

Skipped whole app/model, demos, Part B and exhaustive projection census. Worktree clean. All 174 windows closed.

[Full report](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/review-refgone2/report-5.md)
---

## The report (`report-5.md`)

Not clean — two groups repeat a sentence. Free-plane projections and a real Loft cut can grow silently. The changelog fault count differs.
Sat Dec 12 18:19:10 PST 2026
ee72fda712c9725a1ce3a67a319df08f41d855f1

## Original windows, 18:19:43–18:19:55 PST

Detached ee72fda7, clean. Part A only. All evidence below is in read5, including the copies of the read4 inputs. No clean build in the worktree. The release build finished without warnings. Private mutations and probe tests use a fresh archive review5-src with its own target. The build, tests and scripts have four jobs and four test threads and are offline.

windows5.py and words5.txt show sk-same, sk-gone and sk-three at 78177.876 mm³ (80000 less 580π). Each corresponding end sentence occurs once on open, on selection and in the panel. The length is the full 100 mm. outer and outer-c show 79195.28 and 79169.585. The row, panel and Edges each say the one 45 mm sentence and “The same is true of 1 more edge that reads the same” once. Both show “Picked: 2 edges, 90 mm in all” and “2 edges, 2 whose end face is gone”. Return keeps both. The fourth read's integration of the finish up to the circular wall is in outer-hand.py.

In empty.solid the uncut box is 128000. On open, in the selected status and failure panel, after entering Edges and after adding an 80 mm edge and pressing Take Away Lost, the subject is “the edge saved with no description (owner removed)”. self-off.solid asks “Delete Cut 1 together with Box 1?” and recovers the full bevel at 25070.957 (8000π less π times 20−1/3). All readings use complete remote window text.

The private read_self and read_empties model probes passed. The five app probes audit_projected_{same,gone,both} and audit_outer_{fillet,chamfer} passed using the exact meshes from these files (first5-run.txt, guards5.txt). All the coincident lines have projection index 8. The two real edges have IDs 8 and 13 and volumes 79195.284064 and 79169.585102.

## Changelog finding

Removing just the projected index in part_reference/solve.rs gives 24 faults in a_sketchs_lines_found_as_one_edge_say_each_sentence_once_in_every_place (without-index.txt). Six two- or three-line cells, sk-same and the added later-sketch cell each fail in three places. CHANGELOG.md still says 21. The comment in bindings/sketch.rs says 236 repeated projections, while the hand-back reports 128 + 54 = 182. I have no raw count from that run to settle the discrepancy.

## Loft check in progress

The Loft cell in finish_edges.rs constructs an UnheldEnd for an unattached Loft and a Fillet on a separate Box. The real read_loft5 generated a Loft of two rectangular sections as the cutter of the Box and measured the surviving edge. The Loft has twelve edges and none has a name. In the stored edge, the Loft end has no face. See loft5.txt and parts/loft-{start,moved}.solid. This agrees with exact/names.rs, where translating a Loft accepts only caps. The test can catch the old method but cannot by itself demonstrate the claimed product path.

## Rule-outs on the private archive

mutations5.py restores each source before the next run. Every requested mutation failed on content. No expiry counted.

* Without the sketch edge index there are 24 faults, as above.
* Removing the fold, then restoring the fold and omitting the number, each gives 14 app faults in two_edges_that_read_alike_are_said_once_with_how_many_more and fails words_alike_of_different_edges_are_said_once_with_how_many_more in the model. Only the first version trips the duplicate guard on selecting both finishes.
* a_pick_saved_with_no_description_is_said_so_on_open_on_selection_and_in_edges rejects three independent mutations. Describing before testing quotes the fallback text as though saved (order.txt). Removing the open fallback loses the subject (open.txt). Restoring raw slot text gives “Took away the lost edge, .” (receipt.txt).
* a_rims_end_made_by_a_row_itself_switched_off_holds_nothing rejects removal of clause (c) on the question naming Chamfer 1 (switch.txt).
* a_face_along_a_curve_still_in_its_sketch_is_never_said_gone_by_its_words fails with the old suffix check. The supplied Loft-side record says “along a curve no longer in its sketch” (suffix.txt).
* The previous whole-message comparison still fails both app tests at status.rs:51. Reverting the old article and old lost caller separately fails stored_words_of_unknown_form_are_quoted_whole_in_the_notice_and_in_edges and edges_says_a_lost_edge_on_a_row_named_the_edge_with_its_own_start.

## Product findings on side cases

**Repeated sentences, kind 2.** In groups.solid a 100 × 40 × 20 block has three r5 semicircular openings on each long edge. Finish the two outermost pieces at each side, then delete both outer openings at each side. The four edges become 45 mm each. Open, select Fillet 1, enter Edges. “The same is true of 1 more edge that reads the same” occurs twice in a single notice. The two groups on Line 1 and Line 3 have different first sentences. Edges correctly says 4 edges and 180 mm. The same happens on Chamfer 1 in groups-c.solid and on Sketch 3 in groups-sk.solid. The fold at the end of finish_edges.rs appends one identical sentence per group, with no distinction between them. This is a new repetition of the count sentence. fold5.rs gives 78390.568, 78339.170 and 78177.876, consistent with hand5.py. This uses ordinary generated names throughout.

**Free-plane references.** In free-0.solid Sketch 5 holds one 65 mm construction line on each of two chosen bodies. Move the openings inside in turn (free-1 and free-2). The evaluated lines become 100 mm one by one. The notice stays absent in the history, on open and when selected. In prepare_plane_projection the combined list has separate indices 4 and 23 in the last state, but that path never collects unheld ends. Appending instrumentation which asks what unheld_ends would give shows one, then two records, while actual query and built records stay zero (projection.txt). No key collision was needed. Geometry is right. The two blocks go from 79214.602 to 78429.204 mm³ and the independent extrusion of the sketch's circle remains 37.699. The tag source has the same omission. Checking the tag directly below.

## Side probes

guardsides.rs in the unmodified private app fails its own status.rs:51 assertion on selecting Fillet 1, Chamfer 1 and Sketch 3 in the three groups files above. The sentence it rejects is the count sentence. These are test-only assertions. The release app repeats the words and keeps working. Two groups on a single row are enough. With one group of two alike on a sketch (pair-sk.solid, 78963.274) the count and words are right. When the notch is off centre, 50 and 40 mm are each said once with no fold (pair-lopsided, 79195.284).

**Overlapping words, kind 2.** partial.solid has two 100 mm edges. The first loses an end face. The second has a gone end and one ending elsewhere. Select Chamfer 1. The gone-face sentence occurs twice in the notice, status and panel. This follows from comparing entire records' messages, one a pair of sentences, at finish_edges.rs:310. The app guard also rejects it (audit_fold_partial, guardsides.txt). Edges counts correctly, with one of each kind at 157078.407 mm³. The same warning survives a save and reopen. This part is deliberately constructed with repeated row names. It is not evidence that two different edges got one key.

For the three-alike test I used the public model rename operation to give three independent plate features the same name. Such documents open with an explicit warning about duplicate names. The interactive rename command refuses that name. The two-group finding above does not require this setup. varied.rs builds and saves the parts. See follow-retry.txt, sides-count.txt, windows/retry-*/first and the corresponding -again runs. The plates are joined at the back by a 4 × 4 bridge spanning each 20 mm gap, with the finish at the front. hand5.py works out each volume, allowing 500π per internal bore and 0.5 per mm of bevel.

* threealike has 3 × 100 mm. The one sentence plus “The same is true of 2 more edges that read the same” occurs once, 238919.204 mm³. audit_fold_three also passes.
* twoandone has 100, 100, 80. Two different sentences, one count of 1 more, 280 mm total, 222929.204 mm³.
* mixedpair has two 100 mm edges with one end elsewhere and one face gone. Two sentences, no folding, 157078.407 mm³. All three cases reopen the same way. These are distinct locations with the same description. The phrase “reads the same” is accurate for the printed words. It does not identify the additional location.

**Stored words, kind 3.** Text consisting of spaces still leaves no visible subject. Open blank-chamfer.solid, enter Edges, add the 80 mm edge and press Take Away Lost. The failure reads “Chamfer 1:      (owner removed) is gone.” The receipt reads “Took away the lost edge,      (owner removed).” mark-fillet.solid, with only “(owner removed)” saved, gives “(owner removed) (owner removed)” in the failure, the quoted subject and receipt. A single leading space (spmark-fillet.solid) avoids doubling but leaves the mark alone. Both finishes give the same result on all three inputs, 128000. The truly empty controls work. See text5.py. These are constructed descriptions. pick_words and finish_edges test is_empty, and PickName::saved_words only detects the suffix with its initial space.

**Projection identity.** The instrumented private key5.py captures all projected faces, ends and curves. On sk-three under one and two further blind cuts on its stock, I found one distinct list over 27 appearances of Sketch 3 in the draw and build probes. The 18 edges stay in the same order. The three lines refer to index 8. The end sentences occur once each. Each extra r2 pocket 5 deep subtracts 20π. The exact volumes are 78177.876, 78115.044 and 78052.213. Source programs are later5.rs and planekey.rs. I found no index collision. The separate free-plane omission is described above.

**Delete.** In sw-own-deep the switched-off Hole still counts as gone under another Hole. “Delete Cut 1 together with Box 1?” yields 25061.532. For a copied feature, the stored face belongs to the seed Hole, with an instance parent. A switched-off Pattern or Mirror leaves that seed live. The plan explicitly names Chamfer 1. With it removed or kept the volumes are 25047.918 or 24986.134, and one level deeper 25038.493 or 24976.709. Each is a conservative question and keeping the Chamfer succeeds. See deeper5.rs and switch5.txt. The first attempt mirrored the entire cylinder, so the expected edge was absent. The successful run reflects only the feature. The first window helper assumed the heading was Part 1 or Stock. The Loft and bars have other part numbers, so those probes initially stopped at selection and ran again with the actual heading.

Reverting the earlier Delete walk produces the expected 22 unnamed failures and 35 faults in total (oldwalk.txt). The earlier article rule-out gives 11. The first outer pair's Undo files match their inputs and Return, Redo and reopened resaves match byte for byte.

## Baseline

As required, main means the tag a088e022. The release changelog differs from this head. The branch leaves the v0.34.3 entry of its merged parent 5a53ebdb byte-identical and adds 113 lines under v0.34.4. The tag itself subsequently closed the entry on main. No difference under app, crates or vendor between that parent and tag. See bases5.txt. All existing .solid inputs are byte-identical to the tag. The tag has 1266 tracked parts, with old-before and old-after bringing the branch to 1268.

## Product impact and tag controls

The baseline here was built offline directly from a088e022 into a088-src. The tag build emitted one warning. I used its own release client. See tagwords.txt, follow-tag.txt and results5.py. Side runs with the initial heading assumption were repeated via follow5.py retry. Both builds opened the same source copies.

**Free plane, actual dependent geometry.** In driven-0.solid Part 3 is an extrusion of Sketch 5, 65 × 60 × 3. Equal ties its first line to one of the two external lines. Move Sketch 2's r5 opening from (20,−20) to (20,0), leaving the other body unchanged. In driven-1.solid Part 3 is now 100 × 60 × 3. Part 3 reads 11700 then 18000 mm³. Selecting Sketch 5 says only “Selected Sketch 5” on the head and the tag. Moving the second opening gives driven-2 with the second reference also at 100. No notice. The dimension follows the changed projection, with the correct volume for what was built. The problem is the silent extension. Each of the three files resaved byte-identically on both builds. Evidence in driven.rs, driven.txt, drive5.py, windows/{tag,head}-driven-*/first/{built,select}.txt. The mark of a single combined list in solve.rs is misleading for this case. Only project_sketch on a face calls unheld_ends. prepare_plane_projection in bindings/sketch.rs builds a list but then goes straight to use_projected_edges.

**Loft, actual feature.** In loft-start.solid open Edges on Chamfer 1. Then translate Loft 1 by +12 in Y as in loft-moved.solid. The 1 mm bevel follows 42.5 then 100 mm with no end notice. Both releases show 78228.771 and 76450 mm³. The initial notch removes 1750, the bevel 42.5/2 less 0.125/6 for the taper. The moved tool removes 3500 and the bevel 50. See hand5.py and windows/{retry,tag}-loft-*/first. Both builds have the unnamed end. There is no evidence of a newly wrong computed volume.

I supplied the supposed Loft side explicitly in a saved file too (loftmanual.rs, loft-stated.solid). Both releases say “Chamfer 1 uses its stored point because its old loft name does not identify a section” on open. The file changes on resave on both, as announced. file/names.rs in restore_cap_outlines discards the name when any stored end belongs to a Loft and lacks the section cap identity. Thus the test distinguishes the methods for an invented record, but the hand-back's claimed saved example and the changelog's implication of a correction for a real Loft are unsupported. I did not find a saved Loft pick that exhibits the asserted transition.

**Step back from a088e022.** The two-group count sentence is new. In partial.solid the tag says two different sentences on selection and a single end sentence in Edges, missing the other kind there. The head corrects the count but says three sentences, one repeated. The tag also shows the blank and doubled mark on the constructed inputs. These are older limitations. The tag's ordinary empty input loses the subject, fixed on the head. The tag duplicates the overlapping sketch notice on sk-three and the row notice on trikind, both fixed here. The tag says each of the original sk-same and sk-gone sentences once, as does this head.

## Tracked parts

18:34:35–18:44:34 tag, 18:44:34–18:56:11 head. The separate archives of a088e022 and ee72fda7 opened all 1266 and 1268 respectively. No change in any existing file's recorded row failures, end notices or volume to six decimals. The same ten files have notices. The head check looks for repeated sentences within a row before putting the text in a set. No duplicates reported. Both archives had 44 files with approximate bodies. No timeouts or open/build errors in the probe. The usual refusal of an oversized fillet and warnings about missing face names were printed on both runs. The two additional fixtures give 102803.379721 and 128000 and the latter's intended failure. See corpus5.py, corpus5.sh, corpus-{tag,head}.tsv and deltas-summary.txt.

## Saves, Delete controls and release notes

18:56:11–19:02:51 PST. All 36 earlier sequences' after, Undo, Redo and reopened resave files match the earlier runs byte for byte. All their sequence volumes match (cross3.txt). saves.txt additionally covers outer and outer-c. All 38 have after = Redo = reopened resave and Undo = original. Remote launches and quits across this read total 174 with no unconfirmed exit (quit-check.txt).

The window controls in record5.txt and rollback.txt ran through 19:03:36. Cut 1 deleted alone or suppressed, Cut 2 with Box 2 recovers 25070.957. Stock names Chamfer 1 and both answers leave 25080.096. Rolled back, the question still names Chamfer 1 and rolling forward gives 25080.096 after either answer. clear-miss gives 25132.741 versus 25070.957. Deleting Cut 1 and Cut 2 with the third divider left still omits the Chamfer and gives 25080.096. The new plan wording and listed limits agree with these runs.

The feature examples, the one model caller for text, the original fold of two 45 mm edges and the exact-empty example check out in the release windows. The general promise about sketch lines needs the free-plane qualification. The fold stops being unique for two groups or partial overlap as shown above. Historical “before” examples were also replayed with the relevant mutations, the tag and the previous read's evidence. The first three-pick overlap still trips the status guard when the old whole-message comparison is restored. The selection is now checked too. The new sketch table actually runs 9 generated plus sk-same and the later-sketch case. The generated 90 and 22 counts, refusal of the first article and raw slot caller, and the counts for removing the fold and number are consistent. The draft's 21 and the Loft example are the qualifications recorded above.

## Head suites

19:03:36–19:10:59 PST. Rebuilt and ran the tag's refgone table. The 104 lines match the previous read. The whole head engine passed 459, zero failed or ignored, 19:10:59–19:17:31. The remaining selections are in run.sh. All wall times are from date.

19:17:31–19:37:37 PST. The 13 model binaries passed 92 tests in total, zero failed or ignored. delete_designer_parts, delete_only_states, delete_references, delete_table, delete_with_dependents, finish_edges, legacy_hole_open, named_files, opening_quietly, opens_as_main, refgone, silent_ends, sketch_file_roundtrip. The new 90-cell table has 12 overcalls, the older 106-cell check its same 8 overcalls and 2 misses. 379 product files resave to their own bytes and 889 old files pass against the older record. cmp of tag-cells.txt and head-cells.txt is identical across all 104 lines, including the 96 expected cells and the diagnostic lines.

19:37:37–19:41:53 PST. 119 app tests passed, zero failed or ignored. Filters were edge_edit::, patterns::, tests::seam, delete_question and refresh::tests::health_table::notices. The pattern spacing refusal prints three caught panics and passes. The four private probe failures in guardsides.txt are outside that suite. 19:41:53–19:44:59 the volume gate compared 39, skipped none, all as recorded. Timings computed from run.txt are 6:32 engine, 20:06 model, 4:16 app and 3:06 gate.

## Verdict and boundaries

Not clean. No lost work, wrong measured number or changed geometry relative to a088e022 found. The free-plane and Loft cases are silent extensions on both builds. The new fold introduces repeated sentences on ordinary groups and incompletely folds the deliberately ambiguous partial case. The old whitespace and bare-mark inputs still lose the subject or double the mark. The original four findings are closed on their exact probes, with the stated qualification about what the Loft cell proves. Every requested mutation fails on content. The head's changelog has the wrong count in A1.

I ran all requested Part A selections. I did not run either whole app or model crate, demos or Part B. I did not rerun the engineer's full projection census. My direct observations cover the repeated subtree and the two-source construction above, not a proof for every possible recipe. Three alike and the partial overlap used model-created duplicate names, not an interactive rename. The free-plane and Loft geometry edits used model commands with the saved states inspected in release windows. I checked full remote strings and did not do a separate clipping audit. No migration from an actual old writer producing a whitespace-only pick or bare marker was found or established. No changes were made to the worktree. All mutated private source files compare equal to the head again. 174 of 174 private PIDs confirmed gone. Nothing left running.
Sat Dec 12 19:45:25 PST 2026
ee72fda712c9725a1ce3a67a319df08f41d855f1
