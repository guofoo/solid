Not clean. This branch brings nothing worse than `main`. S1, S2 and (a), (c) and (e) are repaired, and each table fails with its repair out except (b)'s. Two faults stand, both on `main` too:
- S1's ruling "every failing part is said" holds only for the parts rebuilt by the edit. An edit of one part leaves another part's failure unsaid (on the window).
- A suppressed last row gets "Every other feature of Part 1 is built", which is false (on the window).

# Review AD, second piece: `refreshflake2` at `b0926087` (read-only)

Reviewer AD, 2026-12-06 10:26 to 11:15 (times from `date`).
- Worktree: `/Users/edwardtan/git/solid-new/.worktrees/audit` at `b09260877f0854d64570abac7eb84c4e3e167646`.
- Private copy: `reviewAD/copy2` (`git archive HEAD`, its own target). It has switches that put each repair back out: `AD_OUT_S1`, `AD_OUT_S2`, `AD_OUT_AB`, `AD_OUT_C` and `AD_OUT_E`. It also has a counter `AD_MADE` and the probe module `app/src/refresh/tests/orders/ad2.rs`.
- Frozen `main` for comparison: `main-bin-bc746045`.

Nothing was edited or committed in any checkout.

## Findings, worst first

**1. A failing part that the edit did not rebuild is not named.**
- Kind: status hides a failure. CONFIRMED on the window and in the harness. Not this branch's: `main` has it.
- It is the eleventh session's finding 5, first half. S1's ruling ("the parts whose rows the tree marks failed ... every failing part is said once") is met only for parts whose sentence was made in this revision. `Sayings` is reset at every revision (`history.rs`, `say`), and `part_sentences` returns only parts with a saying of the present revision.
- Window, `by-hand-11/parts/twofail.solid` (a copy), head (log `w2-twofail.log`):
  - Opened: "... Fillet 1 failed and is left out. Every other feature of Part 1 is built. Fillet 2 failed. ... Showing Box 2". Both parts named.
  - Box 2 height 20 (Part 2 repaired): "Height 20 mm". The tree still marks "Fillet 1 (failed)".
  - Box 2 height 2: "Height 2 mm. Fillet 2 failed. ... Showing Box 2". The tree marks Fillet 1 and Fillet 2. Fillet 1 is unsaid.
  - Box 1 height 20: "Height 20 mm". "Fillet 2 (failed)" is unsaid.
  - Undo twice: "Undo edit to Box 1. Selected Box 1". Fillet 2 is unsaid.
- My file `files-two-parts.solid` (bracket and box), head (log `w2-twoparts.log`): Chamfer 1 set to 1 (repaired) gives "Size 1 mm. Hole 1: 4 of 4 holes cut", with "Fillet 2 (failed)" unsaid. Undo then names only Chamfer 1.
- Harness (`r2-ad2-names.log`): three parts fail, then Chamfer 1 is repaired: "Size 1 mm. Hole 1: 4 of 4 holes cut", with Fillet 2 and a third fillet marked failed and unsaid.
- `main` (`w2-showing-main.log`): "Height 20 mm" with Fillet 1 failed, the same.
- Holds the merge? It is not a false sentence. It is a failure left unsaid, which the ruling it claims forbids. The architect's call.

**2. "Every other feature of Part 1 is built" when a row of Part 1 is suppressed.**
- Kind: a false sentence (small, words). CONFIRMED on the window, head and `main` alike.
- Steps: twofail, Box 2 height 20. Then Hole 1 > Suppress (row menu): "Hole 1 suppressed. Fillet 1 failed and is left out. Every other feature of Part 1 is built". The tree reads "Hole 1 (suppressed)".
- Not this branch's: the "left out" form predates it.

**3. The old sentence stands after an edit that writes no status and clears every failure.**
- Kind: a false sentence. CONFIRMED in the harness, as the engineer said. Not shown on the window.
- Harness (`r2-ad2.log`): Chamfer 15 settles. Then Chamfer 1 is set by `apply_field` and `document_changed` with no status write. The status still reads "Size 15 mm. Chamfer 1 failed and is left out. Every other feature of Part 1 is built", and no row is marked.
- Mechanism: `standing` (the label equals `written`) holds, `part_sentences()` is empty for the new revision, and the branch writes only when parts are not empty.
- On the window I tried Suppress (menu), the Delete key, Undo, Redo, Roll Back above the failing row, Roll Forward and Hide. Each writes its own status, and the status was true every time (`w2-noreceipt.log`).
- I found no window edit that writes nothing. Candidates not tried: drags in a sketch, where the sketch has its own label, and the Move and Rotate drags.

**4. Small, test strength: (b)'s table does not hold its repair.**
- With the split and fold of `d5f4a9bd` put back (`AD_OUT_AB`), `two_parts_that_fail_alike_are_both_said_in_every_order` passes: 0 faults in 14 orders. (a)'s table fails 14 of 14.
- Both parts are still named and the fold is the same in every order. The per-part duplicate guard does not see a fold, so nothing in the table reads it.
- The engineer's "6 of 14 as it stood" was measured with the stamp still in place.

**5. Small, words.**
- The batch's notices are carried "until another batch speaks". Round (b) compares settled statuses without "Hole 1: 4 of 4 holes cut", which some orders show and others do not. For that notice the settled status still depends on order.
- A Raw sentence seen in passing on opening two brackets: "Checking the input to Chamfer 2. Press Use Pick, then click the new edges ..." (`w2-twobrackets.log`). It settles correctly.

## 1. S1 to S4 replayed

| Ruling | Result |
| --- | --- |
| S1, two parts in one round | Repaired for the reported case. Opening my two files names both parts on the window ("Chamfer 1 failed and is left out ... Fillet 2 failed ... Showing Box 1"; "... Chamfer 2 failed and is left out. Every other feature of Part 2 is built"). An edit of Fillet 2 that still fails names both. Not repaired across edits (finding 1). |
| S2 | Repaired: the table holds (14 and 14 of 14 with the repair out). `record_failure` no longer answers with another part's summary. |
| S3 | The tables are at the grain of one message: 11, 14 or 16 orders a round, generated from lists. |
| S4 | The receipt rule and `delete4`'s tables stand: 54 of 54 `refresh::` tests pass. |

On the window, Roll Back and Roll Forward drop their receipt when the failure sentence comes ("Rolled back to before Hole 1 ..." -> "Fillet 1 failed. ... Showing Box 1"). `main` does the same.

## 2. Each repair put back out (private copy, `copy2`)

| Repair out | Tables | Faults |
| --- | --- | --- |
| S1 (each take's consequence only from the parts said since the last write) | not shown; three parts; two parts (2 rounds) | 16 in 14; 20 in 16; 16 in 14 and 14 in 14 |
| S2 (a waiting row counted under its own part) | first solid beside another failing part (2 rounds) | 14 in 14 and 14 in 14 |
| (a) and (b) (the split and fold put back, one mechanism) | (a) names with full stops: 14 in 14. (b) two parts alike: **0 in 14**, passes (finding 4) | |
| (c) (the replace of the joined text, as I rebuilt it from `d5f4a9bd`) | receipt holds the count | 3 in 11 (the engineer had 4 corrupt and 7 test reads) |
| (e) (Showing = the root's first input) | box: 22 in 11; hinge rolled back: 11 in 11; link: 11 in 11 | |

Logs: `r2-out-S1.log`, `r2-out-S2.log`, `r2-out-AB.log`, `r2-out-C.log`, `r2-out-E.log`.

## 3. What is still text, in the files named

1. **`refresh.rs:24-40`, `new_build_detail`**: `split_once` and `contains` on the joined consequence, to drop a failure that the receipt already holds.
   - This is text surgery after the join.
   - Guarded: it acts only when the receipt begins with the row's name followed by a space, a colon or a full stop, and holds the row's reason.
   - Possible false result, SUSPECTED and not run: two parts failing for the same reason words ("Two 50 mm fillets need 100 mm"), with a receipt about the second part's row. The fallback `known = reason` is cut at its first occurrence, which is the first part's.
   - I found no window receipt that begins with a row name and holds a reason.
2. **`replies.rs:468`, `standing` = label `==` `sayings.written`**: a whole-string compare that decides whether to remake the parts' sentences. It is harmless as a compare, but it is the mechanism of finding 3.
3. **`replies.rs:499`, `report_combination_notices`**: `answer.starts_with("{name}: ") && answer.ends_with(note)` decides whether a notice is already in the receipt. Harmless; at worst a notice is not repeated.
4. **`replies.rs:209, 221, 269, 434`**: the label `==` the measure line, `UPDATING_PICK` or the picked status, and `starts_with("Selected X. ")`. Each replaces a whole status that equals an old one. Harmless.
5. **`refresh.rs:135`** (`== previous.status()`) and **`refresh.rs:148`** (name notes appended). Harmless.
6. **`fields.rs` `receipt()`**: `strip_suffix(". Shift+Delete removes the whole part")`. Harmless.
7. **`history.rs:136`**: `trim_end_matches('.')` on a reason. Formatting only.
8. **Test-only: `tests/status.rs` `check`** uses `replacen(part, "\u{1}", 1)`. If the receipt holds a part's sentence (as round (c) does), the receipt's copy is cut out instead of the part's, which weakens the guard.
9. **Test-only: `orders.rs` `compared`** uses `strip_suffix(notice)`.

## 4. The engineer's two items left

- **The old sentence after an edit that clears every failure and writes nothing**: confirmed in the harness, not found on the window (finding 3).
- **"Nothing of X is shown"**: I could not reach it.
  - I tried a box switched off under a fillet, two failing fillets with the box then switched off, and the bracket beside a box switched off under its fillet. The first gave no failure.
  - In the second, the status was "Suppressed Box 1", while the tree kept "Fillet 1 (failed)" and "Fillet 2 (failed)" unsaid and the round ended at once (one sample). Whether those marks are stale I did not establish: SUSPECTED, not run further, `main` not checked.
  - The branch is still without a test, and I made no document that reaches it.

## 5. The designer's cases on the window (head)

- **Two failures in one part**: "Height 2 mm. Fillet 1 and Hole 1 failed. Showing Box 1" (true). With width 10: "Width 10 mm. Hole 1 failed. The hole entry is outside its named face. Showing Fillet 1" (true). `main` says "Showing Fillet 1" with Fillet 1 failed; repaired.
- **Two parts that each fail**: after an edit of one part only that part is named; after one part is repaired the other is not named (finding 1).
- **Forms**: one per kind of row, two in all. A part whose top row built after a failure gets "X failed and is left out. Every other feature of Part N is built". A part whose top row failed gets "X failed. reason. Showing Y".
- **Rolled back** at Hole 1 with Fillet 1 failing: "Fillet 1 failed. ... Showing Box 1" (true). The receipt is dropped, as on `main`.
- **Last row suppressed**: finding 2.
- **Only the first row built**: "Showing Box 1" (true).

## 6. The two changed expectations

- **The duplicate guard per part** is weaker. It no longer sees a sentence repeated across two parts, or a sentence of a part repeated in the receipt or the notices. With the fold put back, (b) passes (finding 4).
- **Round (b) without the Hole notice**: any difference confined to a trailing notice now passes, including a notice present in some orders and not in others (finding 5).

## 7. One step to the side

Harness, `r2-ad2-names.log`:
- **A row renamed "A. B failed. C"**: "Size 15 mm. A. B failed. C failed and is left out. Every other feature of Part 1 is built". It is said whole; Undo and Redo are right.
- **A row renamed "Extrude 11"**: "Size 15 mm. Extrude 11 failed and is left out ...". Undo and Redo are right.
- **Three parts failing**: all three are named, one value a part, in the tree's order. After one is repaired the other two are unsaid (finding 1).

Window:
- **Undo and Redo across a failure** (twofail): the sentences are right for the edited part.
- **After reopening** a saved file: the "Opened ..." line names every failing part (twofail and both of my files).

**Cost** (copy, `ad2_cost_thirty_rows`), for one edit of a 30-row part (a box with 29 fillets), Fillet 1 to 50 and back:
- `part_sentences` made 2 times, takes that changed 3, walks of the document 1, failing rows looked at 0;
- the same counts for the repair back.

The sentences are made inside `take_built`, on the window's thread (in the test, the test thread). No solve and no build.

Not run: a failure while a sketch is open; save and reopen within one session (Open is not pressed; each "Opened" here is a fresh start on a copy).

## 8. `Document::position`

It is the slot in `items()`: the document's order of storage, not the tree's.
- In the bracket, Chamfer 1 is stored 14th, after Fillet 1 (13th), while the tree shows it under Mirror 1 before Hole 1.
- A Cut's tool (Sketch 4, then Extrude 3) is stored before Cut 1, while the tree lists Cut 1 first.
- A second part's rows are stored after the first's, which agrees with the tree's order of parts. The parts themselves are ordered from `doc.roots()`, not by `position`.

It reproduces the order the old `items()` walk gave, so nothing changes against `main`. Where it shows is the Raw sentence's "first" cause ("X failed. N other features failed"). I did not make a document where that first differs from the tree's first.

## Runs

- `refresh::` on the worktree's test binary at the head: **54 passed, 0 failed**, 557 s (`r2-run-refresh.log`).
- Model `opens_as_main`: 3 passed. `sketch_file_roundtrip`: 6 passed (`r2-model.log`).
- Repair-out runs as in step 2.
- Window probes: twofail, two files, no-receipt edits and Showing on the head; Showing on `main`.

Every app I started was stopped with `quit` and checked gone. One heavy run at a time.

## Not run

- The app's whole test crate (the engineer's 944 on `ed46afa5`; I ran `refresh::` only).
- A window edit that writes no status: sketch drags, Move and Rotate drags.
- A failure while a sketch is open.
- A document that reaches "Nothing of X is shown".
- `new_build_detail` with two parts failing alike.
- (b)'s fold measured with the stamp in place.
- `main` for finding 3 and for the switched-off-box marks.

## The design, in two sentences

The sentences are now values joined once, and within one revision the status is a function of what that revision's answers left. That is whole for the order of arrival. Across revisions it is not a function of the state: `Sayings` is thrown away at every edit, so a part that still fails but was not rebuilt goes unsaid, and an edit that writes nothing leaves the last revision's sentence standing. I would expect the next breakage from any edit of one part while another fails, from edits with no status of their own, and from the batch notices carried between batches.
