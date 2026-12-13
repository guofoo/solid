# Review AL's sixth read of `refgone2` (Codex), 2026-12-12, at `62905860` (Part B and round 6): not clean; a wrong part without a word, from the root rule of N-243

The reviewer's final message, then its whole report, as they reached the architect at 22:27. The prompt: `review-al-refgone2-sixth-read-prompt.txt`. Its parts and probes: `review-al-6-evidence/` (the parts under `.solid.unchecked`: they are evidence of a difference between two programs and are not checked on `main`). What followed: decision N-259 (the root rule withdrawn).

---

**Not clean.** A wrong part without warning, a regression from v0.34.3. No lost work or incorrect volume measurement found.

1. **Split matching.** Open `read6/parts/pp-far.solid`. Extrude 3 builds **540 mm³ on the tag, 2700 on the head**, from identical bytes.  
   `windowcase.py` reproduces it. Restoring only the old sibling filter restores 540. Both sketch support types are affected.

2. **Compatibility.** The tester’s `d-edit-twopieces` actually stores both ends and builds 36105.889 on both programs.  
   The genuine whole-plus-piece save `tag42.solid` builds 36105.889 on the tag and fails at 36161.814 here. Take Away Lost recovers 36132.843, clicking upper recovers both. The changelog incorrectly promises unchanged builds.

3. **Edges.** `split.solid` still promises retention until Take Away Lost, although clicking replaces the pick.  
   Removing and reclicking the lit piece in `tag42.solid` instead restores it beside the lost pick.

4. **Stored text.** `invisible-fillet.solid` and its Chamfer counterpart leave no visible subject with U+200B.

5. **Guard coverage.** `missed.py` inserts a repeated refusal sentence. The torus test still passes.

**Rule-outs:** root rule fails engine and app assertions, click 470 faults, whole-record fold 14 plus guard panic and 8 model faults, stored text 120, sketch index 24.

Three pieces, two splits, end-bearing siblings, exits, folded sentences and older silences checked. Projection recount 988, three identical repeats.

**Runs:** engine 459 in 8m21s, model 39 in 22m02s, app 50 in 4m15s, round trip 21s, 39 volumes in 3m59s. All passed. All 1,268 tracked files unchanged.

Excluded whole app/model suites and demos. No exhaustive tie enumeration. Clean worktree, 147 windows closed.

[Full report and evidence]( /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-refgone2/report-6.md )
---

## The report (`report-6.md`)

Not clean — wrong part without warning on opening a v0.34.3 save, 540 → 2700 mm³. No loss of work or incorrect measurement found.
Sat Dec 12 20:53:58 PST 2026
629058609c230a20852c061a780226e6ed23be43


## First reproduction to try. A fivefold difference from the same window save

Open **read6/parts/pp-far.solid** and select Extrude 3. This is the unchanged output of the frozen v0.34.3 window. The tag reports 15 × 12 × 3 = **540 mm³**. The head reports 75 × 12 × 3 = **2700 mm³**. Both just say “Opened part.solid”. On the head, resaving leaves the file byte-identical. It is the solid itself that changed. Compare windows/tag-pp-far/first/body.png with windows/head-pp-far/first/body.png. The inputs to the two windows were copies of one file.

For the last edit, start at pp-far-before.solid (2700 on both). Change Extrude 2 Position X from 20 to −40. To make the two references by hand, start with pp-true-1.solid. Set Extrude 2 Position X to 20. Edit Sketch 3, pick the short right piece of the front edge and press Dimension. The window adds “Length 2 = 15 mm (reference)”. Finish the sketch and change Extrude 2 X to −40. Both builds saved identical bytes after this route. See windowcase.py, checks/far-{tag,head}.txt and the two written.solid files. The first four follow-up checks named far instead of pp-far selected the wrong test driver (“Fillet 1” absent). I reran all four on identical copies with the sketch driver.

This route stores the original projection's then-current midpoint −12.5. The right and left pieces after the shift are now 25 and 30 mm away by midpoint, respectively. Line 6 explicitly holds the right. On the tag Line 5 is left and the Equal relation drives the extrusion width to 15. On the head Line 5 also binds to the right, hence 75. The smaller window shift in conversion.py updated the held midpoint sufficiently to leave both builds in agreement. The model cases below preserve the first line's original midpoint. Both are real ways to exercise the shared matcher.

The private fardelta.py trace on this exact window save confirms causality. In far-today.txt no sibling is excluded and the measured volume is 2700. In far-before.txt only the old condition is restored, edge 13 is reserved and the measured volume is 540. Both runs report zero unheld ends.

## Same blocker in the model. A saved sketch silently changes which piece drives a part

Open read6/parts/pp-true-3.solid in frozen v0.34.3 and in 62905860. Select Extrude 3 and Sketch 3. The tag reads **35 × 12 × 3 = 1260 mm³**, the head **55 × 12 × 3 = 1980 mm³**. Both say “Opened part.solid” and neither reports a changed or failed reference. The free-plane counterpart pp-false-3.solid does exactly the same. These are model-created parts, no name editing. The frozen tag resaves each byte for byte. See pieceplane.rs, pieceplane.txt, checkside.py and windows/{tag,head}-pp-{true,false}-3/first/{open,body,sketch}.txt and body.png. The first row of each corresponding checks/*.txt identifies the process. This is a wrong part with a correct volume measurement. No new edit was needed to change the part.

To make it, cut a 100 × 40 × 20 block with a radius 5 circle at (10,0). Project the whole top front edge as a construction line into Sketch 3 on the top face (true) or on a free plane (false). Equal ties a rectangle's width to the projected line, the other side is 12, and the extrusion depth is 3. Move the circle to (10,−20), splitting the 100 mm edge, then convert the right piece too. The names have zero and two ends. Move the circle to (−10,−20) and save. The right piece now starts at −5 and ends at 50. The left runs from −50 to −15. The tag reserves the right for the second reference and finds the first on the left. The head gives both the right piece. At the exact tie, pp-true-4 and pp-false-4, the tag builds 45 × 12 × 3 = 1620 mm³, the head reports “has split” and Extrude 3 waits. Stage 2 is the control, both 1980.

The engine condition introduced by 936e976e is shared with sketch lookup. In crates/engine/src/part_reference/solve.rs, find_edge_ends passes a nearest-middle comparison to edge_match.rs. The first line's stored middle is 0. The second line is explicitly on the right. With no sibling exclusion, the nearest wins even though more than one candidate stands. N-243's claim “has split when several do” only follows for a caller without that tie-break. This is a separate regression from the two pre-existing silences listed in v0.34.4.

## Scope and replay

Detached and clean at entry. The release build completed at 20:54:27 PST. I read the changes since ee72fda7, including N-238, N-243, N-252 and N-254, before the two hand-backs. The comparison is v0.34.3 at a088e022. All evidence below is relative to read6 unless stated. The private source is ../review6-src.

### Part B on the hidden window

I started with both the saved split and the pre-edit part. In the latter I rolled back, drew a rectangle on the front, cut through all and rolled forward. I repeated it on a copy with the radius 3 Fillet replaced by a size 3 Chamfer named Bevel. The downstream size 2 Chamfer remains. See partb.py, math6.py and checks/. The hand calculation uses the trapezoid's mean width of 32, length 60 and thickness 20, three through bores of radius 2.5 and a 10 by 5 notch through 20. The downstream bevel removes 60 + 4/45. For the edge split into 15 and 14 mm the removed volume is 15A or 14A − M/15, where A and M are the area and first moment of the removed section about the outside. See math6.txt for both sections.

The failed part is 36161.814 mm³. Edges counts one lost. Take Away Lost refuses the last pick. A click low says “It takes the place of the edge that had split in Fillet 1” and the panel counts 1 edge, 15 mm. Return gives 36132.843. Clicking high as well yields 2 edges, 29 mm and 36105.889. The corresponding bevels give 36094.314 and 36031.614. At the failed row the input reads 36221.903 before the downstream bevel. Undo of Return restores failure, a second Undo returns to the blind cut at 36661.814, and two Redos recover the result.

The eight Return runs (both starters × both tools × one or both pieces) all reproduce the exact bytes on Redo and reopened resave. Undo of the two hand-converted split-c starts restores equal JSON with normalised formatting. The other six also match on bytes. See summarize.py and split-results.txt.

### Compatibility finding. An actual stored part builds differently, without the compatibility warning

The tester's by-hand-14-parts/d-edit-twopieces.solid.unchecked is **not** the example assumed in N-252. Both names have two ends. They terminate at curves 3 and 1 of the notch wall maker respectively. Both programs build 36105.889 and show Fillet 1 with two picked edges, 29 mm in all. On the head remove the lit upper one and Return for 36132.843.

Use instead read4/windows/d-tag-lower/first/after.solid, copied as read6/parts/tag42.solid. This is a real v0.34.2 save. The frozen v0.34.3 window builds both, 36105.889. Its resave windows/tag-tag42/first/again.solid still has pick end counts 0 and 2. The head opens with Fillet 1 failed, 36161.814, “Extrude 1 edge (Line 2 / end) has split” and “2 edges, 1 lost”. The failure is conspicuous and the N-243 geometry intentional. In Edges press Take Away Lost and Return for the lower only (36132.843), or click the unlit upper and Return for both (36105.889). Both reopen correctly. CHANGELOG.md under v0.34.4 instead says “No stored part builds differently”. It does not tell a designer about this case or the two recoveries. Zero cases in tracked files would not prove that claim.

### Instruction finding. Edges still gives the old instruction before the click

On split.solid, Fillet 1 → Edges says “it stays as saved until Take Away Lost takes it out. Click an edge to add it”. That button is refused on this sole pick. Click lower and Return without taking away anything. The stored whole pick has been replaced, not retained with another added. The click's own receipt is correct, but the preceding promise is false. See checks/split-l.txt and app/src/edge_edit/tests/split.rs which explicitly requires the old promise. A click outside the pieces is a different case.

### Rule-outs on split picks, 20:59:14–21:11:57

rule6.py in the private archive. In root-engine.txt, 6 passed and of_two_pieces_a_name_without_ends_loses_none_to_another_reference_of_the_row failed on Found(1) versus Split. In root.txt the 100 exits and the click elsewhere still passed. Only a_pick_without_ends_takes_nothing_from_a_piece_beside_it failed there, on a Fillet building 77624.48773690264 mm³. It panics on the Fillet before the Chamfer iteration. With the piece replacement out (click.txt) a_click_on_a_piece_of_a_split_pick_takes_its_place_by_every_exit failed with 470 faults, starting with Added, 2 edges, 1 lost and a failed Return. Both other app tests passed. No timeouts. Rule 1 thus has one app test and its own independent engine test. A fresh Edges click does not create that state in the 100 cells. The imported state can be resaved by the head (head-tag42), with the same names, as well as by the tag.

### Isolation of the blocker, 21:13:20–21:13:38

delta.py and planevol.rs read the exact same saved files twice, with identical tracing. Only the !name.ends.is_empty() condition changes between runs. In today.txt candidate indices 8 and 13 are 32.5 and 22.5 mm away, no index is taken, 1980 mm³. In before.txt the taken set is {13}, 1260 mm³. The tie at 27.5 mm on each side changes from failure to 1620. Thus turning off just the new condition restores both tag outcomes. The branch test measuring 1,638 picks cannot establish that a row can never hold both names. The hidden windows also agree on all three stages on both planes.

### Further Part B model and app cases

sides.rs (private application harness) and sides.txt. On thrice a click on the middle of three pieces retains it alone and gives 76851.536 mm³. In three-next a whole name plus the two outside pieces is 3 edges, 1 lost, the tag builds all, and choosing the middle restores three on the head at 76841.232. In two-lost and second-bevel, front and back split. I clicked the right back piece and asserted from the two stored face pairs that the front remained lost. After Take Away Lost and Return it is just the back 55 mm, 76846.602 for the Fillet and 76830.899 for the Chamfer. See the initial, clicked and returned counts there. The separate with-ends part has two end-bearing picks on the same pair. Delete the left divider of two. Both windows keep 2 edges, report the 61 mm piece, and display 79195.28 mm³. The exact build gives 79195.284064. This tests preservation on a new physical case, not whether every possible tie between end-bearing names is resolved.

### Exception to replacement in a mixed legacy file

In parts/tag42.solid remove the lit lower piece, then click that same now-unlit piece at another point. Edges returns “Added to Fillet 1. Fillet 1: 2 edges, 1 lost”. Return leaves the row failed, 36161.814. Compare repeat-legacy with repeat-low in checks/. This is the put_back.is_empty() exception in app/src/edge_edit.rs. Restoring what was removed takes precedence over rule 3. It is visible and reversible, but the unqualified click rule in the changelog does not describe this case. The ordinary lower piece replacement then a second distinct click correctly refuses to remove the last edge. A fast double click at identical coordinates instead opens the dimensions and cancels Edges.

Clicking a piece leaves no Take Away Lost button (press-lt). Choosing a piece then an unrelated edge then Escape is byte-identical to the saved failure (press-lxe). The unrelated click alone leaves the split pick lost on Return (press-x). Upper alone gives 36134.860. On gone and changed, both programs add the unrelated pick, preserve one lost, report the failure and save identical bytes at 78429.204 and 78627.372 respectively (lost.py). On the actual legacy save removing the lower then picking upper also works for upper alone. The frozen tag reproduces the original click fault and writes two end-bearing names in tag-original.

The side calculations are 80000 − 1000π for the interior circle plus two half circles, then per mm 1 − π/4 or 1/2, plus 0.0018305 or 0.008367 at each wall. The three-piece middle is 32 mm with two walls, all three 80 with four, the second split's long piece 55 with one. For with-ends use 80000 − 250π less 90 mm of round and two walls.

## Corpus and interface

21:15:38–21:27:47. corpus-head.rs rebuilt every tracked file. Of 1268 there were zero open errors, zero history-build errors, 10 files with end notices, no duplicate messages in that check. Against read5/corpus-head.tsv all 1268 match in failure text, unheld sentences and body volumes to six decimal places. Against read5/corpus-tag.tsv all 1266 common files match. The additions are old-before and old-after, the latter deliberately has a failed Chamfer. See tag-summary.txt and deltas-summary.txt. This compares exact flags and root volumes plus individual row failures. “Zero build errors” does not mean there are no already failed features.

census2.rs reads the document as opened, not just the serialized text. In 786 rows with multiple slots, 2324 names, 1668 two-face names with no ends. Require two actual names in a row and 1638 remain. Require two actual edge names and 1416 remain. There are **zero** matched siblings, even among all 1668, in both face orders. jsoncount.py additionally found 1644 before open-time migration, again zero siblings.

The display answer crosses as StoredEdge::Lost(LostAs::Split(Vec<u32>)). Those are drawing-local indices. No kernel type crosses. The app checks membership in pieces(), handles editing priority, and asks the engine for the new slot. It never chooses the geometric candidates itself. The engine does infer Split from a message substring (LostAs::of) then repeats the lookup for the indices, with duplicated setup in bindings.rs. That is a maintenance risk, not a demonstrated wrong index in this run.

## Round 6

### One sentence at a time

See round6.py, analyze.py and ui-results.txt. I read selection, status and panel from the hidden windows. groups and groups-c now give the Line 1 and Line 3 sentences once each, counting the second 45 mm piece inside each sentence. The windows show 78390.57 and 78339.17. groups-sk gives 78177.876 and “each edge is 45 mm now”. In partial (157078.407) the two-edge sentence ends “each is bevelled from end to end, 100 mm now” and the one-edge sentence says “it is bevelled”, once each. Each selection's text matched after reopening.

threealike and fouralike read “and 2 more edges that read the same” and “and 3 more edges that read the same”, with “they were picked” and “each is bevelled”. The four-plate hand figure is four blocks of 80000 joined across three 20 mm gaps by a 4 × 4 bridge, minus 500π and four 100 mm bevels of section 0.5. It gives 319189.204. Moving each divider instead of deleting it correctly separates Circle 1 through Circle 4. pair-lopsided keeps 50 and 40 mm separate, twoandone folds only the two 100s and leaves 80 alone, mixedpair gives both different reasons. The repeated Plate names in these synthetic models were set via the model API.

topjoint.rs puts a sketch line and a Fillet on the same pair of edges. Both notices appear together in the status, separately owned in app/src/patterns.rs. The clauses differ legitimately (“each edge is 45 mm now” versus “each is rounded ...”). Their common start is not a whole repeated sentence. The second version joint-sk projects the opposite cap. Both show 78943.96, exact 78943.956651. I did not find a production path to a single notice owned by both rows.

### Saved text

I searched model, engine and app for saved_words, description.is_empty, description.ends_with, strip_suffix, trim, as_str and the marker. The engine method has gone. The remaining test at part_reference.rs:546 is for the live PartEdge of a hole, not saved fallback text. Document::saved_pick does the trimming and reads removed owners from the document. blank, mark and spmark now show a subject in both tools, including the failure, the selection, Edges and Take Away Lost. Joined doubled trailing marks with no separating space and a mixture of NBSP, em-space, CR and tab also work. A mark in the middle of literal prose is preserved, plus the actual owner mark at the end (inside-*). That is consistent with stripping only suffix marks. The open tests do not imply that a missing owner can supply a real built notice. The table's sixth-place notice supplies a record directly.

### Finding. A zero-width space still leaves no visible subject

In constructed invisible-fillet.solid or invisible-chamfer.solid the saved text is U+200B. In hidden-* it precedes the mark. Select the failed row, enter Edges, add a box edge and press Take Away Lost. Rust trim() keeps that code point. The rendered panel says “Fillet 1: (owner removed) is gone.”, Edges quotes only the mark, and the receipt has no visible name. See windows/invisible-fillet/first/edges.png, the corresponding taken.png and ui-results.txt. Same uncut 128000 mm³. I do not know a normal design edit that writes this description. This is a limit of N-254's visible-text rule on accepted files, not evidence of geometry damage.

### The old silences and the Loft cell

Confirmed on both frozen tag and head in drive6.py. loft-start → loft-moved translates Loft 1 by 12 mm. Edges reads 42.5 → 100 mm, Part 1 goes 78228.771 → 76450 without an end notice. In driven-0 → driven-1 the free-plane sketch drives Part 3 from 65 × 60 × 3 = 11700 to 100 × 60 × 3 = 18000 with no notice. The two changelog examples match.

In extras.txt the real Loft cut gives an empty first end and one box face at the other. exact/names.rs rejects all but Loft section caps. file/names.rs rejects the inserted old Loft side as an identifier and falls back to the point in loft-stated. The old suffix test required a curve id, so a row name alone cannot trigger it. The named curve-bearing sides I traced have a sketch (extrusion, revolution, rib and sweep profile). I found no app-generated counterexample to the removal comment. This is not an exhaustive proof for every file or kernel shape.

### Round 6 rule-outs and guard gap, 21:29:50–21:31:29

* Whole-record fold restored from ee72fda7 in rule6.py (changing the interface to join the individual singular forms). two_edges_that_read_alike_are_said_once_with_how_many_more gives 14 faults. two_groups_and_a_shared_sentence_say_each_sentence_once trips the app's actual guard at status.rs:46 on “The same is true of 1 more edge that reads the same”. each_distinct_sentence_is_said_once_with_how_many_edges_it_is_true_of gives 8 model faults.
* Taking the raw text verbatim in saved_pick gives 120 content faults in a_picks_stored_text_is_said_with_a_subject_and_the_mark_once_in_every_place.
* Removing the projection index gives 24 faults in a_sketchs_lines_found_as_one_edge_say_each_sentence_once_in_every_place, with an additional count inserted into a sentence for a single edge.
* **Guard coverage finding.** The changelog says every failure and notice read in refgone is guarded. At crates/model/tests/refgone.rs:919 the torus test reads a failure directly, checking only its start and end. In missed.py I changed the engine's Changed response, leaving the test untouched. “It needs a replacement. It needs a replacement.” appears between the ends of the actual refusal and a_closed_rim_between_a_plane_and_a_torus_is_refused still passes. See missed.diff and missed.txt. This is a surviving injected fault in this test, not evidence that the production text repeats or that the entire suite accepts this mutation. Other paths bypass the generic guard too, including fillet_row at line 479 and the notice at 1680 (some have stronger exact comparisons). The split table checks failure_text, status and clicks. It does not read an independently rendered panel, or guard all the exit texts as separate strings.

## Unmodified head runs

Shell date on 2026-12-12 PST, four build jobs and four test threads, release offline, one heavy command at a time. See runs.txt, run.sh and head-*.txt.

| Scope | Start to finish | Elapsed | Result |
| --- | --- | --- | --- |
| solid-engine | 21:31:34–21:39:55 | 8m21s | 459 passed |
| delete_table, refgone, finish_edges | 21:39:55–22:01:57 | 22m02s | 5 + 30 + 4 passed |
| edge_edit::, tests::seam, tests::sources | 22:01:57–22:06:12 | 4m15s | 50 passed |
| every_tracked_part_round_trips | 22:06:12–22:06:33 | 21s | 1 passed, 379 product and 889 old |
| tools/gate/volumes.sh | 22:06:33–22:10:32 | 3m59s | 39 compared, zero skipped, all match |

The 104 lines of head-cells.txt are byte-identical to read5/tag-cells.txt. No failed or ignored tests in those runs. The selection-field access attempts print intentional panics and pass. Counted from --nocapture, 166 distinct cell labels and 746 text checks in the app. 1132 in Delete, 199 in refgone (194 labelled “refgone,” plus five labelled by case, e.g. opposite). The guard does not cover all the paths described above.

### Projection count

In a second, instrumented private run at 22:10:37–22:24:48, all 38 edge_edit and 30 refgone tests passed. instrument.py counts each visit with references in project_sketch, and compares records with those present before the current projection. projects.txt records 38 + 950 = 988 visits, 3 repeated records, all equal including the edge index. I confirm the comment's substantive observation. I did not reproduce 985 as the gross count. It equals this count less three, though repeated records and repeated calls are not interchangeable. Counts may differ between runs.

### End

I ran the requested selections and the tracked-file round trip. I did not run the full model or app suites or demos, as specified. I reused the previous tag corpus baseline. I did not rebuild the tag, start an unrelated owner's process, exhaustively enumerate all possible end-bearing ties or prove the universal Loft claim. Files where I used the model API, a hand-supplied stored text or a constructed record are identified above. The simplest wrong-part case was made and saved by the tag's window from a model-created starter. No hand-supplied names were needed. The v0.34.3 changelog entry and everything after it match a088e022 byte for byte.

147 remote starts and 147 confirmed exits. The final audit checks are below. No repository edits or commits.
Sat Dec 12 22:26:54 PST 2026
629058609c230a20852c061a780226e6ed23be43
Tracked or untracked changes (short status lines)
       0
windows 147 pid lines, 147 confirmed, set() missing confirmations, set() extra confirmations set() matching live pids
