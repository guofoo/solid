`v0.14.5` is tagged with your repairs in it: fourteen demo scripts and 990 tests pass on
`main`, and the tester who rechecked `v0.14.4` found every one of their eight findings gone or
repairable. Thank you. The owner has told us to keep going down the roadmap. The first item
is the one you left out of the names version with a note on what stood in the way, so it is
yours: **v0.15 "On the face"**.

## The bigger picture

A boss sketched on the top of a plate is left in the air when the plate is made thinner. It
is the last place where an ordinary edit puts something silently in the wrong spot (the Union
now says "The bodies do not touch", which is a notice of the fault, not the cure). And every
tester has asked why a circle sketched on a part and extruded is a separate body until one
Shift-clicks. Both come from the same thing: a sketch on a face does not know its face
(N-021). After your version it does, and the most common thing a SolidWorks user does, sketch
on a face and extrude, gives what they expect and keeps giving it when the part changes.

## In your worktree

You are in a new worktree, `.worktrees/v015`, on a new branch `v015` cut from `main`.

## Rulings

1. **A sketch on a face belongs to that face.** Sketch on Face stores the face's name
   (N-042) with the sketch. After any edit below it (the plate's thickness, a dimension of
   the sketch under the plate, a position, a rotation), the sketch lies in the plane of the
   face with that name, wherever it now is. Proof: a 60 by 40 by 10 plate, a circle of radius
   8 sketched on its top, extruded 8; the plate's thickness changed to 4 and then to 20; each
   time the boss stands on the plate and the volume is the plate's plus the boss's, exactly.
   The same with a pocket: its depth below the face stays what was typed.
2. **Where on the face** follows the rule for holes (N-044): the sketch's place is fixed in
   the frame of the item that made the face and follows the face only along the face's
   normal. A sketch on the side of a plate moves out with that side when the plate is made
   wider, and does not slide along it.
3. **A sketch needs only the plane.** A face that a cut has split in two still carries its
   sketch: both pieces lie in one plane. This differs from a hole, which needs a piece.
4. **When the face is gone, the sketch says so** in the document's words ("Sketch 2: the top
   of Extrude 1 is gone"), as a failed feature does, and what is built on it says that it
   waits for the sketch. It never moves to another face by itself. Select the sketch, pick a
   flat face, **Use Pick**: the sketch is on that face, and the status says what it did, as a
   repaired Hole's does. The same Use Pick attaches a sketch from an older file.
5. **Extrude on a sketch that has a face adds to the body the face belongs to**, with no
   Shift-click, and Extrude Cut cuts that body. What goes into the tree is what "Extrude with
   the body selected" makes today. A person who wants a separate body can still have one: say
   how (one switch, in the place a person would look), and keep "Extrude with the body
   selected" working. A sketch on a base plane behaves as today.
6. **The body a command acts on is the one the view shows.** Another engineer is building
   "roll back" (v0.16): the view can then show the part as it was before some feature, and a
   feature made in that state goes in at that place: it wraps the item shown, and what was
   above stays above. Today the item shown is the top of the part. So do not write "find the
   top of the part" into your code: the new Union or Cut wraps the item whose face the sketch
   is on, and takes that item's place under whatever was above it. With nothing above, that
   is what happens today.
7. **No cycles.** A sketch follows a face of the body as it is below the feature built from
   that sketch. However a person tries to make it follow a face that its own feature made or
   changed (Use Pick on a face of its own boss), it is refused with words, and no build can
   run in a circle.
8. **The preview agrees with the truth** (ruling 6 of the names brief): the preview places
   the sketch where the last exact build found its face, and moves it by what it can work
   out itself where it can (a thickness change). Say what can still flicker. A build never
   changes the document, does not mark it modified and adds no undo step.
9. **Files.** The file version goes up by one, written only when a document has such a
   sketch. Every older file opens to the bodies it had: its face sketches stay where they
   are, as today, until attached with Use Pick.
10. **The seam** as before: no kernel type crosses it, and the app does not look inside a
    name except to show the engine's or the document's words for it.
11. **Not in this version**, but do not close the door on them: projecting a body's edges
    into the sketch, and a dimension from a sketch's point to an edge of the body. They will
    use the reference you are making. Say in the hand-back what each would need.
12. **The demo**, `demos/v0.15.sh`: the plate and boss of ruling 1, made with no Shift-click;
    thinner and thicker; a pocket keeping its depth; the plate turned and the sketch turning
    with it; a sketch on a side face following a width change; the face taken away (delete
    the feature that made it, or shell it open), the message, and Use Pick onto another face;
    an older file with a face sketch building as before; save, reopen, same bodies.
