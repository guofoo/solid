You are an engineer joining Solid: a SolidWorks-class 3D CAD application in Rust on Makepad,
built in small versions that a person can use. Read `AGENTS.md`, `docs/ARCHITECTURE.md`
(above all "Sketches"), `docs/ROADMAP.md` and `docs/DECISIONS.md` (N-024, N-042, N-049)
first. Your version is **v0.17 "Outlines"**. You build it whole: the code, its tests, the
check on the real window, its demo script and its changelog entry.

## The bigger picture

A person draws a rectangle, extrudes it, rounds an edge and drills a hole. Then they change
their mind about the shape of one end. In SolidWorks they delete that side of the rectangle
and draw something else, and the part comes back with its round and its hole. Here, deleting
one side removes the whole rectangle, and a rectangle drawn again in its place is a new one:
every feature above has lost its faces and must be picked again. A tester called this the
thing that blocks a person. The cause is one early decision: an outline exists only because a
drawing tool made it (N-024). Decision N-049 replaces that: an outline is whatever the curves
close. After your version a sketch can be edited like a drawing, and the part built on it
survives the edit.

## Rulings

1. **Outlines are found from the curves.** Every closed chain of lines and arcs that meet at
   shared points is an outline, however and whenever it was drawn: by Rectangle, by Line one
   segment at a time, by a slot, after Sketch Fillet, after one side was deleted and another
   drawn. A circle is an outline by itself. An outline inside another is a hole in it, as
   today. Everything today's tools draw gives the same outlines as before, and so the same
   bodies: the four samples and every demo script build to the same volumes.
2. **Deleting a line removes that line**, and the relations and dimensions that cannot live
   without it; the status says what went ("Deleted Line 3 and 2 dimensions"). One undo step,
   with a name. The points other curves use stay.
3. **An open outline shows.** It is not filled; its open ends are marked in the view; the
   sketch says how many ("The outline is open at 2 points"). A feature built on a sketch
   with no closed outline fails as features fail today, with words that name the sketch and
   say why, and the last good body stays on screen.
4. **Closing it brings the part back.** Draw from one open end to the other, the ends
   snapping to the points that are there: the outline is closed, the feature builds, and
   every feature named after what stayed (the top, the sides along the lines that were not
   deleted, the edges between them) is on its face or edge with no new pick. A feature on
   the side that was deleted says which face is gone (N-042) and is repaired with Use Pick.
   Proof: a 60 by 40 rectangle extruded 10, a fillet on the top edge of one long side, a hole
   in the top; one short side deleted; two lines drawn in its place that meet in a point
   beyond it; the body is a plate with a pointed end, with its fillet and its hole, and no
   pick was needed.
5. **A name does not depend on bookkeeping.** N-042 names a side face by the sketch line it
   comes from. Nothing in a name may depend on the order in which outlines were found or
   drawn: adding a second outline beside the first, or deleting and redrawing a side, must
   not change what the first one's faces are called. Where one feature has several outlines
   and so several tops, say how they are told apart, in a way that survives this.
6. **A branch is reported, never guessed.** Where three or more curves meet in one point,
   that point is marked and the sketch says "Lines branch at a point"; curves that belong to
   no single closed chain are in no outline. Regions between crossing lines are not worked
   out in this version.
7. **Paths and centrelines as today.** An open chain is still what Sweep takes as a path.
   Centrelines are never part of an outline.
8. **A sketch in a document is always solved** (N-024): that stays. Curves that meet share a
   point: that stays.
9. **Files.** Every older file opens to the bodies it had. If what an older file stored as
   its outlines differs from what you find in its curves, say in which cases, and keep the
   body the file had. A new file version is written only when a document needs it.
10. **Not in this version:** Trim, Split, lines that cross without a shared point, Offset.
    Say in the hand-back what Trim would need from what you built.
11. **The demo**, `demos/v0.17.sh`: the proof of ruling 4, with the open state and its marks
    and words in between; a rectangle drawn with the Line tool one side at a time and
    extruded; a second outline added beside the first and the first one's fillet still on
    its edge; a branch reported; undo and redo through all of it; an older file opening to
    the same volume; save, reopen, same bodies.
