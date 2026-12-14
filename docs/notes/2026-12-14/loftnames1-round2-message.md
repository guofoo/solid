# loftnames1, round 2 (to the engineer of the branch), 2026-12-14

Review BE is not clean. It is in `docs/notes/2026-12-14/review-be-loftnames1.md`, with
its probe tests, what they printed and the parts of the two findings in
`review-be-evidence/` beside it (the whole folder is
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-loftnames1/`). Decision
N-334 in `/Users/edwardtan/git/solid-new/docs/DECISIONS.md` is the ruling. Same branch
(`loftnames1`), same worktree (`.worktrees/reviewB`), same rules; nothing more under
`vendor/` (the facade's commit stands as read: the fault is not there).

What held, so that you do not spend time on it: both long thin Lofts name every side by
its own line; your hand figures were all made again and agree; each of your four
put-backs fails as you said; Lofts the rule cannot prove stay unnamed (a rectangle to a
circle, a triangle to a rectangle, rounded, turned, three sections); files of the tag
open and save byte for byte.

## Finding 1: a side takes another line's name when the outline is not stored bottom-first

A Loft 20 by 14 to 10 by 8, height 20. A Sketch on Face and a Fillet refer to the side
along Line 2 (+X). Line 1 is deleted and drawn again between its unchanged ends: the
first section's loop is now [4, 3, 2, 5]. Both references jump in silence to the +Y
side: the Fillet's volume goes from 3399.051252 to 3398.483631 and the sketch's
extrusion stays 48 mm3 on the wrong face. No issue is said. The same for a first section
drawn starting from the right, or drawn the other way round: all four sides named, all
four by the wrong line. And where two equal sections become unequal (the first
rectangle widened), +X becomes -Y.

The cause as the reviewer read it, and I agree: where the two sections differ,
`exact/recipe.rs` (about lines 430 to 440) rebuilds each section as a rectangle from its
bounds, whose sides come in a fixed order; the facade's `Side(i)` is an index into
*that* list; `exact/names.rs` (about 165) and the model's `document.rs` (about 1017)
read `i` as an index into the document's loop. Equal sections go another way and index
differently again.

**The rule (N-334, 1): a Loft side's name is a curve of the document, by its identity,
and the index the facade speaks in is translated by the one place that made the list the
facade was given.** Where a stage rebuilds or reorders a section, that stage says which
curve of the document each of its curves stands for (by geometry: the document's line
lying on that side of the rectangle), and the names and the words read that, never the
document's loop order. One function, used by the build, the names and the words. Where
it cannot say (no single line of the document lies on that side), the side has no name.

**Its table**, generated and not listed by hand: the ways a rectangle can be stored (four
starting corners by two directions) and the same after each of its four lines is deleted
and drawn again; by equal sections and unequal ones; by the four sides. In each cell the
test finds, by its own geometry from the document's sketch, the line lying under each
side face, and the side's name is that line or none. Then the edits, on real documents,
against hand figures: a reference to the side along Line 2 (a Sketch on Face extruded,
and a Fillet) through the redraw of Line 1, through the outline drawn again starting at
another corner, through the first rectangle widened from equal to unequal: it follows
+X with the volume it had, or it is said to be gone (when its own line was the one
redrawn); it never lands on another side.

## Finding 2: a name that is written is not read back

`crates/model/src/file/names.rs` (about 300 to 326, `old_loft`) takes every name on a
Loft's face other than a section cap as an old Loft name, drops it with a warning and
falls back to the stored point. A Fillet and a Chamfer on Lines 2 and 3 of a 10 by 10 by
20 Loft; the Loft moved 10 mm; save; reopen: each finish is on the opposite edge (the
centre's y goes 9.961 to 10.039 and 9.977 to 10.023; the volumes are equal only by the
part's symmetry). A Shell and a Hole on one face lose their names the same way, and
`loft-start` picked again loses its notice after a reopen.

**The rule (N-334, 2): what this build writes, it reads.** A Loft side's name saved by
this build comes back as that name. The old rule keeps dropping only what it was written
for, and you say what that was: what did the tag (and the builds before it) write for a
pick on a Loft's side? Read it in the tag's code (`git show v0.34.4:<path>`) and save one
with the tag's binary (`/Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.4/`).
If an old name and a new one cannot be told apart by what is in the file, stop and say
so, with both: that is a question about the file's form and it is mine.

Also from the review: with the two sections exchanged in the file, a name "along Line 2"
still resolved. Say what a side's name holds: if it does not hold which sketch its line
belongs to, a Loft whose first section becomes another sketch must not resolve the old
name to that sketch's line of the same number in silence.

**Its table**: every kind of reference that can end at a Loft's side (the kinds of
`refsay`'s table that can, with the Shell and the one-face Hole), each made, the Loft
moved, saved, reopened: it is on the same face or edge as before the save (by geometry,
not by volume: use an unsymmetrical Loft), the reopened file saved again is byte for
byte the first save, and nothing is said that was not said before. Files of the tag
still open and save byte for byte.

## Then

- Each repair taken out alone fails its table on content. Say the counts.
- `refsay`, `refgone`, `loftnames/faces.txt`: a cell that moves is named with its old and
  new line and the reason; a cell that moves for any other reason than these two rules
  is a stop.
- Merge `main` first (it has moved: `relzero1`, `barfit2`; the changelog will conflict at
  the top and every piece is kept with its own "Still open" under it).
- The changelog's piece says what is now true, and its "Still open" says what a person
  can still meet.
- Runs on the final head (serial, release, offline, four threads): the model's whole
  crate (you add tests under its `tests/`) and the engine's whole crate; the facade's
  crate only if a file under `vendor/` differs from `main`'s, which it should not; the
  app's `edge_edit::tests::promises` and `combine`; `tools/gate/volumes.sh`; the demos
  that use Loft or Sweep and `demos/v0.34.sh`.

Hand back in at most 450 words: the commits; each rule as built, in the code's own
terms; what the tag wrote; the two tables' sizes and what failed before; the put-backs;
moved cells; the runs with counts and seconds; what was not run; the tree clean and
nothing of yours running.
