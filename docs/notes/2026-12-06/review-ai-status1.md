**Not clean.** The rule holds in every status I read against the tree on the window, and review AD's findings 1, 2 and the three "Showing" cases are repaired. What stops it: N-139's notices on the real window come 45 to 60 s after the tree shows them, and an edit made in that time carries them after its own unrelated receipt (Finding 1); "Showing Box 2" is said of a hidden part, new with the branch (Finding 2); and the one-line bar cuts off every part after the first one or two and every notice after them (Finding 8).

# Review AI: `status1` at `63259ed6` (read-only)

Reviewer AI, started 2026-12-06 20:58 (from `date`). Worktree `.worktrees/v016` at `63259ed6`.
Build of the head: `b1-build-head.log` (exit 0, 21:00:03); copied to `reviewAI/bin-head`.

## 1. Review AD's findings, frozen v0.34.1 then head (window, hidden)

Logs: `w/<scenario>-<build>/steps.txt`.

- F1 (twofail, five steps): v0.34.1 "Height 20 mm" with Fillet 1 (failed) in the tree; "Height 2 mm. Fillet 2 failed..." with Fillet 1 unsaid; "Height 20 mm" with Fillet 2 unsaid; Undo x2 "Undo edit to Box 2. Selected Box 1" with Fillet 1 unsaid. Head: every step names every part the tree marks (see steps.txt). REPAIRED.
- F2: v0.34.1 "Hole 1 suppressed. Fillet 1 failed and is left out. Every other feature of Part 1 is built" (Hole 1 (suppressed)). Head: "... Every other feature of Part 1 that is not suppressed is built". REPAIRED.
- Showing case 1 (twofail Box 1 width 10, height 2): v0.34.1 "Fillet 1 and Hole 1 failed. Showing Fillet 1" (Fillet 1 failed); head "Showing Box 1", volume 600 mm3 = the bare 10x2x30 box. REPAIRED.
- F1 replayed on head, Undo/Redo across it: every status names Part 1 and Part 2 exactly as the tree marks them (w/f1-head/steps.txt).
- Hinge (by-hand-11 F5): v0.34.1 "Draft 30 degrees. Extrude 2 and 2 other features failed. Showing Union 1" (Union 1 failed). Head "Draft 30 degrees. Union 1 and 2 other features failed. Showing Extrude 1"; tree marks Union 1, Extrude 2, Linear Pattern 1 failed (3), Hole 1.. rolled back; Extrude 1 panel 14400 mm3 = Union 1 panel 14400 mm3 (the plate). TRUE.
- Link (by-hand-11 F5): head "Opened link-redraw.solid. Sketch 2 and 6 other features failed. Showing Hole 3. 6 features wait for them"; tree: 7 failed, 6 waiting (counted from the rows). Part 1 panel 38230.837 mm3; Extrude 1 panel 38461.744 mm3; difference 230.907 = pi*3.5^2*6 (Hole 3, dia 7 through the 6 mm web). The body on screen is Hole 3's stage (frame w/link-head2/frame.png: the web with one hole). TRUE.
- Two brackets (AD F5 second half; Chamfer 2's mark): window resized to 1500 high so Part 2's rows are in the list: "Chamfer 2 (failed)" is marked; settled "... Chamfer 1 failed and is left out. Every other feature of Part 1 is built. Chamfer 2 failed and is left out. Every other feature of Part 2 is built"; every other row of Part 2 is plain. TRUE. "Checking the input" not seen; seen in passing: "Chamfer 1 failed. <reason>. The features after it are being checked" (form C), then settled.
- AD F3 (an edit that writes no status): not reachable on the window (as AD); the table's WritesNothing column covers it in the harness.
- AD F4: the engineer's fold probe not re-run by me (see section 7).
- AD F5 / N-139 case 1 (enclosure, Hole 1 off then on): see Finding 1 below. NOT REPAIRED on the window.

## Findings, worst first (as found; updated below)

**Finding 1. On the window N-139's notices wait 45 to 60 s after the tree shows them, and an edit made in that time carries them after its own unrelated receipt.** Kind: a notice late, then said of the wrong edit (the class N-139 was written for). CONFIRMED on the window, three runs; the harness cell passes.
- Steps: copy of `by-hand-11/parts/enc.solid`, head build; let it settle (exact check done, 68 s on this machine); Hole 1 > Suppress (row menu); wait; Hole 1 > Unsuppress; read the status and the Mirror rows every 0.2 s.
- `w/n1x-head/steps.txt`: Unsuppress +0.0 s "Hole 1 enabled"; +1.6 s the tree "Mirror 1 (2 of 2 cut)"; +2.5 s "Mirror 2 (4 of 4 cut)"; status unchanged until **+46.1 s**: "Hole 1 enabled. Mirror 1: 2 of 2 holes cut. Mirror 2: 4 of 4 holes cut". No row read "checking" or "being built" in that time, and the remote's `settled` was true.
- `w/n1w-head/steps.txt` (watch 40 s) and `w/n1w-head2/steps.txt` (watch 60 s): the status stayed "Hole 1 enabled" to the end of each watch with both counts in the tree.
- `main` 9e8ca03a (`w/n1w-main/steps.txt`): "Hole 1 enabled. Mirror 1: 2 of 2 holes cut" at +1.3 s (Mirror 2 never). v0.34.1 (`w/n1-v0341`): "Hole 1 enabled".
- The engineer's own plain window run on d214d3c1 (`status1/win-status1/window.txt`) also settled on "Hole 1 enabled"; the full sentence in its hand-back came from a trace build "waiting for each settle" (`enc-settled.txt`).
- An edit made before that settles (`w/n1y-head/steps.txt`): Unsuppress, then 5 s later Sketch 6 (a top-level sketch, not in the part) renamed "Sketch Z". +0.0 s "Renamed to Sketch Z"; the tree's counts back at +1.4/+2.5 s; at **+62.5 s** "Renamed to Sketch Z. Mirror 1: 2 of 2 holes cut. Mirror 2: 4 of 4 holes cut". The counts the rename did not change are said after its receipt: the symptom N-139 was written against ("other rows' unchanged counts appended to an unrelated receipt"), here by the rule's own clause for an edit made before the last one settled, which on this window is any edit made within about a minute.
- Reading: `State::settled` (health.rs) waits for `root_builds.pending` and `nested_builds.pending` to empty, which on the window includes a long build the tree does not show. SUSPECTED that it is the exact build of the part; not established. A further edit made before then gets these counts after its own receipt instead (by the rule's "last state that did settle").

**Finding 2. "Showing Box 2" is said of a part that is hidden.** Kind: a sentence not true of the screen (small, words). CONFIRMED on the window.
- Steps: copy of `twofail.solid`; tick Part 2's visibility box off. Status: "Hidden Part 2. Edge. Round failed and is left out. Every other feature of Part 1 is built. Fillet 2 failed. The face of Box 2 is 2 mm wide beside this edge. A 3 mm fillet needs 3 mm. Showing Box 2" (`w/item4-head/steps.txt`). Nothing of Part 2 is on the screen.
- The table's Hide column and the orders round "a failing part that is not shown" accept it: `shown_body` compares the history's meshes and never reads `visible`.
- On v0.34.1 and main a Hide wrote its receipt alone, so this sentence is new with the branch.

**Finding 3 (small). While Delete's question stands the status is the question, and the tree's failures are not said.** CONFIRMED: `w/cross-head`, `w/item4-head` ("Delete Part 1 (Hole 1) together with Box 1 and Edge. Round?" with "Edge. Round (failed)" in the tree). Cancel brings the health back ("Delete cancelled. Nothing was deleted. Extrude 1 failed. 12 features wait for it"). A question, arguably right; listed because item 2 asks for every such place.

**Finding 4 (small, by design in the code, not in N-137). While a sketch of a failing part is open, the part's failure is in the tree and not in the status** (`health.rs`, the `editing` filter). `w/skedit-head`: Edit Sketch on Sketch 1 of the bracket with Chamfer 1 failed: every sketch status is the sketch's words alone; Finish Sketch adds "Chamfer 1 failed and is left out. Every other feature of Part 1 is built". N-137 point (ii) has no such exception; the architect's call whether it is one.

**Finding 5 (small). Delete's hint is dropped whenever any part fails** (`EditStatus::receipt`: the hint only while nothing follows), and `delete_hint_shown` is set at once, so a designer whose first Delete is in a document with a failing part never sees "Shift+Delete removes the whole part". Read, not run.

**Finding 6 (small, test strength). The table's receipt check reads the receipt from the code under test** for Suppress, Delete, Roll Back/Forward, Hide/Show and Undo/Redo (`receipt(app)` = `edit_status.answer`), and the oracle skips the receipt check when it is empty. A lost receipt in those cells would not be seen.

**Finding 7 (small, item 6). One search of a sentence stays that the hand-back does not list:** `publish_answer` (`refresh.rs`) drops the tool's notice when `text.contains(notice)` (moved from `visit/notice.rs`). A receipt holding those words (a row renamed "Fillet cancelled") loses the notice. Not run.

**Finding 8 (medium: a failure not said where the designer reads it). The status bar is one line; with the health after every receipt, the parts past the first one or two, the count of further parts and every notice after them fall off the window.** CONFIRMED on the window (frame).
- Steps: `reviewAI/parts/fivefail.solid` (five parts, each Box 40x2x30 with a 3 mm fillet that fails; made from twofail's Part 2 by a script), opened on the head at the window's own size. Frame `w/five-grab/frame.png`: the bar ends "...Fillet 2 failed. The face of Box 2 is 2 mm wide beside this edge. A 3 mm fillet needs 3 mm."; "Fillet 3 failed ... Showing Box 3. 2 more parts have failed features" is in the label's text (`w/five-head/steps.txt`) and not on the screen, and the bar's hint is pushed off.
- `status := Label` in a `Bar` (`app/src/layout.rs:454`), one line, no wrap. N-139's notices come after the health, so in a document with a failing part they are the first thing cut.
- On `main` the same clipping happens at open (every part named there too); what is new is that every receipt now carries every failing part's sentence.

## 2. One function

- `State::marked_rows` (`combine/tree.rs`) is the one place a row's mark is decided (`State::mark`: rolled back, suppressed, then from `failures`: waiting / checking / failed, else building / built). `tree_rows` maps its output to the list's text; `State::health` groups the same rows by part. `build_failure_status`, `waiting_count(s)`, `failing_items`, `Sayings`, `install_history`'s sentence, `new_build_detail`, `report_combination_notices` are gone (diff read).
- Other places that still make a sentence about a failure, each from `failures`, not from the marks: a selected row's receipt (`gesture_status` -> `failure_text`, which sets `Holds.failure` so the health leaves that part's sentence out when it is the part's only cause; the part's "N features wait for it" is then dropped too); the Edges line of a Fillet/Chamfer being changed (`edge_edit.rs`, `says_failure`); the Properties panel's note; `export.rs`/`finish.rs` refusals. None contradicted the tree in what I ran.
- The tree showing a mark the status does not say, on the window: while a sketch of that part is open (Finding 4); while Delete's question stands (Finding 3); past the bar's width (Finding 8). The status naming a row the tree does not mark: not found (oracle checks, plus every window step above).

## 3. Each form of the health against the tree (window, head)

| Form | Where reached | Claim | Held? |
| --- | --- | --- | --- |
| A "X failed and is left out. Every other feature of P is built" | twofail opened (Part 1); brackets (both parts) | rows of P other than X plain | yes |
| A "... that is not suppressed is built" | twofail, Box 2 h20, Hole 1 suppressed; bracket rolled back, Union 1 suppressed | others plain or suppressed | yes |
| A "... before Cut 1 is built" | bracket rolled back at Cut 1, Chamfer 1 15 | others plain or rolled back, Cut 1 rolled back | yes (`w/rb-head`) |
| A without claim (rows waiting / checking) | seen only in passing | - | not reached settled on the window |
| B "X failed. reason. Showing Y" | twofail Part 2 (Showing Box 2); s1 (Showing Box 1, 600 mm3 = bare box); hinge (Showing Extrude 1, 14400); link (Showing Hole 3, 38230.837 = 38461.744 - 230.907) | Y plain, body on screen Y's | yes, except a hidden part (Finding 2) |
| C "X failed. reason" (body kept) | `parts/lone-draft60.solid` (Sketch 1 + Extrude 1 drafted 60) opened | - | says nothing of the body; the window shows an undrafted L body at open on head and on v0.34.1 alike (frames `w/lone-*/frame.png`): not this branch's |
| C "X failed. N features wait for it" | `parts/bracket-draft80.solid` (Extrude 1 draft 60): "Extrude 1 failed. 12 features wait for it" | 12 rows read "(waiting for Extrude 1)" incl. Plane 1 | yes |
| C "...Nothing of P is shown" | not reached on the window (only by the engineer's Intersect test) | | not run on window |
| C "...The features after it are being checked" | seen in passing (brackets, bracket Chamfer 15, twofail rename) | rows "(checking)" at that moment not captured | transient |
| D "R waits for C" | not reached | | not run |
| "N more parts have failed features" | `parts/fivefail.solid`: 5 failing: Fillets 1,2,3 named + "2 more parts"; Box 5 repaired: "1 more part"; Box 1 repaired: 2,3,4 named, no count; Box 3 repaired: 2,4; Undo: 2,3,4; Fillet 2 suppressed: 3,4 | the tree's first three | yes (but Finding 8: off screen) |

## 4. Nothing outlives its cause, nothing unsaid (window, head)

- Repaired by an edit of the same part with another part failing: twofail Box 2 h20 -> Part 1 still said (F1). Repaired by an edit that removes a cause in another top-level row: `bracket-draft80` Extrude 1 draft 0 -> "Draft 0 degrees. Hole 1: 4 of 4 holes cut", Plane 1's wait gone with it (`w/cross-head`). No cross-part repair (a part whose failure is mended by editing another part) was built: not run.
- Failing part deleted: `bracket-draft80`, Part 1 > Delete 14: "Deleted 14 rows: ..." and no health (nothing left); Undo: "Undo deletion ... Selected Part 1. Extrude 1 failed. 12 features wait for it". Right.
- Failing row suppressed, then switched on: "Edge. Round suppressed. Fillet 2 failed..." then "Edge. Round enabled. Edge. Round failed and is left out ..." Right.
- Undo/Redo across each: right in every step I ran (f1, item4, cross, rb, five).
- Roll Back above the failure: "Rolled back to before Edge. Round. Roll Forward shows the whole part. Fillet 2 failed ..." (Part 1 unmarked, not said); Roll Forward: "Rolled forward to the whole part. Edge. Round failed and is left out ...". Receipts kept (N-137 (i)). Right.
- An edit that writes no status: none found on the window (as AD); harness only.
- File opened with failures: twofail, brackets, link, fivefail, bracket-draft80: the "Opened" line names every failing part. Right.
- Part hidden while it fails: Finding 2.
- Rename of a failing row to a name with a full stop ("Edge. Round") and a name inside another ("Edge" beside "Edge. Round"): each said whole, Undo/Redo right (`w/item4-head`).
- Two parts failing alike: the two brackets (window) said both.

### 4a. The sketch tools beside a failing part

- New sketch (Sketch Top) while Part 1 fails (bracket, Chamfer 1 15), `w/sknew-head`: every sketch sentence whole and first, the health after it once: "Line: click the corners. Return closes the outline. Chamfer 1 failed and is left out. ..."; "Segment 25 mm, horizontal, 1 corner. The point goes on the Horizontal axis, at (25, 0); hold Alt to place it free. Chamfer 1 failed ..."; "2 corners. A click here places nothing: move the pointer to the next corner. Chamfer 1 failed ..." (a second click on the same place too); Escape "Kept as an open path. An outline must be closed to extrude. Chamfer 1 ..."; Finish "Sketch 5: 1 path, no closed outline. Chamfer 1 ..."; Undo/Redo the same. Never in the middle of the sketch's words.
- Edit Sketch on Sketch 1 of the failing part, `w/skedit-head`: the sketch's words alone while open (Finding 4); Finish "Sketch 1: 1 closed outline and 1 path. Its feature uses this sketch. Chamfer 1 failed and is left out ..."; Undo the same with the health.
- Typed sizes and Undo in a chain (`w/sktyped-head`): typed 30 Return: "Segment 5 mm, horizontal, 2 corners. The point goes on the Horizontal axis, at (25, 0); hold Alt to place it free. Chamfer 1 failed ..."; typed 12: "Segment 8.616 mm at -104.036 degrees, 3 corners. Chamfer 1 ..."; Undo in the chain: "Sketch 5 is as it was opened. Finish Sketch before undoing earlier steps. Chamfer 1 ..." (the sketch's words are sketch9's; whole, the health once after them).
- Not run: a sketch edit that repairs or breaks the later feature.

## 5. The notices (N-139)

- Case 1 (enclosure, Hole 1 on): the harness cell passes (engineer's logs; mine in section 10). On the window: Finding 1 (said 45 s late, or after a later unrelated receipt). Before: v0.34.1 "Hole 1 enabled"; main 9e8ca03a "Hole 1 enabled. Mirror 1: 2 of 2 holes cut" at +1.3 s.
- Case 2 (Chamfer beside a Hole of four), window (`w/n2-head`): bracket opened, Chamfer 1 size 2: "Size 2 mm" for the whole 90 s watched, with "Hole 1 (4 of 4 cut)" back in the tree at +2.7 s. Holds.
- Case 3 (fifth point under a Hole): harness only. Not run on the window.
- A notice that appears with the edit, on the window: `bracket-draft80`, Extrude 1 draft 0: "Draft 0 degrees. Hole 1: 4 of 4 holes cut" (Hole 1's count appeared: said, right by (b)); Undo/Redo the same.
- A document just opened: no notice said at open (enc, bracket, brackets: "Opened X" alone or with the health). Right by the `opened` flag.
- How the tables compare: `every_order` in `health_table.rs` and `orders.rs`'s `every_order` push the whole label text and compare it with the first order's, nothing stripped (the `notice` strip in `orders.rs` is gone; diff read).
- More than three changed notices: not reached on the window or in the table (the code counts the rest: `NOTICES_SAID = 3`, "N more rows have new notices"). Not run.

## 6. What still searches or compares text (read)

| Place | What | Can a name or reason break it? |
| --- | --- | --- |
| `refresh.rs` `publish_answer` | `!text.contains(visit_notice)` (moved from `visit/notice.rs`; not in the hand-back's list) | A receipt holding the notice's words drops the notice (Finding 7). Small. |
| `commands.rs` feature tool | `edit.message() == shown` (new) | Whole compare; at worst the tool's words become a new receipt. Harmless. |
| `refresh.rs` measurement | label `== previous.status()` | Whole compare. Harmless. |
| `replies.rs` hole repeater | `shown == selection || shown.starts_with("{selection}. ")` | Recomputes the selection's own words only. Harmless. |
| `refresh.rs` name notes | joined into the receipt with `join_status` (a value) | No search. |
| `health.rs` `own_reason` | `trim_end_matches('.')` on a reason | Formatting only. |
| `state.rs` `feature_pick_message` | `trim_end_matches('.')` | Formatting only. |
| `replies.rs` `take_sketch_hint` | writes the label directly (bypasses `EditStatus`) | Not a search; a later take rewrites the status only when the health changes. |

## 9. The window's thread (read)

- `health.rs` reaches no engine call: `BuildError::is_missing_pick`, `Document::part_name`, `shown_row` (a walk down a part's first inputs), `copies_cut` and `change_notice` (cached measures; `shown_volume` reads stored figures). `settled` walks `doc.roots()`; `row_notices` asks every built row's notice, only when settled.
- Per take: `compose_status` makes `marked_rows` once and the health once; `tree_rows` makes `marked_rows` again; `publish_answer` once more per receipt. So about two walks of the rows per take, linear in the rows, as the engineer counted (25/11, 59/28, 71/34 on 12, 32, 62 rows). Grows with takes linearly; no per-answer quadratic term found. The `the_cost_of_one_edit_of_a_thirty_row_part` test passes in my run (its counts are printed only with --nocapture: not read).

## 8. Every changed expectation

| Expectation | Tree at that moment | Right by N-137/N-139? |
| --- | --- | --- |
| v0.10 step 7: "Draft 45 degrees. Extrude 1 could not be built: ..." -> "Draft 45 degrees. Extrude 1 failed. <reason>" | Part 3: "Extrude 1 (failed)", the last good body kept | True (form C with the body kept). The window says nothing of the kept body, as before. Demo not run by me (engineer's r5). The same form on a fresh open (`lone-draft60`): "Extrude 1 failed. <reason>" while an undrafted L is on the screen, head and v0.34.1 alike. |
| Bushing delete: "Removed Fillet 1. Cut 1: The cut removes no material" -> "Removed Fillet 1. Shift+Delete removes the whole part" | the only marked row "Circular Pattern 1 (6 of 6 cut)" (engineer) | True by N-139: Cut 1's notice is the same before and after. Read, not run. Finding 5 for the hint itself. |
| Union at 65 no longer repeats "The bodies do not touch" | Union 1's notice unchanged from 60 | True by N-139 (b): the command moved the tool body, not the Union. Read. |
| Suppressed hub: "... that is not suppressed is built" | a suppressed row in the part | True; seen on the window (F2, rb). |
| Rebuild withdraws a timed-out failure; status "Rebuilding Part 1" | `rebuild` removes `given_up` failures of that root (`combine.rs`), so the row is unmarked and reads as being built | True by reading: the status follows the mark; a second real timeout NOT RUN (no part that takes 120 s of CPU in one exact build was found; `LAST_ALLOWANCE` = 120 s). |

## 7. Each piece put back out; the oracle

- The pieces are switches in the branch's own code (`STATUS1_OUT_EVERY_PART`, `STATUS1_OUT_TRUE_CLAIM`, `STATUS1_OUT_SETTLED_NOTICE`, read in `health.rs` under `cfg(test)`), so no private copy is needed to put them out.
- My count from the engineer's logs (`status1/r6`, `r7`, `r8`, on 6eb18dce, summing every "health table:" line): every part out 574 cells, 232 with faults; finding 1's cell 22 faults. True claim out: 574, 53; finding 2's cell 33. Settled notice out: 574, 6; N-139 case 2's cell 11. Same as the hand-back.
- Not one of the three pieces makes finding 3's cell fail (0 faults in r6, r7 and r8): its repair is the `compose_status` call after an edit (`refresh.rs:306`), which is a fourth piece. Also N-139 cases 1 and 3 do not fail with the settled notice out (everything is then said, so "is said" holds).
- The oracle (`health_table.rs`, `oracle`, `read_tree`, `shown_body`) reads the list's row texts (`tree_rows`) and the histories' meshes, and calls nothing of the health. It shares the marks with the code under test (`tree_rows` is made from `marked_rows`), as the brief asks ("the rows as the tree shows them"): a wrong mark would be invisible to it. It does not read visibility (Finding 2), and the receipt it checks comes from the app for most edits (Finding 6).


## 10. Runs (one heavy run at a time; logs in reviewAI/)

- `b1-build-head.log`: app and remote client, 63259ed6, exit 0.
- `t1-table-orders.log` (63259ed6, `refresh::tests::health_table` and `refresh::tests::orders`): **34 passed, 0 failed**, 4605.84 s, exit 0. Cell counts are printed only by failing tests, so my plain run does not show 574 itself.
- `t2-model.log` (63259ed6): `opens_as_main` **3 passed**; `sketch_file_roundtrip` **7 passed**; exit 0.
- Relied on, not repeated: the engineer's app crate on 63259ed6 (`status1/r15-app-crate-63259ed6.log`, read at 22:18: 1025 passed, 0 failed, 2 ignored; exit 0) and every demo (`r17-demos-63259ed6.log` still being written at 22:18; not read).
- Window: every app started with start.sh in the required form, stopped with `quit`, gone by pgrep (each run.sh line "gone N"). Worktree `git status --short` empty at the end.

## Not run

- The three pieces put out by me (STATUS1_OUT_*): not run; counted from the engineer's r6/r7/r8 logs instead (section 7). Each is about 25 to 30 min here.
- A fourth piece (the `compose_status` after an edit, finding 3's repair): a private copy with it switched (`AI_OUT_EDIT_COMPOSE`, `reviewAI/copy/app/src/refresh.rs:306`) is prepared and not built or run.
- Finding 4's fold guard (the engineer's r9): not re-run.
- A real timeout twice (no part found that uses 120 s of CPU in one exact build); Rebuild read only.
- "Nothing of P is shown" and "R waits for C" on the window: not reached.
- N-139 case 3 on the window; more than three changed notices; the bushing delete and the Union at 65 on the window (read only); the v0.10 demo.
- A cross-part repair (a part mended by editing another part); a sketch edit that repairs or breaks the later feature; Move/Rotate drags (an edit with no receipt).
- The demos on 63259ed6 (the engineer's run was in progress).
- The cause of Finding 1's delay (exact build or history request): not established.
