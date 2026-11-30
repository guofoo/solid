# Changelog

One entry per version: what a user can now do, and what is known not to work yet.

## v0.1 "Blocks" (2026-11-30, not yet tagged)

Before the review fixes, `demos/v0.1.sh` passed three consecutive runs on a hidden release
window. The revised build awaits its real-window check.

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
  exactly as saved. New, Open and Close ask for a second consecutive request to discard unsaved changes.
  The window title shows `*` while there are any.
- Shortcuts, whenever a text field does not have keyboard focus: Q / W / E for Select / Move / Rotate, F to
  fit, Delete or Backspace, Escape to clear the selection, Cmd-A (select all), Cmd-D, Cmd-N,
  Cmd-S. Cmd-O and Cmd-Shift-S are meant for Open and Save As (see the last known problem).

**Known problems**
- Open and Save read and write files on the UI thread. A slow volume or large file can pause the window.
- Selection is outside undo history. Undo after Delete restores the bodies unselected.
- A non-Unicode command-line path can panic in Makepad startup, before the app receives it.
- Not yet tried on the running app: Open, Save As, and Save of a document that has never been
  saved, which use the macOS file dialogs (also Cmd-O and Cmd-Shift-S). The demo script reopens
  its file by starting the app with it, and starting with a file opens it through the same code.
