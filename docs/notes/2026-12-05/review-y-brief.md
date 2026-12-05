# Review Y: `trim2` after its fourth round, before its merge (read-only)

You are a reviewer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. You wrote none of this branch and you start without its authors'
context. The branch `trim2` repairs the sketch's Trim. Three rounds by one engineer
were each held by review; a fresh engineer did a fourth with a different design, and
says "Can this be merged: Yes". You read it and run it, and you try to break it. You
fix nothing and commit nothing.

Read first, whole:
- /Users/edwardtan/git/solid-new/AGENTS.md (the project's rules).
- The last review, which held the third round, with its seven findings:
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/review-t-replay2.md . Its
  probes, logs and the parts its findings name are beside it in
  `review-t-replay2-work/` (the parts end `.solid-trim2`: copy one to your scratch
  folder and rename it `.solid` to open it); the reviewer's whole work folder, while
  the scratchpad lasts, is
  /private/tmp/claude-501/s/283008210176/scratchpad/codex/reviewT/replay2/ .
- The rulings the fourth round was held to, and why the design changed:
  `trim2-round4-brief.md` in the same notes folder.
- The hand-back, with the architect's reading at its end: `trim2-handback-4.md` there.

Setup:
- Your worktree /Users/edwardtan/git/solid-new/.worktrees/reviewB : first
  `git checkout --detach 2511f9cd` there (the round is the commits after `64ba9e22`),
  then build
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewY (make
  it; probes in `probes/`, parts in `parts/`).
- A build of `main` to compare with, frozen:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-b9f1f85e/solid (with its
  `solid-remote` beside it): everything the branch merged from `main`, nothing of Trim.

**What your verdict decides.** This is Trim's last round for the version in work. If
your first line is "Clean", it merges. If you find a fault of the class that held it
three times (a relation that a saved document claims and its geometry does not keep; a
Trim that cuts, constrains or changes what the person did not click; a file that
`main` opens read differently), Trim's repair leaves the version. So say plainly, for
each finding, whether it is of that class or small, and whether it is this branch's or
`main`'s too.

## What to do, in this order

1. **The last review's seven findings on the new head**, each by the probe that found
   it, on the hidden window or in a test as it was found: one line each, "gone",
   "still there" or "changed to ..." with the figure.
2. **A file that `main` opens, this branch opens the same.** The last reviewer's 78
   documents and at least ten of your own, each opened with the frozen build of `main`
   and with the branch: the same solved figures to 1e-9, the same freedoms, the same
   redundant list, the same bytes on save. The engineer's record (537 files, 288
   cells, `crates/model/tests/opens_as_main.rs`): read what it compares and against
   which build of `main` it was made.
3. **A Tangent at a point holds its own point** (ruling 1). The claim is that no edit
   can leave a saved document with a Tangent of either kind whose curves do not meet
   at its point. Try to make one:
   - by the routes that did it before: Replace Reference of the edge that held the
     point; deleting the other relation at the point; a distance typed to zero;
   - by routes no table has: a drag that pulls the point away; the curve made
     construction and back; a Row, Ring or Mirror of the tangent pair; the point
     merged with another by a Coincident; an edit of the sketch after a feature was
     built on it; Undo and Redo across each; Save and reopen in between; a sketch on a
     face whose reference edge moves when an earlier feature is edited.
   After each, on the SAVED file: the gap at every Tangent (under 1e-9 mm), or the
   edit was refused and the bytes are the old ones.
   - **Is every refusal honest?** The table has 27 refused cells of 447, and Replace
     Reference is now refused in the two cases that used to leave a gap. For each kind
     of refused edit: could the sketch be solved with the edit made (work it by hand
     or with a control sketch that says the same thing with Coincident and Tangent)?
     An edit a designer would expect to go through, refused because the solver did
     not find the pose, is a finding. What does the person read?
   - The Tangent leaves out its own point-on equation where another row already names
     that point and that curve. Delete that other row, save, reopen: is the point
     still held, and is the freedom count what the equivalent Coincident-and-Tangent
     sketch has?
   - Regularity: for each pairing (line and circle, line and arc, arc and arc, circle
     and arc, circle and circle), at an end and inside a span: does it solve from a
     rough drawing, is anything called redundant that is not, does a drag behave?
   - A file written by this branch's EARLIER rounds (the last reviewer's
     `.solid-trim2` parts are such files): what does the reader do with it now that
     its repair pass is gone? No released build wrote one; say what happens.
   - The relation's own point-on equations taken out in a private copy: the cells
     that fail (the engineer's figures are 26 of 30 and 68 of 447).
4. **Trim moves no relation onto a curve it did not cut, and joins nothing it did not
   cut** (rulings 2 and 3).
   - The last review's `angle-triangle-before`: the 60 degree dimension, the base,
     the extrusion's 125 mm3.
   - Twenty trims of your choosing from the tables and ten of your own: the relations
     of the saved sketch before and after, by id. Every relation after either was
     there before, or names a piece of the curve that was cut, or ties a new end to
     its cutter; and every relation that went is named in the receipt the person
     reads.
   - What is written between the pieces of one cut (the hand-back says: a Point on
     onto the kept piece, or the same Horizontal or Vertical with one Point on; for
     round pieces the shared centre with Equal or a shared end; a Diameter stays): can
     any of these be false after a later edit, or pin a piece the designer then wants
     to move? A circle cut into two arcs and one arc then resized; a line cut in two
     and one half then rotated.
   - A curve cut twice; three cutters at one place; a member of a Row or a Mirror
     trimmed; a curve with a dimension to a curve that goes.
   - "A designer loses any dimension or relation of a curve that goes whole": on the
     lever from a blank sketch, by the designer's own steps, what is lost, what the
     receipt says, and is the sketch still buildable to 2514.416, 3013.634 and
     3474.982 mm2 and 34,749.824 mm3?
   - The heir put back in a private copy: the cells that fail (the engineer's figure:
     6 tests, 34 of 44 neighbour cells).
5. **The thing under the pointer is the thing clicked** (ruling 4), on the hidden
   window: a free point over a line, a construction line beside a drawn one, a
   reference edge, a dimension's text, two curves equally near.
6. **While Trim is armed the next click is Trim's, or Trim has ended and says so**
   (ruling 5): every way of leaving Trim and the Tangent command (Escape, another
   tool, a menu command, Delete, Undo, a click on a tree row, Finish Sketch): the
   sketch is what it was, the status says the tool ended, nothing half-cut is saved.
   The 86 cells the engineer lists as not repaired (other tools): are they `main`'s
   too? Take five and try them on the frozen build.
7. **The fate table takes its kinds from the model's own list** (ruling 6): add a
   kind in a private copy: does something fail?
8. **The runs**, once, one at a time: the model's whole test crate with
   `SOLID_SKETCH_COMPARE=1`, the engine's tests, the app's whole test crate,
   `tools/gate/volumes.sh`, `tools/gate/demos.sh` on every demo.

## Rules that are not negotiable

Read-only: no product file edited in the worktree, nothing committed; private copies
(`git archive` of the head into your scratch folder, its own target) for faults put
back. `../mp/makepad`, `../mp/relax` and `../solid` are read-only; no network
requests, no installs. Offline builds with `CARGO_BUILD_JOBS=6`; the machine is shared
by five workers: one heavy run at a time. By hand the app is started only like this:
`MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours> SOLID_LOCK_DIR=<a folder of
yours> <the binary> --remote <a COPY of a file, in your scratch folder> > app.log 2>&1
&` (it prints `[makepad-remote] pid=N`; drive it with `solid-remote N <command>`,
`help` lists them; the demo scripts under `demos/` and `demos/lib/` show how rows are
pressed, fields typed and curves clicked), always with a file path, and stopped with
`solid-remote N quit` (confirm with pgrep that it has gone); never kill or pkill;
never touch a `solid` process you did not start. The demo scripts and the tests start
the app their own way, and that is allowed. Never press Open, Import STEP, Save As,
Export STL or Export STEP in a window, and never Save a document with no path. Build
nothing and change nothing in the shared checkout
/Users/edwardtan/git/solid-new . A check that a body is exact uses the display
worker's final answer. Times from `date`. Wait for your own runs to end. Honest
reporting: a probe not run is listed as not run.

About two hours.

## What to hand back

Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewY/review-y-trim2.md , its
first line **"Clean"** (no loss of work, no wrong part or number, nothing a saved file
loses or changes, no relation a document claims that its geometry does not keep, no
honest edit refused) or what holds the merge. Then the findings worst first, each with
its kind, CONFIRMED or SUSPECTED, the steps and the file, **whether it is of the class
that held the branch before or small, and whether `main` has it too**; the seven, a
line each; your documents against `main`; the faults put back with counts; the runs;
and every probe you did not run, and why. Your final message: at most 300 words, the
first line the report's first line, then the findings in a line each, the counts, and
the report's path.
