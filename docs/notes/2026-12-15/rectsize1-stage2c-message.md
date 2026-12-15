# rectsize1, one test before the merge (message to the same Codex engineer), 2026-12-15

The review of your branch is clean (decision N-361; the report is
`/Users/edwardtan/git/solid-new/docs/notes/2026-12-15/review-bk-rectsize1.md` in the main
checkout: read its sections 5 and "Findings to rule on"). It merges after one thing.

## Where you work now: a new place

The port to the updated platform is merged into `main`, and your branch has been merged
with that `main` on a trial, which is now **the branch that merges**:

    /Users/edwardtan/git/solid-new/.worktrees/new/reviewP     branch `trial/rectsize1-port`, head `3953a760`

**Work and commit there, not in `.worktrees/v018`** (your session's own directory builds
against the old platform's copy; a branch that holds the port does not build in it).
Start every command with `cd /Users/edwardtan/git/solid-new/.worktrees/new/reviewP &&`
or give the path with `git -C`. Its `target/` is warm. Do not merge `main` into it.

## 1. The missing test (finding 3)

The block in `crates/model/src/document/sketch/loops.rs` that keeps each point of a
rectangle on its own corner when the rectangle has crossed an axis
(`if ordered && seed.rectangle { ... }`) has no test that fails with it taken out. The
reviewer cut it: nothing failed, and a release build then moved point 1 of a crossed
rectangle from (50, 30) to (0, 10) and refused every field when point 1 was fixed.

Add the cells to your grid (`app/src/fields/tests/size.rs`), from its own lists: a
rectangle whose point 1 is at each of the four corners (as a drag across an axis leaves
it), by Width, Height and the two Centre fields, with point 1 free and with point 1
fixed. Each asserts, against figures made by hand: every point stays on its own corner;
the relations, dimensions and identities are unchanged; with point 1 fixed the size
grows away from it and the sentence names the Fix; the saved file; one Undo. The grid's
stated counts follow.

**Show the cut:** the block out alone, the cells that fail, on content; then the tree
restored. **No production line changes in this round.** If a cell is red with the block
in, stop and tell me: that is a fault, not a test to adjust.

## 2. The changelog's piece, in true words (findings 1, 2 and 4: listed, not repaired)

Under your piece's "Still open", in the trial's `CHANGELOG.md` (the entry "v0.34.6 (in
work, untagged)"; the tagged entries are not yours to change):

- The bar's "Related constraints" can leave out the constraint that prevents the edit
  and name one that does not: a horizontal or vertical tie is named only when nothing
  else is. (Replace the present sentence about "without isolating which one": the
  reviewer found the cause is sometimes not in the list at all.)
- The Corners of a slot drawn with the Slot tool cannot be typed: every value is
  refused, though a Distance placed by hand reaches the same shape.
- On a sketch whose outline follows the part, a refusal says the shape as drawn and
  Properties shows the stored points; the two can differ.

Do not repair these here: each has its piece of work after this branch.

## Runs

At four threads (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`), offline: the grid (three
times, as before); the app's modules of stage 2 (fields, dimensions, sketch tools,
features, dimension edit, sketch UI); the model's sketch tests; the guards that read the
sources. Not the whole crates again: the reviewer ran the model's on this trial (892
passed), and this round adds tests only.

## Hand back

The head (one commit on `trial/rectsize1-port`); the new cells and the grid's counts;
the cut's failing cells; `git diff --stat 3953a760 HEAD` (tests and the changelog only);
each run's passed, failed, ignored and seconds; the trial's tree clean and nothing of
yours running.
