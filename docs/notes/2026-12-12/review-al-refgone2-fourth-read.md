# Review AL (Codex, `gpt-6.3-astra`), fourth read of `refgone2`, 2026-12-12: not clean

The reviewer's final message, word for word, as its run ended at 13:44, and below it its
whole report (`report-4.md`). Started at 12:13 on
`review-al-refgone2-fourth-read-prompt.txt`; head read `b5dba7fc`. Its evidence is in the
session folder `codex/review-refgone2/read4/` (not kept here: 218 windows' dumps).
What followed: decision N-238.

---

**Not clean at `b5dba7fc`.** No lost work, wrong measured number or new wrong geometry. Two presentation regressions from `main`.

**New, outside this round — split picks.** In `d-edit.solid`, click only the lower piece. Both round, giving 36105.889 instead of 36132.843.  
`dall.py` and `history.sh` trace this to `8d18ccc2`, after v0.34.2. “Stays as saved” is false. Click the lit upper piece away to keep lower alone.

**Kind 2 — repeated notices.** Select Sketch 3 in `sk-same.solid` or `sk-gone.solid`. One 100 mm edge is described twice or three times.  
`guardproj.rs` fails three assertions. `outer.solid` and `outer-c.solid` also repeat identical descriptions for distinct 45 mm edges. `guardouter.rs` fails twice.

**Kind 3 — empty stored text.** Open constructed `empty.solid`, Chamfer 1, Edges. It quotes only “ (owner removed)” at 128000 mm³.  
`read_empties` exposes the missed caller path. No tracked file has an empty description.

**Coverage gaps.** Kind 1's clause (c) survives all three rim tests. `self-off.solid`, `read_self`, catches it at 25070.957.  
Kind 3's old suffix check survives all 30 `refgone` tests.

**Rule-outs:** old walk 22 unnamed failures, (b) 3 faults, (c) zero, (d) 35. String comparison 2 failures, article 11 faults, raw caller 1 failure.

All 38 exclusions justified. Twelve overcalls, three checked in windows, truthful.

Passed engine 459 (5:54), model 80 (16:58), app 116 (3:16), volumes 39 (1:25). All 1,268 files opened, no new notice. All 36 prior saves matched.

Skipped whole model/app and demos as instructed. Worktree clean, 218 windows closed.

[Full report and evidence](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/review-refgone2/report-4.md)

---

Not clean — sketch notices and notices for equal-length pieces repeat on this head, a step back from main. Empty stored text is misquoted. Clause (c) and the old suffix test survive removal or reversion. Separately a split pick rounds an unclicked piece on main and here. No lost work or wrong measured number found.
Sat Dec 12 12:14:10 PST 2026
b5dba7fc9931d7b8844ec612263bafa56a14f798

## Setup and first windows

Detached b5dba7fc, empty status. The comparison main was a57f4b23 when I began. It advanced to 03791f94 while I was reading. I keep the branch fixed and distinguish the merged parent ec856b74 and live main below. Release builds are offline with four jobs and four test threads. All new evidence is under read4 unless indicated otherwise. The release app and client built in the worktree. The mutations run only under review4-src, a separate archive with its own target. The app build warned that row_notes is unused.

In stock4.py the original stock part asks “Delete Cut 1 and what is built on it: Chamfer 1? Box 1 goes with them”. In stock2, nested, deep-skip, array-skip and mirror-skip it is the corresponding Cut 2 and Box 2. Delete 3 removes the bevel as announced. Only leaves Chamfer 1 failed, with its changed ends reported, at the same 25080.096 mm³ (8000π less one notch). In nested-off the question is “Delete Cut 2 together with Box 2?” and Delete 2 restores the full bevel, 25070.957. In clear-miss the enabled tool clears the part. Delete 3 explicitly removes Chamfer 1 at 25132.741 and only restores the full bevel at 25070.957. See stock-summary.txt, checks/, windows/ and hand.py.

Rollback on pair still names Chamfer 1 with the bar before Cut 2. Both answers show 25132.741 before Roll Forward and 25080.096 afterwards. Only the answer keeping Chamfer 1 reports its failure. Cancel leaves the part alone. See rollback.py and checks/roll-*.txt.

## Delete exclusions

I checked all 38 for the table's stated geometry. 32 require the divider to be stock of its notch Cut at depth one. In read_exclusions I changed the actual input order for the kept A and B separately on all four tool designs. Before applying any of the four suppression choices, these eight reversals have volumes of 163.355 (Cut and Mirror), 162.569 (Hole) and 379.355 (Pattern). They are tool less stock. The solid with the bevel's two named ends cannot be made. A deeper construction with another parent is already covered at depth two. For each of the other six I tried set_suppressed on the actual Box. Both the change and the flag were false, as predicted by is_modifier and repeatable. No hard cell hidden in these exclusions. See exclusions.py, exclusions.rs and exclusions.txt.

Restoring the old walk in a private copy (rules.py, walk-old.txt) gives 22 unnamed failures. Six are the Hole's Box. Eight are stock of a suppressed parent at depth two and eight stock of a suppressed grandparent at depth one. There are also 12 different questions on the overcalls. 34 question mismatches plus the collective unnamed-row assertion make 35 faults. Clause (b) alone removed fails a_rim_whose_other_divider_no_longer_makes_a_face_is_whole_after_the_answer on “deleted alone” (3 faults). Clause (c) alone removed passes all three rim tests, including all 90 cells. See walk-c.diff.

### Finding 1, Delete coverage

In self-off.solid a 6 mm blind Hole centred 19 mm from the axis actually cuts through the outside rim. The two stored end faces are its wall and the Box's right face. Switch off the Hole, then delete Cut 1. The window asks “Delete Cut 1 together with Box 1?” and gives 25070.957. With just the row's own switch ignored, the plan instead offers to delete Chamfer 1 too. My read_self fails on this content (self.rs, self.txt, self-mutant.txt). The three branch rim tests all pass that mutation. A Hole in the table drills above the cylinder into its tool, so the Box still owns the end. The suppressed pattern and mirror cases deliberately name the Chamfer anyway. This is missing protection for (c), with the correct product result on the head.

Without clause (d) two tests fail. “Cut 1 switched off” in the earlier pair gives three faults. The new table gives 32 wrong questions, eight with parent suppressed at depth one, eight with parent suppressed at depth two and 16 with grandparent suppressed at depth two, all entering as a tool. table.txt lists the totals. Earlier (b) is also held outside the 90.

### Twelve conservative questions

Off = Divider for both copied shapes, at each of three depth/place pairs and each deletion. I made three of these from the actual builder. The window read as follows.

* over-a, Pattern at depth one. “Delete Cut 2 and what is built on it: Chamfer 1? Box 2 and Linear Pattern 2 go with them”
* over-b, Mirror under Union at depth two. “Delete Cut 1 and what is built on it: Chamfer 1? Box 2, Union 1, Box 1 and Mirror 1 go with them”
* over-c, Pattern under Cut at depth two. “Delete Cut 2 and what is built on it: Chamfer 1? Box 1, Linear Pattern 1, Cut 1 and Box 2 go with them”

The Chamfer is downstream of the selected Cut and picked on the divided rim. The question promises which rows will go with that answer. It never claims the Chamfer must fail if kept. Those are overcalls, with no false sentence in the question. Delete 4, 6 and 6 respectively leave 25024.741 (8000π less the 108 pocket). Only gives the whole 125.664 mm bevel at 24962.957, less π(20 − 1/3). The Chamfer is already failed at 24972.096 before either answer and recovers on only. Both paths end with no failed row. See over.py and over.txt.

## Merged edge records

words.txt counts each sentence in the open status, the selected row's panel and the Edges status, using the remote text before visual clipping. trikind-start shows 3 edges, 80 mm with no unheld warning (25 + 30 + 25, 78412.03). In trikind and trireverse all three places give both sentences exactly once. Each has one 100 mm edge ending elsewhere. The volumes are 78407.743 and 78379.204. held and opposite give 200 mm, 78329.204 and 78386.283 respectively with one warning edge and two of opposite kinds. In tricap the status counts the Fillet once, says Union 1 and 2, and counts the remaining notice. Return writes one, one, two, two and one names respectively. Reopening clears the Fillet or Chamfer notice.

four.rs and four.py extend this to four front picks and to three on each of two opposite edges, for both finishes. The former gives the same one-edge pair of figures. The latter gives 76815.487 and 76758.407, or 80000 less two through bores of 500π each and two 100 mm finishes at 1−π/4 or 0.5 per mm. All occurrences were one. After saving one kept name I moved the circle back across the edge in split.rs and reopened the results in split.py. All four files, both finishes, say “has split” and “1 edge, 1 lost” at 79214.602. Undo and Redo restored each version. The first six-pick attempt accidentally made the two interior bores tangent. The build refused to verify the edge and my volume assertion failed. I retained tangent-* and separated the bores on the repeat.

I searched for unheld in the app, model and engine (unheld.txt) and traced both consumers. patterns.rs filters the row's own records and calls Document::unheld_words for its message and precedence. edge_edit.rs calls the same function for the count and status. The mesh records have an index scoped to the owner, the sketch solver has no index and leaves those records separate. No caller still drops repeated end sentences by comparing text. There is a suffix comparison in commands/repair.rs:93 deciding whether to append repair instructions. Inside the model, finish_edges.rs:247 still deduplicates adjacent face labels as strings, after merging face identities. This is distinct from dropping entire sentences.

In strings.diff I left the counts alone and replaced only the resulting text with whole-message deduplication over the original records. Both an_edge_found_from_several_picks_says_each_end_once_by_every_count_kind_order_and_row and the_reviewers_held_opposite_and_tricap_say_each_end_once fail at status.rs:51 on the repeated Circle 2 sentence while building the one-edge Fillet. The first three-pick cell is the first such overlap in table order. The branch test reopens serialized JSON in memory. The window runs separately saved and reopened files on disk.

## Stored text and caller

### Finding 2, stored text

empty.solid starts from old-after.solid with just the pick description emptied via the model (names.rs read_empties). It saves, opens and resaves. Open Chamfer 1, Edges. At 128000 mm³ it says ‘The edge saved as " (owner removed)" is gone’. On open the failure reads ‘Chamfer 1:  (owner removed) is gone.’ This loses the subject. It contradicts the promised ‘The edge saved with no description (owner removed)’. The same raw pick passed to lost_words gives the promised text. Document::finish_edges at line 191 calls describe_pick first, appending the owner mark before edge_subject tests for emptiness. The hand-made case in refgone.rs bypasses that step. See names.txt, windows/empty/first/edges.txt and the frame. This is a real product path on constructed data. I found no historical writer producing empty descriptions and no such tracked file.

Both actual fixtures match the previous copies byte for byte. old-before shows one edge, no notice at 102803.380. old-after correctly leaves the block at 128000. Its failure names “the edge between the top of Box 1 and the wall of Hole 1 (owner removed) is gone” and asks for replacement. The Edges status quotes the whole name and mark once, followed by “is gone” and the lost-pick instruction. See the remote UI dumps directly for quoted text. The early check helper’s simple regex skips statuses with internal quotes.

names.rs scanned 1268 documents, 3729 stored picks, 176 between two different makers and 1093 finish picks. The only fallback was old-after. No embedded quote, empty description, doubled mark or wrong subject in those files. As a stress control, quotation.solid displays ‘The edge saved as "edge at "Head" / wall (owner removed)" is gone’. It preserves the inner quotes literally, which is awkward. suffix.solid has an existing mark and still shows it just once.

The private article removal gives 11 content faults in stored_words_of_unknown_form_are_quoted_whole_in_the_notice_and_in_edges. The caller removal fails edges_says_a_lost_edge_on_a_row_named_the_edge_with_its_own_start on ‘1 lost. the edge edge …’. See subject-run.txt. The caller gap from the last read is closed.

The missing-curve wording is now decided from face.curve and the sketch's curve_name in document.rs:716–732. Removing that wording fails four of five focused tests, including ag5_two_circles_one_deleted and the_records_of_picks_found_as_one_edge_are_one_record_said_once. Restoring the former suffix test alone passes the same five. They hold the common output. They do not distinguish the method. See curve.diff, curve.txt and absent.txt.

## By-hand finding 1, separate from this round

A different fault, resolution of a previously lost split pick by a sibling pick (N-135). No work lost, a wrong extra round relative to the user's selection, correct numbers for what was built. The new end-merging code is not needed. The behavior is already on the supplied main binary. It is a step back from the supplied v0.34.2.

dall.py made the Cut in each real window from a fresh copy of d-edit.solid. Roll Back before Hole 1, Front, Sketch on Face, rectangle (50,15) to (70,20), Extrude Cut, Through All, Roll Forward. The Fillet has split. In Edges, Take Away Lost refuses to empty the Fillet. Click only the lower piece. Main and head immediately show “Picked: 2 edges, 29 mm in all” (15 + 14), and the Take Away Lost button goes away. Return saves the former whole-edge pick, now with the upper piece’s two ends, beside the lower pick. The reclassification is unannounced, the count is explicit. “It stays as saved until Take Away Lost takes it out” is false. Skipping the refusal gives the same result. Starting with the upper piece does the converse. Click lower, then click the lit upper away to keep lower alone. At the tag a click on lower gives one lit edge 15 mm with the old one still lost. Return leaves the failed row and explicitly reports that. After adding lower, Take Away Lost works there and leaves lower alone. Undo and Redo restore both saves exactly. The first mapping click was outside the edge and cancelled Edges. I corrected it from the private remote frame.

dresults.py works out the two different sets of numbers in the session notes. Start at 60 × 32 × 20 less three 5 mm bores through 20 and a 10 × 5 × 20 notch. The r3 spandrel area A is 9(1−π/4), its first moment inward M is 27(1/2−π/4+1/3). The lower piece removes 15A = 28.971248, upper 14A−M/15 = 26.953548 under the 1 in 15 slope. Fillet 1 alone shows 36165.978 or 36192.932. Chamfer 1 takes a further 60.088889. Part 1 shows 36105.889 for both, 36132.843 for lower only and 36161.814 at failure.

**Commit proved in two further release windows.** history.sh built db436970 and then 8d18ccc2 with the same platform in a separate archive. Only engine sources differ between those commits. Starting each with a copy of the same frozen-main split save, the parent lights one 15 mm piece, still has one lost, stores the empty end list and leaves Part 1 at 36161.814. The child lights both pieces, 29 mm, saves the upper end identities on the old pick and builds 36105.889. See history.txt and dresults.txt. For these two additional probes the split input is in d-frozen-lower/first rather than a local split save. The local comparison flag for Undo is therefore false. The three supplied builds' original runs include the local save.

8d18ccc2 introduced consideration of the other picks into Mesh::stored_edges and the build. In edge_match.rs:226–236 a different pick uniquely claims one of the candidates by its ends, leaving exactly one, automatically accepted. In Edges the added pick triggers a complete relight. The finish job captures the resolved names and kept_names prefers the returned names. This is the opposite direction from several stored picks becoming one edge. It predates unheld end reporting. It belongs to none of the three designs.

## Tracked inputs and scope

983ba2d7 has 1266 tracked .solid paths and the head has 1268. Only the two old files under tests/refgone are new. The file reader and round-trip rules match main. every_tracked_part_round_trips enumerates git ls-files and covers these as ordinary product files. No saved corpus under opens_as_main's six FOLDERS, volumes.rs or old_files::is_old covers that folder. The new refgone test loads both fixtures by name.

The two historical Undo saves also cmp equal against their shared input at d-frozen-lower/first/split.solid.

## Head runs

The full solid-engine run passed 459 tests, zero failures or ignored, 12:40:10–12:46:04 PST. See run.sh and run.txt for the narrow lists and start and end times.

The ten model integration binaries passed 80 tests with zero failures or ignored, 12:46:04–13:03:02. They include all 30 refgone, all four delete_table, silent_ends, delete_designer_parts, delete_only_states, delete_references, delete_with_dependents, opens_as_main, named_files and sketch_file_roundtrip. every_tracked_part_round_trips reports 379 product files saved to their own bytes and 889 old files against main's saved record. The 104 REFGONE_TABLE lines are unchanged from 983ba2d7. The older 106-cell table reports the identical eight overcalls and two misses. The new table passed with 90, 12 and the 32+6 exclusions.

The app filters edge_edit::, patterns::, tests::seam, refresh::tests::health_table::notices and delete_question passed 116 with zero failures or ignored, 13:03:02–13:06:18. This includes the rollback, 22-cell, three adjacent cases and real lost caller. The spacing refusal test prints the three previously seen caught mesh bounds panics and passes. Volume gate 13:06:18–13:07:43, 39 compared, none skipped, all as recorded.

Frozen main on empty.solid says “The edge  (owner removed) is gone”. The blank failure is older. Quoting only the added mark as if it were the saved description is new. The supplied d-edit-twopieces.solid itself builds at 36105.889 in main and on the branch.

## Earlier repairs

In initial.py, first.py, replay.py, others.py and control.py I repeated the earlier window cases. The first Cut deleted alone or suppressed makes the second question “Delete Cut 2 together with Box 2?”. That recovers the bevel at 25070.957 and the bore limit still gives 102867.259 versus 102803.380. Deleting just the third notch displays 25015, and the model asserts 25015.016. Deleting both ends of the piece while leaving notch 3 still misses the Chamfer at 25080.096. The case/accent controls, both lost and said for all four prefixes, two picks in both orders on each finish, Return, Escape and the last-edge guard all held. In the two-pick cases each of the three texts has each sentence once, 1 edge ending elsewhere, with one stored name after Return. See words.txt and the original UI dumps in windows/.

All 36 old sequences match read3 for the post-edit file, Undo, Redo, reopened resave and displayed volume (cross3.txt). All 40 including four, four-c, six and six-c satisfy after = Redo = resave and Undo = pre-answer bytes, with the proper pick counts (saves.txt). No change of part or number found on those paths. The supplied saved two-piece part also opens on the tag with both pieces and the same 36105.889. The difference is in picking, not reading a fully resolved pair.

## Changelog

At the start of the read and against the merged parent, the difference is 72 added lines, no removal. Live main subsequently gained by-hand and points1b entries. I checked both baselines. The v0.34.3 passage left by the second read and the “five of them” sentence are preserved as on the merged parent.

* The named Delete questions, volumes, third-read history, stock and rollback examples are confirmed by the reruns above. Read the opening rule as a test for when the plan may assume the rim whole. As a statement of physical necessity its “only where” is too strong. The listed overcalls actually become whole without satisfying that condition, and both ends disappearing with an unrelated notch left does not make the rim whole. These limits are real and correctly identified below the rule.
* The merged record, single terminology, illustrated counts, historical duplication and two orders are confirmed. No caller compares whole sentences to deduplicate them. The suffix and adjacent-label comparisons are scoped above.
* The old-format quotation and case examples hold. The no-description sentence fails on a saved file, as recorded in Finding 2. The no-longer-present curve wording on the real sketches and its new source in the code check out.
* The named tests, 90/128 and exclusions, 16+6 misses, rollback, 22 plus three, the record test, the old-file pair and five artificial descriptions, both duplicate assertions, 11 wording faults and the caller failure all checked out. The app table uses serialization and reopening in memory, supplemented by the actual saves here. All four limits reproduce.

## Finding 3, one record per edge, a step back on sketches

Open read4/parts/sk-same.solid, select Sketch 3. The root notice, the selection status and the panel each say “The edge Extrude 1 edge (Line 1 / end) no longer ends at the side of Extrude 2 along Circle 2 where it was picked; the edge is 100 mm now” twice. Frozen main says it once in each. In sk-gone.solid the same three places each say the gone-face sentence three times against once on main. In sk-three.solid the two sentences occur twice each in each place on both builds. That partial overlap is an older fault. Evidence is in proj.rs, proj.txt, proj-ui.py, proj-count.txt, windows/{head,frozen}-sk-*/first/{root,select}.txt and the corresponding frames. Counts are in the window's full text, including text outside the visible width.

The -start files have no warning on either build. Use two sides of a semicircular opening as construction lines via Convert Edges on the top face. In Sketch 2 move the opening from (20,−20) to (20,0). Both lines now reference the same straight front edge between −50 and 50. For three lines start with two notches, delete the left and move the right, or delete both and draw one bore anew. The little r2 Cut in Sketch 3 uses the face. The changes were made by model operations, saved, reopened and read on both releases. From 100 × 40 × 20 take 80π for that Cut and 250π per semicircular opening, or 500π for the bore. The original one-opening part gives 78963.274, two openings and all the final parts give 78177.876 mm³. All numbers match.

At crates/engine/src/part_reference/solve.rs:400–403 the resolution has the projected edge index. At line 376 every record gets edge: None. UnheldEnd::merged in edge_set.rs:116 cannot identify these matches, and patterns.rs:735 now trusts that merge. The prior whole-string filter hid identical sentences. The result also contradicts the changelog's general promise about one record. The Fillet and Chamfer checks above still pass.

## Finding 4, stored text test coverage

The fuller curve-all run from 13:30:07 to 13:37:02 passed all 30 refgone tests with the old suffix check back. This is a test gap for the method, with no observed wrong output from that specific substitution. Four focused cells do reject dropping the missing-curve wording. The implementation on this head follows the ruling.

## Corpus recheck

13:14:17–13:29:47 PST. full-corpus.sh, compare.sh and corpus-ran.rs cover all 1268 paths. Against the third read's 1266, the same ten have unheld notices. The added fixtures have none. The added old-after has its intended Chamfer failure. Ten initial approximate builds differed, five showing transient failures on the channel shape (deltas-summary.txt). I compared the histories in late.tsv against earlier.tsv, then the final worker measurements in review4-src-results.txt against review3-src-results.txt. Both comparisons match byte for byte, including the worker’s volume, area, face and edge counts. No new failure or volume change on an existing file was confirmed.

Because the corpus comparison takes a set of notices, I checked multiplicity separately in noticelist.rs. Across all ten affected files each row in each built mesh has one record and a single unheld sentence. Repetition on the new parts therefore does not hide a change to a tracked part.

## More on finding 3

Private app tests audit_projected_same, audit_projected_gone and audit_projected_both (guardproj.rs and proj-guard.txt) all fail at app/src/tests/status.rs:51 on Command::Pick of Sketch 3. These are content assertions. The guard runs in tests. The release window repeats the words and remains usable.

### Kind 2, a separate case with two real edges

Open outer.solid or outer-c.solid and select Fillet 1 or Chamfer 1, then Edges. Both the status and panel give the identical gone-face sentence twice. Main gave it once. Edges correctly counts “Picked: 2 edges, 90 mm in all” and “2 edges, 2 whose end face is gone”. This is a second way the one-row status can fail the application's own guard. It already fails on selection for both finishes in audit_outer_fillet and audit_outer_chamfer at status.rs:51. The two pieces have distinct IDs 8 and 13. Their records must stay separate. Both descriptions name “Extrude 1 edge (Line 1 / end)” with a deleted curve of Extrude 2, and both lengths are 45 mm. Neither sentence distinguishes left from right. This is a presentation regression within kind 2. No count or geometry is wrong. See outer.rs, outer-ui.py, outer-hand.txt, guardouter.rs and outer-guard.txt.

Start with three r5 half openings on the front edge centred at −30, 0, 30. Finish only the outermost two pieces at 1 mm. Delete the outer circles. The nominal removal is 90 times the cross section, 1−π/4 for the Fillet or 1/2 for the Chamfer. At distance t from the front, the opening gives the finish another 2(5−√(25−t²)) mm of length. Weight that by the depth 1−√(1−(1−t)²) or 1−t and integrate from 0 to 1. outer-hand.py gives extra volumes 0.003661 and 0.016734. From 80000−250π this leaves 79195.284 and 79169.585. The window shows 79195.28 and 79169.585 before and after Return on both builds.

As a control, keep the original four picks (equal.solid, equal-c.solid). The outer two extend, the middle two lose their ends. Both releases report the failure and leave the block with its middle notch at 79214.602. The probe's initial straight-prism estimates for a successful finish do not apply when the feature fails, and omit the circular correction above.

Undo returned the outer files to their input bytes. Redo and the reopened resave matched the Return save on both frozen main and head.

## Final comparisons and scope

The branch adds 72 changelog lines and removes zero relative to both ec856b74 and a57f4b23, with byte-identical v0.34.3 entries. Relative to main at 3a56a903 there are 77 additions and 48 removals and v0.34.3 differs. The intervening changes on main are 03791f94 and 182f07a2. See baselines.py and baselines.txt. The branch's v0.34.4 statement about one merged record applies to finishes, with the sketch counterexamples above. The two distinct 45 mm edges do have two records.

I found no lost work, wrong measured number or new wrong geometry in the round. The unexpected second rounding is an older wrong selection outcome outside this round. Kinds 2 and 3 have product findings. For kind 1 the missing clause (c) protection is a test gap. I found no false Delete question in the new table. Its known third-divider limit is unchanged.

All requested runs and four principal rule-outs completed. I did not run the whole app or model, or demos, by request. I used the model for all 90 generated cells, with three of the twelve overcalls in the window. I did not separately perform every suppression choice after reversing stock and tool, since all eight constructions already lacked the required initial part. I did not locate a historical writer for the constructed empty description. I verified the sketch and symmetric cases on saved model edits in the window and app harness, without recreating those sketches gesture by gesture. I compared full UI strings, without a separate legibility audit at other window sizes. The corpus run emitted a triangulation warning about three of 468 boundary edges on one face. I did not investigate its cause. No corpus input failed to open. The test-only assertions in the extra probes are separate from the passing branch suites.

The private archive matches the worktree outside .git and target (recursive diff returned 0). The hidden launches have 218 remote PID records, 218 successful quits and pgrep confirmations, zero missing and zero matching live PIDs (quit-check.txt). No worktree changes or commits.
Sat Dec 12 13:43:54 PST 2026
b5dba7fc9931d7b8844ec612263bafa56a14f798
