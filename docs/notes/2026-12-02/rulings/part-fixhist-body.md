## Your findings: history, outlines and density (review of the document)

Numbers are the review's. Rulings say what must be true, not how.

- **4 (a wrong part, silently).** A 40 by 20 rectangle with a round hole of radius 2,
  extruded 10. One outside side is deleted in the sketch. The part becomes a plug the size
  of the former hole (125.664 mm3 where there were 7,874.336), and the build succeeds: the
  circle that was a hole is now the only closed outline. What must be true: an outline that
  was a hole in another never becomes material because the outer one was opened. A sketch
  whose outer outline is open is open; the feature fails as v0.17 says ("no closed
  outline"), the last good body stays, and closing it brings the plate back with its hole.
  The neighbours: an island inside a hole; two outlines of which one is opened; a slot.
- **6 (a wait that never ends).** A circle extruded from a sketch on a plane 20 above Top; a
  later Hole made to miss; the Fillet above it selected: the window stays at "Checking
  feature history" for ever. The recovery asks for a recipe that the base-plane sketch
  cannot give and returns without an answer. What must be true: every request for a build
  gets an answer, a result or a reason, on every path; nothing the window waits for can go
  unanswered. Look for every early return in the history worker and its callers.
- **8.** Opposite sides of a rectangle deleted and each remaining side closed into a
  triangle: whichever is closed first takes the old cap's name, so a feature on the old top
  follows the order of drawing. What must be true: when one outline becomes two and it
  cannot be told which is the old one, neither is: both are new, and a feature on the old
  face says its face is gone and asks for a pick (N-042, N-049).
- **11 (a wrong mass).** A part's density set to 7.85; its Hole removed; the box that is
  left shows density 1. What must be true: a part has one density, and it stays with the
  part through every edit that keeps the part: removing or deleting a feature, a new
  feature on top, roll back and forward, undo and redo. (Another engineer is making a
  combination state whose density it takes; this is the other half.)
- **12.** A separate boss on the top face of a holed box; the Hole made to miss; the box
  recovers without its hole but the boss waits for its sketch. What must be true: when a
  failed feature passes its body on (N-050), everything that refers to that body is rebuilt
  on it, in other parts too.
- **13.** A box mirrored across a plane that belongs to a second part, with Keep Original;
  the second part deleted: the mirror loses its plane and the original box goes with it;
  a Fillet above waits. What must be true: a mirror or pattern that fails passes on what it
  would have kept (the original, when Keep Original is on), like every other failed
  feature.
- **16.** Rolled back to before a Cut, with the stock shown still selected; Shift-select a
  separate tool; Union: refused with "Box 1 is part of Cut 1". What must be true: Union,
  Cut and Intersect made while rolled back go in at that place, by the same one operation
  that wraps the body shown for every other command.
- **17 (a number that is not the picture).** Rolled back to before a Cut; its cylinder tool
  selected in the tree: the panel shows the tool's volume though the window shows the
  stock without the cut. What must be true: everything that belongs to a rolled-back
  feature is marked rolled back, and nothing the panel shows belongs to something the
  window does not show.
- **18.** A Mirror of a Hole is suppressed and the Hole has failed: the export's list of
  what is not in the file blames the Mirror too. What must be true: a suppressed feature is
  never reported as failed.
- **The neighbours** of 6, 12 and 13 together: go through every kind of feature and ask
  what it passes on when it fails, and what refers to it from outside its own part.

The engineer who built History is, at this moment, changing how the tree is shown
(`app/src/object_list.rs`, `app/src/parts.rs`, `app/src/history.rs` for rows and menus) on
another branch. Keep your changes to the evaluation in `crates/model/src/document/history.rs`
and to what `app/src/history.rs` and `app/src/combine.rs` ask of it, and name each line of
`app` you had to change.
