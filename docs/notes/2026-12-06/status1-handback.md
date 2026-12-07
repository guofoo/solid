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
