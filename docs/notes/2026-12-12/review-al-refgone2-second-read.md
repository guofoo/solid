# Review AL of `refgone2`, second read (Codex, `gpt-6.3-astra`), 2026-12-12, 06:42 to 08:36: four findings, no loss of work, no wrong part or number

On `e679051c`. Prompt: `review-al-refgone2-second-read-prompt.txt`. The reviewer's headline is "Not clean" by its prompt's wider wording (no false sentence); by decision N-101's definition (no loss of work, no wrong part or number) the branch was merged at `22022f0b` with the four findings sent back (decision N-214). Its final message first, then its report, both word for word. Its evidence is in the reviewer's folder under `read2/`.

---

**Not clean at `e679051c`.** No silent loss or incorrect built volume established.

1. **Delete offers to discard a recoverable Chamfer.** In `pair.solid`, delete Cut 1 only, then delete Cut 2.  
   Delete 3 gives 25132.741 mm³. Delete Cut 2 only restores the bevel at 25070.957. `read_rims` reproduces it. A through-Hole variant also overcalls.

2. **Edges loses an end notice according to pick order.** Enter Edges on `gone-first.solid` and `live-first.solid`.  
   The same edge gets different classifications. Both omit one sentence. `read_coalesced_kinds` fails six assertions across Fillet and Chamfer.

3. **A row’s name still changes case.** Name the stock `the edge` and cutter `The edge`.  
   `prefix-said.solid` and `prefix-lost.solid` identify the wrong name. `read_owners` fails four cases.

4. **Changelog inaccuracies.** The third-notch test passes with its reported volume increased by 1000 mm³ (`nan.txt`).  
   The whole-rim guarantee, tag’s lost-edge quotation and H1’s exact cutoff also need correction.

**Rule-outs:** All requested removals failed content assertions. Stored-pick counting produced 17 faults, capitalization three, unconditional rim exemption six. Both former coverage gaps now fail branch tests. Receipt, refusal, `kept()`, all eleven health cells and both N-201 rule-outs failed as required.

Engine 458 passed, targeted model 47, app 108 plus three additional tests. All 39 gate volumes matched. No new failed row or unexplained volume change across 1,266 parts. All 27 save sequences matched.

Skipped whole app/model suites and demos as instructed. All 117 windows exited. Worktree clean.

[Full report and evidence]( /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-refgone2/report-2.md)
---

Not clean at e679051c — second read complete.

## Findings in order

1. Delete offers to remove a recoverable Chamfer. In read2/parts/pair.solid delete Cut 1 only, then ask to delete Cut 2. Compare Delete 3 with Delete Cut 2 only (steps-False, steps-True, read_rims). The related through-Hole example is drill.solid.
2. Edges drops one of two different end notices when stored picks resolve to the same edge. Enter Edges on gone-first.solid and live-first.solid. Only pick order differs. See read_coalesced_kinds.
3. The stock named “the edge” becomes “The edge”, the cutter's name. Select Fillet 1 in prefix-said.solid or open Edges in prefix-lost.solid. See read_owners.
4. The changelog overclaims a volume assertion, states a whole-rim guarantee contradicted by its own exception, misquotes the older lost-edge reason and gives the former H1 cutoff. See nan.txt, rim-both, tag.txt and windows/h1/first/select.png. The known third-notch and layout limitations themselves are excluded.

All paths to parts and evidence below are relative to read2 unless qualified. Probes using the first read's parts read them from ../parts. No requested repair survived removal in its own targeted branch test.

Started
Sat Dec 12 06:42:30 PST 2026
e679051c318b80a5700d07109bafa10367ddb133

## Environment and first window runs

The working directory started clean, detached at e679051c. makepad.rev and relax.rev identify 15cf31c3a and dec2c5b01. I ran cargo clean --release once before the in-place locked offline build of the app and remote. Build succeeded with the existing row_notes warning. All new evidence is in read2/ next to this report, including build.txt, first.py, checks/, windows/ and parts/. The first review's parts and hand.py supply inputs and independent numbers. Four Cargo jobs and four test threads, one heavy run at a time. The archive review2-src is private with its own target and the same platform revisions archived in the first read. git diff --stat from 84661d0c shows only CHANGELOG.md. From 2797011e it shows that file and app/src/edge_edit.rs and app/src/refresh/tests/health_table/notices.rs, nothing in crates.

* two-become-one.solid. Edges reads “Picked: 1 edge, 100 mm in all” and “1 edge, 1 whose end face is gone”. Return says “Fillet 1 now has 1 edge”. At 79414.159 mm³ the new save, Redo and reopened save match byte for byte with one name. Undo exactly matches the supplied two-name file. Clicking the lit edge now gets the last-edge guard. Escape saves the two original picks unchanged. Unsuppress without Return restores both edges and 78637.29 mm³ (78637.2861 by hand). See kept and guard.
* case-collision and case-accent retain stock, Stock and étau with “The edge” preceding the name. The displayed volume 79200.65 matches the hand figure for 65 mm rounded to the cutter.
* rim-three.solid. Cut 1 asks “Delete Cut 1 and what is built on it: Chamfer 1? Box 1 goes with them”. Delete 3 removes the Chamfer. Delete Cut 1 only leaves it failed with changed ends. Both produce 25027.450 mm³ from 24962.371. Selecting both Cut 1 and Cut 2 asks “Delete Cut 1 and Cut 2 together with Box 1 and Box 2?” Delete 4 leaves Chamfer 1 failed and 25080.096 mm³ as disclosed. See rim-all, rim-only, rim-both and the earlier hand.txt. The hand figures subtract 52.6454067 per remaining notch from 8000π and an additional 12.4344005 when the arc is bevelled.

The direct model probes in audit2.rs passed 5/5 including both lost cases. The original audit_coalesced_set harness confirms one slot on save and reopen, one lit and one counted even after a click. See harness-model.txt, harness-app.txt and checks/lost-low.txt and lost-accent.txt. Both lost cases in the window name the intended stock with exact case and report “has changed its ends” at 79214.602.

## Private rule-outs

mutate.py applies one change at a time to the private archive, writes the diff and restores the bytes in finally. Keys below are the .diff and .txt filenames. All failures listed here are assertions on content from the branch's own tests. No private assertions were in the harness at this point.

* 6. Removing only the Chamfer built condition fails a_failed_chamfer_says_in_edges_only_the_length_and_a_built_one_that_it_is_bevelled. It claims a 65 mm bevel when the 30 mm Chamfer failed.
* 7. all to any fails an_end_two_faces_made_with_one_still_made_is_of_the_first_kind. The moved tool still makes Line 4 but the sentence says both faces are gone.
* 1. Restore counting and saving by stored pick. two_stored_picks_found_as_one_edge_are_one_edge_until_return_writes_one_name reports 17 faults including one lit and two counted, wrong receipt, duplicated saved pick and no last-edge guard.
* 2. Restore both capital conversions. a_rows_name_starts_no_sentence_and_is_said_as_written reports three wrong sentences including the lost stock edge.
* 3. Make the rim exemption unconditional again. a_rim_split_by_cuts_names_its_chamfer_unless_the_answer_leaves_it_whole reports six faults on deleting one of two and one of three. Both questions omit the Chamfer that fails.
* cap. Let the bar say ends outside the three. Both N-201 tests fail. an_unheld_end_that_is_the_fourth_notice_is_counted_and_not_said_in_every_order catches an unexpected Fillet 1, an_unheld_end_among_the_three_said_leaves_a_union_counted_in_every_order catches Union 2.
* old. Put back just the pre-84661d0c oracle, keeping the new tests. Both fail, as does meanings::a_typed_value_belongs_to_the_extrude_as_it_was at notices.rs:68. It expects no overflow after seeing only two notices, but the status says one more.

## Hand-over checks

The in-place app run in head-app.txt passed 108/108 including all three seam tests, edge_edit, patterns, the five notices tests, the three groups of eleven cells and the original failing meanings case. There are caught panics in the deliberately unbuildable pattern spacing test under --nocapture. The test passes. edges_counts_each_kind_of_unheld_end_by_edge visits an unconditional three-element loop with exact caption, sentence, Edges count and occurrence assertions in every iteration. It now reaches each kind alone and both together. All eleven named cells print zero faults.

* receipt. Removing receipt_holds.notice fails edges_counts_each_kind_of_unheld_end_by_edge with the first-kind sentence twice. The unmodified window says it once on entry.
* refused. Restoring the early return fails an_answer_the_document_refuses_ends_edges_and_the_window_answers at “the refusal ends Edges”.
* kept. Replacing kept() with set() fails a_kept_edge_is_stored_as_it_is_now_when_the_fillet_cannot_be_built at edge_edit/tests.rs:1038, on the old stored name. The message says the feature could not use those edges and the editor is closed.
* short and omitted. Both fail all three an_unheld_end_is_health_on_a_{fillet,chamfer,sketch}_in_every_order tests. With short removed the merged oracle catches missing text at notices.rs:81. Each cell gets one fault. With the unheld notice excluded from counted(), Fillet cells have 22 faults each, Chamfer 22 each and the four sketch cells 44, 33, 22, 22. The earlier hand-back's short failure totals predate the new oracle.

## Integrations

merge.py and merges.txt compare both parents. Counting explicitly declared tests including intervening attributes in app and crates, 503b950f has 2576 against 2552 and 2525. 2797011e has 2576 against 2576 and 2525. Neither merge loses a name against its first parent. Against main the one change is the pre-existing N-142 replacement of the_end_faces_of_a_named_edge_count_and_a_face_pieces_borders_do_not with neither_the_end_faces_of_a_named_edge_nor_a_face_pieces_borders_hold_a_row. A made-up pair of faces was replaced with a real build, the changed plan expectation and a surviving Chamfer at 23980 mm³. No resolution weakens that test. The health table retains both count_in and UNHELD_* and updates five negative assertions to “The edge” (the engineer counted four). The three panel: &[] additions in notices.rs are the only changes there at 503b950f against its second parent. That parent did not assert those panels in the named cells. Its existing status assertions and per-take checks survive.

part_reference.rs retains the branch's matcher for a Hole boundary line and main's stale_pick and split_pick handling. bindings.rs classifies a split as split_pick, a missing match through missing_pick. A projected sketch edge goes through part_reference/solve.rs, with the refusal returned as lost_curve. The distinction matters when testing the window. In front.rs a centred 10 mm notch splits the front top edge of an 80 × 60 × 10 plate symmetrically. Widen the cutter beyond both sides and that edge disappears. The original volume is 48000 minus 90π for the bore, 47717.257. The two failed sketches pass on 47000 and 40000. Selecting and editing Sketch 1 reports “Box 1 edge (front / top) has split” and “is gone” respectively. Redrawing curve 4 of the link gives Sketch 4 “Extrude 1 edge (Arc 1 / top) has changed its ends” at 60041.867. All three keep the Release, Replace and Delete instructions. See checks/sk-*.txt. An initial back-edge control was unaffected by the front cut, as expected. On the original plate the Fillet panel says “Picked: Part 1” and says Return takes every edge of Part 1. No selection/words change against the smalls1 parent.

The additional smalls1 tests of an unknown maker and lost-pick repair words passed 3/3 (smalls.txt). Tests confirm the unknown-maker path. The plate window independently confirms the named part in the Fillet tool. No dropped pick wording found. The branch has five corrected selected-row guards, versus four stated in the hand-back. The first merge retained the smalls1 text and the second added the previously reported limitation on a last-row selection. The resulting smalls1 piece, 3477 bytes, occurs unchanged on main and HEAD. The v0.34.2 entry, 90288 bytes, matches main byte for byte. Main has itself changed that entry since the original tag. See merges.txt.

## N-201

The classification is read from the suffix after the exact item name in the tree. Eligible warnings share one loop, one total and one order check. The old count, combine and repeat checks remain. The expected words for an unheld end come from combination_notice, checked for prefix and the correct door. A wrong number produced in common by the panel and bar can agree with itself. The two literal checks on the final status and the selected panels catch this for the named visible sentences only. I changed both shared numbers in the private copy (oracle.py, shared.diff, shared.txt). Both named tests failed on their own literal checks with 22 faults each. I then changed only the 100 mm round of the fourth, counted Fillet to 109 mm. The altered sentence was produced (fourth.txt) and both passed. The cap tests cannot certify that hidden text or a transient common error. That is a limit on their scope, not a false number seen on the head.

## Changelog and runs

Finding. CHANGELOG.md lines 237–239 claim all six cells check each build against a hand figure. The third of three notches deleted in crates/model/tests/delete_table.rs has after set to f64::NAN, skipping the numerical check. See nan.diff and nan.txt. Adding 1000 mm³ just to that answer changes the reported 25015.016 to 26015.016 and a_rim_split_by_cuts_names_its_chamfer_unless_the_answer_leaves_it_whole passes. The actual 25015.016 agrees with the two remaining notches and bevel. Also lines 161–163 say the rim is whole when every row at the stored ends goes. The third divider counterexample above contradicts this, even though the limit is accurately disclosed later. The disclosed build limitation itself is not a new finding.

run.txt records the in-place runs. All 458 engine tests passed. The model's 47 passed include refgone (27), delete_table (2), silent_ends (4), opens_as_main (3), named_files (4) and sketch_file_roundtrip (7, including every_tracked_part_round_trips). The volume gate compared 39 bodies, skipped zero, all as recorded. The 96-cell run confirms 804 found, 6 refused, 21 gone, 76 waiting and four with a notice. The Delete table records 106 with 8 overcalls and 2 misses. I rely on the engineer's full app and model runs and 34 demos as instructed.

doc_rules.py and doc_rules.txt extend the earlier changelog checks. No rim exception fails the whole-rim and known-limit expectations. Reinstating the N-176 exception fails the engine's an_end_no_longer_at_the_edge_found_is_named_and_only_it, AG5's two circles, H1's door, the row matrix and 96-cell table, Return on a lost end face and the Chamfer health table. Forcing the second kind off fails the same model tests, Return, Edges counts, patterns' row words and both finish health tables. Omitting the Fillet build condition fails a_failed_fillet_says_in_edges_only_the_length_of_its_edge. The further checks below repeat the earlier N-151 and N-158 removals. The short-notice mutation counts quoted in the changelog describe the earlier test run. The head's oracle now fails sooner. The words about sketches not run that way refer to the engineer's run. I ran them above.

## Side probes

Finding. In read2/parts/prefix-said.solid the row with both edge faces is “the edge” and the cutter is “The edge”. The Fillet says “The edge edge (Line 1 / end) ended at the side of The edge”. In prefix-lost.solid Edges changes that same name in its lost sentence. sides.rs read_owners fails on both and also on “the edge beam”. finish_edges.rs:38 treats a name beginning “the edge ” as a point description. Controls “The edge” and “stOck” retain their letters. See sides.txt.

## Corpus

corpus.sh reapplies the first read's comparison to the identical tracked input list, with its saved tag output. The 1,266 files opened and built with no new failed row. Of 304 model fixtures none have an end notice. All ten are edited parts in the notes. The Dec 7 list of 851 has six (five elsewhere, one gone), and the Dec 11 count is right too (seven elsewhere, three gone). The four additional examples are H1, the other bracket, widened web and AG5's two circles. No tracked .solid change since the first read.

Raw changed.txt shows 24 changes. Eleven are approximate on the tag run and exact on this run. I used the gate's lines_of with DisplayWorker through its final answer on both builds for just those eleven (final_vol.sh, final_vol.rs, deltas.txt). All eleven are exact and the two sets of results match byte for byte, including area and volume. The remaining thirteen are the same edited examples with originally failed rows as in the first review. I found no change of volume or notice on an untouched example. I did not independently rebuild unchanged approximate results through the display worker.

## Delete with two notches

rims.rs reuses the six-cell test's geometry with a second version bored through a block. The initial sides.rs probe passed a plan to another document and hit the revision guard. The corrected probe asks each copy its own question. See rims.txt and hand.py. A 1 mm chamfer on the complete outside rim removes π(20 − 1/3), on the inside π(20 + 1/3). Each notch takes 52.645407 from the outside or 55.354593 from the bored block. The inside bevel on the quarter between notches uses the arc at radius 20 + u times depth 1 − u integrated from 0 to 1. Both the two-notch start and the three-notch start agree.

Finding. Delete Cut 1 only on pair.solid and then select Cut 2 and press Delete. In pair-separate.solid the question offers to delete Chamfer 1 as built on Cut 2. Choosing Delete 3 discards a recoverable feature and leaves 25132.741. Delete Cut 2 only recovers the bevel of 125.664 mm on the whole rim at 25070.957. Deleting both together also recovers it and does not name it. Suppress the first Cut instead and the same overcall occurs. The plan checks whether all end makers are among the rows in this deletion (delete_plan.rs:131, references_given in the loop over items). An already removed Box 1 cannot be in that set. This is the reverse of the disclosed third-divider miss. The deletion is explicit and undoable. I found no silent loss. See read_rims, checks/pair-{all,separate-*,suppress-*}.txt.

The prefix error is also visible in the window in checks/{prefix,long}-{said,lost}.txt. The lost row itself gives the original spelling. Entering Edges changes it. The other case controls pass there too.

## Two kinds on two picks of one edge

Finding. On the two-circle block round the two outside pieces. Move the right circle from (20, −20) to (20, 0), delete the left. Both picks now find the same 100 mm edge. Select Fillet 1 and enter Edges on read2/parts/gone-first.solid, then live-first.solid, which reverses only pick order. The row says “ends elsewhere” and reports both ends. Edges says “1 edge, 1 whose end face is gone” in the first file and “1 edge, 1 ending elsewhere” in the second. Its status loses the sentence of the other kind in both. The same happens for a Chamfer in gone-bevel and live-bevel. See kinds.rs, kinds.py and checks with those names. app/src/edge_edit.rs:213 keeps only the first unheld notice per resolved edge before classifying it. This disagrees with the row and the precedence documented above edges_count_words. A count of one and one name on Return are correct. The settled volume is 80000 − 500π less 100(1 − π/4) for the round (78407.743) or 50 for the bevel (78379.204).

The single picked middle edge with both kinds is a useful control. Selection's two sentences are present in the remote string. The caption and panel in windows/middle/first/select.png and the cut-off second sentence in the status match the disclosed limitation. In windows/h1/first/select.png, the two lines show and the caption is cut off. CHANGELOG.md:299's exact cutoff is stale. At 1320 × 900 the last complete words are “Edit Sketch,” and only part of the c appears, not “click”. Replace Reference remains unreadable as disclosed. The layout itself belongs to smalls2.

mix-edges.rs reproduces this in the private app harness. read_coalesced_kinds fails on six content checks, the classification in the two gone-first cases and a missing sentence in each of the four. Each input body gives the harness two notices. The same edge with both kinds on a single stored pick (middle) passes, as do one lit and one written in all five. See mix-edges.txt.

## Further rim and pick checks

* Starting at pair.solid, steps-True and steps-False repeat the two deletions in the same window, with the overcall on the second question. The 125.664 mm rim is 40π. Undo and Redo restore the respective volumes. The missing third-divider exception explains neither the two-step overcall nor the difference from selecting both together.
* I also find an overcall of the same consequence on a through Hole. On parts/drill.solid select both cuts. The question names Chamfer 1. Delete 5 takes it off at 102867.259. Delete Cut 1 and Cut 2 only keeps it around the complete bore (102803.380). With a third notch still cutting that bore the Chamfer really does fail and both answers give 102811.904. See drill.rs read_rims and checks/drill*.txt. The separate cylinder used as a cutting tool in bore.solid gives the same results (rims.rs and checks/bore*-*2.txt). Four initial bore probes assumed the stock was Part 1 and failed at selection. The rerun used Part 2. The inner rim has faces from two features, outside document.rs:1020's one-feature special case. This extends the example of the general Delete overcall already allowed in the changelog. I would distinguish this inherited limit from the single-feature pair regression.
* Three picks collapse to one in triple and triple-c. Three become two when the rear 100 mm edge is also picked in side. These give respectively 79978.540, 79950 and 79900. Return writes one, one and two names and the receipts and lit counts agree. Bringing back the divider afterwards gives “has split” and no finish in all three (78429.204), also in two-split (78714.602). Undo Return before restoring the divider recovers all three pieces in the first two and the two ends plus the rear edge in side, at 78412.028, 78389.170 and 78354.187. See sides.rs read_multi and sideui.py.

## Window replays

saves.py compares 27 sequences. Undo matches all 27 pre-answer files byte for byte. After, Redo and reopened resave are identical in each. See saves.txt. For the forced failure the pre-answer file is the failed Fillet of radius 30, after changing the radius. The volumes, names and words are in checks/ and windows/, independent calculations in hand.py and hand.txt.

* tc1 and mirror recover 65 mm at 79200.651. The saved end is now Circle 2 in tc1, back to Circle 1 on Undo. Chamfer gives 79182.093. The G1 round is 44 mm at 34662.230. Failed at 30 it shows only the 44 mm length at 34700. Return clears the notice while the failure remains. The Box bevel gives 35178. The removed hole and both removed holes give a 100 mm round at 79414.159 and 79914.159. The diamond tool's changed end is still of the first kind at 78535.786. Mixed on two edges gives both classes in the count at 77608.394.
* G2 at 60 holds 105951.531 across each door. Clearing one row's warning leaves the other's. From the newly kept Fillet, putting Length 1 back at 50 fails “has split” at 95758.390, undone at 105951.531 and repeated by Redo (drill.rs read_undo_new_divider). This saved file also matches the earlier g2-kept-50 used in the g2back window. Both corrected claims about what is kept and the dates of the notice counts check out.
* H1 and notch out give 39.931 mm at 58163.491. Notch in gives 39.242 mm at 57322.578. Same-edge Replace clears the warning in all three. Release on H1 leaves four freedoms, volume unchanged. Web widened gives 94.248 mm at 47089.110. Where the window rounds to fewer digits the comparisons use that display precision. The model tests independently check the dimensions, link redraws, whole-rim projection, the one-gusset refusal, the two-gusset recovery, the pattern copy limit and the deleted-hole refusals. No new wrong volume in these runs.

## Historical claims and controls

* Finding on wording. CHANGELOG.md:94–96 correctly attributes the capitalisation bug to the tag and main, but the quoted reason there is wrong. I opened read2/parts/lost-low.solid through the tag's model, established StoredEdge::Lost against its input mesh, and passed the actual saved description to status_lost (tag.rs old_status, tag.txt). It says “Stock edge (Line 1 / end) is gone”. It cannot say “has changed its ends”. The file implementing this is byte-identical between v0.34.2 and main. On the head it reads “The edge stock edge (Line 1 / end) has changed its ends”. entry.txt also confirms the changelog at the first merge retained its first parent's piece and that smalls1 is present once and whole on the head.
* I reran the older removals against this head as well (read2/older.py, older.txt, history.py and n158table.txt). With N-151 off the two silent Fillets and the two-hole Chamfer fail. Without the end check in Delete, the first-of-two-holes case fails. With N-158 off both bracket tests, curves 4 and 5 and the gusset test fail. The 96-cell test prints 798, 6, 23 and 80 waiting, and differs on just the double redraw. Suppressing notices breaks AG5, AG4's web, the row matrix and H1 plus the five selected app cases including both Edges doors. Dropping the initial capital on the compound edge description fails the web and row matrix. No timeout counted.
* control.py reran the previously quiet 25 mm pick and 20 mm web, the redraw with one face still holding, the failed Chamfer and mixed failed Fillet, the suppressed Cut, both cut-away cases, two original picks and the STEP-derived stock. The failed finishes say only the lengths. A terminal Fillet goes immediately on Delete. G2 and H1 ask about their respective Extrude and Cut when deleting Sketch 4. Cancelling preserves the volume.

## Scope

All observations are on e679051c except the labelled tag comparisons, private removals and earlier evidence. No new silent loss, wrong solid or incorrect built volume established. The deliberate Delete choices did remove a bevel that could have survived. The material disagreements are what the commands tell the designer and what the recorded checks claim. The Hole case is consistent with the general whole-edge limitation. I have not established that it first appeared on this branch.

As instructed I did not run the entire model or app suites or any demo. I did not rebuild a v0.34.1 app, launch a tag window or repeat every historical intermediate build. I used the saved tag corpus and additional tag model runs. I did not force a refused answer via a window gesture, exercise a live merge, repeat the first review's artificial mesh-without-recipe mutation or instrument the early display races again. I did not independently reconstruct every unrelated pre-existing limit in the changelog, such as free-plane reference health, every pattern axis and placement by two distances. The 96-cell tests and real parts cover the changed claims. I tested the stated window size, not other scales. Source comparisons count explicit test functions in app and crates, not macro expansion. All app data, documents and probes for this read are private. See read2/pgrep.txt for the exit and PID checks.

## Close

diff -qr excluding .git and target found no differences between the private source copy and audit. The working tree was not edited. No commits. All my foreground runs have exited and all hidden windows quit via the remote.

Sat Dec 12 08:35:51 PST 2026
e679051c318b80a5700d07109bafa10367ddb133
detached
status entries        0
windows 117 pid lines, 117 confirmed, set() missing confirmations, set() extra confirmations set() matching live pids
