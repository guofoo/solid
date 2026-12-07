# `refgone`: hand-back of round 3 with N-151 and N-158 (in hand at 04:15; head `c551a069`)

From the engineer of `refgone` (`a22e52ff0dbc17ed4`, `.worktrees/fixhist`), who had
`refgone-round3.md` (review AG's findings, decisions N-151, N-154) and then N-158 (the
bracket of the twelfth by-hand session).

Can this be merged: Yes. Head c551a069 on `refgone`; the tree is clean.

**Commits since my last hand-back:**
- 643cfae7: merge of `main` (sketch9, sketch9d, step3); no conflicts.
- 1b19a48a: N-158 in `edge_match::find`, through a new `end_faces` field that every
  caller fills; the new cells; cells.txt re-recorded.
- c551a069: changelog.

I stopped the earlier chain on e9fba194 once N-158 meant changing the code. Its plain
model run had already passed.

**1. The bracket.** Length 1 set to 60: every row builds, 106177.726 against a hand
figure (10,000 more than at 50, less the slot 1300.938, plus the round 193.142). The same
method gives 96115.920 at 50, recorded 96115.921. The slot's solved points are the same
at 50 and at 60. With N-158 out, the test fails at refgone.rs:972: four rows, "has
changed its ends".

**Finding, not this rule:** the file stores Sketch 4 2 mm lower than the build solves it
(projected corner y 8, x ±24 against y 10, x ±34), at 50 as at 60.

**2. F1 (both routes), F2 and case 1:** still refused, unchanged, green with N-158 in.
AG's 10 parts give the same answers under N-158 as under N-151.

**3. Counts** (found / refused while an edge between their faces stands / rightly gone):
- N-151: 798 / 6 / 23
- N-158: 804 / 6 / 21

One cell changes: the link with curves 4 and 5 redrawn, from 13 failing rows at 38230.837
to case 1's four rows at 60041.867. A test checks it against the same document with the
window and Fillet 1 switched off. That is not a closed-form hand figure.

The fourth decimal of 28 link cells moved by +0.0006; the window's number is unchanged.
The cause is step3's kernel: the same drift shows with N-158 out.

**4a.** The point on the projected end moves 16 mm (x −34 to −50) with no failing row and
no sketch error. The window was not checked.

**4b.** One gusset moved off: "Fillet 1: Extrude 1 edge (Line 3 / Line 4) has changed its
ends.", nothing rounded. That is true: the end changed. Both gussets moved off: the whole
100 mm is rounded, by hand.

**5.** The Edges panel reads `find`. Delete's bar cannot read N-158 because it needs the
body. Delete table 8/2, unchanged.

**Runs on c551a069:**

| Run | Result |
|---|---|
| refgone | 18/18 |
| delete table | green |
| model | 843 passed, 0 failed, 4 ignored |
| model with `SOLID_SKETCH_COMPARE=1` | 843 passed, 0 failed, 4 ignored |
| engine | 457 passed, 0 failed |
| app | 1015 passed, 0 failed, 4 ignored |
| volumes | 39 as recorded |
| demos | 34 passed, 0 did not |

## The architect's reading (04:17 by the clock)

- The branch's own change against `main` is 22 files (the engine's `edge_match.rs`,
  new, 371 lines; `part_reference`, `bindings`, `edge_set`; the model's delete plan and
  finish edges; the tests `refgone.rs` with 96 cells, `silent_ends.rs`, the delete
  table), no kernel file. Its head holds `main` as of 22:01 on the 6th (without
  `solver1`, merged since); a trial merge with `main` now is clean; the two sides meet
  only in `crates/model/src/document.rs`, in different places. At the merge I run the
  model's `refgone`, `delete_table`, `take_sketch_edit` and the two file tests on the
  merged tree; the whole suite is the release check's.
- **Three things I want read by someone who did not write it:**
  1. *"The file stores Sketch 4 2 mm lower than the build solves it"*, at 50 as at 60.
     A stored pose that is not the built one is either the known lag of a sketch whose
     reference moved (`exact2a`: the pose that follows the part settles where it is
     solved) or a wrong number a designer meets on opening Sketch 4. Which, on the
     window: what Edit Sketch 4 draws and what its dimensions read, and whether Finish
     with nothing changed alters the body or the file.
  2. *N-158's price in a sketch (4a)*: a point tied to the end of a projected piece
     moves 16 mm when the piece becomes the whole edge, with no row failing and no
     word. I ruled the price for the Fillet (100 mm, not 68, said in the changelog, not
     on the row). For a sketch point it was "not checked on the window": what does a
     designer see, and does anything built on that sketch move with it (a volume
     before and after)?
  3. *The 28 cells re-recorded in their fourth decimal* are laid to `step3`'s kernel
     ("the same drift shows with N-158 out"): confirmed by running the cells on the
     head with N-158 out, and on `main`.
- Reviewer AG's delta started at 04:17 at `c551a069` (`review-ag-brief-2.md`,
  `.worktrees/audit`).
