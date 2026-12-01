# Changelog

One entry per version: what a user can now do, and what is known not to work yet.

## v0.3 "Sketch and extrude" (2026-11-30)

The demo script of `docs/ROADMAP.md` passes on a release build: `demos/v0.3.sh` sketches an L,
extrudes it, cuts a hole with a second sketch, widens the L by editing its sketch, exports STL
and reopens the file on a hidden window (three runs in a row). `demos/v0.1.sh`,
`demos/v0.1.1-checks.sh` and `demos/v0.2.sh` still pass.

**What you can now do**

The sketch buttons are at the bottom of the object list: Sketch Front, Sketch Top, Sketch Right,
Edit Sketch, Extrude, Extrude Cut and Revolve.

1. Click **Sketch Top** (or Front, or Right). A sketch is added and the view turns to face its
   plane, with a grid in it: u (red) to the right, v (green) up. A second toolbar row appears:
   Line, Rectangle, Circle, Pick, a Size field and Finish Sketch. Clicks snap to whole
   millimetres and to the corners already drawn; a small cross shows where.
2. Draw outlines:
   - **Line**: click each corner; click the first corner again (or press Return with three or
     more) to close the outline. Backspace takes the last corner back, Escape abandons it.
   - **Rectangle**: click one corner, then the opposite one, or type its size into Size ("40 20",
     "40x20" or "40,20") and press Return.
   - **Circle**: click the centre, then a point on the circle, or type the radius into Size.
   The status bar shows the size while you draw. An outline with no area is refused and says why.
3. With **Pick**, click an outline to edit its numbers in the properties panel: a rectangle's
   centre, width and height, a circle's centre and radius, a path's corners as "u,v; u,v; ...".
   Delete removes the picked outline. Every outline added or changed is one undo step, also in
   sketch mode.
4. **Finish Sketch** (or Escape when nothing is being drawn) puts the view back where it was. An
   empty sketch is removed again. Commands that make no sense while sketching (adding shapes,
   combining, extruding, Move and Rotate, New) say "Finish the sketch first".
5. With the sketch selected, **Extrude** makes a body 10 mm high; change Height (negative goes
   the other way) or tick Both sides in its properties. **Revolve** turns it a full circle about
   the sketch's v axis; change Angle. An outline that crosses the axis is refused with a reason.
6. Select a body and a sketch (either order) and click **Extrude Cut**: the sketch is extruded
   and cut from the body as one Cut, with both under it in the tree.
7. Select a sketch in the tree (or double-click it) and click **Edit Sketch**: change its
   outlines and the part rebuilds at once, even before Finish. A sketch under a moved or turned
   feature is edited in place.
8. The Move and Rotate handles now sit at the middle of the selected bodies, and a ring turns
   them in place. Copies of a combination's inputs get names of their own, and combining a body
   with an input of another says which.
9. Save and reopen keep the sketches; STL export writes the bodies only. v0.1 and v0.2 files open.

**Known problems**

This list replaces the one under v0.2.
- Sketch Right faces its plane from the left (from -X) and Extrude on it goes towards -X:
  the mirror of the Right plane in SolidWorks, where it is seen from the right and extrudes
  towards +X. Front and Top are as in SolidWorks.
- The sketch buttons sit at the bottom of the object list, not in the toolbar, and are easy to
  miss.
- While a sketch under a feature is edited, the body it belongs to is tinted blue like the active
  sketch, so the sketch's own outline is hard to tell apart on it.
- Some refusals use the modelling engine's own wording: a revolve across the axis says "the
  entire revolve profile must lie at u >= 0 in its sketch plane", a flat rectangle "rectangle
  size must be positive in both directions". The live line status reads "1 corners".
- The Export STL button has not been tried on the running app: it opens the macOS save dialog,
  which a scripted run must not raise. The demos export through the command line, which shares
  the code that turns the bodies into STL.
- A path on the command line that is not valid Unicode makes the app stop at start-up (exit 101),
  inside Makepad's own start-up code, before Solid runs.
- Open and Save read and write files on the UI thread. A slow volume or a large file can pause
  the window.
- Selection is outside undo history: Undo after Delete brings the bodies back unselected.
- Not yet tried on the running app: Open, Save As, and Save of a document that has never been
  saved, which use the macOS file dialogs (also Cmd-O and Cmd-Shift-S), and the "click again"
  guard of Open. The demo scripts reopen a file by starting the app with it, which opens it
  through the same code. Also not tried: Alt to turn sketch snapping off.
- The thin world axis lines look dotted where they cross the grid lines, and grow wider very
  near the camera.

## v0.2 "Combine" (2026-11-30)

The demo script of `docs/ROADMAP.md` passes on a release build: `demos/v0.2.sh` makes a plate
with four holes, changes a hole, exports STL and reopens the file on a hidden window (three runs
in a row). `demos/v0.1.sh` and `demos/v0.1.1-checks.sh` still pass.

**What you can now do**
- Select two or more bodies and choose Union, Cut or Intersect from the toolbar. The first body
  you pick is the base: Cut takes the others away from it. The result is one item, selected,
  and the status bar says what was made ("Cut 1: Box 1 minus 4 bodies").
- See the result in the object list with its inputs indented under it, as deep as you nest
  them (a union of combinations shows three levels). Only the top item of each tree has a
  visibility box.
- Click an input in the list to edit it: its own name, sizes, position and rotation (headed
  "Position in Cut 1"), and the result rebuilds. Its result is highlighted in the view; it has no
  handles of its own, and a drag moves only the top items you selected.
- Read a combination's size and volume in the properties panel ("40 x 5 x 30 mm, about 5435
  mm3"), from the built body.
- See at once when a combination cannot be built (an intersection of bodies that do not touch):
  it is not drawn, its row reads "Intersect 1 (failed)", and the status bar says why. An edit or
  Undo that makes it buildable again brings it back.
- Delete an input (the combination keeps its other bodies), or a whole combination. The app
  refuses, and says why, to delete the base of a combination on its own or to leave a
  combination with fewer than two bodies.
- Duplicate a whole combination. Undo and redo all of the above, and save and reopen it; v0.1
  files still open.
- Export the visible bodies as a binary STL file with the Export STL button, or without a window:
  `solid --export-stl part.stl part.solid` (prints `Exported N bodies, T triangles to <path>`;
  exit 1 with one line of explanation when a body cannot be built or a file cannot be read or
  written).

**Known problems**

This list replaces the one under v0.1.1.
- The Export STL button has not been tried on the running app: it opens the macOS save dialog,
  which a scripted run must not raise. The demo exports through the command line, which shares
  the code that turns the bodies into STL.
- A combination's handles sit at its own origin, which is where the world origin was when it was
  made, not at the body: a union of a cylinder and a cone beside a box shows its arrows inside
  the box. By the code, a ring then turns it about that point too (not tried on the window).
- Duplicating a combination copies its inputs under their old names, so the list then shows two
  "Cylinder 1" rows (the copied combination itself is called "... copy").
- Choosing Union, Cut or Intersect with one top item and an input selected says "Select two or
  more bodies", although two are selected: inputs do not count.
- A path on the command line that is not valid Unicode makes the app stop at start-up (exit 101),
  inside Makepad's own start-up code, before Solid runs.
- Open and Save read and write files on the UI thread. A slow volume or a large file can pause
  the window.
- Selection is outside undo history: Undo after Delete brings the bodies back unselected.
- Not yet tried on the running app: Open, Save As, and Save of a document that has never been
  saved, which use the macOS file dialogs (also Cmd-O and Cmd-Shift-S), and the "click again"
  guard of Open. The demo scripts reopen a file by starting the app with it, which opens it
  through the same code.
- The thin world axis lines look dotted where they cross the grid lines, and grow wider very
  near the camera.

## v0.1.1 (2026-11-30): fixes from the code review

The fixes for what the code review of v0.1 found. `demos/v0.1.sh` still passes (three runs in a
row), and `demos/v0.1.1-checks.sh` checks the fixes below on a hidden window.

**What changed for you**
- Closing the window with unsaved changes asks first: the first close is refused with a message
  in the status bar, a second close straight after it discards them.
- New, Open and Close share one "click again to discard": only the same command straight after
  it discards. Anything else in between, or a save that fails, asks again.
- Save keeps the file's own name. A document started from a file named `bracket` is saved to
  `bracket`, never to `bracket.solid` beside it.
- Clicking into a field and away changes nothing: no new value, no `*`, no undo step. A value is
  stored with every digit you typed (12.34567 stays 12.34567, though the panel shows 12.346).
- Return in a field applies it and Escape puts the old value back; both hand the keys back to
  the view.
- Shortcuts work whenever you are not typing in a field, also right after clicking a toolbar
  button or a name in the object list.
- While you hold a handle, Undo, Redo, Delete and the other commands wait until you let go. The
  whole drag is still one undo step, a drag that comes back to where it started records nothing,
  and the position where you let go counts, even after a very quick drag.
- Hiding a body takes it out of the selection, Cmd-A selects only what is shown, and a hidden
  body cannot be selected until it is shown again (the status bar says so).
- A click picks what you see: from inside a body you can click the body behind it, and a handle
  that is not drawn cannot be grabbed.
- An arrow seen end-on and a ring seen edge-on are no longer drawn, and a press there never
  turns the camera.
- New and Open put the camera back to the starting view; Open then frames the bodies.
- Top and Bottom look exactly straight down and up, and orbiting stops at the poles.
- A new or duplicated body that would land outside the view makes the view frame everything.
- Every command says in the status bar what it did: "Renamed to Ball", "Radius 22.5 mm",
  "Hidden Box 1", "Selected Cylinder 1", "Front view", and so on.
- A selected body is tinted clearly blue, so a selected sphere or torus is easy to see.
- A save or open that fails names the file once in its message.

**Known problems**

This list replaces the one under v0.1; everything there not repeated here is fixed and was
checked on the running app.
- A path on the command line that is not valid Unicode makes the app stop at start-up (exit 101),
  inside Makepad's own start-up code, before Solid runs.
- Open and Save read and write files on the UI thread. A slow volume or a large file can pause
  the window.
- Selection is outside undo history: Undo after Delete brings the bodies back unselected.
- Not yet tried on the running app: Open, Save As, and Save of a document that has never been
  saved, which use the macOS file dialogs (also Cmd-O and Cmd-Shift-S), and the "click again"
  guard of Open. The demo scripts reopen a file by starting the app with it, which opens it
  through the same code.
- The thin world axis lines look dotted where they cross the grid lines, and grow wider very
  near the camera.

## v0.1 "Blocks" (2026-11-30)

The demo script of `docs/ROADMAP.md` passes on a release build: `demos/v0.1.sh` plays it on a
hidden window and checks every step (it passed three runs in a row).

**What you can do**
- Start the app and see a 3D view with a ground grid and coloured X, Y and Z axes.
- Orbit (drag), pan (right button or Shift-drag), zoom (wheel), Fit (button or F), and jump to the
  Front, Top, Right and Isometric views.
- Add a box, cylinder, sphere, cone or torus from the toolbar. Each new body is placed on the
  ground to the right of the others and is selected.
- Select a body by clicking it in the view or its name in the object list; Shift-click adds to or
  removes from the selection, in both places. Clicking empty space clears it.
- Move the selection by dragging an arrow of the Move tool, or by dragging a selected body over
  the ground; turn it by dragging a ring of the Rotate tool (snaps to 1 mm and 5 degrees; Alt for
  free movement). Or type the position (mm) and rotation (degrees) in the properties panel.
- Change a body's sizes (width, height, depth, radius, top radius, tube radius) in the properties
  panel. Its exact size and volume are shown at once. Impossible values (zero, negative, not a
  number, a torus tube as wide as its radius) are refused with a message and the old value stays.
- Rename, recolour (eight swatches), hide and show (the box in the object list), duplicate and
  delete bodies.
- Undo and redo all of these, as many steps as you like (toolbar, Cmd-Z, Cmd-Shift-Z, Cmd-Y). A
  whole handle drag is one step.
- Save to a `.solid` file, start a new document and open a saved file; the model comes back
  exactly as saved. New asks you to click again before throwing away unsaved changes, and the
  window title shows `*` while there are any.
- Shortcuts, while the view has the keyboard focus: Q / W / E for Select / Move / Rotate, F to
  fit, Delete or Backspace, Escape to clear the selection, Cmd-A (select all), Cmd-D, Cmd-N,
  Cmd-S. Cmd-O and Cmd-Shift-S are meant for Open and Save As (see the last known problem).

**Known problems**
- Keyboard shortcuts work only after the view has been clicked. A click on a toolbar button, a
  list row or a field takes the keyboard focus, and Cmd-Z, Escape and the rest then do nothing
  until you click in the view again. The toolbar buttons always work.
- Closing the window does not ask about unsaved changes: they are lost. (Found by code review;
  not tried on the running app.)
- A new body can land partly or wholly outside the view (each is placed to the right of the
  others) and the view does not follow; press Fit. After New, the view keeps the previous
  document's camera: with a body moved to X 600 and fitted, New then Box shows an empty view.
- Selecting a numeric field and leaving it without typing writes the rounded value it shows
  (three decimals) back into the model: a radius typed as 12.34567 and saved becomes 12.346,
  marks the document changed and adds an undo step.
- Undo pressed while still holding a handle drag leaves the drag running. (Found by code review;
  not tried on the running app.)
- The status bar does not report renaming, recolouring, hiding or typed values; it keeps the
  previous message.
- A selected sphere or torus is shown only by a light blue tint (they have no edges to outline),
  which is easy to miss.
- Not yet tried on the running app: Open, Save As, and Save of a document that has never been
  saved, which use the macOS file dialogs (also Cmd-O and Cmd-Shift-S). The demo script reopens
  its file by starting the app with it, and starting with a file opens it through the same code.
