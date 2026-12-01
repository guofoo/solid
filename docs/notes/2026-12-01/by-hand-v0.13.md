# By-hand session on v0.13 (2026-12-01)

An engineer who wrote none of the code used the release build of `v0.13` on a hidden window:
the README's tour exactly as written, the four samples, then a part of their own off any
script. Findings only; nothing was changed. This is their report as handed back. The frames it
names were in the session's temporary folder and may no longer exist.

**Verdict:** v0.13 is safe to show to SolidWorks users if someone guides them, but not to hand
over unguided. The first thing that will trip them is the plate sketch. If they dimension a
rectangle and then Sketch Fillet its corners, the fillet is refused. If they fillet first and
then dimension a side, the radius can no longer be changed.

## Findings, worst first

### 1. The tester's own part cannot be exported to STL, and the message names the wrong cause. Blocks the person.

- **What they did:** built a 92 x 60 x 10 plate with five holes (Linear Pattern); added a boss
  with a centred hole and joined it with Union; made one Extrude Cut circle at (-20, 15) and a
  Circular Pattern of it (6 around Y); selected the top item and pressed Mirror (plane Right,
  Keep Original); saved and ran `solid --export-stl out.stl mypart.solid`.
- **What happened:** `The model is too far from the origin for STL.` The part is 92 mm across
  and centred on the origin. Volume, save and reopen all work. The same file with only the
  Mirror suppressed exports. The four samples and the tour file all export.
- **Cause (inferred):** each mirrored cut overlaps its original by about 0.02 mm, so the union
  keeps six hair-thin lens-shaped through-holes. The STL check treated a triangle that
  collapses in 32-bit numbers as a precision failure and worded every such failure as "too far
  from the origin".
- **Expected:** STL export works, or a message that names the sliver.

### 2. Sketch Fillet and dimensions do not mix. Blocks the person.

- **(a) Dimension first**, the SolidWorks order: draw a rectangle, dimension it 90 x 60, pick
  the four corners, press Sketch Fillet. Result: `Corner 1 (Point 4): The edit requires other
  points to move.` Nothing is rounded.
- **(b) Fillet first, then dimension:** round four corners (R12 by default), dimension the top
  side: that works. Then click R12 and type 8: `The shared radius does not fit the adjoining
  lines.` Every value is refused (10, 11.9, 12.5, 15, 6). With no length dimension, 12 to 8
  works.
- **(c)** After filleting, clicking a side dimensions only its straight part (68), not the
  overall 92.
- **Expected:** dimension and fillet in either order, and change the radius at any time.

### 3. Mirror fills every hole that is not symmetric, without a word, and a patterned feature cannot be mirrored on its own. Wrong shape.

- After the Mirror, moving the seed hole of the row of five from X -30 to -35 made all five
  holes vanish from the final part: the mirrored copy is solid where the moved holes are, and
  the union fills them. The first Mirror press had already silently filled all six circular
  cuts.
- Mirror on the Cut under the Circular Pattern is refused (`For Mirror, select a body that is
  not part of another`). A Mirror of a pattern has no `Whole body` box, so whole-body mirror is
  the only one on offer.
- **Expected (SolidWorks):** Mirror copies the selected features across the plane and leaves
  the existing holes alone.

### 4. Remove Feature on a pattern's seed hole turns the pattern into five copies of the plate. Wrong shape.

- Delete on the seed is refused, so the tester pressed Remove Feature. Status: `Hole 1
  removed. Extrude 1 is back.` The pattern then repeated the whole Extrude: 212 x 20 x 60 mm
  and 130,272 mm3 (it was 57,291). Undo restores the part.
- **Expected:** the pattern goes with its seed, or the app asks first.

### 5. Typing right after pressing Hole edits the item that was selected before. Wrong shape, timing-dependent.

- Click a face of the finished part, press Hole, at once click where the new hole's Depth
  field sits, type 8, Return.
- For about 0.5 to 1 s the status reads `Building Hole` while the panel still shows the
  previous feature. The 8 went into the previous hole's Diameter and the new hole was never
  created. In another try the new hole's X and Y were blank for a moment; typing there gave
  `The picked face is unavailable`.

### 6. A boss sketched on a face becomes a separate body, so a "through" hole in it stops at the plate. Confusing.

- Sketch on Face, Circle, Finish Sketch, Extrude, as the status invites: the Extrude is a
  second top-level body. Hole plus Centre on the boss top bores through the boss only, and it
  still stops at the plate after a Union.
- The how-to says to Shift-click the body before Extrude to get a boss. Nothing on screen
  says so.

### 7. Sketch Fillet with nothing picked leaves the previous tool active. Confusing.

- The status changed to "Pick corners..." but Rectangle stayed active, so the corner click
  started a new rectangle.

### 8. Measure's label on the line shows a different quantity depending on the faces. Confusing.

- Two nonparallel faces: the label on a 91.55 mm line reads `12.146 mm`, the distance from the
  point to the face.
- Two parallel faces: the label read the slanted `19.198 mm`, with the wanted 10 mm only in
  the status bar. (Found later: the first pick was on a rim, not a face.)

### 9. The green Y axis looks dashed above `plate.solid`. Cosmetic.

- It is aliasing, not a dash pattern: the axis is a hard-edged band about 1.4 points wide
  that snaps between one and two pixels every 55 pixels or so when it is slightly off
  vertical.

### 10. Smaller items

- The bracket sample's bore is 1 mm off-centre; the new fields show `X -1`, `Y 1`.
- Line tool: two clicks, then Escape, discards the segment (documented; Path is for open
  lines).
- Fields: `12mm` and `3+4` are not accepted; an empty X answers "The hole centre must lie on
  its picked face"; `-0` reports `X -0 mm`.
- Escape during a section-arrow drag does not cancel the drag. With a sketch point selected,
  Escape finishes the sketch instead of clearing the selection first.

## What worked well

- The README tour works exactly as written. The fillet kept its edge after 60 was changed to
  80.
- All four samples open and look right with icons.
- Hole X, Y and Centre are exact once the hole is built, on a top face, a boss and a side
  face.
- Linear Pattern: Count, `Whole body` and Undo all behave, with exact volumes. Circular
  Pattern of a cut works.
- Count, Angle, Axis, Spacing and Diameter refuse bad input with clear messages.
- Circles drawn over a hole and a boss in a sketch on a face sit exactly on their edges.
- Seven dimensions stay readable; clicking a number edits it; free points drag; a point under
  a relation mark can still be picked.
- All six views, Section with the arrow dragged, On Face on a side face, and wireframe work.
- Undo and redo, 17 steps each way. Save and reopen bring everything back.

## Looked for and not found

- Mirror or pattern of a single feature anywhere in the tree.
- A "merge result" switch on Extrude, or Through All across bodies.
- Pattern direction or axis by picking an edge or a round face.
- Convert Entities (project body edges into the sketch).
- Dimensioning a rounded rectangle to its virtual sharp corners or overall width.
- Orthographic standard views (outside a sketch they are in perspective).
- Double-click to edit a sketch or feature, or to show its dimensions.
- Units and arithmetic in fields.

## Where each finding went

| Finding | Ruling sent to | File in `rulings/` |
| --- | --- | --- |
| 1 | Save and export engineer | `by-hand-fixes-stl.md` |
| 2, 3, 5, 7, the sample's bore, field messages, Escape in a sketch | Patterns, holes and fillet engineer | `by-hand-fixes-patterns-holes-fillet.md` |
| 4 | Same engineer, already from the review | `review-fixes-patterns-holes-fillet.md` |
| 8, 9, Escape during a section drag | View engineer | `by-hand-fixes-view.md` |
| 6 | Status text now; a boss that merges by default is on the roadmap under "Then" | |
