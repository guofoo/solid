v0.25.1 is merged into `main` and at the gate: one edit of the 200-line sketches in 6 and 9
ms where it was 2.3 and 21 seconds, every target met, and the comparison against the old
path kept as a switch. Thank you. That switch has already earned its keep, as you will see.

An engineer who wrote none of today's code has just reviewed the sketch side of the second
eight versions. They ran the whole model suite with `SOLID_SKETCH_COMPARE=1` and found no
difference between your banded solve and the general one, and no impossible hold wrongly
refused. They did find three faults where your v0.25 tools meet v0.22's references (a
sketch that refers to its part: converted edges, points on the part), and one suspicion.
They are yours.

## In your worktree

You are on a new branch `fixsketch`, cut from `main` (everything through v0.30 and v0.28).
One commit per finding, each reproduced by a failing test before you change anything, each
with its neighbours. The reviewer's probe is at
`/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/reviewC/review_c_probe.rs`.

## The findings

1. **A file that will not open, and a wrong sketch without a message (confirmed).** A
   sketch on the top of an 80 by 10 by 60 box; Convert the top edge (y = 30) as a drawing
   curve; a line drawn from (-24, 15) to (-24, 45); Trim its upper part at (-24, 40). Trim
   reports success. It refuses to trim a converted edge, but it splits every curve the
   trimmed one crosses, the converted edge included (`crates/model/src/document/sketch/trim.rs:31`,
   `:46-62`, `:117-140`). The converted edge keeps its id on the longest piece, but its
   stored first endpoint is the old corner, which is no longer an end of that piece. Save
   writes a file that Open refuses ("item 2 has an invalid referenced curve or endpoint"),
   and the engine pins the shorter piece to the whole edge, so the drawn line's end jumps
   to the far corner. The reviewer saw from the code that `join_trim_endpoints` can do the
   same when a drawn curve's end sits on a converted edge's endpoint.
   What must be true: a converted curve is the part's, not the sketch's: no sketch tool
   splits it, moves its ends or merges its points away. Trim against it cuts the drawn
   curve where it meets the converted one and leaves the converted one whole. And by
   decision N-068, every file Solid writes, Solid opens: check Mirror, Pattern, Offset,
   Sketch Fillet, Delete and the outline finder against converted curves, snapped points
   and v0.30's origin and axes for the same fault, with a test for each that saves and
   reopens.
2. **A stale state shown (confirmed).** `replace_part_edge`
   (`crates/model/src/document/sketch/references.rs:379-428`) copies the sketch with its
   cached inspection and never clears it; `release_part_edge` and `edit_on_part` do. After
   Replace Reference the panel's free and fixed colours, "fully constrained", "already
   implied" and the drag start read the old sketch until the next edit. What must be true:
   the cache you made in v0.25 and v0.25.1 can never be older than the sketch it describes.
   Do not patch this one call: make it impossible to change a sketch's points, curves or
   relations without invalidating what was worked out from them, and say how.
3. **Copies that could fold to the other side (suspected).** A Sketch Ring's copies are tied
   by an angle without a sign, min(θ, 360 − θ), so the copies at 72° and 288° carry the same
   relation; a Sketch Row along a line is tied by Parallel and a length, which has no
   direction (`crates/model/src/document/sketch/copies/pattern.rs:85`, `:36-38`). Build a
   ring of five and change the seed's radius from 10 to 40 in one edit; a row along a
   slanted line and turn the line through vertical. If a copy changes side, repair it so
   that each copy keeps its place in the ring or row; if not, a test that says so.
4. **Undo steps without names.** Trim and the copy tools name their step inside the
   candidate document of `edit_on_part`, so the step that is recorded has no name. Every
   undo step has a name.
5. **Two things for every gate from now on,** from the reviewer's suggestions: the model
   suite passes with `SOLID_SKETCH_COMPARE=1` (say what it adds to the suite's time, and I
   will add it to the gate), and one test that saves and reopens after every kind of sketch
   edit.

## How to work

- A changelog entry at the top titled `## Fix release (number given at the merge)`. No
  other document.
- Another engineer is repairing, on `fixreverse`, what Reverse Direction does to a typed
  depth; a third is integrating the first reviews' fixes on `fixes1`, which will be merged
  with yours. Name every shared file you change.
- Before you hand back, on a release build: every `demos/*.sh` once and the whole suite;
  `CARGO_BUILD_JOBS=4`. About ninety minutes. Hand back **leading with "Can this be merged:
  Yes" or "No"**, in your last message and in `DIR/report-fixsketch.md`.

The environment rules are the ones you were given. Commit on `fixsketch` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017
