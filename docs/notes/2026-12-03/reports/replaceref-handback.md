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
