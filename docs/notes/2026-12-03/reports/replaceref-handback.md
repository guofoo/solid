# Replace Reference stays in its part: hand-back of branch `replaceref` (2026-12-03; merged at 10:56 as v0.33.12)

By a Claude engineer (Opus). The architect's record of the engineer's message. The brief
is `../rulings/replaceref-brief.md`; the finding is review J's third.

**Can this be merged: Yes.** Commits `72a6fd17`, `db1d317d`, merge `2409e34a`. After
`git merge main`: every target built; all 34 demo scripts pass, none changed; 1,970 tests
passed, 0 failed; the table of volumes 38 bodies, all as recorded.

What Replace Reference did before:
- a face of the same part, or of a pattern's copy of it: moved, rightly;
- a face of the part that the sketch's own feature made: refused as circular, rightly;
- another part, with a joined boss (attached or "(fixed)"): the sketch moved and the boss
  stood on the other part;
- another part, with a cut: **the cut silently vanished** (the plate read 24,000 again);
- another part, with a Hole at its points: the Hole failed;
- nothing built, or a separate body: moved rightly.

Now a boss, a cut, a Hole or a Rib keeps its sketch on its part and nothing changes:
"Extrude 2 is a boss of Part 1. Pick a flat face of Part 1." A sketch with nothing built
moves and says "It now belongs to Part 2"; a separate body goes along and "stays a
separate body". A piece that a cut removes whole says "is gone: a cut or a change of size
removed all of it". Tests: `crates/model/tests/replace_reference_parts.rs`, two in
`app/src/finish/face_sketch.rs`, the seam guard, the gone-not-split test in `names.rs`.
Seen on the hidden window: the refusal, the move and the gone piece.

Not done: the words for a gone piece cannot name the feature that removed it. "A sketch
that two features use" cannot arise: a sketch has one parent.

Architect's note: the merge's one conflict was the changelog (resolved; the entry is
v0.33.12 in landing order).

## Second round, `replaceref2`, for the second pass's findings 6 and 18 (hand-back at 14:44, merged at 14:46)

**Can this be merged: Yes.** Head `0cbad983`, merged with `main` as `b2ad2d42`. Every
target builds with its tests; `tools/gate/demos.sh` 34 of 34; 2,070 tests, 0 failed; the
table of volumes 38 bodies, all as recorded. The architect's merge was clean and every
target compiled on the merged tree.

- **How "that body" is decided.** The document walks up from the sketch's feature
  (`sketch_feature_stock`); the first item that applies the sketch to another body
  decides: for a boss, a cut or an intersection, the base (the first input) of the Union,
  Cut or Intersect it is in; for a Hole at the sketch's points or a Rib, its source. A
  later Union, Cut or Intersect does not widen it, whichever operand comes first. Only
  faces of that body, or of items inside it, are allowed.
- **The reviewer's case**: refused, rolled back and through Use Pick; the volume stays
  47,941.150444, the file is unchanged byte for byte, both orders of the Union tested.
  "Extrude 1 is a cut in Box 1, in Part 1. Pick a flat face of Box 1."
- **An attached sketch under a joined boss** is shown and given the stock below its
  feature, by the same path as a "(fixed)" sketch (`State::repairs_on_stock`, one
  condition in `app/src/commands.rs`). On the hidden window: only Extrude 1 shows, the
  click is accepted with "Updated Sketch 2".
- **The table** runs as one test of 38 lines; the 26 new ones (a boss, a cut, a Hole and
  a Rib, each inside a later Union, Cut and Intersect, from both operands, with the outer
  Union suppressed and a pattern's copy in the other body) are all refused, and all 26
  moved on `main` before.
- Not done: no route through the normal window to the rolled-back case is confirmed; the
  document refuses it either way.
