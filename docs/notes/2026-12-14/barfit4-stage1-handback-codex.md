# barfit4, stage 1: the hand-back (Codex, gpt-6.3-astra, high effort; 20:34 to 20:53 on 2026-12-14)

Session `01a277fa-fb02-7981-9d59-5564cd53be9a`, worktree `.worktrees/new/port1`, branch `barfit4` at `d04536fa`. No source changed, nothing committed. The last message first, then the report as written (its links point into the session's folder; the files kept are in `barfit4-stage1-evidence/`).

## Last message

[Stage 1 report](</private/tmp/claude-501/s/283008210176/scratchpad/codex/barfit4/report.md>) · [Measurement folder](</private/tmp/claude-501/s/283008210176/scratchpad/codex/barfit4/>)

**A. The closing sentence — 492 states**

359 had no closing sentence. Of 133 that did, 25 omitted only the selected row, 17 omitted that row and others, and 91 omitted only other rows.

The 42 self-references include Linear Patterns, failed Fillets and Chamfers, Sketch 3 with changed edges, and the reversed bracket. All 199 clicks on omitted rows exposed their detail in Properties. The bar stayed identical after 22 clicks. Eleven closings included an owner without a visible notice mark.

`StatusPieces` loses row identity. The repair is medium-sized, carrying owners through composition and choosing the closing words during fitting.

I propose these three endings.

- **All selected** — “More in Properties for this row”
- **Some selected** — “More in Properties here and on other marked rows”
- **None selected** — “More in Properties for the marked rows”

Where a mark is absent, name the destination or give it a visible mark.

Pattern Counts 6, 12 and 50 produced notices of 384, 940 and 4,474 characters. Grouping identical consecutive omissions could reduce each to two lines at 760. I left `patterns.rs` untouched.

**B. Finish Sketch — 410 cells**

120 whole readouts, 13 cut, 141 missing despite available room, one legitimately unable to fit, and 135 inputs that kept editing open.

Both by-hand cases reproduced. Of the 141 missing readouts, 31 were created and subsequently cleared by health recomposition or a worker report at `refresh.rs:302`. The other 110 were never created on row-click and feature-command exits.

A further fault surfaced at all three widths. A positive face answer preserves the readout but silently removes three failed-row notices.

The repair should retain the readout with the completed sketch’s answer through subsequent worker updates. Medium-sized for explicit Finish, larger across every exit.

**C. Receipt cost**

I ranked 57 live examples. The longest twenty all used two lines and left no navigation hint. With three failures, one first omitted Fillet 2, eighteen Fillet 3 and one Fillet 4. Arbitrary names and paths prevent an absolute ranking.

Seven receipts repeated a feature name. Saying it once recovered the third notice in BJ’s Chamfer case and increased its hint from zero to 98 points. This is a small formatter repair.

**The tables** already expect A’s misleading ending. For B they settle the marked document before Finish or inject worker state downstream of the real input.

All 196 hidden windows quit normally and were confirmed gone. The tree is clean at `d04536fa`. No source changes, commits or remaining processes.

## Report

# barfit4 · stage 1 · 14 December 2026

Measurement on local branch `barfit4` at `d04536fae6f4fcc38c60e172be3aa846f84e6f50`. Release app and client built here offline, four jobs and four test threads. Hidden Metal windows, 820 points high. No tracked file changed and nothing was committed. The decisions file in this checkout ends at N-353. N-350 and Architecture describe the port, N-351 records BJ. N-289 is the earlier release closure, with the panel rule in the roadmap, N-283 and the subsequent bar work.

**For the ruling** I would tie the closing words to the row actually shown in Properties, keep a readout with the answer to a completed sketch until the next independent input, and name the created feature once. A fourth observation matters to the second rule. A positive face answer drops the entire list of failures even at 1320. Keeping the readout alone would leave that hole.

## A · Where to read the rest

[Every state](A.tsv) gives the actual words, the selection, the owners of omitted pieces, which have no notice suffix in the tree, whether a click changes the bar and which details come back on it. [The 199 individual clicks](A-clicks.tsv) give the resulting words. [Properties](panels.tsv) gives the target text and bounds. These are observations on copies of documents under [parts](parts/), with inputs and frames under [windows](windows/). The counts below exclude the separate Count field and control probes.

| Width | States | No closing words | Only current row omitted | Current and others | Only others |
|---|---:|---:|---:|---:|---:|
| 760 | 164 | 88 | 12 | 15 | 49 |
| 1000 | 164 | 123 | 7 | 2 | 32 |
| 1320 | 164 | 148 | 6 | 0 | 10 |
| All | 492 | 359 | 25 | 17 | 91 |

| Rows probed per file | States | No closing words | Only current | Both | Only others |
|---|---:|---:|---:|---:|---:|
| 1 | 168 | 120 | 24 | 0 | 24 |
| 2 | 150 | 123 | 1 | 8 | 18 |
| 3 | 117 | 85 | 0 | 7 | 25 |
| 5, extra reversed bracket | 57 | 31 | 0 | 2 | 24 |

A row here can have a failure, a wait, a count or a change notice. The number of pieces can differ. The lost-edge sketch and its waiting extrusion share one health sentence. The bracket has four change notices and one full Hole count shown on selection. The other files cover one or three failed Fillets, Fillet plus Chamfer, a measured oversized Chamfer, one split sketch edge, a sketch with two changed edges, shallow and long pattern misses alone and followed by failures or a disconnected Union. `fixtures.py` and `extras.py` show the changes to the by-hand copies and BJ's stack. `lost` gives the former Line 1 a new curve ID. It actually says “Extrude 1 edge (Line 1 / end) is gone.”

At each width I took the opened file with no selection, an ordinary row, each affected row, Fit with that row still selected, selecting it again, cleared selection, and a new sketch open. A case is a distinct history and width, including equal displays. The same window was resized across the widths. I then replayed the transitions at the target width, including fresh openings. In all 199 the starting words, ending words and panel text matched. [Counts and names](astats), [replay checks](summary.out).

**The 42 self-references** are 25 outright wrong directions and 17 incomplete ones. In the latter there can still be something to do elsewhere. Here “trio” means select, Fit with the selection retained, reselect. P is Linear Pattern 1 at the indicated Count, F is Fillet 2, C is Chamfer 3 and U is Union 1.

* Only current, 25. P6 and m3 (Sketch 3, ends elsewhere and split), each trio at 760. P12 and P50, each trio at all three widths. P6F, Fit on F at 1000.
* Current and others, 17. At 760 the P trio and Fit on every other affected row in P6F, P6FC and P6U. At 1000 Fit on F and C in P6FC. At 760 Fit on Sketch 4 and Fillet 1 in reverse.
* Only others, 91. Nothing selected in 28, ordinary row in 14, another probed row in 49. The last group already includes people on a marked row whose own words are present. “A marked row” gives them no way to identify which other one. In the open sketch the health is withheld upstream in all 51 states.
* Separately, a real Count field edit from 3 to 6 with spacing 50 reproduced “Count 6. There is more: select a marked row in the tree to read it” at 760 with the pattern still selected. At 1000 and 1320 the notice fits. See [the narrow frame](windows/count6/after.png).

**What a click buys.** Of 199 omitted-owner visits, 177 changed the bar and 22 left it identical. Only 121 put the target's own detail back on the bar. All 199 exposed that detail in Properties. A panel can explain a failure and its repair without repeating the part-level “Showing Box 2” or the wait count. Selecting a different row recomposes the status and can displace another piece. The 96 row-by-width panel checks found the complete detail, including all copy numbers. P50 required scrolling at every width. [Count 12](windows/A-P12/select0-760.png) fits the panel at once. [Count 50 scrolls](windows/scroll50/760-6.png). The text node is whole even when its visible rectangle is clipped. I checked node contents, bounds, scroll positions and representative GPU frames, not every glyph by eye.

**Marks are not guaranteed.** In 11 of the 133 closings at least one omitted owner has no notice suffix, seven in P6U and four in reverse. A separate [zero-mark example](windows/unmarked/row.png) has a long sketch summary followed by selection of Box 1. Only the disconnected Union is left out. There is no marked row to select. [Selecting the Union](windows/unmarked/union.png) gives “The bodies do not touch”. A caption can also be ellipsized before the mark is legible. A rule that simply says “another marked row” still fails.

### How the closing words are made

* `combine/tree.rs::marked_rows` walks headings and rows. The marks are RolledBack, Suppressed, Waiting, Checking, Idle, Failed, Building and Built. `tree_rows` also decorates rows with counts, unheld ends, hole specs, fixed placement and exact-build state. A suffix alone does not imply a health message.
* `health.rs::health` excludes headings and withholds health while editing or answering a deletion/discard question. It emits a part sentence for failures and waits, then short notices on Built or Building rows in tree order. It counts beyond three named parts and three named notices. A failure can own several waits or share the piece with other failures. A full count comes from `own_notice` for the acted-on row, or selection. Idle repeats and suppressed/rolled rows do not generate short health just by having that state.
* `combine.rs::row_notice` covers partial hole or copy counts, changed or split edge ends, an ineffective or disconnected repeat, unchanged combination tools, disconnected bodies and a split cut. A failure's own measured omissions are already in `commands/repair.rs::failure_text`. Density is panel information. `selection.rs::gesture_status → with_row → split_row` moves a picked row's words ahead of health, with Holds suppressing duplicate content. A failed hole repeater can instead become the receipt itself. A selected row's health and its panel need not use identical words.
* There is only one producer of the literal in production. `refresh.rs:47–67,233–244,462ff` builds `StatusPieces` from the receipt (including earlier answers, idle words, hint or cancellation), the split row, health, own counts, then worker events. Commands, fields, Save/Undo/Redo, selection, receipt replacements, deferred answers, worker reports and health recomposition converge here. `parts.rs::part_hover` carries these pieces through prefix, tip and restore. Resizing or changing the hint refits them. Plain writes and substituted file/close texts have no pieces and cannot synthesize the sentence.
* If the entire message fails, `fit_status` tries successive prefixes, reserving `STATUS_MORE` after worker words while any row is missing. It stops at the first miss, even if a later small piece would fit. `joined` knows only strings and a count. `cap_status` can still shorten the closing words or remove them entirely. See [a long row exit](windows/bareunion/row.png) and [a 300-word rename](windows/limit3/huge.png). No previous label width or bad wrap is needed.

**Proposed words**, with the old closing sentence measuring 333.48 points. Use the remaining owners after each candidate prefix, including grouped owners. Prefer actual short row names where those make the destination clearer.

| Omitted owners | Closing words | Points |
|---|---|---:|
| All on the row shown | More in Properties for this row | 182.20 |
| Some on it | More in Properties here and on other marked rows | 302.23 |
| None on it | More in Properties for the marked rows | 235.23 |

Use singular for one. Where a mark is absent, name the target by a short unambiguous tree location, for example “More in Properties for this row and the Union in Part 1” (322.95 points). Alternatively give every omitted owner a visible mark independent of caption clipping. A tool's picks, a heading sharing an ID and a multi-selection are not proof its Properties are shown.

**Size** is medium. Carry owner IDs or owner sets from health, own counts and selection through EditStatus and StatusPieces, use the actual Properties row and role on each refit, invalidate on its change, keep this metadata through hover and worker updates. Enumerate candidate prefixes longest first since the closing cost now changes with the owners. No need to change layout. One function can choose the words at join time. Several producers must retain identity. Universal marks would also require tree work. Test from row kinds × notice sources × selection before/after × width × receipt/worker order. Assert the destination against the actual drawn row and scrollable panel, including duplicate names, multiple failures per part, grouped counts and the unmarked Union.

### One sentence per omission

[Exact notices and line counts](patterns.tsv) use spacing 50, two holes cut. Count includes the seed. Character counts exclude the feature prefix and the panel's final stop. The three line counts are the uncapped notice alone in Makepad at 760, 1000 and 1320.

| Count | Off part | Characters | Lines |
|---:|---:|---:|---|
| 6 | 4 | 384 | 4 / 3 / 2 |
| 12 | 10 | 940 | 8 / 6 / 5 |
| 50 | 48 | 4474 | 37 / 28 / 21 |
| 8 | 6 | 568 | 5 / 4 / 3 |
| 14 | 12 | 1126 | 10 / 7 / 6 |
| 52 | 50 | 4660 | 39 / 29 / 22 |

`crates/engine/src/hole_copies.rs` supplies the reason on each LeftOutCopy. `app/src/patterns.rs:789–869` filters by owner. `omission_words` maps each record through copy/entry naming and the point or coincidence description. `hole_count_words` joins all of them. Each additional one-digit copy costs 92 characters including its separator, two-digit 93. This is shared by sketch drills and copies, including circular, grid, mirrored and coincident cases and failed holes carrying omissions. Repeated cuts/Ribs without hole records get a summary. Unheld ends have a separate per-edge sentence path (`unheld_notice`, model `unheld_words`), already grouping repair instructions by kind. Combination reasons are bounded. Idle additions group by suppressed seed. Motion and revolve events can repeat per anchor or feature outside the row notices.

A future local change in the omission formatter could group consecutive identities with identical reasons and advice. Preserve each different landing, point, angle, grid coordinate and target. For these linear examples only, “Count 6. Linear Pattern 1: 2 of 6 holes cut. Copies 3–6 land off the part and remove nothing. Check the pattern’s spacing, count or plane” prices at 2 / 1 / 1 lines for Counts 6, 12 and 50 with the numbers adjusted. This is a text measurement only. No changes to the copy naming work in progress.

## B · When the readout disappears

[315 core cells](B.tsv), [50 new drawing and repeat cells](B-hand.tsv), [extra routes and worker frames](B-extra.tsv). Each includes the status, visible readout, its line, rows used and free, and the line and text possible under N-330. “Lost” means there is room for at least a complete first token with an ellipsis. The early worker frames are evidence of a transition, counted only at settlement. Counts use one result per action and width, including the repeat controls.

| Input or final event | Cells | Whole | Cut | Lost with room | Cannot fit | Still editing |
|---|---:|---:|---:|---:|---:|---:|
| Escape, Return, Save | 135 | 0 | 0 | 0 | 0 | 135 |
| Toolbar Finish, core | 45 | 34 | 2 | 9 | 0 | 0 |
| Same sketch finished again, core | 45 | 40 | 5 | 0 | 0 | 0 |
| Different tree row | 45 | 0 | 0 | 44 | 1 | 0 |
| Extrude | 45 | 0 | 0 | 45 | 0 | 0 |
| New outline and open path, first | 25 | 10 | 2 | 13 | 0 | 0 |
| Same drawing again | 25 | 21 | 4 | 0 | 0 | 0 |
| Late Revolve report | 9 | 0 | 0 | 9 | 0 | 0 |
| Same sketch after report, again | 9 | 9 | 0 | 0 | 0 | 0 |
| Seven more feature routes | 21 | 0 | 0 | 21 | 0 | 0 |
| Positive face answer | 6 | 6 | 0 | 0 | 0 | 0 |
| Total | 410 | 120 | 13 | 141 | 1 | 135 |

Of 141 lost, 81 had two free lines, 34 had one, 14 had room for all the words on line three and 12 for a cut on line three. Of 120 whole, 29 used line one, 57 line two and 34 line three. All 13 cuts were on line three. The single no-fit, `B-latefull-1000/row`, ends the third row at 942.68 of 981 points. The gap takes 4 and “Sketch…” needs 52.09. That absence is correct.

**How the core is made.** Each of the three widths × fully constrained circle, free circle (3), circle plus path (7) × five histories × seven actions. The histories are plain document (no health), prior Fit receipt, settled Count 3, settled three failed Fillets, and Count 6 rebuilding after drawing and undoing a circle. No truly empty live status was available. The sketch tool has its own words. Notices on the document are intentionally absent while editing. Each case records the actual previous text. In the core order, Save immediately precedes the first Finish on plain, one and three. Fit and Undo explicitly replace it in the other two. The repeat starts from the plain Pick cue, and the drawing runs from Escape’s receipt. The late run starts the next action before the pattern has replied. The repeat makes no edit. Only Save to the current private file was used. At small widths I invoked toolbar buttons by their remote accessibility press even when outside the visible toolbar.

**31 readouts made and then cleared.**

* All nine late core Finishes. The other 36 first Finishes retain their text, including the 18 with stable notices. A marked row by itself is insufficient.
* All 12 new P3 and P6 drawings, one and six circles, one path, all widths, plus the separate Sketch 6 reproduction. Escape kept the open chain. Six plain and six three-failure controls retained a readout. Snaps changed some control freedoms, recorded in the table. The two by-hand cases share the same cause. Compare [Sketch 3 at 760 with 24](windows/hand-P3-760-6/first.png) and [again](windows/hand-P3-760-6/repeat.png), [Sketch 6 at 1320 with 7](windows/hand-byhand6-1320-1/first.png) and [again](windows/hand-byhand6-1320-1/repeat.png). Each early UI tree contains the complete readout. At 760 the settled P3 summary uses two lines and leaves a third, at 1320 one and leaves two.
* Nine genuine worker events, independent of row recomposition. `event.py` uses the projection construction in `crates/model/tests/plane_projections.rs` with an extruded rectangle as support. In the rectangle's editor select Line 3, type Height 14 for 10, click Finish so the field enters on blur. The dependent Revolve answers “The profile moved off the axis. This revolve now has a bore”. At each width, fully constrained, free and mixed, the readout went from whole to absent. [Early](windows/eventfull1000/finish.txt), [after](windows/eventfull1000/after.png), [again](windows/eventfull1000/repeat.png).

`actions.rs:168 → sketch_ui.rs::sketch_command` remembers the ID only for explicit Finish. `features.rs::finish_sketch` takes the editor, completes any chain and makes the summary. `sketch_status` publishes that summary, then gets the freedom and `dimensions::state_note`, installs the readout, hides the hint and refits. The Properties cache in State is separate. A new edit can have no current count yet. On delivery, `replies.rs::take_built → publish_notices` calls `compose_status` for changed health or `build_status` for an event. Refresh after an edit can also compose. Both reach `show_edit_status → show_status_keeping`. At `refresh.rs:302` every such write sets the readout to None and restores the hint. The fit correctly prices what remains. On the second Finish the count already participates in the first publication, unchanged health causes no further write and the bore report is not generated again.

**110 missing readouts never made.** The 44 row clicks with room are all core row clicks except the no-fit above. `picks.rs::pick_item` finishes the old sketch, selects another row and calls `status` on the combined receipt, queuing only a face hint. Clicking the same edited row returns early. The 45 Extrudes and all 21 supplemental exits likewise never install a note. Extrude, Extrude Cut, Revolve and Revolve Cut use `make_feature_at_depth → finish_sketch_for_feature`. Rib goes through `start_sections`. A valid Hole uses `commands.rs → finish_sketch_for_hole` or the held pick's `commands/picking.rs::finish_picked_hole`. Sweep and Loft first gather another sketch, then Return in the picker starts the job and `sections/editor.rs::build_picked_sections` finishes the editor. These paths either discard the summary or pass no finished ID. A later job receipt is another normal write. In [the route runs](routes.out) Revolve, Hole, Loft and Sweep were made. The two cuts and Rib refused after closing the editor. An earlier refusal, such as no points for Hole or a missing axis needing a pick, can leave it open.

**135 non-exits.** `sketch_ui.rs::sketch_key` and `sketch_tools.rs::escape/close_with` handle the draft, picks, field or outline. Plain Escape and Return did not finish the editor, nor did Escape on the live path. Return in a command picker is a different route. Save keeps the editor by N-297/N-320. A command blocked by `blocks_in_sketch` also leaves it open. Deletion of an empty sketch, losing the edited row in refresh, and replacing a document are teardown paths with no surviving finished sketch to describe.

**The opposite failure.** In six face probes Finish on a free XZ circle at the top of the box gave the separate-body hint and kept the readout. In the three with failed rows, all three notices disappeared, without even the closing words. See [before](windows/face3/loaded.txt) and [after](windows/face3/answer1320.png). `take_sketch_hint` calls `write_status` on the positive answer. That bypasses the reset but writes only the new summary, without the pieces. A negative answer writes nothing. Conversely the normal writer cancels a pending face query. These are two reasons to keep a single owner for the answer.

**Size** is medium for explicit Finish and larger across exits. Make the finished sketch's identity and note part of the logical answer. Capture a surviving editor's transition once, before another row or feature takes over, and attach it to that command's answer through deferred input, feature completion, face substitution, health and worker updates. The face reply should replace just the summary. Expire it on an independent action or invalid identity, not on a redraw or another take. Include note changes in fit invalidation. Do not simply remove line 302. It clears unrelated old answers too. Keep N-330's geometry. On feature exits Properties may now describe a different item. The old no-fit justification that Properties always repeats the sketch note needs that qualification.

The test should start at the window's actual input dispatch, generate tool and draft states × sketch state × exit route × notice classes × order of final answers × widths, and include a field entered by pressing Finish. Hold and release genuine results deterministically in tests. Assert the editor transition, saved sketch, checked numeric freedom, full receipt and row owners, first draw, final draw and next independent input. Include the opposite face case with other failures and test early refusals separately from refusals after closure.

## C · What the receipt costs at 760

There is no input-independent top twenty. `fields::apply_field` includes the entered name, `selection/words.rs` can join a list of names, Save includes the path and what is in hand, and `EditStatus::receipt` can join earlier answers. A separate 300-word rename measured 26 lines before capping. [Zero](windows/limit0/huge.png), [one](windows/limit1/huge.png) and [three](windows/limit3/huge.png) all show the three-line prefix and ellipsis. No room even for the closing sentence. Counting arbitrary longer names would let one maker occupy all twenty places.

I ranked **57 distinct live examples** by unwrapped font advance, using names from the by-hand plate, normal generated names and the private paths, with the artificial 300-word stress case kept separate. [Full ranked words, sizes, maker, hint and first omitted row](C.tsv). The makers cover the sketch summary, summary plus selection, field rename, tree selection, history, command and picking prompts, picks, edges, cancel, Save with a draft or pending tool, creation and updated finish results. This is a reproducible sample. A short folder path would change the ranking considerably.

The price includes no other rows first, then Fillet 2 alone, then Fillets 2, 3 and 4 from the same failures as BJ's stack. The status has 741 points for layout. A one-line navigation hint gets up to 381 points of 731 minus the status advance, zero below 48. Multiline gives it zero. Fit with rows uses the prefix and closing cost, not a character count.

**Longest twenty** all take two lines alone, leave zero navigation hint and fit Fillet 2 when it is the sole failure. None repeats the feature name. The last column gives the first row lost with three under the same fit. [Replays](C-replay.tsv) include both live marked versions of all twenty. Save during an open chain suppresses health before fitting, so in that live case no notices are offered at either count. Its column is the hypothetical cost if offered.

| Rank | Receipt | Points | First left out |
|---:|---|---:|---|
|1|Long sketch, exit by selecting Box 1|1377|Fillet 2|
|2|Long sketch, Finish|1280|Fillet 3|
|3|Save with Extrude Cut|1237|Fillet 3|
|4|Save with Fillet|1209|Fillet 3|
|5|Save with Chamfer|1207|Fillet 3|
|6|Save with Linear Pattern|1170|Fillet 3|
|7|Save with unfinished Line|1153|Fillet 3|
|8|Save with Mirror|1132|Fillet 3|
|9|Undo edit of long name|1100|Fillet 3|
|10|Redo edit of long name|1099|Fillet 3|
|11|Save with Circular Pattern|1082|Fillet 3|
|12|Save with Revolve Cut|1067|Fillet 3|
|13|Save with Hole|1065|Fillet 3|
|14|Save with Sweep|1064|Fillet 3|
|15|Save with Shell|1029|Fillet 3|
|16|Rename the sketch|1002|Fillet 3|
|17|Save with Rib|1000|Fillet 3|
|18|Save with Sketch on Face|932|Fillet 3|
|19|Save with Loft|903|Fillet 3|
|20|Plane prompt|836|Fillet 4|

Across 57, 33 one-line and 24 two-line receipts. Navigation space was whole for 11, partial for 19 and zero for 27. All 57 fit one failure. With three, 30 kept all, eight first lost Fillet 4, 18 Fillet 3 and one Fillet 2. The first twenty excluding Save first lose 4 in eight, 3 in four, 2 in one and none in seven. These are fit comparisons. The sketch readout can occupy the hint's place, and a tool may supply its own hint.

**Seven repeated names** include the four Created results below and three distinct Redo answers. [Text trials](C-once.tsv) replace only the second subject by a pronoun to isolate the cost, and price a clearer rewrite separately. All four remain one line alone. Numbers are navigation points. The Redo counts use the same name and numeral in identical messages just once across files. Only the approximate Chamfer loses any of the three notices in the current four, and both alternatives recover it.

| Created | Current | Name once, minimal | Name once, rewrite |
|---|---:|---:|---:|
| Fillet 2, lug |151|182|180|
| Chamfer 1, lug |108|161|159|
| Fillet 1, approximate |86|120|228|
| Chamfer 1, approximate |0|98|206|

The two rewrites priced here are “Created Fillet 2. It continues along tangent edges from the pick: 7 edges, 141.115 mm in all” and “Created Chamfer 1. Its extent along tangent edges is unknown on an approximate body”. The literal pronoun trial has two different “it”s and is unsuitable copy. BJ's older “Created Fillet 2” left 381. A single name helps but cannot buy all that back while retaining the run. Redo creation of Fillet 1, Fillet 2 or Chamfer 1 followed by “Selected” and the same name already leaves 381, one line, all notices. Dropping that clause changes no fit. If selection must still be stated, refer to the same item once, and retain a different selection by name.

[BJ reproduction](windows/C-stack-Chamfer/created.png) from the supplied stack, Front, Fit, Chamfer, (577,450), Return, final answer, resize. The final receipt says **Created Chamfer 1** and that its extent is unknown on an approximate body. The window did not refuse creation. It kept Fillets 2 and 3 and dropped 4. [Fillet on the same stack](windows/C-stack-Fillet/created.png) kept all three. The older 381 comparison is BJ's record, no older binary run here.

**Size** is small for the chain receipts. `finish.rs::finish_modifier` prefixes “Created {name}” to `FinishReach::words` which names it again. `unsaid_run` extracts “How far …” from `FinishEdges::stored_words` and prefixes creation again when the answer changes. The failed variant can even name it again in “while … fails”. Give creation its own subject once, use the typed run or reason directly and preserve panel, pre-pick, singular/plural, counts, length, uncertainty and pending wording. No change to `fit_bar` or geometry. History is a separate small change in `picks.rs::history_status` if the rule extends to it. Generate from finish types, direct/tool-first routes in `finish/reach_table.rs`, pick counts, run/no-run, approximate/failed/late results, intervening actions, name lengths and failed-row sets. Assert both immediate and replacement words plus actual visible hint and notices. Include Undo/Redo with same and different selected IDs. Do not replace repeated substrings in arbitrary user names.

## What the current tables hold

**A** is already present. `bar_fit.rs::selected_at_900` uses a real pick and settles it. The Count 9 test edits via `apply_field` plus status and document change, moves through Plane 1, then picks the pattern. It explicitly expects `pieces.joined(0)`, today's bad direction. The reversed bracket expects `joined(2)`. The generic write hook in `write_status_keeping` judges whole prefixes, the cap and line count at fixed widths. Its expected words come from the same join. It never asks whose text went missing or follows the instruction. `bar_history::publish` supplies synthetic strings, fills `receipt_row` and the remaining notices directly, and compares histories of seven makers against a fresh fit. The row IDs and actual selected panel that distinguish the cases are absent.

**B** has stable ingredients but lacks the transition. `bar_fit/readout.rs::PARTS` has full, circle, path, marked and face examples. The marked case settles before Finish. The helper sets input rows, calls State's Edit and then App's Finish directly. The 132 checks deliver the later answer only for the face cases. They do not draw a new chain, end it with Escape, then finish across a changed health take. `bar_history` covers Worker as a synthetic ordinary interruption, and its face table expects ordinary interruptions to retire the readout. Neither crosses a live exit with the arrival of health or an event belonging to that exit, or checks that the face reply kept unrelated notices. The first-draw and grouped-number cases remain valuable. The new table must enter before the editor is closed and before the field blur, row selection or feature press that closes it.

## Evidence, checks and limits

* [Audit](audit.txt), [process ledger](closed.txt), [build](build.txt), [A](astats), [B](bstats), [C](cstats). 196 hidden windows, 506 PNGs. Every process returned 0 after its own remote quit, logged remote quit and was absent from pgrep. The initial caption probe missed a suffixed button and was retried with its real caption. A comparison script failed on a second dynamic source lookup and that run was repeated separately. The first font compilation lacked a manifest path. A setup expression for the event variants and an early read of unfinished evidence also needed reruns. All resulting sets above were verified after completion.
* `driver.py` adapts BJ's local remote helper. `aclass.py`, `cross.py`, `lastwindows.py`, `bclass.py`, `extras.py`, `routes.py`, `event*.py`, `cclass.py`, `compared.py`, `resolve.py` and the control scripts store the inputs and results. Each window has its own private file, data, locks and trace. The supplied by-hand parts and BJ's flat `stack.solid.unchecked` were copied or used as JSON inputs only.
* `font.py` prices text with the release Makepad light Label linked from this build. `measures.py` enumerates whole-word alternatives independently, using the observed status and complete note from the same or control Finish. [Comparison](differences.txt) across 2,570 UI captures found zero line-count differences and one navigation difference over a point, an intermediate 1320 branch Chamfer frame with a 345-point box versus 381 predicted. All 57 ranked 760 observations match. No inference of a final fit from that intermediate frame. Initial immediate comparisons caught unsettled failures and the Line cue replacing Save on resize. I repeated those at the target width with the rows settled or the Save answer visible. All 74 final comparisons in the replay sheet agree with the corresponding offered pieces.
* Coverage is a finite set of documents and histories. No exhaustive ranking over arbitrary names, selected lists or paths, no forced worker crash or all possible delivery schedules, no Cartesian product of every secondary tool with every history, no system file panels, no other platform or old build. The 57 originals were read live. For the corresponding private Save paths the folder names vary slightly across replays. The narrower sample and both marked versions retain the same line and omission outcomes wherever health was offered. Uncapped prices, alternative wording and combinations outside the replay sheet and stack are text measurements. No repair, mutation test, suite or demo run in this measurement stage.
