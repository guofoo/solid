Not clean — three regressions from f54e593e and one test gap. No loss of work, wrong part or wrong number found.
Sat Dec 12 09:10:46 PST 2026
983ba2d7deb83acc68f7e1ef507cd82174a8aa1b

## Replay

I started at detached 983ba2d7, clean, on the second read's platform. Builds and tests use four jobs, four test threads, locked offline builds and one heavy run at a time. In-place release binaries for the window. The private archive review3-src uses its own target. Evidence below is under read3. See initial.py, checks/, windows/, initial.rs, initial.txt, mix-edges.rs and mix-edges.txt. Two model probes and the app probe passed.

* Delete Cut 1 only on pair.solid first leaves a failed Chamfer at 25080.096. Delete on Cut 2 then asks “Delete Cut 2 together with Box 2?” and offers Delete 2 or Cancel. It recovers the 125.664 mm bevel, 25070.957. This holds on reopening the intermediate file and on pair-suppress with Cut 1 off too. The bare 25132.741 was the old Delete 3 result on these files, no longer offered. See hand.py and hand.txt for integration of the notch and the bevel.
* The through-Hole exception is listed accurately. On drill.solid with Cut 1 and Cut 2 selected, Delete 5 removes Chamfer 1, 102867.259. Only keeps it on the complete bore, 102803.380. A bore has distinct makers for the wall and top. On rim-three with Cut 3 alone removed the full-precision result agrees with 25015.016, the cylinder less two notches and 12.4344005 of bevel.
* gone-first, live-first, gone-bevel and live-bevel each say “1 edge, 1 ending elsewhere” in Edges with both kinds of end in the status, one each. Round 78407.743 and bevel 78379.204. The receipt counts one and the file has one pick. All four Undo saves match the two-pick input. After, Redo and reopened resave match byte for byte (early-saves.txt).
* The four names “the edge”, “The edge”, “the edge beam” and “edge at home” survive both sentences. The notice gives 65 mm at 79200.651. The lost middle pick leaves the block at 79214.602. See prefix, upper, long and at, each with said and lost.

## Private removals and rollback

rules.py restores the original file after each change. All four branch failures are assertions, with the exact diffs and transcripts in rule1 through rule4.

1. The previous plan fails a_rim_whose_other_divider_no_longer_makes_a_face_is_whole_after_the_answer with six faults, including the wrong question and bare volume for each starting state.
2. Keeping the first notice alone fails an_edge_found_from_two_picks_carries_both_kinds_of_end_in_either_order with eight, including the count by first pick and sentences missing by order.
3. Reading the start from the description fails a_row_named_the_edge_is_said_as_written_in_the_notice_and_in_edges with six, affecting “the edge”, “the edge beam” and “edge at home” in both places.
4. Adding 1000 to the observed volume only for Cut 3 fails a_rim_split_by_cuts_names_its_chamfer_unless_the_answer_leaves_it_whole twice, at 26015.016 against both independent targets.

**Rollback.** In pair.solid select Cut 2, Roll Back, select Cut 1, Delete. The window rolls back Box 2, Cut 2 and Chamfer 1 and shows the cylinder less one notch, 25080.096. It asks “Delete Cut 1 and what is built on it: Chamfer 1? Box 1 goes with them”. Cancel leaves the part alone. Both Delete 3 and Delete Cut 1 only show the bare cylinder at 25132.741 while the bar stays before Cut 2. Roll Forward brings back Cut 2 and gives 25080.096 in both. With Delete 3 the bevel is gone as announced. With only it remains and fails with changed ends. Undo restores the original pair, Redo repeats each result. The question correctly predicts the complete part. Excluding the rolled-back maker here would hide a real dependency when rolled forward. The document cannot see this window state. The status helper lists Delete 3 and Cancel even with “only” visible, an existing omission. See rollback.py, checks/roll-{all,only,cancel}.txt and matching frames.

## Finding 1 — suppressed stock

read3/parts/stock.solid is rim-three with Cut 3 suppressed. Both earlier notches are still there and the bevel builds at 25015.016. Delete Cut 1. The new plan asks “Delete Cut 1 together with Box 1?” and leaves Chamfer 1 failed at 25080.096. The f54e593e plan names it and offers both answers. See plan.rs read_stock and plan{,-parent}.txt. baseplan.sh uses the exact previous delete_plan.rs in the private archive, restoring the head afterwards. Document::makes_faces checks whether the child was the first input of a suppressed parent, then advances into the parent and returns false for its own suppressed flag. It loses the distinction between stock and tool at any depth. The two-level nested case also reproduces. This differs from the known third-divider miss. Only one active notch was deleted, and the other stored divider is still active.

The hidden window confirms the regression (stockui.py and checks/stock.txt). The question omits Chamfer 1 and Delete 2 says afterwards “Chamfer 1 failed. Chamfer 1: Cylinder 1 edge (top / wall) has changed its ends.” Undo restores the bevel. Stock2 gives the same outcome from Cut 2, as does nested.solid from a switched-off Hole in the first tool. Suppressing the whole first Cut there really does remove its tool (nested-off) and Delete 2 then recovers the complete bevel. The overcall after the first deletion or suppression is fixed in the original pair. Undoing that deletion and re-enabling the suppressed cut both bring back the proper question (undo-first and on-again). In stock3 and three-tool, an unrelated third notch is live, so the existing limit also applies.

The enabled Cut 1 in clear-miss.solid has Box 1 moved to x = 50. “The cut removes no material.” Delete Cut 2 still names the recoverable Chamfer (25132.741 with Delete 3, 25070.957 with only). This is an overcall shared with the previous plan. In eaten.solid Cut 1 fails outright by removing the entire cylinder and the downstream row waits. There is no measurable resulting body. I did not use the harness NaN as a volume. The first deep probe had no pick name for two tangent drillings. I separated them in extra.rs and repeated the comparison. deep-skip, array-skip and mirror-skip give the same new miss for a surviving stock divider.

Only named_items' one-feature rim case reads the broadened predicate. The outer reference checks all still test the actual deletion set. wide.rs on delete_table's real route builders compares the question, labels and rows of 70 plan calls (some repeated with empty measured ends) against f54e593e's plan. Face, Attachment, CylinderEnd, Projection and PlaneSupport with the top switched off on StockChain, PatternCopy, MirrorCopy and FinishBetween match (wide.diff empty). Entry::EdgeEnd found no eligible edge on those four shapes. The notched cylinders above test those ends directly.

## Finding 2 — three picks on one edge

In trikind-start.solid the three picks are the left, middle and right pieces of the front edge in that order. Move the right circle inside and delete the left. In trikind.solid open Fillet 1 and Edges. “1 edge, 1 ending elsewhere” is right. Each of the two sentences is said twice. The two outer picks give one sentence apiece and the middle one gives both as a pair. Both edge_edit.rs and patterns.rs deduplicate whole messages, so neither sees the overlap. See kinds.rs, triple.py, check-kinds.py, checks/trikind.txt. Reverse the order and use Chamfer (trireverse) for the same duplication. The row already duplicates in this case. The Edges status now duplicates too.

With one other edge held (held), Edges counts two with one ending elsewhere at 78329.204. With two pairs found as two edges (opposite) it counts two, one per kind at 78386.283. These are 80000 less 500π for the hole and two 100 mm bevels or rounds. tricap adds three disjoint unions of two 10 mm cubes each. On open the warning counts once toward the cap and one more row is counted. Return leaves three Unions and one saved Fillet edge. All five receipts count the edges correctly. The first attempt to generate these documents omitted the edits in the probe source. Its volume assertion failed (unmoved.txt), then the corrected probes passed the hand figures.

read_triples in triedges.rs checks the two counts inside the app. run-tri.sh swaps all three production files for their f54e593e versions together for the baseline, leaving the same test. See counts.txt. The previous Edges status omitted a kind and did not duplicate. The new status gives both twice. Thus the duplication in Edges is new, while the duplicated row text was present on main. The first harness version continued on to Return, where the app's own duplicate sentence assertion also fired during the build on both versions (app/src/tests/status.rs:51, *-triples-return.txt). Both release builds' behaviors are compared in the harness. The head's real window confirms the entire save sequence.

## Names

names.rs opens all 1266 files. Of 3727 stored picks, 174 have two distinct makers and no corner, 151 on finishes. Two stored descriptions lack “edge at”, both Fillet 2 in version 13 (recheck-border and demos/fixtures/history-plate). They start “the edge between”. All 174 live descriptions and all 151 finish subjects have the expected prefix. Document::finish_edges and unheld_end_words call describe_pick. Live owners or recorded removed owners let saved_words rebuild those words. A rename to “the edge beam” and a current deletion of the maker both worked. With no information about an absent owner, pick_words.rs:52 falls back to the old description. That is the risk for the new “The ” prefix.

## Finding 3 — old file without its maker

I built the model at 0a38d5c1, just before 730040714 introduced remember_removed_names. oldwrite.rs uses the model commands, the actual edge pick on a 40 mm through Hole in an 80 × 80 × 20 block and a 1 mm Chamfer. It saves, removes the Hole with release and saves again. No file editing. Version 13 old-before.solid displays 102803.380, the full bevel. old-after.solid displays the full block at 128000 with the lost Chamfer. Open Edges and the status says “The the edge between the top of Box 1 and the wall of Hole 1 (owner removed) is gone”. The earlier build saved the phrase but no removed owner. This is a real counterexample even though both tracked examples repair their descriptions on read. The failure reason is true. See legacy-ui.py and checks/old-after.txt. The hand-constructed fallback cases historical and foreign and the current owner-deleted case are controls.

Search in crates/model/src and app/src (search-all.txt, search-main.txt) included strip_prefix, strip_suffix, starts_with, ends_with, contains, replace_range, get(..1), to_uppercase, to_ascii_uppercase and make_ascii_uppercase. Also followed saved_words into engine/src/pick_words.rs and checked the call sites of describe_pick, status_lost and lost_words.
* The sentence subject in finish_edges.rs uses faces and corner_first. The same file at 240 still inspects the **end description** for a suffix “ along Curve {id}” to change it to “along a curve no longer in its sketch”. This is a remaining literal description test under the broad reading of N-214. I did not find a row name that fooled the suffix on these files.
* export/step.rs:29 strips a row's name and colon from an error, and :41 compares a generated tool failure with the named tool. commands/repair.rs:93 and :133 test message endings to avoid repeating a notice or repair advice. replies.rs:437 checks the selection prefix. refresh.rs:10 supplies punctuation, :130 checks an existing answer. These inspect formatted messages and can include names. document.rs:1886 parses a numbered name for naming, outside sentence generation. The capitals in model/src/file.rs:649 and app/src/features.rs:214 are for an OS error and a fixed “click the lost curve” instruction respectively. I found no other production first-letter conversion of an edge owner in those trees.

run-old.sh with read_legacy_subject confirms the regression. In before-oldapp.txt the same file gives “The edge between” on the three f54e593e production files. On the head it fails the text assertion for old-after alone (now-oldapp.txt). My initial harness unwrapped an expected failed build and stopped early on both. I kept those transcripts as *-oldapp-unwrap.txt and passed the error through to the state on the repeat.

## Finding 4 — app test gap

One more removal separates the app from its model test. Keep the new subject and status code. Revert only the lost-edge caller in app/src/edge_edit.rs at 116 to passing the old raw words. The selected branch tests in edge_edit, patterns and seam pass, 100/100 (raw-lost.diff, raw-lost.txt). The model test constructs the complete sentence itself. It cannot observe what the app sends. In raw-probe.sh, read_legacy_subject now fails on prefix-lost.solid with “1 lost. the edge edge (Line 1 / end)” where the head says “1 lost. The edge the edge edge (Line 1 / end)”. This is a gap in the runs named here. I make no claim about the unrun app tests. The head passes that case. All four specified rule-outs above still fail as required.

## Changelog at 983ba2d7

* The two starting states, Delete question, figures and earlier behavior on pair are accurate (initial, rollback, hand and rule1). The plan has no rollback input. The general rule about deletion and switching off is true for an absent divider and a tool that goes away. It is unsafe to infer the converse about live stock from it. See finding 1. An enabled row that misses the part also shows why this predicate cannot establish whether a face was actually made.
* Both picks' kinds are present. The count, precedence, order independence and single occurrence for the named **two** picks all hold. The earlier first-pick behavior is visible in rule2. Extending “once” to several picks as in the ruling fails on three.
* All four names, both contexts and the earlier capitalization are confirmed (rule3, now-oldapp and the windows). The subject is now chosen by topology. The text after it still depends on the file, as in finding 3.
* The named tests, fault counts, notch integral, volume and newly asserted sixth answer check out. “Each” is supported. The through-Hole passage matches both answers on drill.

## Scope of the head runs

I searched crates/model/src and crates/model/tests for delete_plan, plan_deletion, plan_deletion_measured, delete_planned, delete_unasked and DeletePlan, including the unasked and stale-plan paths (entry.txt). I checked delete_rows, delete_features, references_of, references_measured and measured_end_rows separately (adjacent.txt). They do not themselves enter the plan. That gives the library and delete_designer_parts, delete_only_states, delete_references, delete_table, delete_with_dependents, refgone and silent_ends. I included opens_as_main, sketch_file_roundtrip (including every_tracked_part_round_trips) and named_files. See run.sh.

The five removed test lines in the two commits were the old comment on the untouched piece, the NaN for its answer and the check skipping a NaN hand figure in delete_table, then the two calls passing raw lost descriptions to status_lost in refgone. The first three became a documented numeric answer and an unconditional check. The other two now build sentences from the typed picks and points first. The prior expected text remains. The app test file only gains lines.

The 106-cell table passed. Its eight overcalls and two misses (the tool of Cut 2 and the edge of Chamfer 1) are byte-identical to the second read, including the names of the routes, reasons and summary. See delete-bars.txt. The stock miss above is outside that table. The six notch cells passed too.

184 model tests passed with zero failed or ignored across those binaries. The 104 lines of REFGONE_TABLE (head-cells.txt) compare byte for byte with read2/head-cells.txt. every_tracked_part_round_trips passed.

115 selected app tests passed with zero failed or ignored (28 edge_edit, 68 patterns, four seam, eight refresh, seven delete_question). The valid-spacing failure-path test prints three caught bounds panics in Makepad csg_mesh/src/mesh.rs:268 and passes. The second read also printed three. tools/gate/volumes.sh returned 0, 39 compared, zero skipped, all as recorded. See run.txt, head-app.txt, head-model.txt and head-volumes.txt.

## Tracked files

compare.sh uses the second read's corpus-head.tsv as the baseline, under the helper's old name corpus-tag.tsv. The lists of 1266 paths match and git reports no .solid edit. All opened, zero build errors, the same ten notices in the same words, all under notes. The first-allowance history run returned ten approximate volumes where the earlier run got exact ones. Five are the channel/stair family, with a timeout at row 7 and failures through row 11. I retained that output in changed.txt and comparison.txt. The other five are shelled-fillet and the sphere and torus section cases.

final_vol.sh runs both private revisions with DisplayWorker to its final answer. Ten exact results apiece, identical including volume to six decimals, area to four, face and sharp edge counts. verify-final.sh repeats the per-row history on the head with build_within and the final 120 s CPU allowance. The ten records match the second read byte for byte (late.tsv and earlier.tsv). No newly failed row, new notice or changed final volume.

## Windows and persistence

saves.py compared 36 sequences including Return, Replace Reference and Release Reference. In each, the save after the answer, Redo and reopened resave are identical. Undo matches the file before that answer, including both earlier picks or all three where applicable. For replay-fail the comparison starts at the failed radius of 30. cross.py also compares all 27 sequences from read2. All four saved states per sequence match the other revision byte for byte and every displayed volume in those sequences agrees (cross.txt). See replay.py, control.py, first.py, others.py, checks/ and windows/. This includes the case and accent controls, the two-pick guard, Escape and the separate rim answers.

The hand figures in hand.txt agree at the precision displayed. The 65 mm round and bevel are 79200.651 and 79182.093, the failed round shows a length only at 34700. The web's 94.248 mm goes with 47089.110. The bracket stays at 105951.531 and clearing the sketch leaves the Fillet warning. The link has 39.931 mm at 58163.491 or 39.242 mm at 57322.578. A displayed 58163 or 57323 is rounded to whole cubic millimetres on those paths. The additional triple, triple-c and side volumes are 79978.540, 79950 and 79900. No change to a saved part surfaced in the wording changes.

## Disposition and limits

No lost work or wrong part or number found. The missing warning, duplicate Edges sentences and doubled article are steps back from f54e593e. The missed Chamfer is still in the file, explicitly failed after Delete, and recoverable. The duplicate row notice, the enabled cut that misses, the through bore and the third-divider limit are older. The new app caller gap was shown by a private change alone. The outstanding literal suffix test is inherited. I found no counterexample for it with a live named curve.

As requested I did not run the whole model, app or engine, other status tables or demos. The private comparisons used the earlier production files in the same harness, not a separate f54e593e window. I did not try every combination of parent depth, suppression and rollback, all historical writers, a live file merge, or all possible names. The broad route probe could not choose an EdgeEnd on the four listed shapes. I did not obtain a volume for the deliberately failed Cut that removes its entire stock. The coverage claim for the app mutation extends only to the selected tests. The raw first-pass timeouts, setup failures and deliberate failing probes are retained. No run was credited on a wait failure.

The private archive compares equal to the worktree outside .git and target. The repository was never edited. All hidden processes were stopped by the remote's quit and checked with pgrep.
Sat Dec 12 10:26:36 PST 2026
983ba2d7deb83acc68f7e1ef507cd82174a8aa1b
detached
status entries        0
windows 138 pid lines, 138 confirmed, set() missing confirmations, set() extra confirmations set() matching live pids
Sat Dec 12 10:26:37 PST 2026
