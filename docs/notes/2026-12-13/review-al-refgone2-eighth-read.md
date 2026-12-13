# Review AL, eighth read of `refgone2` at `13c546de` (Codex): not clean, 2026-12-13

The reviewer's final message and its report, word for word, as they reached the architect at 03:27. The prompt it answers: `review-al-refgone2-eighth-read-prompt.txt`. What followed: decision N-275 and `refgone2-round9-brief.md`. Its probes, scripts and the parts its findings stand on are in `review-al-8-evidence/` (parts under the name `.solid.unchecked`, N-131); its window transcripts and frames (390 MB) are in the session folder `scratchpad/codex/review-refgone2/read8/`, which a reboot clears.

---

## The final message

**Not clean — `13c546de`.** [Full report and evidence](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/review-refgone2/report-8.md).

**1. Wrong finish — code and N-267.** In `read8/parts/tag-switch.solid`, enable Cut 2, Fillet 1, Edges, Take Away Lost once, click the lit 18 mm piece.  
“Took away” leaves both rounded, **73237.83 instead of 73241.69 mm³**. Reproduced on the tag, previous head and head. Extending the engineer’s table gives 24 faults.

**2. Lost click — code and preservation ruling.** `tag42`, add left, remove upper and lower, click upper.  
“Put back” leaves upper dark. Return fails at 36161.814. Also reproduced on Chamfer.

**3. Stored text — code.** `sign-fillet.solid` and `sign-chamfer.solid` lose the minus sign before the owner mark.  
The displayed description changes from −12 to 12. Saved text survives.

**4. Changelog.** Three reversal counts belong to the earlier table. Current comparable counts are 1464, 440 and 501.

**5. Test gap.** `plural.diff` falsely says “the ONLY piece” in 36 clauses. All six selected tests pass.

**Comparisons:** 110 paired actions, zero geometry, saved-byte, count or volume differences. Four corrected hints. Tested 94 additional clause sequences, including overlapping pieces, six losses, four pieces and hidden edges.

**Runs:** model 148 passed (15m57s), app 82 passed, one ignored (3m34s), 1,268 round trips (22s), 39 volumes (2m13s). Promise table 3,194 reachable states, 23,474 promises.

No existing saved-work loss found. Skipped engine (unchanged), whole crates, demos, corpus rebuild, manual timing and unreachable press fallback. Duplicate-name UI provenance remains unproved.

Detached, clean, 412 windows confirmed closed. Nothing running.

---

## The report

Not clean — 13c546de. A “Took away” click still rounds both pieces on a tag save. No opening regression or loss of existing saved work seen.

Sun Dec 13 02:21:19 PST 2026
13c546deca2263afdd95415d4b5aef4013caa481

## Decision for the architect

A wrong finish after a click and a lost click after put-back both predate this round. The new code preserves the decisions, including those two errors. The ruling required preservation and also required the engineer to bring back states the words could not describe truthfully. The saved-sign regression is in this round. The ordinary tests pass. Private-copy content failures, a gap in the wording check and count corrections are below.

## Finding 1 — removal can round the very piece just removed (code and scope of N-267)

**Use [the tag-written part](read8/parts/tag-switch.solid)**. Enable Cut 2, choose Front, Fillet 1, Edges. Both the rear and front picks are lost. Take Away Lost once. The bar now says of the front edge “it stays as saved until Take Away Lost takes it out”. The 18 and 35 mm pieces are both lit. Click the lit 18 at (396,610), then Return. “Took away Extrude 1 edge (Line 1 / end). Fillet 1: 2 edges.” The lost pick has resolved, both pieces remain lit, the panel still says 53 mm, and the hint in the remote tree is 35 mm (offscreen). The file saves both with ends. **73237.83 mm³**, the same as taking away the two lost names with the button and keeping both pieces. The other side gives the same error. This is a wrong part relative to the click, with a correct panel total and no warning that the clicked piece is still included. Same result on v0.34.3 and bf17cb52. It is not a difference on opening a file.

Controls from copies, checks/switch-head-*.txt and windows/switch-head-*/first. t means Take Away Lost, a and c the 18 and 35. t alone fails at 73249.204. ta and tc both give 73237.83, no failed row. taa gives 73241.69 for 35 alone, tcc gives 73245.34 for 18 alone. tt then a works on the first click. Escape after ta restores the failure. For a 100 × 40 × 20 stock the rectangle removes 37 × 7 in section. Two quarter circles and the far semicircle remove another 25π. Thus 80000 − 20(37 × 7 + 25π) = 73249.204. A radius-one finish removes (1 − π/4) per mm. The independent 53, 35 and 18 mm figures agree to the displayed precision.

**Provenance.** toggle.rs makes a working two-edge Fillet by model commands, both Cuts suppressed. The rest uses only the frozen tag's window, switch.py and twins.py. Open parts/tag-switch-before.solid (79957.08), enable Cut 1, Front, Fillet 1, Edges, click left and right of the three front pieces. Return and Save. The other split keeps the row failed at 77643.806. Tag save SHA-256 5f1688b80caa5e7e3b0b768416c5a0432ec91a64ff7984740f5cb9021e4dd9fa, regenerated byte for byte. It contains rear whole, front whole and both outer front names. Enabling Cut 2 spans the gap between the two notches and removes the middle piece. This route needs no hand-edited names. It matters that the row still failed on the tag. In the earlier one-split control bridge-save the successful tag edit refreshed all three names and the subsequent loss was “has changed its ends” instead. bridge-two, prepared in the model, shows the same hazard from a working three-pick part.

The fault is in treating the removal of a stored slot as removal of a geometric edge. When all candidates are taken, edge_match.rs:245–249 falls back to the pool, so the lost whole initially lists two already lit pieces. Removing a named piece lets the whole bind to it by elimination. edge_edit.rs:434–440 relights, then unconditionally reports removal. This defeats both the N-267 stays-lost criterion and the hit-based hint rule. The generated table's two-piece class never includes the whole beside both pieces.

Earlier independent constructed control, same mechanism. In parts/coverboth.solid the whole name is beside **both** pieces by their ends. Edges shows 3 edges, 1 lost, “it stays as saved until Take Away Lost takes it out”. Click the lit 55 (arm-coverboth-a) or 35 (-c). “Took away Extrude 1 edge (Line 1 / end). Fillet 1: 2 edges.” Both remain lit, 90 mm. Return rounds both, 78409.89. The file goes from [whole, left, right] to [left, right] in effect, not to the single edge one intended to keep. Similarly coverall-a and -b, 80 mm of three still picked, 77626.63, the same as pressing Take Away Lost. The name did leave the set, but the edge did not. The loss disappears as the whole can now find that piece. The count is honest. This is a counterexample to the instruction “a lit edge to take it away” and to the brief's explicit test for “stays as saved” (every other click must leave it in the set **and lost**). The split pool with no free candidate includes lit edges. The table would flag TakenOut on such a piece. Its two-piece list is only whole plus **one** named piece.

Another constructed boundary, not a claim of normal authoring. sametwo-a gives two identical whole names the same two pieces. “The second stays as saved”. Click 55 once. Two edges 90 mm, no loss, 78409.89. Return saved two names with ends where the two names had none. The second was not directly replaced by the click, but it too found the other piece. On three pieces (same-abc), the first click really did leave the second lost. The next took the second's place, the third added the remaining edge. A single real tag42 click to take away the upper also has a control where it *is* removed. The two constructed cases above concern a different overlap.

## Replay on the new head

Read N-267, N-270, both briefs and hand-backs and compared the seventh-read report and evidence. The old release binaries were copied into read8/old from the audit worktree before the new build. They were last built in the seventh read at bf17cb52. New build 20.21 seconds. All evidence below is relative to read8.

* Fresh-reverse and the reversed Chamfer, left out and in again. “Put back in Fillet 1 as it was stored”, hint “Edge of Extrude 1, 18 mm”, panel 3 edges 80 mm. Swapped tag42 gives 15 for 15. The original wrong hints are fixed.
* tag42, lower out. “A click on the piece taken away puts it back; a click on another of its pieces takes its place”. Lower again reports put-back, 2 edges, 29 mm. Upper instead “It takes the place of the edge that had split in Fillet 1”, 1 edge, 14 mm. Upper out and back gives Added and two end-bearing names as qualified. These replays are fixed.
* fresh-mixed says “a click on one of the pieces of the second takes its place; the first stays as saved; Take Away Lost takes out all but the last, one a press”. Middle gives 2 edges, 1 lost and a press removes the gone rim. two-lost offers a piece of a lost edge for that edge and “all but the last”, removes the first then refuses the last. Both fixed.
* aftermark-* on both tools now says “the edge saved with no description (owner removed)”. realmark-* says “Old wall (owner removed)”. One mark per subject, including the receipt. Fixed. See eight.py, aftermark.py, checks and windows.

* The private change redraw-table.diff is byte-identical to read7/shadow.diff. At 02:25:31 the branch's everyday-edits table stopped at said_once with “It needs a replacement” twice in a Missing point refusal. The source test itself correctly stayed green. The sketch-refusal gap is closed.

## Decision and application compared

Read both handlers. All body and display guards still precede the decision. Hit body must equal edges.input so the different spelling of the lit predicate has the same result. Refused last, listing Every on first removal, removing all matches in reverse order, group matching of removed names, taking the first eligible lost slot, adding a new name and refusing an existing one all retain their order and writes. Slot construction moved before the search for a split but followed put-back both times and serves both remaining paths. TakeAway::next matches the former first-lost/count guard. The hint holds the hit only while the same mesh is shown and that hit is lit.

differ.py replays every unique prefix on both programs. Return/save on a separate copy per prefix exposes the effective saved names and points at each step, without disturbing longer sequences. Escape saves the original state. compare8.py and hints8.py check whole saves, displayed volumes, panel set counts and lit totals and compare the drawn region and orange edge pixels of the remote frames using mask.c. Hints are read even if the remote tree marks them offscreen. A request for a button absent from the window is recorded separately, never counted as a press.

## Finding 2 — a reachable pick is claimed but does not light (N-267's preservation ruling and code)

parts/tag42.solid is a genuine old save. Open Front, Fillet 1, Edges. Click the left 30 mm edge, the upper 14, the lower 15, then the upper again (zulu). Alternatively left, lower, Take Away Lost, upper (zltu). Immediately before the final click the set is one lit left edge. The head answers “Picked: Extrude 1 edge (Line 2 / end). Put back in Fillet 1 as it was stored. Fillet 1: 2 edges, 1 lost”. The clicked upper is dark. The panel says “Picked: 1 edge, 30 mm in all”. Return explicitly fails, part 36161.814. See checks/step-{old,head}-tag42-{zulu,zltu}.txt, their step3u.png and after.solid files. This is a lost click and a false description, with failure visible. It was not caused by this refactor. The old receipt said Added.

At app/src/edge_edit.rs:475–480, back holds the whole and the lower name. stored_edges resolves them **together**. The whole therefore finds the upper only by elimination. PutBack restores the whole alone, where it has split. No name of the clicked piece was stored. This contradicts the comment about finding the piece by its name alone and the changelog's assertion that the piece lit through the whole is picked anew. A preserved behavior expressly singled out by the brief as a state to bring back for decision. The generator has no added unrelated edge followed by removals. Even with three stored picks it tests clicks on pieces of currently lost picks and does not try unlit pieces when there is no current loss. This example needs no constructed file or geometry change.

## Paired results, 02:25:36–02:38:02

comparison.txt, hints.txt, steps.py, plan.py, differ.py, retry.py. Initially misread three order-case file labels as the clicks themselves. No app launched on those nonexistent sources. Corrected the mapping and ran all three. The 51 seventh-read control lines reduce to 44 distinct sequences after removing seven repeated tag controls. The read6 click paths are mostly the same. I also included the Chamfer forms, gone and changed, thrice, three-next and both tools' second split edge, plus adjacent exits. Counting repeated steps of different sequences, 56 paths / 117 paired checks. Seven checks confirmed no Take Away Lost button in either build. That leaves 110 actual paired actions (62 clicks leaving an edge lit, 32 removals, one face hit, 12 presses and 3 Escapes). 91 distinct prefixes each saved both ways. Zero differences in files including all pick names and coordinates, visible lit masks, full viewport crops, panel counts and sums, or result volumes. Four hint changes, all corrections (27 to 18 three times, 14 to 15 once). All 62 lit clicks agreed with the hand lengths. In 38 the hint existed in the remote tree but was offscreen at 1320 × 900. Removal falls back to a remaining edge. None lit means no hint, including the sole lost state. No measurement error established on these steps.

The extra 12 paths (57 further checks including four absent buttons, 27 extra distinct prefixes) also had no cross-version geometry, count, bytes or volume differences. The hit checker flags ten occurrences of the same unlit put-back fault, including repeats in longer sequences. On fresh-cham, add the 100 mm opposite edge, remove left, Take Away Lost, remove right, click the 27 mm middle (datcb). The same failure, only the 100 mm edge lit, 76858.407. Also fresh-two datctb on Fillet (the second t is absent). The hint then tracks the remaining edge, not a measurement of the new click. On tag42 a further upper click can replace the now-lost pick (zltuu, 44 mm total), with the downstream Chamfer then explicitly failed. Escape instead restores 36105.889. ll saves whole/lower, lu upper alone, uu lower/upper by both ends, zulu and zltu whole/left, proving it really is the old whole that comes back.

## More states on the hidden window

arms.rs makes genuine names before and after the cuts. mkfile8.py assembles stress cases from them, including combinations the normal authoring commands may exclude. armui.py and rear8.py drive the window, arm-summary.txt indexes the checks/arm-* transcripts. The remote tree holds the full status. On a 1320 × 900 frame a long status can run out of the visible bar before the promises are reached (arm-ord6-btttttt/first/start.png). I checked text separately from visibility.

* Single, three pieces. Replaced by 18, 27, 35 separately. Added another edge and removed the loss. Four pieces, 16, 17, 22, 21 separately, together 76, 77690.31. Back from Front clicked the near edge and left the far split lost. In Back, all three far pieces could replace. The first middle coordinate landed in a gap and cancelled. Retried at x707. three-apKm replaced all three splits at 18, 50 and 27, total 95, 77623.41. All-lost three instead allowed two presses and refused the third.
* ord1 to ord6 put the one split at each position among six losses. “The first” through “the fifth” and “the lost edge 6” each answered the middle hit. Five presses took the other five in order. 77638.01. Also five presses first on ord6 then replacement. firstthird and secondfourth put two replaceable losses among gone ones. Both orders of the two replacements on firstthird, the remaining one removed, 77 mm, 77627.28. Same on secondfourth with three gone removed. Pressing until refusal leaves one when all are lost, even if one could have been replaced.
* onegone refuses until another edge is added. keepone, keepgone, allgone confirm “it stays”, “they stay”, “takes them out”, “all but the last” and the next refusal or absent button. manyback with one then two taken away says “the piece” then “a piece” and “another”. Both put-backs, middle replacement and press were carried out separately. With only one named piece restored the whole still has two candidates, so is correctly lost. twoedge combines two put-backs with two splits and a gone rim. The initial Front/Back attempts using m on Front missed, so I count only the steps which actually hit. The fallback “takes out the first p” for fewer than lost minus one is unreachable because every lost name counts separately and TakeAway stops only at one edge or zero lost.

## Finding 3 — visible signs can vanish in a saved description (code)

Constructed missing-owner text in parts/sign-fillet.solid and sign-chamfer.solid. Open, select, Edges. “− (owner removed) 12 mm” becomes “12 mm (owner removed) is gone”. The Edges subject explicitly quotes “12 mm (owner removed)”. unit-* drops ° from “45 (owner removed) °”, trail-* drops ± after Ø10. The earlier build kept those characters but repeated the mark. See checks/{old,head}-sign-* and windows/head-sign-fillet/first/edges.txt. Six Escape/resaves preserve the stored pick names. The change misquotes a signed description, with no dimensional change to the part. Document::saved_pick at crates/model/src/document.rs:715 filters for a letter or number separately in each run between marks. The ruling and changelog concern what is left as a whole. The 40 cells miss meaningful symbol-only runs next to words.

## Words, hint source and guard

The eight seventh-read descriptions on both tools went through open, selection, Edges, last-pick refusal, add, Take Away Lost, Escape and save. The two zero-width cases, dots, bare marks and combining signs alone give “the edge saved with no description (owner removed)”. ⅞ and 山9 followed by the zero-width space survive. U+3164 still passes as a letter as ruled. Old wall followed by one or two marks gives Old wall and one mark, “edge (owner removed) top” gives edge top and one mark. Left and Right with an embedded mark become “Left Right” and the mark. See wordmore.py, words7.py, windows/*/first/*.txt for the full text where the summary's simple quote parser returns an empty bar. The new suffix-only reversal failed 108 content checks, raw text 312 and removal of the letter-or-number test 72 in a_picks_stored_text_is_said_with_a_subject_and_the_mark_once_in_every_place. First raw-text experiment used a borrowed String and did not compile. Corrected to an owned clone before counting.

READS recognizes .reason(), .message, unheld_words(, status_lost(, lost_words(, sketch_error and sketch_constrain(. Both relation calls go through constrained before redundant and Missing point are checked. Moving it out failed the source assertion. RowEdit::apply reads a refusal without these spellings, as documented. cover.solid's Delete only and Delete only then Undo for Holes 2 and 3 record the Circular Pattern refusal through map_err and the “not made” arm, outside said_once. The check there is exact comparison with the recorded lines. The guard is literal.

## Finding 4 — the expanded test's totals for three reversals are stale (record)

Like for like, status-only press mutation live.diff on the head versus pre-status.diff with the earlier generator gives **501 versus 148**. The two other like-for-like figures are 1464 versus 446 and 440 versus 204. The fourth (102) and the hint (74) stand as printed for the default failing run.

Current private-copy results in hand.txt, put.txt, press.txt, many.txt and hint.txt. Counts summed over the actual failing subtests, matching the hand-back convention. Hand table restored 1464, put-back sent to replacement 440, an extra press from TakeAway::presses 579. The record prints 446, 204 and 148. With just the old promises.rs restored, I get 446, 204 and 162 respectively. The press mutation site matters. Answering as for one split instead of several gives 102 on the new table. Reverting to last_part gives 74. These are content failures, no deadlines. A failing holds assertion stops further tables in the same test, including the later two-piece orders on a hint failure. These totals are not all the changed states. See also the private pre-* logs.

### Extended checks

* Finding 1 reproduced by the branch's own oracle. covercheck.diff adds only a caller of table on the two-piece block, the same Whole, Left and Right in all orders, with no production change. 24 faults, twelve TakenOut in place of a promised answer, twelve violations of stays-lost. On the window the second click really takes the edge out (coverboth-aa leaves 35, 78421.69, cc leaves 55, 78417.4). One click on 55 leaves it lit but the hint node reads 35, and a click on 18 in coverall gives 27. These two hints were offscreen on the standard window. TakenOut clears clicked before seeing whether the click actually left the hit lit.
* pairedarms.py brings the arm transcripts to 94 sequences including the misses. together-aKccFa restores two removed pieces, one from each split, each still lost until the other candidate is resolved. together-aKcmFb replaces both instead, 54 mm and 77632.21. twoedge-aKcmFbt does the same with one gone pick removed at the end. double-abp and -apb either order, both leave 77 mm and 77627.28. allrestore-abca gets the put-back-only clause when all the pieces are out. ordlate-bpttttt reaches “the lost edge 6 and lost edge 7” and resolves both, then five removals. The singular “its” following a list is awkward but the replacements each worked.
* The generator makes each distinct ordered set of 1 to 3 from Whole, Left, Middle, Right, Rim, Bottom and BottomLeft. It takes none, each one and each pair away in increasing stored order only. It separately tries the first split's first piece without any earlier removal. The additional two-piece sets are Whole beside Left or Right in either order. Both tools. No extra unrelated addition, duplicate whole, full coverage of all pieces beside the whole, fourth piece or sixth loss. enter treats refusal as an exclusion, so the excluded count and reasons deserve separate checks. The decision used as expected behavior comes from production. Receipts, lights, totals and effects of presses add independent checks.
* Correction to the press comparison above. pre-status.diff changes only the ordinary status caller, leaving the receipt caller alone. This reproduces 148 for the **old** table, 1052 states, 134 excluded, 7860 promises. On the current table, with holds changed only to print and continue instead of stopping that test at its first failing subtable, counts across *all* subtables (all-*.txt) are 1500, 456, 626, 104, 80 respectively for hand, put, shared press count, many, hint. The runs with continuation are diagnostic counts, not red tests. 80 is two checks per wrong hint for 40 clicks. Both pieces on both tools have the order-sensitive case, 55 reported as 35 for [Left,Whole] for example. The ordinary head test stops after its first two-piece subtable and reports 74.
* **Finding 5, coverage gap in promises.rs.** plural.diff substitutes “the ONLY piece taken away” when multiple pieces can come back. 36 clauses actually printed that false assertion, yet all five promise tests and the split put-back test passed (plural.txt). The check only looks for “puts it back”. The real wording was correct. This is an unprotected distinction even within the generated states. space.diff shows the explicitly documented literal limit of the source check by putting a space before the opening parenthesis.
* A synthetic change to the in-memory description on put-back alone (names.diff) stayed green. For this unchanged edit finish_edges returns early without saving the draft, so that mutation does not change the names saved. Removing put-back or just restoring Added fails the receipt assertion. Reversing names at submission without altering the receipt fails the saved-name equality at split.rs:330. See reverse-draft, outandback and receipt logs.

### Earlier counts on this head, private archive

The no-replacement mutation gives 584 in a_click_on_a_piece_of_a_split_pick_takes_its_place_by_every_exit. The withdrawn condition gives 12 in a_whole_reference_beside and 8 in a_whole_pick_beside. The entire-record fold gives 14 in two_edges_that_read_alike, a repeated sentence guard failure in two_groups_and_a_shared_sentence, and 8 in the model. Sketch record without edge gives 24. With the old subject, 11. Raw caller fails the lost-edge article assertion. String comparison fails both app guards. Doubled torus sentence fails at the guard. See click, beside-*, whole*, noedge, article, caller, strings, missed logs and same-stem diffs. No waits counted.

The old Delete walk gives 35 reports, 34 different questions and one list of **22** unnamed Chamfer failures (16 stock, 6 HoleInTool with divider off). Clause (c) removed passed three other rim tests including the generated walk, then failed a_rims_end_made_by_a_row_itself_switched_off_holds_nothing as expected. It asks to delete Chamfer 1 as well (selfoff.txt).

## Scope and six controls

git diff bf17cb52 13c546de --stat gives 11 files, 926 insertions and 141 deletions. No engine, kernel or file format changes. lib.rs exports LostPick and document.rs re-exports it and changes how the fallback description is displayed. describe_pick fills copies (history tags, attachment recipes, repick messages). remember_removed_names is separate and unchanged. No persisted field change here. parts.rs selects the hit when it belongs to the same exact mesh and remains in the lit selection, otherwise last_part. The app takes split candidates from the engine and uses mesh APIs. No new kernel type. The seam test itself did not change.

03:01:20–03:01:29. Hidden release and frozen tag. Compared all captured row, bar, panel and volume lines, with no differences. pp-far 15 × 12 × 3 = 540, true and false 3 each 35 × 12 × 3 = 1260, true and false 4 each 45 × 12 × 3 = 1620. No tie split. tag42 36105.889. The comparisons and diff gave no reason for the separate full-corpus rebuild. The requested round trip is distinct.

## Requested runs and limits

Times from date on December 13, PST. Offline release, four jobs and four test threads. See read8/runs.txt and head-*.txt.

| Head check | Wall time | Result |
| --- | --- | --- |
| Model, 03:01:29–03:17:26 | 15m57s | 148 passed. Library 107, delete_table 5, finish_edges 4, refgone 32. 104 lines identical by cmp to read5/tag-cells.txt. |
| App, 03:17:26–03:21:00 | 3m34s | 82 passed for edge_edit, selection, parts, seam and sources. Six expected panics passed. One manual bracket timing test ignored. |
| every_tracked_part_round_trips, 03:21:00–03:21:22 | 22s | 1 passed. 379 product files to own bytes, 889 old to main's save, 21 first poses retained, no failures. |
| tools/gate/volumes.sh, 03:21:22–03:23:35 | 2m13s | 39 compared, none skipped, all as recorded. |

The current promise table printed 3862 states, 3194 exercised, 23474 promises, zero faults. 214 exclusions had no split to answer, 348 tried a loss behind an earlier one and 106 were last-edge refusals. These are attempted setup routes, not a proof that no different sequence can reach the same set. The previous-build six controls also match both other programs (verify.py). The two earlier clause counts of 446 and 204 and the status-only 148 were reproduced by actually restoring the pre-addition generator.

No engine suite because the branch diff has no engine file. No full app or model, demos or separate 1268-body comparison per scope. No run of the ignored manual timing benchmark. No window state for the unreachable shorter-than-all-but-one press fallback. Did not enumerate every high-cardinality order or every view. The missed rear hits are recorded above with their corrected runs. Did not prove a UI-only path to *identical duplicate whole names* or to the symbol-only fragments in constructed descriptions. The independent removal counterexample uses distinct names. The model made the initial geometry, and the tag window made the problematic combination. No claim of lost pre-existing work.

412 hidden app launches, 412 remote quits and confirmed exits, no matching live PID (window-check.txt). Private copies restored for all ten changed sources, no additional test file left in that source tree. No commits or tracked audit-tree changes. The report, source probes, transcripts, saved files and remote frames are in the review folder.

Final check at Sun Dec 13 03:27:22 PST 2026
Detached at 13c546de, git status --short empty. All foreground commands collected.
