`v0.14.5` is tagged with your view and panel work in it: fourteen demo scripts and 990 tests
pass on `main`. Thank you. The owner has told us to keep going down the roadmap. Four small
things that testers asked for by name sit in or beside your part of the code, and together
they are a version: **v0.19 "Everyday"**.

## The bigger picture

None of these four is hard, and each is something a SolidWorks user does in their first ten
minutes and finds missing: a Front view that is a true elevation, typing "1in" or "20+5"
into a field, being told that a file is already open elsewhere, and running a row of holes
along an edge. They are the difference between "it works" and "it feels like a tool I know".

## In your worktree

You are in a new worktree, `.worktrees/v019`, on a new branch `v019` cut from `main`.

## Rulings

1. **The model view has no perspective** (decision N-051). The app starts that way, the six
   standard views are true elevations, and turning the view by hand keeps it so. A
   **Perspective** button among the view buttons, with an icon in the style of the others,
   turns perspective on and off; it is a way of looking, not saved. Picking, the handles,
   the section plane and its arrow, Measure, Fit and zooming at the pointer all work the
   same in both. The sketch view is as it is today. The demo scripts click at places worked
   out for the old view: change each with the smallest change that keeps it testing what it
   tested, and list them. Do not keep the old scripts alive with a hidden switch back to
   perspective: they must test what a person gets.
2. **Fields take units and sums.** Every field that takes a length reads "12mm", "1.2cm",
   "0.5in", "1 in", "2ft", and sums with + - * / and brackets: "3+4", "60/2", "2*(3+4)",
   "1in+2mm". A bare number is millimetres, as today. Every field that takes an angle reads
   "90deg" and "1.5708rad"; a bare number is degrees. After Return the field shows the value
   in millimetres or degrees. What cannot be read is refused in the words fields use today,
   naming what was not understood ("'12mn': mn is not a unit"). One reader, in one place,
   with its own unit tests; every numeric field of the panel goes through it, a dimension's
   Value too. Counts (a pattern's number of copies) take whole numbers and sums, no units.
3. **A file that is open elsewhere.** Opening a document that another running copy of Solid
   has open says so, before anything else, and offers the choice a person expects: open it
   anyway, or not. The command line's path and the Open button behave the same. A copy that
   crashed must never leave a file that cannot be opened: say how you know the other copy is
   still running. The refusal of a Save over a file changed underneath, which exists, stays.
   The warning is words in the window, not a system dialog.
4. **A pattern's direction from an edge.** With a straight edge picked, Linear Pattern runs
   along that edge. The pattern remembers the edge by name (N-042), so it follows the edge
   when the part changes, and says which edge is gone when it is, as a fillet does. The
   panel shows that the direction comes from an edge and lets a person go back to X, Y or Z.
   Proof: a plate with one slanted side, a hole, a row of four holes along the slanted edge;
   the slant changed; the row follows. For a pattern of a whole body and for a pattern of a
   hole or cut alike. The engine already resolves a named edge for Fillet: use that, and do
   not look inside a name in `app`.
5. **The demo**, `demos/v0.19.sh`: the six views as true elevations (two parallel edges at
   different depths land on the same pixels, checked on a frame); Perspective on and off; a
   box sized with "1in" and "20+5" and a rotation typed as "90deg", and a refusal; the same
   file opened by two copies, the warning, and both answers; the row of holes along a
   slanted edge and the slant changed.
6. **Not in this version:** saved preferences, a choice of display units, named views.
