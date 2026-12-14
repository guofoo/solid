# `loftnames1`, stage 2: the ruling (decision N-315) and what is built

For the engineer of `loftnames1`, on top of `6ccd2894`, same branch, same worktree
(/Users/edwardtan/git/solid-new/.worktrees/reviewB), same rules. One rule changes for this
stage: **the facade may be changed** (`vendor/csg_brep_model/src/names.rs` only; nothing
under `vendor/csg_brep`), as a commit of its own that I read myself (N-085).

---

Your inventory is accepted as measured, and way (b) is taken: a Loft's side gets a role in
the facade and a name in the engine. Decision N-315 in
/Users/edwardtan/git/solid-new/docs/DECISIONS.md is the ruling; read it. Not (c): its words
are false as you probed them, and it names what the design leaves unnamed. Not (a): the
kernel does not keep what it would stand on, and no cell needs it.

## 0. `git merge main` first

Your branch was cut from `refsay1`'s head. By the time you read this, `refsay1` is in `main`
with a closing round of its own, which added cells to `refsay`'s table that you also added
to, and `smalls2` is in `main` too. Merge `main` before anything else; the table's files
are yours to resolve (both sides' cells stay; make the record again and show that no
recorded line of either side changed but the count line).

## 1. A name only where it is proved

Your probe names a side by the curve of the first section nearest to the face's inside
point carried along the axis. I think that names a face wrongly on a long section with a
strong taper: a Loft from a rectangle 100 by 4 to one 2 by 2, aligned: the inside point of
a short side lies about 25 from its own curve and about 2 from a long one. **Measure it
first** (that Loft, built as the engine builds it, each face's role under your probe against
the role you can see is right), and one with the roles reversed (the first section the
small one).

Whatever that shows, the rule the facade follows is: **a side of a Loft has the role of a
curve of the first section only when the face has an edge that lies on that curve, within
the tolerance the facade already uses for a Revolve's sides. A face for which no curve
passes has no role, as today.** A wrong name is worse than none: N-135 reads names as
promises. Use what the facade can already ask of the kernel; if it cannot ask a face for
its edges, say what it can ask and propose the nearest thing that is still a proof (a
point of the face in the first section's plane, not its inside point).

## 2. The engine's half

- `Side(i)` of a Loft becomes "side" with the curve's label from the section's sketch
  ("Line 2", as a Sweep's and an Extrude's sides say it), not "Curve 2". Find where the
  label comes from.
- "section cap" among the caps in `Makers::stops` (`edge_match.rs`), so that a Loft's cap
  and side are neighbours as an Extrude's are. This is the one rule's file: `refgone`'s
  table and the promises table must not move by a line. Show it (cmp).

## 3. What names make possible gets a cell, or stays refused

With names, things that were refused on a Loft become possible: a sketch on a planar side,
a Hole from a straight edge, a pattern along an edge, Measure on a side, a Fillet's or a
Chamfer's pick stored with names. For each that now works: one cell with a figure worked
by hand (the Extrude from a sketch on the sloping side of the tapered Loft: its volume; a
Hole's place; Measure's area of a side). One that you cannot hold to a hand figure in this
stage stays refused as it is today, and you say which.

## 4. The table turns

The three lines of `loftnames/faces.txt` and the twelve cells of `refsay/cells.txt`
re-recorded, each of the twelve saying the move in true words; the four cells on bodies of
triangles stay silent and listed. Each repair taken out: which cells fail. An old file
(review AL's `loft-start`, saved before) stays silent until its edge is picked again: a
cell that says so, and one that picks it again and then says the move.

## 5. The record

The changelog under `## v0.34.5 (in work, untagged)`, in a designer's words: what a Loft's
sides are called now and where a designer meets it; under "Still open": bodies of
triangles (a bent Sweep, a Loft of three sections or of different curves, a drafted
rectangle) have no names, so a Fillet or a Chamfer there still moves in silence
(9.697 to 21.550, 22.5 to 50); a file saved before stays silent until the edge is picked
again; sections reordered call the sides gone. And your two findings as they were measured since (decision N-319, `chamferend1`): the
Chamfer whose edge ends at a conical Loft's wall is a body the program calls approximate,
with its reason; the kernel's solid was right and the facade's triangulation refused it.
That piece repairs it in `vendor/csg_brep_model/src/tess.rs`; do not touch that file. If
`main` holds the repair when you merge it, that cell of `refsay` meets its hand figure
(22.625) and comes out of `DIFFERS`; if it does not yet, the cell stays as it is and the
other branch takes it out. A conical Loft's volume reads 0.0006 mm3 over: listed.

## Commits and runs

The facade's change as one commit that touches nothing else; then the engine's; then the
tests and the record. Runs (four threads, one heavy run at a time): the facade's own tests
(`-p csg_brep_model`, whole); the engine's whole crate; the model's whole crate (you touch
its tests); `tools/gate/volumes.sh`, and the volumes table of `main` beside yours (they
must be the same 39 lines); the app's `edge_edit::tests::promises`, its health tables and
whatever of the app reads a face's name (Selected, Measure) by filter; the app's whole
crate only if you change a file under `app/`. Not the demos.

## Hand back

Your final message, at most 450 words: point 1's measurement and the rule as built, with
the facade's lines; the engine's two changes and the proof that `refgone` and the promises
table did not move; point 3's list (works with its figure, or stays refused); the table's
counts before and after; each rule-out; the record; the runs with counts and
real/user/sys seconds; what you did not run; the head and its three commits; the tree
clean and nothing of yours running. The detail in `loftnames1-stage2-detail.txt` in your
report folder (the one you used: `.../scratchpad/loftnames/`).
