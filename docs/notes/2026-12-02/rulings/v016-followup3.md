v0.16 "History" is merged into `main` and at the gate. You merged five times while versions
kept landing under you, and the one mechanism for wrapping a body is what three later
versions now stand on. I looked at your frame of the deleted hub: the status reads as a
person would say it. Thank you. With History in, the tree is a history in everything but
its looks. That is your next version: **v0.28 "The tree"**.

## In your worktree

You are on a new branch `v028`, cut from `main` (everything tagged so far, with v0.16).

## The bigger picture

Every tester has remarked on the tree and none was stopped by it: "a nested CSG tree, newest
on top, and it grows one indent per feature". A SolidWorks user reads a part from the top
down in the order it was made: sketch, boss, cut, fillet. Ours reads from the last feature
inward, and a part of sixteen features is sixteen indents deep. The same testers
double-clicked a face expecting its dimensions, and pressed the right mouse button
expecting a menu, and got a selection and a pan. None of this is geometry. All of it is
what makes a person feel, in the first minute, that this is a tool they already know.
After your version the tree reads as a history, and the two gestures a SolidWorks user
makes without thinking do what they expect.

## Rulings

1. **A part is a heading with its features under it, in the order they were made, oldest
   first.** One level of indent, not one per feature. A feature made from a sketch has its
   sketch as a row under it; a Cut or Union has its tool's feature under it (with that
   feature's sketch); nothing goes deeper than that in the ordinary case. The document
   underneath stays what it is, "inputs under their result" (N-050): this is how it is
   shown.
2. **A part has a name of its own**, shown as its heading ("Part 1" until changed), which
   stays when a feature is added on top. It travels with the part as its colour and its
   position do (N-020), and is saved. The heading is where a person selects the whole
   part: its visibility, colour, position and rotation are the heading's, Shift+Delete's
   meaning is "delete what the heading names", and a panel heading such as "position in
   ..." names the part, not its newest feature.
3. **Rows keep their texts.** A feature's row reads exactly as it does today, with its marks
   ("(failed)", "(waiting)", "(rolled back)", "(suppressed)"). Whatever finds a row by its
   name still finds it. The place where the part is rolled back to is drawn as a bar
   between two rows; Roll Back and Roll Forward stay as buttons.
4. **View and tree point at each other.** Clicking a face or an edge lights the row of the
   feature that made it (you have that mapping from Delete, v0.14.5); selecting a row
   lights what it made in the view.
5. **Double-click a feature**, on its row or on a face it made: its driving dimensions are
   shown over the part (its sketch's dimensions, its depth or height, a fillet's radius, a
   hole's diameter). Clicking one puts it in a field; Return rebuilds the part. Escape or a
   click elsewhere puts them away. Edit Sketch stays for everything else.
6. **The right mouse button.** A click without a drag opens a menu at the pointer with the
   commands that apply to what is under it: on a face (Sketch on Face, Hole, Shell, Plane,
   Measure, Roll Back to before this feature, Delete this feature, Hide the part); on an
   edge (Fillet, Chamfer, Linear Pattern along it, Measure); on a row (Edit Sketch,
   Suppress or its opposite, Roll Back, Delete, Rename, Hide); on empty space (Fit, the
   views, Perspective). Each entry does exactly what its button does, with the same
   refusals. A drag with the right button still pans. Escape or a click elsewhere closes
   the menu. Look in the platform (`../mp/makepad`, read-only) for a menu widget before
   drawing one.
7. **The demo scripts read the tree.** Twenty-two of them. Ruling 3 is there so that most of
   them need nothing. Change each one that does need it with the smallest change that
   keeps it testing what it tested, and list them. Five versions are open beside yours and
   will bring scripts written for today's tree: say in your hand-back exactly what a script
   has to do differently, in three lines an engineer can follow in a merge round.
8. **Files.** The part's name: a new file version, written only when a part's name is not
   its default; take the number that is free on `main` when you merge. Older files open
   with "Part 1", "Part 2" in their order.
9. **The demo**, `demos/v0.28.sh`: the README tour's part made step by step and the tree
   read after each step, oldest first; the part renamed and a feature added, the name
   staying; a face clicked and its row lit; a double-click on the boss, its height changed
   from the label; the menu on a face, on an edge, on a row and on empty space, one command
   run from each; a right-button drag still panning; a part of twelve features no deeper
   than two levels; rolled back, with the bar; save, reopen.
10. **Not in this version:** dragging rows to reorder, folders, a filter box, dragging the
    rollback bar, renaming by a slow double click.

If time runs short, cut ruling 5's editing (show the dimensions, edit in the panel), then
ruling 4. Rulings 1, 2, 3 and 6 are the version.

## How to work

- In work beside you: v0.22 (sketches that refer to the part's edges; a Hole from two
  edges), v0.23 (end conditions for cuts; it moves the Extrude Cut recipe into the model on
  top of your `wrap` operation, and puts End and Depth on the Cut's own panel), v0.25 (more
  sketch tools), v0.26 (kinds of hole by screw size; a Rib), v0.27 (STEP import: an
  imported part is a part with no features under its heading). All of them add rows,
  buttons or panel fields. Name every shared file you change.
- Everything else as before: tests with their neighbours; the changelog entry, README
  lines (the tour's wording about the list), a few lines of `docs/ARCHITECTURE.md`; the
  release checks before you hand back (your demo five times, every other demo once, the
  whole suite; `CARGO_BUILD_JOBS=4`); the timing table; about three hours; and a hand-back
  that **leads with "Can this be merged: Yes" or "No"**, in your last message and in
  `DIR/report-v028.md`.

The environment rules are the ones you were given. Commit on `v028` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v016
