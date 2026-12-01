# Changelog

One entry per version: what a user can now do, and what is known not to work yet.

## v0.4.1: a clean shell (2026-12-01)

Fixes to two problems that v0.4 shipped with. All five demo scripts pass on a release build.

- **Shell is exact for bodies with flat faces.** The inside walls are flat, the inside corners
  straight and sharp at any zoom, and each inside wall is one face that can be picked whole.
  A shelled 60 x 40 x 20 box is 40 triangles built in half a millisecond (it was 108,142
  triangles and a quarter of a second); a 200 x 100 x 150 box no longer takes two seconds. The
  demo's STL export went from 29,608 triangles to 836. A shelled cylinder keeps a round inside
  wall and a flat floor.
- **A fully filleted box has no stray crease lines at its corners**, and a whole-body Chamfer
  after it no longer bevels them.

**Known problems**

- A shell of a body with curved faces that is not a straight extrusion (a sphere, a filleted
  free shape) still uses the sampled inside of v0.4: rough inside corners, many triangles, slow.
- A fillet on every edge of a body that is not a plain box (the L bracket, say) can still show
  short crease lines where three rounds meet.
- Not seen on the window beyond the demo's frames: the fix was checked by unit tests, the demo
  script and one frame of the shelled box.

## v0.4 "Finish" (2026-12-01)

The demo script of `docs/ROADMAP.md` passes on a release build: `demos/v0.4.sh` opens the v0.3
bracket from a version 3 file, fillets an outer edge, chamfers another, sketches on the top face
and cuts a pocket 4 deep, drills a 6 mm hole through, shells a separate box with its top open,
changes the fillet's radius, suppresses and enables the chamfer, undoes and redoes, saves,
exports STL and reopens the file on a hidden window (three runs in a row). `demos/v0.1.sh`,
`demos/v0.1.1-checks.sh`, `demos/v0.2.sh` and `demos/v0.3.sh` still pass.

**What you can now do**

The toolbar has three rows. The second now holds the shapes and the sketch buttons, with
**Sketch on Face** before Edit Sketch; the third holds Extrude, Extrude Cut and Revolve, the new
**Fillet**, **Chamfer**, **Shell** and **Hole**, and Union, Cut and Intersect. While you sketch, the
sketch tools take the place of both lower rows.

1. With **Select**, point at a body: the face or edge under the pointer lights up in yellow-orange
   (a face is tinted and outlined), and an edge wins when the pointer is within a few points of
   it. Click to pick it: it turns red-orange and the body is selected. Shift-click adds or
   removes a part; a click on empty space clears the picks. The status bar's right side says what
   you picked and what you can do with it ("Edge of Extrude 1, 10 mm. Fillet rounds it, Chamfer
   bevels it", "Flat face of Box 1, 1200 mm2. Shell, Hole or Sketch on Face"); the properties
   panel sums the picks ("Picked: 2 edges, 60 mm in all"). A click on an object's row in the list
   selects the object as a whole and drops its picks.
2. **Fillet** rounds the picked edges (2 mm; change Radius in its properties). With a body
   selected and no edge picked, it rounds every sharp edge. **Chamfer** does the same with a
   bevel (Size 1 mm). A radius that does not fit is refused in plain words ("A 25 mm fillet does
   not fit. The distance to the next edge across the face is 20.000 mm"); after a later edit
   that does not fit, the row reads "Fillet 1 (failed)" and the last good part stays on screen.
3. **Shell** hollows the body with 2 mm walls and leaves the picked flat face open (the top and
   a side were tried). Change Thickness in its properties. A face that is not the outermost one along
   its normal, or a wall that fills the body, is refused and says why.
4. **Hole** drills a 5 mm hole through, starting where you clicked on the picked flat face. In
   its properties change Diameter, and Depth: a number for a blind hole, or "through".
5. **Sketch on Face** starts a sketch on the picked flat face: the view turns to face it, and the
   face's corners are snap points. Draw as on a base plane and Finish. Select the body and the
   sketch and choose **Extrude Cut**: the cut goes into the body (a pocket; select the extrusion
   and set its Height, -4 for 4 mm deep). Choose **Extrude** with the body and the sketch
   selected and the extrusion is added to the body as a boss (a Union, one undo step).
6. Every finishing feature is an item with the body under it, in the order you made them, and
   any of them can be edited later: change a fillet's radius deep in the tree and the part
   rebuilds. Tick **Suppressed** to leave a feature out (its row reads "(suppressed)"), and
   untick it to bring it back. **Remove Feature** takes it out of the tree and gives its body
   back. Undo and redo all of these; save and reopen them. Files of v0.1 to v0.3 still open; the
   app now writes version 4.

**Known problems**

This list replaces the one under v0.3.
- Shell makes the inside from a sampled distance field. The walls and floor are flat, but where
  they meet the creases are serrated: a fine saw-tooth along the inside corners, plain from a
  steep view and when zoomed in, less so from the default view. The opening's corners are
  slightly rounded while the inner wall corners are sharp, with a short dark stub at each.
  Picking the inside floor picks only its flat middle. A large shell takes seconds (a 200 x 100
  x 150 mm box: about 2 s); the window stays responsive meanwhile.
- A fillet on every edge of a box leaves short dark crease lines where three rounds meet at a
  corner, and a Chamfer of the whole filleted body then bevels those tiny creases.
- An edge is a whole chain of edges that meet smoothly: the bottom edge of the filleted bracket
  is one 118.7 mm edge that runs round the fillet.
- The properties panel does not scroll. With a part picked on a Hole (two sizes, Suppressed and
  Remove Feature, and a two-line "Picked" note), the Colour row falls below the bottom of the
  window at its first size.
- In Move and Rotate the picks are not drawn, but the panel still shows the "Picked" note and
  Fillet, Chamfer, Shell and Hole still use them (by the code; not tried).
- Not in this version: a rollback bar in the tree, picking vertices, moving a hole after it is
  made, counterbored holes.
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
  guard of Open; Alt to turn sketch snapping off. The hover and pick colours were looked at on
  the grey, tan and orange body colours and on the blue of a selected body, not on the other
  four colours, and only at the window's first size.
- The thin world axis lines look dotted where they cross the grid lines, and grow wider very
  near the camera: in the Front view the Z axis is a wedge drawn over the bodies in front of the
  origin.

## v0.3 "Sketch and extrude" (2026-11-30)

The demo script of `docs/ROADMAP.md` passes on a release build: `demos/v0.3.sh` sketches an L,
extrudes it, cuts a hole with a second sketch, widens the L by editing its sketch, exports STL
and reopens the file on a hidden window (three runs in a row). `demos/v0.1.sh`,
`demos/v0.1.1-checks.sh` and `demos/v0.2.sh` still pass.

**What you can now do**

The toolbar has two rows. The first holds the document (New, Open, Save, Save As, Export STL),
Undo and Redo, the Select, Move and Rotate tools, Duplicate and Delete, and the views at the
right. The second holds the shapes (Box to Torus), the sketch buttons (Sketch Front, Sketch Top,
Sketch Right, Edit Sketch), the features (Extrude, Extrude Cut, Revolve) and the combinations
(Union, Cut, Intersect). While you sketch, the second row shows the drawing tools instead.

1. Click **Sketch Top** (or Front, or Right). A sketch is added and the view turns to face its
   plane, with a grid in it: u (red) to the right, v (green) up. The planes are SolidWorks':
   Front is seen from the front, Top from above and Right from the right. The second toolbar row
   now shows Line, Rectangle, Circle, Pick, a Size field and Finish Sketch. Clicks snap to whole
   millimetres and to the corners already drawn; a small cross shows where. The bodies step back
   (light grey, thin outlines, no highlight) so that the sketch stands out.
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
   the other way) or tick Both sides in its properties. A positive height goes towards the side
   the plane was seen from. **Revolve** turns it a full circle about the sketch's vertical axis;
   change Angle. An outline that crosses the axis is refused: "The outline must lie on one side
   of the axis it turns about".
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
