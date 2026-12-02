## Your findings: reference planes and sketches on faces (review of the document)

Numbers are the review's. Rulings say what must be true, not how.

- **1 (a crash with unsaved work).** Two reference planes selected, Loft or Sweep: a panic
  on the UI thread. What must be true: no selection can make a command panic. Every command
  that takes sketches refuses anything else with words. Look at every `unwrap`, `expect`
  and index in the command paths that a selection can reach, not only these two.
- **2 (a file that cannot be reopened).** A file whose sketch is attached to a body that is
  missing; a new item is given that body's id and comes to own the sketch that refers to
  it; Save writes a cycle that Open then refuses. What must be true: every file Solid
  writes, Solid opens. An id that anything in the document still refers to is never given
  to a new item. And Save never writes what Open would refuse: check it before the file is
  replaced, and refuse with words if it would.
- **3 (a file that cannot be reopened).** A plane whose face name is ambiguous (the top of
  an extrusion with two outlines, without saying which): Open accepts it and clears the
  name; Save writes a plane with no name; the next Open refuses the file. Same rule as 2:
  what Open has accepted, Save writes in a form that Open accepts again.
- **5 (a wrong part).** Duplicate of a part with a boss sketched on a plane that was made
  from that part's face: the copy's sketch still goes through the original's plane, and the
  copy's boss stays behind when the copy is moved. What must be true: a copy of a part is
  whole by itself: everything inside it that refers to something inside the original
  refers to the copy's own (planes, attached sketches, named edges and faces of patterns
  and mirrors, references of v0.22's sketches). A reference to something outside the part
  still points outside.
- **7 (a wrong place).** X = 100 typed on a part of its own that was extruded from a sketch
  on a plane 20 above Top: the number is stored and the part does not move. What must be
  true: a part's Position moves the part by that much, whatever it was made on.
- **9.** A new Box is placed so that it overlaps a part made on an offset plane: the
  automatic placement reads the sketch's base frame and misses the plane's distance. What
  must be true: a new primitive is placed clear of what is there, wherever that was made.
- **10.** Separate body is ticked on a sketch on a plane; Use Pick puts the sketch on a
  face; the tick is lost and the next Extrude joins the body. What must be true: Use Pick
  changes where a sketch is, and nothing else about it.
- **14.** A plane on the top of a box that also has a hole drilled elsewhere on that top;
  the Hole is removed; the box and its top are still there, but the plane says "the top of
  Box 1 is gone". What must be true: removing or deleting a feature carries over every
  reference that still has a target, of every kind, not only direct sketch attachments.
- **15.** A Loft between a section on a face and a section on a base plane fails or builds
  depending on which is first. What must be true: the order of sections in a Loft or a
  Sweep's inputs does not decide whether their planes can be found.
- **The neighbours:** v0.22 added a third kind of reference since the review (a sketch's
  converted edges, points and dimensions to its body): put every one of the cases above to
  it as well (duplicate, remove a feature under it, an id reused, a file with a missing
  target, Use Pick).
