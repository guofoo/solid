Your repair is right, and its number says why it mattered: a sixteen-item part took 1.57 s to
open and now takes 0.1 ms. It does not merge cleanly: v0.27 (STEP import) landed in the
reader while you worked, and `crates/model/src/file.rs` conflicts in one place. That merge is
the first thing in this round. The rest is what I told you was coming: the two reviews and
the by-hand session are back.

## What came back

Two engineers who wrote none of today's code confirmed thirty-four faults in it; a tester
built three real parts by hand. The reviews are in `DIR/review-a.md` (the document) and
`DIR/review-b.md` (geometry and window), the tester's findings in `DIR/by-hand.md`. Read all
three: several are about names, and you will see the pattern. Four fresh engineers are
repairing most of them on branches `fixfiles`, `fixview`, `fixdoc` (planes and attached
sketches, the document review's findings 1, 2, 3, 5, 7, 9, 10, 14, 15) and `fixhist`
(history and outlines: 4, 6, 8, 11, 12, 13, 16, 17, 18). The ones below are in code only you
know.

## In your worktree

You are on a new branch `fixnames`, cut from `repairs3`. First `git merge main` (it is at
`0a2f4bf`: v0.22, v0.23, v0.25, v0.27) and resolve `file.rs`, keeping "opening a file builds
nothing" true for an imported part as well; then the findings, one commit each, each
reproduced by a failing test before you change anything, and each with its neighbours.

## The findings

1. **Geometry review, finding 3 (a wrong part, silently).** A cube patterned 50 mm along X;
   the copy cut away; the survivor mirrored across its right face at X = 10. The cutter is
   moved so that it removes the original instead. The mirror's stored face name now
   resolves to the copy's right face at X = 60, builds as exact and says nothing: both
   faces have the same generator, and the resolver takes whichever is the only one left.
   What must be true (N-042): a name is the name of the face or edge that was picked. A
   copy's face is another face. When the picked one is gone the feature says so and asks
   for a pick; it never moves to a face that merely has the same maker. This holds for
   every kind of named pick there now is: Fillet, Chamfer, Shell, Hole, a sketch's face
   (v0.15), a plane's faces (v0.24), a mirror's plane and a pattern's edge or axis (v0.19,
   v0.20), an Up to Face (v0.23), and a sketch's references to edges and corners (v0.22);
   and for copies made by Linear Pattern, Circular Pattern, Mirror and Duplicate.
2. **Geometry review, finding 11.** One vertical corner of a 50 by 20 by 40 box rounded at
   2 mm. A click on the 48 mm straight edge that is left along the front top: the name is
   that edge's, and right; the length shown is 89.142 mm, the whole tangent chain's, and a
   pattern along that edge loses its direction. What must be true: what is said and used
   about a picked edge is about the edge that was named. The tangent chain is what Fillet
   and Chamfer take when a person clicks one of its members, as today, and nothing else.
3. **By hand: a Hole's X and Y are refused for a place that is on its face.** Flange: a
   disc 120 in diameter and 12 thick, a hub 60 in diameter and 30 high joined on it, a bore.
   Iso view; click the disc's top in front of the hub; Hole: it reads X 25, Y -37. Typing X
   27, then X 40, then Y 0 (with X 40), then Y -45 (with X 0, Y -30) each gave "The hole
   centre must lie on its picked face"; every one of those places is on the ring. After a
   small accepted change (X 25.5) the same edits went through. That was before your v0.22
   changed how a pair is typed. Play exactly these steps on today's `main`; if any of it is
   left, find the cause (my guess, no more: the face is a ring and the test is made against
   a piece or a stale body).
4. **By hand: a Hole's numbers change when the hole has not moved.** Bracket: a Hole on the
   wall at X -20, Y 15; the wall made 80 high instead of 60. The hole stays where it was in
   the part, which is N-044 and right. But the panel now reads X -40, Y 5, because X and Y
   are read from the middle of the face, and the face grew. The tester took the hole to
   have moved. What must be true: a hole's X and Y change only when the hole moves. They
   are read in the frame the hole is fixed in (N-044), not from the middle of its face.
   Centre still puts the hole at the middle of the face. From two edges (v0.22) is how a
   person ties a hole to the part. The demo scripts and the changelog quote X and Y values:
   change each script with the smallest change and list them; I will record this as a
   decision.
5. **By hand: words that mislead.** The end face of an extrusion that runs sideways is
   called "the top of Extrude 1" (a plane made from a bracket's end face says so). A sketch
   on the bottom face of a disc is labelled "Top (XZ)". Measure names an edge as "the edge
   between the side of Extrude 1 along Line 5 and the side of Extrude 1 along Line 6". What
   must be true: the words for a face say what a person sees: top and bottom only when the
   face looks up or down; otherwise the end or the start of the extrusion. A sketch on a
   face says which face it is on. An edge's name fits in the status bar. The audit found
   the words for a name written in three places (`crates/model/src/document.rs`,
   `crates/engine/src/exact/names.rs`, `exact/round.rs`): one place now. These are words
   only: the stored names and every file stay as they are. Search `demos/` for each phrase
   you change.

## How to work

- A changelog entry at the top titled `## Fix release (number given at the merge)`, in the
  style of the entries there, with the line for your `repairs3` work in it. `docs/ROADMAP.md`,
  `docs/DECISIONS.md` and `AGENTS.md` stay mine.
- The engineer of History is changing how the tree is shown and uses the mapping from a
  picked face to the feature that made it (`app/src/parts.rs`): leave that mapping where it
  is in this round, and say in your hand-back what moving it behind the engine would take.
- Before you hand back, on a release build: every `demos/*.sh` once and the whole suite;
  `CARGO_BUILD_JOBS=4`. About two hours; take the findings in this order and say exactly
  which are done. Hand back **leading with "Can this be merged: Yes" or "No"**, in your last
  message and in `DIR/report-fixnames.md`.
- One more thing you reported: "the shared-file lease test reported another holder". Twelve
  engineers are running the same tests on this machine, and the lock registry is one folder
  in the temporary directory. I have noted it for the engineer on `fixfiles`; if you meet
  it again, rerun and say so.

The environment rules are the ones you were given. Commit on `fixnames` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v015
