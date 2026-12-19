# Roadmap

Solid is a SolidWorks-class 3D CAD application. This roadmap replaces the old plan
(`../solid/docs/design/MILESTONES.md`: 12 milestones, 4,227 requirements, a 95/100 gate each).

**Status (2026-12-15, 23:10): v0.1 to v0.34 are done and tagged, with repair releases through
v0.34.5 (2026-12-14). The architect's grade of v0.34.5 is 84 of 100 (90 passes; 88 on
v0.34.4), given after the sixteenth by-hand session: every piece held and about forty
volumes were right, and it found a typed size that is not reached and not said. No new
command has been started since v0.34 (2026-12-03): the work has been repairs, each read
before it merged (N-101). **`main` builds on the platform as the owner updated it on
2026-12-10: the port merged on 2026-12-14 at 20:28 (N-354).** In work: v0.34.6 (merged: what a
Fillet's pick says of its tangent run, N-356, a typed size in a sketch that keeps its
constraints, N-361, N-362, the status bar's words, N-369, the gate of Edit Sketch,
merged on a review that was not clean with its three open findings in the changelog,
N-373, N-378, the names of a Loft's sides with the words for a pick on a copy, clean at
its sixth read, N-380, N-384, typed Corners on an outline with copies or a fillet,
held to what nothing free has to move for, clean at its third read, N-386, N-388, and
the toolbars that wrap, clean at their third read with three claims of the changelog
cut to what was measured, N-390, N-392, and a Loft that is exact however each
section's sketch was made, clean at its first read, N-363, N-400, N-406; read and back
with an engineer, each not clean: Dimension asking for its value, in its third round,
N-357, N-393, N-405, what Sketch on Face says of a pick it cannot use, with one rule
for every field's number, N-372, N-396, an Edit Sketch that opens only on a checked
answer, the first of two stages that replace the gate, N-382, N-403, and every
sentence about a pattern's copy, `copysay1`, N-397; ruled and waiting: a refused
creation that keeps its tool and its picks, `retry1`, N-372, Section's list in a
sketch, `sectionpick1`, N-390, the bar's late answer, `lateanswer1`, N-394, a finish
on the original of a repeat removed alone, `removealone1`, N-397, the order of a new
Loft's sections, `loftorder1`, N-398, and the digits of an approximate body's finish,
`aboutdigits1`, N-400). Next: the repairs to a sketch's close, which waited
for the port (N-293), the three updates to the architecture below (N-103), then v0.35. Since
2026-12-15 the long test runs and the demo scripts go to the owner's devhub nodes (N-374, N-384).
Assemblies, drawings and the other platforms are under Later and not started. Every worker
is a Codex agent (owner, 2026-12-15, N-404).**

## How this roadmap works

- Work ships in **versions**. Each version is a thin slice a person can use from start to finish.
- Each version has a **demo script**: a short list of clicks a stakeholder can follow. The version
  is done when the demo script works on a release build.
- Each version has a **timebox**. When the timebox runs out, scope is cut and the version ships.
  The timebox is never extended to finish everything.
- Every version keeps all earlier demo scripts working. The app on `main` always starts.
- The order of what is not built yet is a proposal. Stakeholder feedback after each demo can reorder it.
- The old requirements are a catalogue to pull ideas from. They are not a checklist to satisfy.

Timeboxes are estimates in working days of the agent team, not promises.

## Done

### v0.1 "Blocks": create and manipulate solids

Timebox: 2 days. Done on 2026-11-30, the day it was started. `demos/v0.1.sh` plays the demo script
below on a hidden window and checks every step.

**You can**
- Start the app and see a 3D viewport with a ground grid and axes.
- Orbit, pan, zoom, fit to view, and jump to front / top / right / isometric.
- Add a box, cylinder, sphere, cone or torus from the toolbar.
- Click a body to select it, in the viewport or in the object list. Shift-click adds to the selection.
- Move and rotate a body with an on-screen handle, or by typing numbers.
- Change a body's size in the properties panel (width, radius, height) and see it update.
- Rename, recolour, hide, duplicate and delete a body.
- Undo and redo every one of these.
- Save to a file, open it again, and start a new document.

**Demo script**
1. Start the app. Add a box. Add a cylinder.
2. Drag the cylinder so that it overlaps the box. Rotate it 90 degrees.
3. Change the cylinder's radius in the properties panel.
4. Undo three times, redo three times.
5. Save, start a new document, open the saved file. The model comes back as it was.

**Not yet**: combining bodies, sketches, picking faces or edges, export.

### v0.1.1: the review's fixes

Done on 2026-11-30. An independent code review of v0.1 found 14 faults and a start-up panic,
none on the demo path. All are fixed with tests except two: a path argument that is not valid
Unicode still panics inside Makepad's own start-up, and reading and writing files off the UI
thread waits (files are a few kilobytes). `demos/v0.1.1-checks.sh` checks 13 of the fixes on a
hidden window.

### v0.2 "Combine": union, cut, intersect, and export

Timebox: 1 day. Done on 2026-11-30. `demos/v0.2.sh` plays the demo below and checks it; STL export
is checked through the command line (`solid --export-stl out.stl part.solid`).

- Select two or more bodies and choose Union, Cut or Intersect.
- The result is one item in the tree with its inputs under it. Editing an input's size or
  position rebuilds the result.
- Volume and bounding size of the selection are shown.
- Export the model as STL.

Demo script: make a plate (box), cut four holes (cylinders), change the hole diameter, export STL.

### v0.3 "Sketch and extrude": the SolidWorks workflow

Timebox: 2 to 3 days. Done on 2026-11-30. `demos/v0.3.sh` plays the demo below and checks it.
Arcs can be stored and extruded but there is no arc tool yet; Revolve turns about the sketch's
vertical axis.

- Start a sketch on one of the three base planes. The view turns to face it.
- Draw lines, rectangles, circles and arcs with snapping to the grid and to existing points.
- Closed outlines are filled to show they can become solids.
- Extrude a sketch to add material, or to cut material from a body. Revolve a sketch about an axis.
- Sketches and features appear in the tree in order. Double-click to edit either, and later
  features rebuild.
- Sizes are typed while drawing or edited in the properties panel. No constraint solver yet.

Demo script: sketch an L-shaped outline, extrude it, sketch a circle, extrude-cut a hole through it,
edit the first sketch and watch the part rebuild.

### v0.4 "Finish": fillets, chamfers, shells, holes

Timebox: 2 days. Done on 2026-12-01, in one night. `demos/v0.4.sh` plays the demo below and
checks it. Cut: the rollback bar (decision N-022). A shell's inside corners are rough (see the
changelog's known problems).

- Point at a body with Select: the face or edge under the pointer lights up. Click to pick it.
- Fillet and chamfer picked edges, or every edge of a body. Shell a body, leaving a picked face
  open. Drill a hole on a picked face.
- Start a sketch on a flat face of a body. Extrude Cut goes into the body; Extrude with the body
  selected adds to it.
- Suppress a feature, or remove it and keep the body.

Demo script: turn the v0.3 bracket into a finished part with a rounded edge, a bevel, a pocket
sketched on its top face and a drilled hole, and shell a box beside it.

### v0.5 "Dimensions": constraints in sketches

Timebox: 3 days. Done on 2026-12-01, in one night. `demos/v0.5.sh` plays the demo below and
checks it. The solver is the platform's (decision N-023).

- Relations: horizontal, vertical, coincident, parallel, perpendicular, tangent, equal, fix.
- Driving dimensions: length, distance, radius, angle. Edit a dimension and the sketch follows,
  and every body built on it.
- The sketch says whether it is under-constrained or fully constrained; fully constrained
  lines turn dark. What is still free can be dragged.
- Dimensions and relation marks are drawn as text over the view and listed in the panel.

Demo script: a rectangle dimensioned 60 by 40 with a fixed corner; a circle with a radius and
two distances; extrude; change the width to 80 and watch the body follow; a conflicting
dimension is refused; remove a dimension and drag the freed corner.

### v0.7 "Patterns and mirror"

Timebox: 1 day. Done on 2026-12-01, ahead of v0.6, which waits for the owner's kernel decision.
`demos/v0.7.sh` plays the demo below and checks it.

- Linear Pattern: a row of copies of a body along an axis. Circular Pattern: copies about an axis.
- Mirror a body across a plane, keeping the original or not.
- A pattern or mirror is an item with its input under it: change the count and what is built
  on it follows.

Demo script: half a bracket mirrored into a whole one; a plate with a row of four holes from
one cylinder; the count changed from 4 to 5; a flange with six bolt holes.

### v0.8 "Sketch tools"

Timebox: 1 day. Done on 2026-12-01. `demos/v0.8.sh` plays the demo below and checks it.

- Arcs in an outline, a rounded corner (Sketch Fillet), a slot.
- Centrelines: they take part in relations and dimensions and do not extrude.
- Revolve about a centreline you drew, with the profile on either side of it.
- Relations that appear by themselves while drawing: a line drawn level is horizontal, a point
  dropped on another point stays on it. Alt places freely with none.

Demo script: a 60 by 40 plate drawn with Line, two corners rounded, a slot, dimensioned until
fully constrained, extruded; a dimension changed and the body following; half a profile and a
centreline revolved into a ring.

### v0.9 "Look inside"

Timebox: 1 day. Done on 2026-12-01. `demos/v0.9.sh` plays the demo below and checks it,
including the cut's cap colour on the frame.

- Section: cut every body by a plane (Front, Top or Right, with an offset and a flip) and look
  at the cut, which is closed with an outlined cap. A way of looking: it changes nothing in
  the document.
- Display modes: shaded with edges, shaded, wireframe.
- Measure: the distance between two picked points with its parts along X, Y and Z; for two
  flat faces the angle between them and, when parallel, the gap.
- Surface area and centre of mass under the volume.

Demo script: the shelled box and the bracket with its pocket and hole cut by a section plane;
wireframe and back; the pocket's depth and the shell's wall thickness measured.

### v0.10 "Sweep, loft and draft"

Timebox: 1 day. Done on 2026-12-01. `demos/v0.10.sh` plays the demo below and checks it.

- Path: an open chain of lines and arcs in a sketch. Sweep carries a profile along it, with
  mitred corners.
- Loft between profiles on parallel planes, as a smooth ruled surface (square to circle).
- Draft on an Extrude.

Demo script: a bent handle swept from a circle; a funnel lofted from a square to a circle; a
tapered boss; a dimension of the path changed and the handle following.

### v0.11 "Repeat and place"

Timebox: half a day. Done on 2026-12-01. `demos/v0.11.sh` plays the demo below and checks it.

- Pattern or mirror a hole or a cut, not only a body.
- A Hole at a typed position on its face, or centred on the face; move it afterwards.
- One Sketch Fillet for several corners with one radius.

Demo script: a plate with one drilled hole; the hole repeated as a row of four; the row's count
changed; the hole moved by typing and the row following; a boss with a hole centred on it; a
rectangle with all four corners rounded by one radius, changed once.

### v0.12 "Views and dimensions"

Timebox: half a day. Done on 2026-12-01. `demos/v0.12.sh` plays the demo below and checks it.

- The sketch view without perspective, so a body under the sketch lines up with it.
- Back, Bottom and Left views.
- Drag the section plane, or put it on a picked face.
- Dimension lines and arrows in a sketch.
- Measure from a point to a face.

Demo script: a sketch on the top face of a plate with a hole, its circle exactly over the hole;
the sketch's dimensions with their lines and arrows; the six views; the section plane dragged
through the part; the height of a boss measured from a point on it to the plate's face.

### v0.13 "Icons"

Timebox: half a day. Done on 2026-12-01. Judged by eye on grabbed frames; every demo script
still passes.

- Every toolbar button has an icon over its name: 31 from the old project's set, 39 drawn to
  match. The toolbar keeps its height.

### v0.6 "Exact": exact geometry

Timebox: 1 day. Done on 2026-12-01, after v0.13: it waited for the owner's kernel decision
(N-035). `demos/v0.6.sh` plays the demo below and checks it.

- The kernel Makepad removed, restored in `vendor/` behind the modeling interface.
- Curved faces are true faces: volumes, areas and centres of mass are exact and shown to
  three decimals.
- After an edit the triangle preview shows first, as fast as before, and the exact body
  replaces it when the document has been quiet for a moment (decision N-040).
- A hole that crosses its plate's edge extrudes.
- A body the kernel cannot build stays as the triangle engine built it.

Demo script: a cylinder's volume to six digits; a box with every edge rounded; a shelled box; a
plate with a hole on its edge; the four samples; a closed STL from an exact body; the old
engine forced by a switch.

### v0.14 "Names": faces and edges keep their identity

Timebox: 1 day. Done on 2026-12-01. `demos/v0.14.sh` plays the demo below and checks it.
Cut: a sketch on a face still does not follow its face (it needs a reference from a sketch to
a body that is not ownership, and a guard against cycles).

- A fillet, chamfer, shell or hole remembers the face or edge it was put on by what made it
  (which feature, which side, which sketch line), not only by a point (decision N-042).
  After a large edit below, it stays on its edge, or says plainly which edge is gone.
- A hole follows its face when the plate under it is made thicker, wider or turned.

Demo script: a 60 mm plate with a fillet on a short edge, stretched to 200 mm; the README
tour's part resized; a hole and its chamfered rim following edits; an edge removed by
deleting its sketch line, and the message; an older file with point picks building as before.

### v0.15 "On the face": a sketch belongs to its face

Timebox: half a day. Done on 2026-12-02, in an hour and a half. `demos/v0.15.sh` plays the
demo below and checks it.

- A sketch on a face follows its face when the body under it changes (decision N-057).
- Extrude on such a sketch adds to the body it was sketched on, and Extrude Cut cuts it,
  without a Shift-click. Separate body, in the sketch's panel, makes a part of its own.
- A sketch whose face is gone says which, and Use Pick puts it on another.

Demo script: a plate, a circle sketched on its top, Extrude: one body. The plate made thinner
and thicker: the boss stays on it. A pocket keeps its depth. The plate turned and widened:
the sketch goes with its face. The face taken away: the message, and Use Pick onto another.
An older file with a face sketch building as before.

### v0.16 "History": the tree as a history

Timebox: half a day. Done on 2026-12-02; it landed last of its batch, after five merges with
the versions that landed before it. `demos/v0.16.sh` plays the demo below and checks it.

- A feature above a failed one builds on the body below it (decision N-050). Only a failed
  base feature leaves what is above it waiting.
- Roll Back shows the part as it was before a feature; a feature made then goes in at that
  place; Roll Forward shows the whole part.
- The status gives a command's own result first and what followed from it after.

Demo script: a plate with a hole, its mirror, two fillets, a chamfer and a shell; the plate
moved so that the mirrored hole falls off: the Mirror fails and the rest is built, and the
exported STL says what is not in it. A plate with a hole and a rounded edge, rolled back to
before the hole, a groove cut, rolled forward: groove, hole and round are there. Export
refused while rolled back. Known limit: nothing can be inserted between a pattern or mirror
of a feature and its seed; it is refused with words.

### v0.17 "Outlines": edit the outline of a sketch

Timebox: half a day. Done on 2026-12-02. `demos/v0.17.sh` plays the demo below and checks it.

- An outline is any closed chain of lines and arcs that share points, however it was drawn
  (decision N-049).
- Delete one side and draw another: the body comes back, and what was on the sides that
  stayed is still on them. Open ends and branches are marked in the sketch.

Demo script: a 60 by 40 plate with a fillet and a hole; one short side deleted (two orange
marks, "The outline is open at 2 points", the last good body still in view) and two lines
drawn to a point in its place: a plate with a pointed end, its fillet and its hole, with no
new pick. A rectangle drawn one line at a time. A second outline added and the first one's
fillet still on its edge. A branch reported. An older file opening to the same volume.

### v0.18 "Exchange": STEP export

Timebox: half a day. Done on 2026-12-02. `demos/v0.18.sh` plays the demo below and checks it.
Not yet opened in SolidWorks: that check is the owner's, with the files the engineer left.

- Export STEP from the window and from the command line (`solid --export-step out.step
  part.solid`), with our own AP214 writer over the exact bodies: true planes, cylinders,
  cones, spheres, tori and B-spline blends (decision N-052).
- A body that is only "about" is left out and named, with its reason.

Demo script: the four samples exported; each file read back by a reader written for the test
(it shares no code with the writer) and its volume and area compared with the body's, to one
part in a million; a part that is "about" left out and named; a document with nothing exact
refused, and no file left.

### v0.19 "Everyday"

Timebox: half a day. Done on 2026-12-02, in under an hour, ahead of v0.15 to v0.18, which were
started with it. `demos/v0.19.sh` plays the demo below and checks it.

- The model view without perspective, with a Perspective button (decision N-051).
- Fields take units and sums: "12mm", "0.5in", "3+4", "60/2", "90deg".
- A warning in the window when a file is already open in another copy of Solid, with Open
  Anyway and Cancel (decision N-053).
- A linear pattern's direction picked from a straight edge, which it then follows.

Demo script: the six views as true elevations, checked on frames; Perspective on and off; a
box sized with "1in" and "20+5" and turned by "90deg"; the same file opened twice and both
answers; a row of holes along a slanted edge and the slant changed.

### v0.20 "Measure and mirror"

Timebox: half a day. Done on 2026-12-02, the first of the batch a by-hand survey ordered
(decision N-055). `demos/v0.20.sh` plays the demo below and checks it.

- Mirror across a picked flat face; a circular pattern about a picked round face or edge.
  Both follow what was picked (decision N-058).
- Measure between straight edges and from the axis of a hole or a boss; a round face's
  diameter.
- A density on a part, and its mass under the volume.

Demo script: half a bracket mirrored across its end face and made longer; six holes about an
off-centre boss, and the boss moved; on the surveyed angle bracket, each wall hole's 7 mm
diameter and its 15 and 20 mm from two edges read with two clicks; a density of 7.85 typed
and the mass read.

### v0.21 "Enclosure": an exact Shell

Timebox: half a day. Done on 2026-12-02. `demos/v0.21.sh` plays the demo below and checks it.

- A Shell of a box with rounded corners, and of a body made of several features, is exact,
  and so is everything put on it. Before, it was "about", and so was the rest of the part,
  which kept it out of a STEP file.
- The Shell's inner faces have names, so what stands on them follows a change of the wall.
- A Shell can leave several faces open.

Demo script: the surveyed enclosure built step by step, each step against its formula:
rounded box, shell, four bosses with blind holes, five vents, a notch, a chamfer:
43626.569 mm³, never "about". The length changed to 140 and the wall to 3, the bosses still
30 high. A closed STL and a STEP file with one solid of 66 faces. Two chambers joined by a
thin neck, which still cannot be shelled exactly, and the reason given.

### v0.22 "Sketch on the part"

Timebox: half a day. Done on 2026-12-02. `demos/v0.22.sh` plays the demo below and checks it.
The by-hand survey wanted this eight times in three parts, the most of anything.

- Convert the edges of the part into sketch curves that follow them.
- A point snapped to a corner, an edge or the centre of a round rim keeps that relation; a
  dimension from a sketch point, circle or line to an edge of the part drives the sketch
  (decision N-063).
- A Hole placed by its distances from two edges of its face.
- A repaired Hole keeps its place; X and Y can be typed in either order.

Demo script: a boss whose outline is two converted edges and two drawn lines, flush with its
plate after the plate grows; on an angle bracket's wall, a circle 15 from the top edge and 20
from the end, cut through, and the same as a Hole from two edges, both still 15 and 20 after
the wall is made taller and longer; an edge taken away, the message, Replace Reference and
Release Reference; a dimension that contradicts another, named.

### v0.23 "Up to"

Timebox: half a day. Done on 2026-12-02. `demos/v0.23.sh` plays the demo below and checks it.

- A cut or a boss ends Blind, Through All, Up to Face or Up to Next (decision N-062).
- End and Depth are on the Cut's own panel.
- What a cut is, is built and committed by the document, not by the window's code.

Demo script: five vents cut Through All through a wall of 2, then 3, then 10 mm, each volume
against its formula; a boss up to the rim of a shelled box, and the box made taller; a hole
Up to Next through the first wall only, at 2 and at 5 mm; a blind groove that stays 2 mm; a
face taken away under an Up to Face, and the message. Limits: Up to Next needs flat stock
and a boundary square to the cut that covers the profile; a new cut starts Blind at 10 mm.

### v0.24 "Planes"

Timebox: half a day. Done on 2026-12-02. `demos/v0.24.sh` plays the demo below and checks it.

- A reference plane at a distance from a base plane or from a flat face of a part, or
  midway between two parallel faces. It is an item in the tree, drawn as a pale rectangle
  with its name, and it follows what it was made from (decision N-059).
- A sketch on it; a mirror across it; the section plane on it.

Demo script: the surveyed angle bracket's gussets as a SolidWorks user makes them: a plane
10 mm in from one end face, a triangle on it extruded both sides into the bracket, a plane
midway between the ends, the gusset mirrored across it; the bracket made 120 long and both
gussets still 10 mm from their ends. A plane 20 above Top with a part on it. The section on
a plane. A plane's face taken away, the message, and Use Pick.

### v0.25 "Sketch more"

Timebox: half a day. Done on 2026-12-02. `demos/v0.25.sh` plays the demo below and checks it.
Cut: a pattern's count cannot be changed after it is made.

- A circle is sized and dimensioned by its diameter. A rectangle from its centre, and a
  Midpoint relation.
- Mirror, Pattern (a row or a ring) and Offset inside a sketch, tied to their originals.
- Trim: a piece of a line, circle or arc between two crossings (decision N-061).

Demo script: a 100 by 70 rectangle from its centre, widened and still centred; five vents
from one by a pattern; four bosses from one by two mirrors, and the first one moved; a
groove from a circle by Offset, and the circle resized; a circle and a rectangle trimmed
into a keyhole and extruded, the volume against its formula.

### v0.25.1 "A sketch that keeps up"

Done on 2026-12-02. From the code audit and the sketch engineer's own measurement: one edit
of a length took 2.3 s on a sketch of 200 lines and 21 s when the lines were joined by
coincidence relations. Now 6 and 9 ms; a sketch of 61 curves made with v0.25's tools edits
in 24 ms and drags at about forty positions a second. Solved positions agree with the old
path to 1e-9 mm on every sample and demo sketch. Solving still runs on the UI thread
(N-025): a large sketch of coupled or redundant relations can still pause the editor.

### v0.26 "Holes and ribs"

Timebox: half a day. Done on 2026-12-02. `demos/v0.26.sh` plays the demo below and checks it.
The table of screw sizes was written without access to the standards and must be checked
against them before anyone machines from it.

- A Hole is Simple, Counterbore, Countersink or Tapped, and takes a metric screw size (M2 to
  M12) that fills its diameters; edited numbers read "custom" (decision N-070).
- A Rib from one line: a wall of a typed thickness that fills from the line to the part.

Demo script: a flange with six M8 counterbored holes on a bolt circle, each volume against
its formula; a countersunk hole, and a chamfer that stays on a counterbore's rim from M8 to
M10; M3 tapped holes in an enclosure's bosses; the surveyed bracket's gusset as one line and
a thickness, adding exactly 2700 mm3, and still closed after the bracket is resized; a rib
that cannot close, refused.

### v0.27 "Exchange in": STEP import

Timebox: half a day. Done on 2026-12-02. `demos/v0.27.sh` plays the demo below and checks it.
Tested on our own exports and on hand-written files in the forms other systems use; no file
from another CAD system has been read yet.

- Import STEP from the window and the command line (`solid part.step`): each solid becomes an
  exact part that can be measured, cut, drilled, rounded, patterned and exported again.
- The part's geometry is kept inside the document as STEP text (decision N-064).
- A solid that cannot be read exactly is left out and named with its reason.

Demo script: the five exported files read back, each volume against its number; an imported
bracket with a hole drilled and an edge rounded, cut by a section, saved, reopened without
its STEP file and exported again; a file with one solid that cannot be read and one that can;
a broken file refused with its line; a file in inches.

### v0.28 "The tree"

Timebox: half a day. Done on 2026-12-02. `demos/v0.28.sh` plays the demo below and checks it.
Every tester had remarked on a tree that read from the last feature inward and grew one
indent per feature.

- A part is a heading with its features under it in the order they were made; a sketch sits
  under its feature and a cut's tool under the cut (decision N-072).
- A part has a name of its own, which stays when features are added.
- Clicking a face lights the row of the feature that made it. Double-click a feature to see
  its dimensions over the part and change one.
- The right mouse button opens a menu of what applies to what is under it; a drag still pans.
- The place a part is rolled back to is drawn as a bar between two rows.

Demo script: the README tour's part made step by step, the tree read after each step; the
part renamed "Mount" and a feature added; a face clicked and its row lit; a double-click on
the boss and its height changed from 10 to 12 on its label; a command run from the menu on
a face, an edge, a row and empty space; a part of twelve features no deeper than two
levels; rolled back, with the bar.

### v0.29 "Nothing lost"

Timebox: half a day. Done on 2026-12-02. `demos/v0.29.sh` plays the demo below and checks it.

- A recovery copy of unsaved work is written a few seconds after each change, in Solid's own
  data folder, never beside the document. After an unclean end it is offered back in the
  window: Open Recovered or Discard (decision N-073).
- A Recent list of the last ten documents.

Demo script: a part edited and not saved; the app ended at once, as a crash would; started
again: the offer, Open Recovered, the same volume, Save to the original path, and the copy
gone. The same for a document that never had a name. Discard, with its second press. A clean
Quit leaving nothing. Two copies of Solid not offering each other's work. A data folder that
cannot be written, and work going on. Recent, with a file that is gone.

### v0.30 "Habits"

Timebox: half a day. Done on 2026-12-02. `demos/v0.30.sh` plays the demo below and checks it.
From the second by-hand session, whose verdict was "not without a guide, though it is close":
what was left were things a SolidWorks user's hands do without thinking.

- Dimension is a tool: press it first, then click what is to be dimensioned.
- The origin and the two axes are part of every sketch, for dimensions and relations.
- A boss, a cut or a rib is mirrored and patterned as a feature (decision N-071).
- A Reverse Direction switch on an extrusion.

Demo script: a sketch dimensioned with the tool, each kind of pick once; an off-centre 100
by 70 rectangle centred by 50 and 35 from the origin, fully constrained; the surveyed
bracket's gusset mirrored as a feature, 60120 mm3 at 80 long and 87480 at 120; a row of five
bosses from one; a boss flipped by the switch and back.

## Next

### In work: the batch ordered by a by-hand survey (decision N-055)

On 2026-12-02 a tester playing a designer with ten years of SolidWorks built three ordinary
parts from a description, on v0.14.5 and again on v0.19: a pipe flange, an angle bracket and
an enclosure. All three were finished, and every volume worked out by hand matched to three
decimals. Their first sentence: "nothing can be placed relative to the part". What they
reached for and did not find, by what it cost them, is the order below. v0.20, v0.21 and v0.24 have landed and are under Done.

### The repairs for the reviews of 2026-12-02 (done, v0.30.1 to v0.30.5)

Four reviews by people who wrote none of the code, two for each eight versions, confirmed 52
faults: a crash, four ways to lose or corrupt a file, and some twenty wrong parts or wrong
numbers given without a word, most of them where two versions built at the same time met.
Every one was reproduced by a failing test before it was repaired, and the branches were
merged by one engineer per pass (decision N-069), who found six more faults that no single
branch had. Decisions N-065 to N-068 and N-078 are the rulings.

### The third by-hand session's findings (done, v0.30.6)

A designer's third visit, on the code of v0.30.5: "No, not without a guide"; 15 of 25 for
"it does what it says" and 10 of 20 for "needs no guide" (decisions N-074 to N-078). Each
branch was begun by a Codex engineer and finished by a Claude engineer after the usage limit.

| Finding | Repaired on |
| --- | --- |
| Measure between hole axes read wrong | `bh3measure` |
| A driving dimension on a part's edge; a sketch that failed when its part grew; a Hole that did not stay centred; From two edges while rolled back | `bh3refs` |
| Up to Next on a rounded shell; Mirror's plane; a cut that removes nothing; a prompt on close | `bh3ends` |
| Quit could cut off a Save; the Recent list dropped an update (N-078) | `fixwaits` |
| An exact Rib over a filleted corner; one approximate feature locked the part | `bh3rib` |
| Choices as lists; Select Other; used sketches hidden | `bh3ui` |
| A Sketch Row's fields; mirror about any line; a typed length for a line | `bh3sketch` |
| Demo scripts and exact builds independent of machine load | `fixload` |

### v0.31 "Hole positions" (in work; decision N-080)

**A user can** place holes the way the Hole Wizard does: draw points in a sketch on a face,
dimension them, and make one Hole at all of them. *Timebox: half a day.*

Demo script:
1. Box 100 x 60 x 10. Sketch on its top face. **Point**: four points. Dimension each 10 from
   the two nearest edges of the part. Finish.
2. With the sketch selected, **Hole**: the panel reads "At the 4 points of Sketch 2".
   Counterbore, M5, through. One row in the tree; the volume matches the formula.
3. Edit the sketch: a fifth point at the origin. Five holes. Change one 10 to 15: that hole
   moves and the others stay.
4. Box length 100 to 140: every hole is still 10 (or 15) from its edges.
5. A round boss on the top; in a new sketch a point snapped to the centre of the boss's
   rim; **Hole**, tapped M4. Move the boss: the hole stays on its axis.
6. Delete one point: four holes, and a Measure between two others reads as before. Save,
   quit, reopen: the same part.

### v0.32 "Holes where a designer puts them" (on `main`; decision N-083)

**A user can** drill into a round face from a point on a plane over it, end a hole in the
first void it meets, and place a hole from any two straight edges of the part.
*Timebox: half a day.*

Demo script:
1. A pillow block: a base, a round boss on a pedestal, a bore through the boss. On a plane
   above the boss, a sketch with one **Point** over the boss's middle. **Hole**, simple, 6 mm,
   Depth **Up to Next**: an oil hole from the top of the boss into the bore. The volume
   matches the formula.
2. Raise the boss by its dimension, above the plane: the oil hole still starts on the boss
   and ends in the bore. Make the bore larger: it still ends in the bore.
3. A cover: a plate with a rim joined round its edge. Click the plate's top inside the rim,
   **Hole**, countersunk M4, **From two edges**: pick two outer edges of the part, 8 and 8.
   The hole is drawn while the edges are picked. Make the plate longer: the hole is still 8
   from both.
4. Click the round face of the boss and press **Hole**: the status says how a hole is put on
   a round face.

### v0.33 "Command first" (done, tagged; decision N-087)

**A user can** press a command and then pick, as in SolidWorks, for the sketch commands and
the feature commands; make a grid with one pattern; choose Mid Plane as an End.
*Timebox: half a day.*

Demo script:
1. A rectangle. Press **Sketch Fillet**, type 8, click the four corners: four rounds, one
   click each. Escape.
2. A circle through the rectangle. Press **Trim** and click two pieces: each goes at its
   click.
3. Two lines. Press **Parallel**, click one, click the other: the relation is made at the
   second click, and the tool waits for the next pair.
4. A 5 mm circle. Press **Sketch Row**: Count 5, Spacing 12, second direction Count 4,
   Spacing 12; click the circle; Apply: a grid of twenty. Change the first Count to 6:
   twenty-four.
5. Finish. **Extrude Cut**, End: Through All. A boss elsewhere with End: **Mid Plane**.
6. Press **Hole** with nothing selected, click the top face: a hole where the click was.
7. Press **Mirror** with nothing selected: the status asks for the feature, then the plane.

### v0.34 "Straight on the part" (tagged 2026-12-03; decisions N-091, N-098)

**A user can** drill a Hole straight on a round face; delete a feature together with what
is built on it, after being told what that is; add an edge to a Fillet or a Chamfer that
is already made, or take one away. Cut a groove with Revolve Cut. *Timebox: half a day.*

Demo script:
1. Open a flanged hub: a Revolve with a bore, a Fillet at the foot of the hub, a keyway
   cut in the bore and a Chamfer on the keyway's edges.
2. Click the hub's round outside, press **Hole**: Tapped M5, Depth: Up to Next. The panel
   shows **From end** and **Angle**; type 15 and 90. The hole goes through the wall into
   the bore, 15 mm above the flange; the volume is the hand figure.
3. Make the hub 10 mm higher by its sketch's dimension: the hole is still 15 mm above the
   flange and still ends in the bore.
4. Change **Angle** to 0: the hole now enters over the keyway and ends in its slot.
5. Select **Fillet 1**, press **Edges**: the view shows the hub before the fillet with the
   fillet's edge lit. Click the rim of the flange: two edges lit. Finish: both are
   rounded, and the volume is the hand figure. Again, click the first edge: one edge.
6. Select **Cut 1** (the keyway) and press Delete: a bar names what is built on it (its
   Chamfer) and what goes with them, and asks. Answer **Delete 3** (the number counts every
   row that goes): they go. One Undo brings them back.
7. Press **Hole** and click the round face of a ball: refused in words that name the way.
8. A shaft with a journal of 20: a sketch of the groove's section beside the axis, and
   **Revolve Cut** pressed in the sketch: a groove 1.5 wide and 18 at its bottom, the volume
   the hand figure. Change the bottom to 17: the groove is deeper, the volume follows.

### In work

Engineers: two Codex at a time and Claude subagents for the rest (N-084). A change to the
kernel is reviewed by the architect, against the table of volumes (N-085).

| What | State |
| --- | --- |
| v0.33.1: the sketch habits of the fifth by-hand session | Tagged `v0.33.1` (2026-12-03 01:21) |
| v0.33.2: the seam between the window and the geometry (N-089); what the README's reader found (a Hole repeated with features after it, "about" on every number of an approximate body, the status) | Tagged `v0.33.2` (2026-12-03 02:20) |
| v0.33.5: a face keeps a lasting name through a cut and a mirror (N-090); a face that cannot be named gets a sketch fixed at its place that says so (file version 37) | Tagged `v0.33.5` (2026-12-03 04:53), with v0.33.4 inside it |
| v0.33.4, the sketch: a true count of degrees of freedom with the free thing named, nothing redundant accepted, a diameter across a centreline (file version 36), Sketch Mirror of points, feature commands in an open sketch | On `main`; checked with v0.33.5, no tag of its own |
| Up to Next from every side of a hub; the status, Plane as a command, Rebuild in every row's menu, what a click will pick named before the click (`words3`, Claude) | Tagged `v0.33.3` (2026-12-03 03:18) |
| Review H: v0.33 to v0.33.2 read and run by a reviewer who wrote none of it | Done: seven confirmed faults, none that loses work |
| The repairs for review H: a command that builds on another command's picks; a Hole repeated along a picked edge; a round rim as a direction; the two guard tests (`fixh`, Claude) | In `v0.34` as v0.33.11 |
| Every test's folder in the temporary directory its own; a demo passes only by its exit status and its last line (`tmpnames` to `tmpnames3`, Claude; N-092, N-095, N-097) | In `v0.34` |
| v0.34 "Straight on the part" (N-091): a Hole on a round face (file versions 38 and 42); Delete with what is built on it; a Fillet's or a Chamfer's edges changed; Revolve Cut | Tagged `v0.34` (2026-12-03), after two holds (N-095, N-097) |
| Reviews I and J, by engineers of the other kind than the authors, and the second pass of I: 16, 9 and 22 confirmed faults, each back to the engineer who wrote the code (v0.33.12 to v0.33.19; the second rounds of Delete and Edges) | In `v0.34` |
| The third pass of review I (Codex, on the Claude-written repairs, Revolve Cut and v0.33.16 to v0.33.18), the second pass of review J (Claude, on v0.33.13 to v0.33.15), and the eighth by-hand session, all on `v0.34` (N-098) | Done: 18 confirmed faults (three of loss of work), 4 small ones, and marks of 21, 18 and 15 |
| The seventh grade, on `v0.34`: 76 of 100 (83, 85, 78, 72, 66 before) | In the changelog under v0.34 |
| v0.34.1, repairs only (N-099, N-100, N-123): a tool's picks are not the selection (`fixh3`); Delete says what it removes on every path, leaves a part its body and takes only what stands on the row (`delete3`, `delete4`); Revolve Cut finds its part and asks for its axis, and a cut that leaves two pieces says so (`revcut2`); the digits' bound measured, and a STEP file we can read back (`digits3`); a cylinder's outline as a reference in a sketch, Collinear (`sketch8`); Edges' "lost" decided on the exact body; a point on a crossing; one count of waiting rows; repeated Holes (`holes6`); Fillet and Chamfer at a boss (`fillet2`); a Circular Pattern asks for its axis (`cpaxis`); three kernel faults repaired in the kernel (`kernel1`, `kernel2`; N-109); Trim (`trim2`); and the three its tag was held for: a repeat over a row that made nothing (`seedoff`), a cut that goes through (`through1`), the status whichever answer comes first (`refreshflake`) (N-125, N-127, N-128) | Tagged `v0.34.1` (2026-12-06), held after its cut for two faults of its own |
| The eighth grade, on `v0.34.1`: 75 of 100 (76, 83, 85, 78, 72, 66 before). The tenth by-hand session, on the candidate: 19 of 25, 20 of 25, 13 of 20; a link, a cover and a plate finished and about 40 volumes right, no work lost; "not yet without a guide" | In the changelog under v0.34.1 |
| v0.34.2, repairs (N-133, N-167): lines drawn square stay square, typed or clicked, a click that picks nothing says so, and the cue is made again when the view moves (`sketch9`, `sketch9d`, N-136, N-153); one answer for a click in the Line, the Path, the Centreline and the Slot, and what the cue promises the click does (`sketch10`, N-160, N-161); a chain closed on its first corner is squared only where that moves nothing unsaid, and a typed length gives way to the close (`close1`, N-157, N-168, N-177, N-181; one fault listed, N-182); a point two relations put at one place is stored as one place (`exact2a`, N-119, N-132); the close of a heavy sketch takes the edit its last trial solved (`solver1`, N-156); a STEP file whose seam carries noise reads back, and the link and the lever go to STEP (`step2`, `step3`, N-138, with the kernel's fault 8 kept as an ignored test, N-152); two parts that fail in one edit are both named, and what the status says of failures follows the document after every edit (`refreshflake2`, `status1`, N-137, N-165, N-175). **Not in it** (the box, N-167, N-179, N-183): `refgone2` (a sketch that calls an edge "gone": the tenth by-hand session's worst finding), `smalls1`, `close2`, `redraw1` | Tagged `v0.34.2` (2026-12-08). The release check on 2026-12-07, alone: 34 demos, 2500 tests, the solver comparison 828, 39 volumes as recorded. The grade follows the thirteenth by-hand session, on the tagged build |
| v0.34.3, repairs: a sketch does not call an edge "gone" that is there, and an end of an edge that changed is said in its row and in the Edges panel (`refgone2`, N-151, N-158, N-180: first); the commit keeps a closing side's direction only where the solve that holds it moved nothing that reads (`close2`, N-182); the small ones of the eleventh and twelfth by-hand sessions (`smalls1`, N-166, N-178: merged on 2026-12-11 after a clean review, N-193); an end typed onto another point is joined to it, and the receipt says which typed sizes the join left out (`points1`, N-188, N-222: merged on 2026-12-12 after a clean fourth read, N-227; the tests its fourth read asked for, `points1b`, merged the same day, N-232); cut on 2026-12-12 at 15:28 with what was merged by then (N-193, N-244). The workers are a mix of Codex agents and Claude subagents on Opus 5.5 (N-186). **Not in it:** `refgone2`'s later rounds (N-223, N-238), a curve drawn again in the place of one removed (`redraw1`, N-155: not started), and the tree on the platform as the owner updated it on 2026-12-10 (`port1`, N-187: built, its review not clean, N-245). Listed, not in it: Midpoint inferred while drawing; Coincident of a sketch point with a model edge; a drag that draws a line; a preview of a tangent arc before its end; the filter of a refusal's list; the false "redundant"; the Edges panel's length | Tagged `v0.34.3` (2026-12-12). The release check on 2026-12-12, alone: 2620 tests, 34 demos, the solver comparison 861, 39 volumes as recorded. Used by hand before the tag (N-231); one step back from v0.34.2 listed (a piece of a split edge clicked in Edges rounds both, N-238). The grade is 84 (N-247) |
| v0.34.4, repairs (its content closed on 2026-12-13, N-289). What the thirteenth by-hand session found on v0.34.2 (N-188; the grade was 81): a Mirror or a Pattern whose seed is suppressed says so (`seed1`); Arc pressed in a Line chain is tangent to the chain (`arc1`: merged on 2026-12-12 after a clean fourth read, N-250). What the fourteenth found on `main` before v0.34.3's tag (N-231): one piece of a split edge clicked in Edges rounds that piece and no other, by one law of a click (`refgone2`, N-238, N-275; merged after a clean tenth read, N-289). The close's check of a typed length leaves the window's thread where it would take long, and what is pressed meanwhile is answered in order after the close's receipt (`closework1`, N-220, N-276, N-281, merged on N-101's line, N-284; its one listed fault repaired by `heldcue1`, N-287, N-288). The app's test crate made cheaper without losing a cell, its first two stages (`testtime1`, N-206, N-260, N-273) | Done, tagged 2026-12-13. Checked on 2026-12-13 at four threads beside the other work: 2,752 tests, 34 demos, the solver comparison 870, 39 volumes as recorded. Used by hand before the tag (N-290); nothing in what that found is a step back. The grade is 88 (N-295) |
| v0.34.5, repairs: what left v0.34.4 at its close (N-283, N-289), in this order. First, a row's notice shown whole in its panel and at most three lines of the status bar, the fillet's failure naming the right edge, small words, and from the fourteenth session a projected edge called a centreline, a depth rounded in the status and a sketch left at the top of the tree by a refused insert (`smalls2`: its fourth round, N-283). The port of the tree to the platform as the owner updated it on 2026-12-10 was in this version and has left it (N-325): five rounds of `port1` and five reads, the fifth not clean, on answers made of the old solver's last bits. It goes on as `port2`, which pins the solver the tags were built on, probed first; v0.34.5 is tagged on the copy of the platform that v0.34.4 was. Then: an open path's receipt names the Tangent it inferred and says where that moved a corner, and the commit of a close makes what its cue announces, or the cue does not announce it (`cue1`, N-197, N-232); two ends made Coincident close their outline, the join's words where the sketch is fully defined and a join onto the origin that does not end the line (`weld1`, N-202); the last side of a Line chain typed back onto its first corner closes the outline as a click there does, and the click on the first corner of a typed outline that does nothing until the pointer has moved (`selfclose1`, N-211); every reference to an edge that reads the edge's ends says when an end has changed: seven kinds of reference by seven edits, 49 cells against hand figures, seven of them a number that moved in silence (`refsay1`, N-254, N-289, N-294: a sketch on a free plane and a sketch's edge that has split are stage 2; a piece cut again that should read as split, and pieces that read alike, stage 3; a Hole's distances and a pattern's direction read the edge's line and stay silent); a Loft's side faces get names, so that the four kinds of reference that end at one can say when it moves (`loftnames1`, N-294, N-315: a role in the facade only where an edge of the face lies on a curve of the first section, read by the architect; bodies of triangles stay unnamed); a Chamfer whose edge ends at a conical Loft's wall or at a revolved arc is shown as the exact body the kernel builds, where the facade's triangulation refused it and an approximate one with a flat end was shown (`chamferend1`, N-315, N-319: no pole on a plane, measured over the corpus first); what the window shows after an edit is what it shows when the saved file is opened (`approx1`, N-261: the cause is in the window and not in the engine, a preview taken after the final answer for the same recipe; the truth is the failure; a table of routes by documents asserts that every route shows what the opened file shows, N-303). From the fifteenth by-hand session (N-290): Sketch on Face pressed with nothing selected takes the flat face clicked next (`facefirst1`: the first thing that trips a SolidWorks user; merged 2026-12-13, N-302); a Fillet's or a Chamfer's pick says how far the tangent chain carries it, before Return (`chainsay1`: measured, the part built is right by the rule and the fault is words; its repair under six laws built, N-339, N-340, and its review clean, N-351; it merges after the tag; out of this version, N-344); Save ends nothing and finishes nothing: the tool, its picks and its form stay in hand, a typed value is entered, the key does what the button does, and one sentence names what is open and not in the file (`savehand1`, N-297: 262 states, in 55 of which Save today closes what was open; the first Save of a new document and Save As under the same law are `savehand2`, N-307). After the port is merged: a refusal names the relations the platform's own conflict analysis names (`conflict1`, N-196); every test the engine makes on a settled sketch (a line's two ends, corners, an overlap, a crossing) is judged at the sketch's zero through one function and held by one generated table, and no line shorter than that zero can be drawn, typed, dragged to or made by a tie (`zero1`, N-245, N-248; by N-304 it rules first where the zero stands, at the door of a gesture and of a new feature and not over what a document already holds, and what a designer can still do with a sketch that holds a detail under it; its first cell is a neck of 8,000 mm3 that v0.34.4 itself loses when its file is opened again; its first question, by N-310, is that a gesture is refused at the zero for what it makes and not for what it found, since on the port a sketch that already holds a side under the zero cannot have a size changed); a sketch commit is tried on the window under a count and handed to the worker when the count is passed, in place of the forecast that `closework1` routes by (`meter1`, N-273) | Next. `facefirst1` is merged. In work: `smalls2` (merged, N-312), the port (out of this version, N-325: `port1` not clean on its fifth read; `port2`, which pins the tags' solver: built, every criterion of N-327 held on its own head; its third run with `main` stopped on one approximate body that reads "volume unavailable" for "about 0.3 mm3", ruled as the platform's mesh and kept by name, N-347; a short fourth run, then its review with the whole runs, N-336, N-342), `loftnames1` (its facade commit read and accepted by the architect, N-329; review BE not clean: a side takes another line's name when the first section's outline is not stored bottom-first, and a saved side name is dropped when the file is read, N-334; its second round repaired both for a Loft referred to directly; the second read not clean: the side of a patterned or mirrored Loft is dropped when the file is read, N-341; repaired in its third round, and the third read holds every name but finds a grid pattern's copy called "copy 202", N-349; a small fourth round; out of this version, N-344), `refsay1` (stage 2 and its closing round merged, N-322; the passing wrong area its last look found on `main` is `areawait1`, merged, N-326; what its inventory found on `main` is `relzero1`, merged, N-331: a Release Reference that moves the line it releases and a body's row that says volume 0; and `editwait1`, N-331, N-338: an edit in Edit Sketch taken on a pose not yet checked against the part; its review not clean, a refused Return or Escape after Undo eats a half-drawn line, N-343; its second read not clean either, a refused pick, field or click still leaves something behind, N-348; a third round by a fresh engineer with the gate at the input's entry, out of this version, N-344), `savehand1` (merged, N-320), `barfit1` (the status bar's stale fit: merged, N-321; the readout's place on the bar in a sketch is `barfit2`, merged, N-333: the bar could end in the first digit of a number; a no-break space taken as a place to cut is `barfit3`, merged, N-335), `finishtie1` (two finishes of equal width: which is named is the feature's own order; its review not clean, a pick taking another's place across a notch, N-324, N-332; merged on a clean second read with a test for each clause of the rule, N-337), `chamferend1` (merged, N-328), `approx1` (merged, N-318). **Cut on 2026-12-14 to what is on `main` (N-344):** `editwait1`, `loftnames1` and `chainsay1` go to v0.34.6; two tests of the app that two of the merges left red on `main` were repaired first (`mainred1`, merged on a clean read, N-342, N-345); the release check on that head, at four threads beside the other work, is green (2,846 tests and none failed, the facade 38, 34 demos, 39 volumes, the comparison 889); the sixteenth by-hand session found every piece to hold and nothing that holds the tag (N-346). **Tagged on 2026-12-14 at 19:12, graded 84 of 100 (N-353).** v0.34.6, repairs, in this order: the port, **merged on 2026-12-14 at 20:28 (N-350, N-354)**; `chainsay1`, **merged on 2026-12-14 at 21:06 (N-351, N-356)**; `editwait1` and `loftnames1` when a read of each is clean (N-348, N-349); then a typed Width that a held corner half takes back in silence (`rectsize1`, the session's worst finding, the tag's too; measured as a class of 184 cells with 43 silent and 14 that delete what holds the sketch, and in repair under three laws, N-352), the bar's words where a notice is cut (`barfit4`), and Dimension asking for its value (`dimvalue1`, now the first thing that trips a SolidWorks user). The third stage of the tests' cost was measured and closed unmerged (19 per cent where a third was asked, N-291) |
| v0.35 (N-133, N-134): an Extrude or a Revolve from a sketch on a base plane joins the part it meets (SolidWorks's Merge result), chosen by the one rule a cut already uses; Separate body on every such sketch. The one new command, reviewed before its merge and used by hand before the next (N-103) | Next, when v0.34.2's reviews are clean |
| The sixth grade, on v0.33.5: 83 of 100 (85, 78, 72, 66 before). "No, a SolidWorks user still needs a guide"; 22 of 25, 19 of 25, 16 of 20; all three parts finished and every exact volume right, but one diameter edit silently made a tube of a shaft | In the changelog under v0.33.5 |
| v0.33.6: a point placed on a centreline, a line, an arc or an axis is tied to it; Fix pressed first; Undo stays inside an open sketch; Hole in the sketch toolbar (N-093; `snaprel`, Claude) | In `v0.34` |
| v0.33.9: the status while a part is checked names only what failed (N-093; `words4`, Claude) | In `v0.34` |
| v0.33.8: a boss from a fixed sketch joins its part; a sketch follows its face when the pieces join again (file version 40; `names3`, Codex) | In `v0.34` |
| v0.33.7: a file that is opened and saved is the same file (N-094); a dimension to a round edge of the part (file version 39; `sketch5`, Codex) | In `v0.34` |
| v0.33.10: a dimension edit leaves the centreline where it is; a sketch on a plane refers to the part's edges; a round edge seen edge on; a diameter to the sketch's own axis (file version 41; `sketch6`, Codex) | In `v0.34` |
| Revolve Cut (N-093, into v0.34; `revcut`, Claude) | In `v0.34` |

### After the first clean review (decision N-103)

Before any new command, three updates to the architecture, in this order. Each is the
structural repair of a class of fault that was repaired case by case on 2026-12-03.

1. **A tool owns its picks.** The selection is only what the person selected; what a tool
   has picked lives with the tool and ends with it. (Today the two share one set, read by
   42 files of the window, and a table of 584 cells guards the exits.)
2. **A body says what it is.** The engine hands the window a body with its kind (preview,
   exact, final but approximate, failed) and the revision of the document it answers; a
   question that needs the exact current body takes a type that cannot be made from
   anything else. (Today each reader checks a flag: a late answer over a typed size, an
   edge called lost on a preview, a click on a body no longer current. And on 2026-12-13 a preview
   taken over the final failure of the same recipe, so that one file showed an approximate
   part after an edit and a failed one when opened: what a window holds is read from four
   flags in three places, and the fault was one reader reading two of them. Repaired at that
   one reader, `approx1`, N-303.)
3. **Native bodies are measured by the engine's own exact integral**, the one the STEP
   importer uses, so that three decimals are true on every exact body without leaning on
   the kernel's measure and without changing the kernel.

Then new commands again, one at a time: brief, build, review before the merge, a by-hand
session on it, then the next. Held and ready: a round face's outline as a reference in a
sketch and Collinear (`sketch8`). Asked for by the eighth by-hand session: a Plane that
takes a second reference after a plain click, a drill point and thread depth on a Hole.

## Later (pulled in by demand, order not fixed)

- **App basics**: autosave and crash recovery, recent files, preferences, units, shortcuts,
  command search, several documents in tabs.
- **Viewing**: hidden-line display, several section planes, appearances.
- **More features**: reference planes and axes, threads, text, the rollback bar, twist and
  guide curves for sweeps, a helix.
- **More sketching**: trim, offset, mirror, polygons, ellipses, splines, dimension arrows.
- **Assemblies**: parts placed in an assembly, mates, interference check.
- **Drawings**: 2D views of a part with dimensions, PDF and DXF output.
- **Platforms**: Windows and Linux. macOS comes first.
- **The tests' cost**: a memory of builds keyed on what one body's build reads, not on the
  whole document (`testtime2`, N-291): it would have to prove that nothing outside its key
  changes an answer.

## Where the old milestones went

Nothing in the old plan is thrown away. It is cut thinner and reordered so that something
usable ships every few days.

| Old milestone | What it was | Where it goes now |
| --- | --- | --- |
| M1 First light | Workspace, kernel foundations, viewport | v0.1 (thin slice) |
| M2 Sketches in a part | Sketcher, constraints, document | v0.3 (drawing), v0.5 (constraints) |
| M3 First solids | Extrude, revolve, booleans, holes, patterns | v0.2, v0.3, v0.4; patterns later |
| M4 Part core complete | Fillets, shells, sweeps, STEP | v0.4, v0.6; sweeps later |
| M5, M6 R1 second tier | Interface and modeling depth | Later, by demand |
| M7 Assemblies | Assemblies and mates | Later |
| M8 Drawings | 2D drawings | Later |
| M9 to M12 | Professional and advanced depth | Later, by demand |

## What is deliberately left out of early versions

These exist in the old design and come back only when a version needs them:
persistent face naming, crash-recovery journal, translations, accessibility checks, performance
budgets, fuzzing, coverage targets, nightly suites, layer-rule tooling, and the requirements trace.
