# slotcorners1: the cut (message to the same Codex engineer), 2026-12-15

Review BK read your round 2 at `418d5a19`. Everything you reported replays: the three
findings against hand figures, the four take-outs with your counts, twelve edits at twice
the gap, no edit of `main` refused, refusals byte-equal. It found one more wrong shape,
and decision N-371 said what follows from that. Read first, in the main checkout
(`/Users/edwardtan/git/solid-new`): decision **N-379** (the last row of
`docs/DECISIONS.md`) and the report,
`docs/notes/2026-12-15/review-bk-slotcorners1-second-read.md`.

## The finding

A Line rectangle (10,10)-(50,30); a Centreline (-5,10)-(-5,60) with only Vertical on it;
Sketch Mirror of the four sides. Corners typed on the seed, `10,10; 70,10; 70,30; 10,30`:
"Updated outline", the centreline at -0.5556 and the copy at (-71.1111,10)-(-11.1111,30).
Typed on the copy, the seed moves 8.9 mm. A typed U, a Width and a Length placed by hand
keep the centreline at -5; `main` refuses both Corners edits. The reviewer's files are in
`/private/tmp/claude-501/s/283008210176/scratchpad/reviewBK/sc2/parts/`.

## The ruling: the cut, as a law

No further work on reach. Do not make this edit land on the right figure.

**The one place that accepts a result made with the typed outline held knows, as a
closed list with no default, what may have moved: the typed outline; the outlines the
tools made its partners and copies (Offset, Row, Ring, Mirror, a Sketch Fillet's ends);
and what a relation carries rigidly with a typed point. If anything else moved (a
centreline, a pivot, a guide, an unrelated point), the result is not taken, and the edit
is refused with `main`'s sentence, the file unchanged.**

- The list is yours to find: the narrowest that keeps every cell your table proves.
  Say in the hand-back what is on it and why each entry must move, and which cells, if
  any, fall from reached to refused.
- It is a check on the result, in the place where the hold's answer is accepted, for
  both uses of the hold (a typed Corners, and a rectangle's size beside an Offset). It
  compares the sketch before and after, as your side check does. The ordinary solve,
  tried first, is `main`'s and is not touched (law 2).
- "Moved" is by the tolerance your other checks use; say which.

## The table gains

Made by the tools, typed from the seed and from the copy, each refused and byte-equal as
on `main`, red first on `418d5a19`'s code:
- a Mirror about a centreline that nothing holds (the reviewer's two cases, and a slot);
- a Ring about a pivot that nothing holds;
- a Row along a guide that nothing holds;
- where a drawing can be made, the arms the reviewer did not reach: a Length on a line
  whose direction nothing holds, an Equal pair, a Midpoint, with the typed outline held.
And one cell that shows the check does not eat what is right: each of the above with the
construction held (pinned, or dimensioned to the origin) still reaches as it does now.

## The changelog

Under this piece's "Still open": a typed Corners is refused where a copy stands on a
centreline, a pivot or a guide that nothing holds; a typed U or V of a corner, or a
dimension, reaches the same shape. Say it in a person's words.

## `main` has moved

`editwait1` is merged (decision N-378): the gate of Edit Sketch, in `app/src/edit_gate*`,
`fields.rs`, `main.rs`, the viewport's `view/drag.rs`, and guards in
`app/src/tests/sources.rs` with tables of every way into a field. `git merge main` first,
in `/Users/edwardtan/git/solid-new/.worktrees/new/reviewP` (your session's own directory
is elsewhere: work there by its absolute path). If the guards' tables ask for a row
because of something of yours, say so; do not weaken a guard.

## Runs, at your final head on the merged tree

Each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, as tasks you can stop: the
build; the grid; the model's twelve sketch targets and its sketch unit tests; **the
model's whole crate** (`cargo test --release --offline -p solid-model --no-fail-fast`);
the guards that read the sources; `tools/gate/volumes.sh`; `tools/gate/demos.sh`; the
new check taken out alone, failing on content in the new cells.
**Not yours this round: the app's whole crate.** The architect runs it once at your final
head on another machine (decisions N-342, N-377). Say the head plainly so that it can.

## Hand back

Your last message is the report, in full, and the new section appended to your
`report.md`: the head and commits; the list and its reasons; the cells that changed
between reached and refused; the new cells and their red count; each run's command,
passed, failed, ignored, seconds; what you did not run; the tree clean, every hidden
window ended with `quit` and seen gone, nothing of yours running. The rules of your brief
hold.
