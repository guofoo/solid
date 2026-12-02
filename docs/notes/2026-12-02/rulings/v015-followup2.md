v0.15 is merged into `main` and at the gate. It came back clean and already combined with
v0.19, which saved a round: thank you. While you worked, a designer with ten years of
SolidWorks built three real parts in Solid by hand (a pipe flange, an angle bracket, an
enclosure), on v0.14.5 and on v0.19. All three were finished and every volume matched to
three decimals. Their first sentence was: **"nothing can be placed relative to the part."**
The thing they reached for most, eight times in three parts, is what your hand-back's
ruling 11 describes. It is yours: **v0.22 "Sketch on the part"**. Two faults they found in
repairing holes are yours too, and come first because they are small.

## In your worktree

You are on a new branch `v022`, cut from `main` (v0.19, the audit's first repairs, v0.15).

## First, two faults from the by-hand session (one commit each, with tests)

A. **Use Pick on a failed Hole puts the hole where the person clicked, not in its place, and
   says nothing.** Steps, on v0.19: a flange (a disc, a hub joined on it, a bore of 40 drilled
   from the hub's top on the axis). Click the hub's side, Delete: the hub goes and Hole 1
   fails ("the top of Extrude 2 (removed) is gone"). Select Hole 1, click the disc's top
   face, Use Pick. The bore lands at X -1.688, Y 1.688, where the click was, although the
   axis lies on the picked face. Clicked further out, it broke into a bolt hole. The status
   read only "Chamfer 1 failed. 2 features wait for it".
   What must happen: a repaired hole stays where it was in the part (its last place, carried
   onto the picked face along that face's normal) whenever that lands on the picked face,
   also when the item that made its old face is gone. Only when it does not land there is
   the hole put at the click. Either way the status says which happened, in words like the
   ones you wrote for v0.14.5. And the answer to the command a person has just given comes
   first in the status; a summary of other failures comes after it, never instead of it.
B. **A hole cannot be moved by typing X and then Y.** Typing X was refused ("The hole centre
   must lie on its picked face") because Y was still at the click point and the place in
   between was off the face. A person can type X and then Y, or Y and then X, to reach any
   place on the face, whatever the place in between: say how you made that so, and what the
   panel shows in between.

## The bigger picture of v0.22

Every position in Solid today is a coordinate that the person works out by hand: the
tester's wall holes "15 from the top edge and 20 from each end" became grid-snapped clicks
and sums, and nothing ties them to the part, so nothing holds when the part changes. In
SolidWorks they would convert an edge, dimension to an edge, or drop a point on a corner,
and the sketch would follow the part from then on. v0.15 gave a sketch its face. This
version gives it the rest of the part: its edges and corners. After it, a person places
things the way they think: from what is already there.

## Rulings

1. **Convert.** In a sketch that has a face, with edges of the support body picked (or a
   face, for all its edges), **Convert** makes sketch curves that lie on those edges as seen
   in the sketch's plane: lines for straight edges, arcs and circles for round ones. A
   converted curve is tied to its edge by name (N-042): it follows the edge when the part
   changes, cannot be dragged, and is drawn so that a person can tell it from a drawn one.
   It is a curve like any other for outlines (v0.17 finds outlines from curves that share
   points: a converted edge can close an outline with drawn lines), relations and
   dimensions. An edge that is neither straight nor round in the sketch's plane is refused
   with words. Proof: a boss on a plate whose outline is two converted edges of the plate
   and two drawn lines; the plate made longer and wider; two sides of the boss stay flush
   with the plate's sides, and the volume is the formula's.
2. **Points on the part.** While drawing in such a sketch, a point snaps to a corner of the
   support body, to an edge, and to the centre of a round edge (the rim of a hole, the foot
   of a boss), and the snap leaves a relation that holds when the part changes: on that
   corner, on that edge, concentric with that rim. Alt places freely, as today.
3. **Dimensions to the part.** **Dimension** between a sketch point, line or circle and an
   edge of the support body gives a distance that drives the sketch like any other
   dimension. Proof, the tester's own case: on the wall of an angle bracket, a circle of 7
   dimensioned 15 from the top edge and 20 from the end edge, cut through; the wall made
   taller and longer; the hole is still 15 and 20 from those edges.
4. **One way.** The part is given; the sketch follows. Nothing in a sketch can move the body
   it refers to, and the cycle guard of v0.15 covers these references. The sketch says
   whether it is fully constrained, counting them.
5. **When what it refers to is gone,** the sketch says which edge or corner, in the
   document's words, keeps its last solved shape, and what is built on it waits, as for a
   missing face. The reference can be given a new pick, or released so that the curve or
   point becomes an ordinary one.
6. **When the part changes so that the sketch cannot be solved** (a dimension to an edge that
   now contradicts another), the sketch says so and names the dimension; it keeps its last
   solved shape. "A sketch in a document is always solved" (N-024) still holds for every
   edit a person makes.
7. **A build never changes the document.** What a sketch's points come to after the part has
   changed is worked out by the build and shown; it is not written into the document, does
   not mark it modified and adds no undo step. You met this in v0.15 with the placement
   fields: the same rule, now for every coordinate of a sketch that has a reference.
8. **A Hole from two edges.** A Hole on a flat face can be placed by its distances from two
   picked straight edges of that face. The panel shows the two distances in place of X and
   Y and lets a person go back. The hole follows those edges. Proof: the same wall hole,
   made as a Hole.
9. **Exact bodies only.** References are found on the exact body. On a body that is only
   "about" the commands are refused with words that say so.
10. **Files.** The next file version, written only when a document has such a reference;
    take the number that is free on `main` when you merge (17 is promised to v0.17, 18 to
    v0.20: yours will be settled in your merge round, so keep it in one place).
11. **The demo**, `demos/v0.22.sh`: the proofs of rulings 1, 3 and 8; a point dropped on a
    corner and one concentric with a hole's rim, and the part changed; an edge taken away
    and the message; a contradiction and its message; undo and redo; save, reopen, same
    bodies; the two faults A and B.
12. **Not in this version:** references from a sketch on Front, Top or Right to a body;
    edges seen edge-on (silhouettes); Offset; a relation between two different bodies.

If time runs short, cut from the bottom: ruling 8, then 3's circles, then 2's concentric.
Rulings 1 and 3 on straight edges are the version.

## How to work

- In work beside you: v0.16 (a failed feature passes its body on; roll back: the document's
  evaluation and the tree), v0.17 (outlines found from curves; it is merging with your v0.15
  right now, so the sketch code in `crates/model` will change under you once more: keep
  your sketch changes in files of their own where you can), v0.18 (STEP export, beside the
  exact build), v0.20 (a mirror across a picked face, a pattern about a picked axis,
  Measure between edges, in `app/src/patterns*` and `app/src/measurement*`), v0.21 (an
  exact Shell, in the engine's shell code). Name every shared file you change.
- Everything else as in your last brief: tests with their neighbours; the demo scripts'
  texts and click places; the changelog entry, README lines and a few lines of
  `docs/ARCHITECTURE.md`; the release checks before you hand back (your demo five times,
  every other demo once, the whole suite; `CARGO_BUILD_JOBS=4`); the timing table; about
  three hours; and a hand-back that **leads with "Can this be merged: Yes" or "No"**, in
  your last message and in `DIR/report-v022.md`.

The environment rules are the ones you were given. Commit on `v022` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v015
