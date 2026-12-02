`v0.19` passed the gate on `main` (fifteen demo scripts, 1,003 tests) and is being tagged.
Well done, and fast. A by-hand session came back while you worked: a designer with ten years
of SolidWorks built three real parts (a pipe flange, an angle bracket, an enclosure), partly
on your build. Your three items worked as a SolidWorks user expects: true elevations ("the
sections now read correctly"), sums in fields ("120/2", "75/2+3/2" made radii painless), and
a pattern along an edge on an exact body. Their ranked list of what they reached for and did
not find has several things in your part of the code. They are your next version:
**v0.20 "Measure and mirror"**.

## The bigger picture

The tester's first sentence was: "nothing can be placed relative to the part". Sketches that
refer to the part are another engineer's work. But the same complaint shows in three smaller
places that are yours: a Mirror always starts on the Right plane and its plane has to be
typed, where a SolidWorks user clicks a face; a circular pattern cannot turn about a hole or
an edge of the part; and Measure knows only points and flat faces, so the tester checked
every hole position by reading the STL. You made a pattern follow a named edge in v0.19.
This version does the same for a mirror's plane and a pattern's axis, and lets Measure
answer the questions a person asks of a finished part.

## In your worktree

You are on a new branch `v020`, cut from `main` (v0.19, plus a first round of audit repairs
in the engine's worker).

## Rulings

1. **Mirror across a picked flat face.** With a flat face picked, Mirror uses that face's
   plane. It remembers the face by name (N-042), follows it when the part changes, and says
   which face is gone when it is. The panel shows that the plane comes from a face and lets
   a person go back to Front, Top or Right. For a mirror of a whole body and of a hole or a
   cut alike. Proof: half a bracket mirrored across its end face; the half made longer; the
   mirror plane moves with the end face and the whole is twice the half.
2. **A circular pattern about what is picked.** With a round face picked (a hole's wall, a
   boss's side), the pattern turns about that face's axis; with a straight edge picked,
   about that edge. By name, following, as above. Proof: a plate with a boss off centre and
   one small hole beside it; six holes about the boss's axis; the boss moved; the six follow.
3. **Mirror and patterns start with what is selected.** A selected Hole or Cut is mirrored
   or patterned as a feature; a selected body as a body. The tester once got "Whole body"
   ticked for a selected Hole on one part and unticked on another: find the rule, make it
   one rule, and say what it is.
4. **Measure answers more.** Two straight edges: the distance when parallel, otherwise the
   angle and the shortest distance. A round face or a circular edge alone: its diameter and
   where its axis is. An axis (through a round face) to another axis, to a flat face, to a
   straight edge, to a point: the distance. A point to an edge. The words in the status say
   what was measured ("Axis of Hole 1 to the side of Extrude 1 along Line 2: 20 mm"). What
   exists today (point to point, point to face, face to face) is unchanged.
   Proof: on the tester's bracket, two holes of 7 in the wall, 15 from the top edge and 20
   from each end: each of those numbers read with two clicks.
5. **Mass.** A part has a Density in its panel, in g/cm³, 1 until changed; the mass is shown
   under the volume, in g, or kg above 1000 g. Saved with the part. The file version for it
   is **18**, written only when a density is not 1 (versions are given in the order versions
   land: 15 is yours from v0.19, 16 and 17 belong to two versions that land before this
   one; your reader admits 1 to 18 for now, and the merge round will settle it).
6. **A panel heading names what is selected.** The tester saw "Position in Chamfer 1" with
   Circular Pattern 1 selected. Find the cause; the heading names the selected item's own
   place.
7. **The demo**, `demos/v0.20.sh`: the proofs of rulings 1, 2 and 4; a density typed as
   "7.85" and the mass read; ruling 3 on a Hole and on a body; save, reopen, same bodies.
8. **Not in this version:** reference planes as items of their own, a mirror between two
   faces, materials by name.

## How to work

- Three versions are still in work beside you: v0.15 (a sketch on a face follows its face:
  sketch placement, `app/src/features.rs`), v0.16 (a failed feature passes its body on; roll
  back: the document's evaluation, the tree), v0.18 (STEP export), and a new one, v0.21 (an
  exact Shell, in the engine's shell code). v0.17 (outlines found from curves: the sketch
  code) is back and merging. Stay out of those places where you can and name every shared
  file you change.
- Everything else as in your last brief: tests with their neighbours, the demo scripts'
  texts and click places, the changelog entry and README lines, the release checks before
  you hand back (your demo five times, every other demo once, the whole suite), the timing
  table, about three hours, and a hand-back that **leads with "Can this be merged: Yes" or
  "No"**, in your last message and in `DIR/report-v020.md`.

The environment rules are the ones you were given. Commit on `v020` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019
