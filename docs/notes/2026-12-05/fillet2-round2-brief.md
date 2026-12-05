# fillet2, second round: what review U found, and the rulings

To the engineer of `fillet2`, on the same branch (`.worktrees/audit`, head `0c2cf9c6`).
The review is /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-u-fillet2.md
(a Claude reviewer, two hours; read it whole). Its probes, hand figures and saved parts
are in /private/tmp/claude-501/s/283008210176/scratchpad/reviewU/ (`probes/`, `hand/`,
`kernel/`).

## What stands

No work is lost and no volume is wrong. Your two hand figures hold (24,206.536788 and
31,661.841319 by the reviewer's own working). On the designer's own steps the branch
ends where `main` does not: three edges kept, "The boss stands 2 mm above the adjoining
face. A 3 mm fillet needs 3 mm.", saved and reopened the same. With the names taken out
32 of 48 cells fail; with the measured height out, 2 of 4 tests. 2,180 tests, 39 of 39
volumes, 34 of 34 demos.

## Why it is held

The diagnosis was right and the repair stopped at the designer's two cases. The old
sentence still gives a length measured on the display's triangles one step away
(finding 1: "The distance to the next edge across the face is 0.012 mm" for an R0.999
fillet on a 1 mm step, where nothing in the body is 0.012 mm across; finding 7: 1.587
and 1.603 where the ledge is 1.000). And a file the branch saves is read by the last
build with two picks "gone" (finding 2). A designer acts on the figure in a refusal; a
figure that is not in the body sends them to look for something that is not there.

## The rulings

**A. A figure in a refusal is a figure of the exact body, or it is not given**
(findings 1 and 7; `main` says the same, and this branch is where it is repaired).
- One function writes the refusal of a fillet (and of a chamfer, which shares the
  sentence) from what was measured. It never takes a length from the display's mesh:
  where `finish.rs`, `approximation.rs` or `feature_refusal.rs` measure on triangles
  for these words, that goes.
- What a designer needs to hear is what the fillet has too little of: "The wall of
  <feature> is 1 mm high beside this edge. A 3 mm fillet needs 3 mm." or "The face of
  <feature> is 1 mm wide beside this edge ...", the width measured square to the edge
  on the exact body's own edges and faces. `boss_fillet.rs` does this for one shape
  (an open junction of a round boss on a flat face); it becomes the general measure or
  is replaced by it: a closed junction (a boss standing inside a face), a boss with a
  rounded or chamfered rim (the straight wall under the round is what counts: 1.5 mm
  in the reviewer's case), a conical boss, a square boss, a pocket's floor.
- Where the fillet is smaller than every such width (R0.999 on a 1 mm step), no width
  is blamed: the kernel's reason is said alone.
- Where no exact figure can be had for a shape, no figure is given, and the hand-back
  lists the shape.
- With two bosses picked, the sentence says which ("the boss of Extrude 3").
- **Held by** a table generated from lists, of real documents: the shape at the edge
  (the reviewer's seven, above) by the step (0.5, 1, 2, 3) by the fillet's radius
  (under the least width, equal to it, over it) by one edge or several picked. Each
  cell asserts that it builds exactly when the hand rule says it fits (and its volume
  against a hand figure where it builds), and where it does not, that every number in
  the sentence equals the body's own figure to 1e-6 mm. With the mesh measure put back
  the table fails: the count in the hand-back.

**B. A file this build saves is read by the last build as its own file of the same
part is** (finding 2: `main`'s build opens a lever saved by the branch, at the original
sizes, with "Extrude 1 edge (Arc 1 / top) is gone", 2 lost; the file's version is still
41). In this order of preference:
- (a) by construction: what the last build reads of a pick (its name as `main` writes
  it, its stored point) is saved as `main` saves it, and what is new (which half, the
  face it ends at) rides in a field the last build keeps and ignores (the model keeps
  unknown fields: `crates/model/tests/unknown_fields.rs`). The last build then finds
  the pick as it always did.
- (b) where that cannot be had, the file's version says so and the last build refuses
  the file in its own words rather than opening it with picks lost. Version 43 is
  taken by `trim2` (not merged yet): take 44, only for a file that holds such a name.
- **Held by** a record made once with a build of `main` (`git archive main` into your
  scratch folder, its own target; say how it was made): for each of your 48 naming
  cells, the file the branch saves, opened by `main`'s build: the picks it keeps, the
  row's words, the volume. The test compares with that record. The reviewer replays it
  on the frozen build.

**C. A pick follows through every order of the edits** (finding 3: after the web's
Radius goes to 18 with the boss still at 30, the branch says "gone, 2 lost" where
`main` keeps both; they come back at 36; a designer who pressed Take Away Lost in
between would have lost them).
- The name first; where the name finds nothing, the stored point, as `main` does. An
  edge that is there is never said to be gone.
- **Held by** the designer's four edits in each of their 24 orders, as a generated
  table: after every step the branch keeps at least the picks `main`'s build keeps
  (the record of B, extended), and at the end the three it should.

**D. Two sentences** (findings 4 and 5).
- The changelog's known problem says the limit as it is: at a boss radius of 17.125
  and above no fillet from R1 to R4 can be made at the foot; 17.09 and below build.
- "cannot close a corner where the selected edges meet" is the kernel facade's
  sentence and is being changed there (below). Leave it; do not rewrite it in the
  engine.

**E. A repair that no test holds** (finding 6): the outward-facing test of `4d2155b5`
taken out fails nothing. A cell that reaches it and fails without it, or the code comes
out.

## The kernel's part is now in work elsewhere

`kernel2` (a Claude engineer, in `vendor/` only) repairs the corner itself: the
reviewer bisected it to boss radius 17.09 building and 17.125 failing. When it lands,
your radius-18 cases will build. Write the lever's tests so that "which radii the
kernel builds" is one list in one place, and say in the hand-back where it is: whoever
merges second turns it there.

## Order and time

A and B hold the merge. Then C, E, D. About two and a half hours. If A's general
measure cannot be had in that time, hand back "No" with the shapes it covers and what
stands in the way; do not narrow the rule to the reviewer's examples to reach "Yes".

## What stands from your brief

All its rules. `git merge main` first: `main` has taken the large `picks` change
(`app/src/visit/`, `app/src/selection/`); you should not need the app's side, but read
`app/src/visit/` before touching it. Nothing under `vendor/`. At the end, once: build
every target, the engine's and the model's tests, **the app's whole test crate**,
`tools/gate/volumes.sh`, `tools/gate/demos.sh` on every demo; `CARGO_BUILD_JOBS=6`, the
machine is shared by five workers. By hand the app is started only hidden, with a file
path and private data and lock folders, and stopped with the remote client's `quit`.

## What to hand back

At most 300 words, leading with **"Can this be merged: Yes"** or **"No"** and why: the
commits after `0c2cf9c6`; A: the one function, the shapes it measures and those it
does not, the table's cells and how many fail with the mesh measure back; B: (a) or
(b), the record and how it was made; C: the 24 orders; D and E in a line each; where
the list of radii the kernel builds is; every sentence that changed, old and new; the
runs with counts; what is left. The same reviewer reads the new head.
