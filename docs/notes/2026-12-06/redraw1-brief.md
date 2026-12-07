# `redraw1`: a curve drawn in the place of one that was removed takes its name (drafted 19:16; starts when `refgone` is handed back)

To the engineer of `refgone` (`a22e52ff0dbc17ed4`), on a new branch `redraw1` from
`refgone`'s head (it needs N-151's cells), in `.worktrees/fixhist`. Decision **N-155**
(the design; read it whole), after N-146 and N-154. Reviewed by a fresh reviewer before
its merge.

## Why

A face is named by its feature and the sketch curve that made it. A curve deleted and
drawn again gets a new number, so every face and every end it named falls silent, and
N-151 refuses what it cannot tell apart: the designer's first case (one line of the
link's first sketch drawn again) fails four rows. Keeping the name where the designer
plainly drew the same curve again repairs that case whole, Fillet 1 included.

## The rule (N-155)

1. When a curve is removed from a sketch (Delete, or a Trim that takes the whole curve),
   the sketch remembers its name with its kind and its joints: for a line or an arc the
   two points at its ends that stay in the sketch because something else still uses
   them; for an arc also its sense; for a circle its centre if it stays. A curve whose
   joints do not stay leaves nothing to remember.
2. When a curve is added, if it is of the kind of a remembered curve and its ends are
   that curve's joints (the same points, or points the same command makes one with
   them), it takes the remembered name and the memory is dropped; otherwise a new name.
   Two remembered curves fit: none is taken.
3. The memory is part of the sketch in the open document (Undo and Redo carry it), is not
   written to the file, and lasts until the document is closed.
4. Nothing else changes: N-151 decides what is found.

## A first word before building (hand back; resumed with the answer)

- What "the same point, or made one with it" is in the commands a designer's redraw goes
  through (the Line tool's chain, a single line, the Arc tools, a circle): a shared point
  id, or a new point with a Coincident relation; and whether the name can be taken at
  the one place a curve's number is given out (`add_curve`) or must be given after the
  command's relations are made.
- Everything that relies on a curve's number never coming back: caches keyed by item and
  curve, undo's motions, the labels ("Line 2"), outlines and loops, a Revolve's axis,
  construction flags, old picks. For each: safe, or what must be done.
- Whether any test compares an open document with its reopened file in a way that would
  see the memory, and where the memory lives so that the file's bytes do not change
  (`sketch_file_roundtrip`, `opens_as_main`).
- Where the rule cannot be kept, and a counter-case if there is one: a name taken by a
  curve the designer did not mean (two lines between the same joints one after the
  other; an arc redrawn the other way round; a line redrawn after its neighbour was also
  redrawn, so that the joint itself is new).

## Then

- The table from lists, through the document's commands: kind of curve (line, arc,
  circle) by how it was removed (Delete, Trim away) by how it was drawn again (on the
  same joints; through a Coincident relation; elsewhere; as another kind; after Undo and
  Redo of the removal; after a save and reopen), asserting the curve's name, which rows
  build, and the volume against the part as saved.
- Named cells: the designer's first case (no row fails, 58163.491 mm3, Fillet 1
  included); review AG's wider notch (still refused, 74612.770); the notch drawn again
  at the same place (new curves: what N-151 says, said in the known list).
- Each fails with the repair out.
- On the hidden window: the designer's first case by the by-hand session's own steps
  (`by-hand-10`), the tree's rows and the status after Finish.
- Runs: the model's whole crate (plain and with the compare switch), the engine's, the
  app's whole crate, the volumes, every demo.

The rules of `refgone`'s brief stand.
