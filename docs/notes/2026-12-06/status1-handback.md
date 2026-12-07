# `status1`: hand-back (in hand by 17:19; head `e104835c`)

From the fresh engineer of `status1` (worktree `.worktrees/v018`, branch `status1`),
started 11:33 from `status1-brief.md` (decisions N-137, N-139).

**Can this be merged: No, not yet.** The rule holds in every check I ran, but the whole app
crate last ran on d214d3c1 (967 passed, 0 failed). The final commit, which changes the
health's "Nothing shown" form, was only partly rerun (29 of 29 passed), and finding 4's
cell does not fail on main. A reviewer is still owed. I also ran past the five-hour box.

**Commits** (status1): ab040083, d214d3c1, f4377fcf, 527656e6, 43cd9b9f, ad5aa7f3,
8d2c1f42, e104835c.

**One function:** `State::marked_rows` (app/src/combine/tree.rs) walks the tree once. It
reads rolled_rows, suppressed, failures, waits_for, the checking state and
feature_building. Both `tree_rows` and `State::health` (app/src/health.rs) use it.

**Forms of the health:**
- A: "X failed and is left out." plus a true claim: "Every other feature of P [that is not
  suppressed] is built" or "...before Y is built". Without the claim when rows wait or are
  being checked.
- B: "X failed. reason. Showing Y" (the top row did not build).
- C: "X failed. reason. Nothing of P is shown" (the window keeps no body), "X failed. N
  features wait for it", or before the history answers "...are being checked".
- D: "R waits for C".
- More than three parts: "N more parts have failed features".
- A and B both stay: A means the failure was left out and the part built; B names an
  earlier body on screen.

**Table:** 13 documents × 22 edits × 3 follow-ups, plus 7 named cells. On main, 200 of 317
cells in six documents fail. Findings 1, 2, 3 and N-139 cases 1 and 2 fail in all 11
orders on main. With a piece out (named cells only): every-part loses finding 1,
true-claim loses finding 2, settled-notice loses N-139 case 2. Whole-table counts with
each piece out were not run.

**Findings:**
- 1, 2, 3: repaired.
- 4: passes on main too.
- 5: notices settle to one string; the stray "Checking the input" sentence was not
  re-checked.

**Text-handling places:** gone are new_build_detail, standing, report_combination_notices,
the Delete hint's strip_suffix (now a value), replacen, and the orders strip. The
whole-status compares, the name notes and trim('.') stay; they are harmless.

**Cost:** one edit of a 31-row part costs 75 walks of the marks and 2 parts' sentences
over 36 takes.

**Expected statuses changed:**
- v0.10 demo: "Extrude 1 could not be built: …" is now "Extrude 1 failed. …".
- Bushing delete: was "…Cut 1: The cut removes no material", now "…Shift+Delete removes the
  whole part".
- Union tool at 65: no longer repeats its notice.
- Suppressed hub: "that is not suppressed" added.
- Rebuild: the timed-out failure is no longer said.

**Window** (log win-status1/window.txt): finding 1, five steps: Box 2 height 20 gives
"Height 20 mm. Fillet 1 failed and is left out. Every other feature of Part 1 is built".
Finding 2: "…that is not suppressed is built". Showing case: "…Fillet 1 and Hole 1 failed.
Showing Box 1…". Enclosure: "Hole 1 enabled. Mirror 1: 2 of 2 holes cut. Mirror 2: 4 of 4
holes cut". The hinge and link Showing cases were not run.

**Runs:** app crate 967 passed; demos 34 of 34; model opens_as_main 3 of 3,
sketch_file_roundtrip 6 of 6.

**Notices:** counts (copies_cut, repeat_notice) and combination warnings fit rule (b).
Revolve, sketch-motion and worker reports are said once as events.

**Left:** the review.

## The architect's reading (17:19)

- The design is built as ruled: one function marks the tree and makes the health from
  one state; the places that cut or searched a sentence are gone; findings 1, 2 and 3 and
  N-139's cases fail on `main` in every order. The trial merge with `main` is clean (29
  files, the app, one demo and the changelog).
- What is owed is evidence, and the box does not cut it. Back to the engineer for: the
  app's whole crate and every demo on the final head; the table's size said plainly and
  the count each piece loses when it is out, whole; finding 4's cell shown as a guard (it
  fails when two alike sentences are folded); the three window rows not run.
- Three changed expectations want their whole strings before a reviewer reads them:
  **the bushing's delete** (is Cut 1's notice still said: N-139 (b) says a notice that
  appears with the edit is said), **Rebuild and the timed-out failure** (is the row still
  marked: N-137 says a marked row is said), and v0.10's line. And the cost: 75 walks over
  36 takes against the reviewer's 2 and 1 on `main`, counted by one counter on both.
- Then a fresh reviewer (review AI).

## The second hand-back: the evidence (in hand by 20:57; head `6eb18dce`)

**Can this be merged: Yes**, at head `6eb18dce`. That is the merge of `main` `5e15e386`
(which holds `exact2a`) into `e104835c`. Only `CHANGELOG.md` conflicted, and I kept all
four sections under v0.34.2. `dimensions/tests.rs` merged itself: `origin: None` from
`exact2a`, my health asserts kept. No sentence changed with the merge. `main` has moved on
since (`a5778c56`, sketch9 and sketch9d). A trial merge of it is clean, but nothing below
ran on it.

**Runs** (logs in `status1/` in the scratchpad):
- r1, on `e104835c`: app crate 962 passed, 0 failed, exit 0.
- On `6eb18dce`:
  - r2: app crate 962 passed, 0 failed.
  - r3: `opens_as_main` 3 passed, `sketch_file_roundtrip` 7 passed.
  - r5: demos 34 passed, 0 did not. The earlier 34 of 34 ran on `8d2c1f42`.

**Table:** 13 × 22 × 3 = 858 combinations, of which 574 are cells (the rest are edits a
document has no target for), plus 7 named cells × 11 orders. `main` ran 6 of the 13
documents (317 cells) plus the named cells.

| Piece out | Cells of 574 that fail | Named cell that fails |
| --- | --- | --- |
| every-part | 232 | finding 1, 22 faults |
| true-claim | 53 | finding 2, 33 faults |
| settled-notice | 6 | N-139 case 2, 11 faults |

**Finding 4's guard:** I made the health fold sentences that differ only in their digits
(private, undone). Finding 4 then fails in all 11 orders (22 faults; it says only "Fillet
2 failed…Showing Box 1"), and the alike document fails 45 of its 61 cells.

**5.** Bushing. Old (`main`): "Ready" before the delete, then "Removed Fillet 1. Cut 1: The
cut removes no material". New: "Removed Fillet 1. Shift+Delete removes the whole part".
Cut 1's notice is the same before and after the delete, so the delete did not make it. The
only marked row, before and after, is "Circular Pattern 1 (6 of 6 cut)".

**6.** Rebuild.
- `main`: "Rebuilding Part 1" while the row still reads "Fillet 1 (failed: out of CPU
  time)". So `main` does not say a marked row.
- Branch: Rebuild withdraws the failure, the row is unmarked, and the status is
  "Rebuilding Part 1", settled the same.
- Timed out again: "Rebuilding Part 1. Fillet 1 failed. Exact geometry timed out. Choose
  Rebuild…", row marked. The second timeout was simulated in a probe, not timed out for
  real.

**7.** v0.10 was "Draft 45 degrees. Extrude 1 could not be built: This draft…height." and
is now "Draft 45 degrees. Extrude 1 failed. This draft…height". The old text was a
failure's sentence (`record_failure`, `main` `combine.rs:622`), not the receipt.

**8.** Cost. A take counts when a worker's answer changed the window. Same counter on both
trees, walks of the rows over those takes:

| Rows | Branch | `main` (`tree_rows`) |
| --- | --- | --- |
| 12 | 25 over 11 | 13 over 12 |
| 32 | 59 over 28 | 37 over 36 |
| 62 | 71 over 34 | 40 over 39 |

So about two walks a take on the branch and one on `main`, whatever the size. The number
of takes depends on how the answers batch (36 last time, 28 now). The branch makes 2
parts' sentences, `main` 3. The reviewer's "2 walks" was `main`'s own WALKS counter, which
counts something else.

**Window rows, merged build:**
- Hinge, settled: "Draft 30 degrees. Union 1 and 2 other features failed. Showing Extrude
  1". Marked: Union 1, Extrude 2 and Linear Pattern 1 failed; Hole 1 and five rows below
  it rolled back.
- Link: "Opened link-redraw.solid. Sketch 2 and 6 other features failed. Showing Hole 3. 6
  features wait for them". Marked: 7 failed, 6 waiting.
- Two brackets: "Checking the input…" never appeared. Settled: "…Chamfer 1 failed and is
  left out…Part 1… Chamfer 2 failed and is left out…Part 2 is built". Part 2's rows were
  not in the visible part of the list, so I could not read Chamfer 2's mark.

**Head:** `6eb18dce`.

## The architect's reading (20:57)

- The evidence is what was asked: the app's crate and the demos on the final head; the
  table whole with each piece out (232, 53 and 6 of 574 cells); finding 4's cell shown as
  a guard; the three changed expectations each with its whole strings and the tree's
  rows, and each right by N-137 and N-139 as I read them (the bushing's notice did not
  change with the delete; Rebuild unmarks the row and the status follows the mark;
  v0.10's line is the health's sentence); the cost counted by one counter on both trees
  (two walks of the rows a take where `main` makes one, whatever the size).
- For the reviewer: the cover's "Showing Hole 3" while seven rows have failed and six
  wait (is the body on screen Hole 3's?); Part 2's mark in the two brackets; a timeout
  that really happens twice.
- `main` gained `sketch9`, `sketch9d` and `step3` after this head. The sketch tools'
  words changed there and this branch reads statuses whole, so the engineer merges
  `main` once more (clean in git), and the reviewer reads that head while the engineer
  runs the app's crate and the demos on it.
