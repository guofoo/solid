# Changelog

One entry per version: what a user can now do, and what is known not to work yet.

## v0.1 "Blocks" (2026-11-30, not yet tagged)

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
