v0.33 is on `main` (merge `c1633fed`): command first for twenty commands, grids in one
edit, Mid Plane, the gap between two edges, with Trim trimming at the click as it always
did. Thank you for stopping when two branches wanted the same file version instead of
picking one. You are in the same worktree on a new branch, `sketch3`, cut from today's
`main`.

A designer built three parts on v0.32 this evening (before your v0.33), finished all three,
and still said "a SolidWorks user needs a guide": their mark for that was 13 of 20, the
lowest of the five rows of the grade. Their first sentence: "The first thing that trips
them is a profile typed segment by segment. It keeps every length and angle, so it has two
dimensions too many, and the first resize is refused." What is left in the sketch is
yours. The report: docs/notes/2026-12-02/by-hand-5-on-v0.32.md (findings N3, N4, N8, N9,
N10, N14; the rows F6, F10 and F12 of its first table; the list "What I reached for and did
not find"). The parts: docs/notes/2026-12-02/by-hand-5/ (`knob.solid`, `cap.solid`,
`channel.solid`).

## What must be true (the rulings; they say what, not how)

1. **A typed outline is not over-defined (N3).** Line, click the origin, type "12.5 0",
   "6 90", "7.5 0", "18 90", "20 180", "24 270", a Return after each: the outline closes and
   reads "Fully constrained", and then Length 3 from 7.5 to 12.5 is refused: "the
   constraints cannot all hold. Conflicts with Length 1 ... Angle 6 = 270". Every segment
   kept its length and its angle, and a closed chain needs two fewer. From now on:
   - a typed angle of 0, 90, 180 or 270 makes the segment Horizontal or Vertical, as a
     click along an axis does, not an angle dimension; any other angle is an angle
     dimension, between the segment and the one before it where there is one;
   - a typed segment's dimension that the sketch already fixes is not added as a driving
     dimension (the solver can say whether a dimension is redundant: a click on a size
     that is already fixed is refused today with "The driving dimension is redundant").
     The segment that closes the chain therefore adds none;
   - the designer's outline, typed exactly as above, then takes 7.5 to 12.5, and the
     outline follows;
   - **a redundant dimension is never accepted silently**: the designer added a Distance
     of 20 to a circle that was already on the rim; it was accepted ("Dimension added",
     the degrees of freedom unchanged) and failed the flutes at the next resize. Find how
     that one got past the test for redundancy, and close it.
2. **A Sketch Ring and a Sketch Row copy points (N4).** A free-standing point is a hole
   position (v0.31). A Ring of one point about the origin is a bolt circle; a Row of
   points is a line of holes. Each copy is a point of its own that a Hole takes as a
   position; the ring or the row can be edited afterwards as one of curves can, and a
   copy's point picked opens "Edit Sketch Row" as a copy's curve does (the designer found
   that only a curve does, "by trial"). You chose this afternoon to refuse with
   instructions; now build it. Points and curves may be mixed in one ring.
3. **A dimension's label does not take the click meant for what is under it (N8, F12).**
   "Clicking the hole point picked 'Distance Point 1 to Horizontal axis = 0 mm'; clicking
   an inside corner picked 'Distance Point 5 to Line 1'; clicking the slot's line picked
   'Distance 1 = 14 mm'", with Marks on or off; the designer zoomed in every time. Where a
   point, then a curve, is under the pointer, it is picked before a label that also is;
   a label is picked where it alone is under the pointer, and by a double-click on it
   wherever it is (which edits it, as today). Say how a label that lies wholly on top of a
   curve is still reached, and test it.
4. **The wheel zooms at the pointer in a sketch (N9)**, as the README says and as it does
   outside a sketch. Today it zooms about the sketch's origin.
5. **Horizontal and Vertical take two points (N10)**: the two are put level, or one above
   the other. Today: "Horizontal needs one or more lines". With your command-first tool:
   a line at each click, or two points as a pair.
6. **A typed size is a dimension (N14).** A circle made with a typed Size of 6 has a
   Diameter of 6 that a person can see and edit; a rectangle's typed sizes are its two
   dimensions; a slot's typed width is one. Today each leaves degrees of freedom. A size
   that came from a drag or a click is not a dimension, as today. The rule of this
   afternoon holds: what is stored is what is shown (decision N-086), and a dimension the
   sketch already fixes is not added.
7. Everything a person does in a sketch goes through the window's input queue (merged
   today from another engineer: `app/src/deferred_input.rs`; while a dimension is solved
   on its worker, input is held and replayed in order). A new way in that you add goes
   through it; say which you added.

For every case you make work, name its neighbours (the same thing one step to the side) and
test them too. Tests where the logic lives. If the file format changes, take the next free
file version (34 is yours already; read how `crates/model/src/file.rs` chooses and say
which you took), and files of every older version open to the same sketches.

## Where others are

One other engineer is at work, moving modelling rules out of the app into the engine
(`app/src/patterns.rs`, `parts.rs`, `features.rs`, the engine's replies): where you must
change a file they are in, make the smallest change and name it. Change nothing under
`vendor/`.

## The rules, as in your brief (read them again)

Edit files only in this worktree and in your report folder
(/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/sketchhabits ).
No network, no installs, no external crates; builds offline with `CARGO_BUILD_JOBS=6`. The
app only with its window hidden and folders of your own; stopped with the remote client's
`quit`, never kill or pkill; never Open, Import STEP, Save As or an Export button; never
Save a document with no path. Commit on `sketch3` only; never `main`; never push; never
rewrite history. A test waits for a fact, never on a clock of its own. The demo scripts
read button names, field order, status texts and click places: if you change any of those,
change the script in the same commit with the smallest change, and list each with its
reason; a script must still check what it checked before, and a person's steps never get
longer. The changelog: a new heading at the very top of `CHANGELOG.md`,
`## v0.33.1: sketch habits from the fifth by-hand session (2026-12-02)`. Leave `docs/` and
`AGENTS.md` to the architect.

Before you hand back, on a release build: `git merge main`, build every target, tests
included (`cargo test --release --offline --no-run`); `demos/v0.25.sh`, `demos/v0.30.sh`,
`demos/v0.31.sh` and `demos/v0.33.sh` three times each; every other `demos/*.sh` once;
`cargo test --release --offline --no-fail-fast`; the model's tests with
`SOLID_SKETCH_COMPARE=1`; `tools/gate/volumes.sh`; and on the hidden window, with frames
you look at: the designer's knob outline typed as above and then resized; a bolt circle of
six holes made as a Ring of one point and a Hole, then made eight; a hole point picked
with a dimension's label on top of it. Timebox: about two and a half hours. Order: 1, 3,
2, 6, 5, 4. When time runs short, cut scope, stop at a clean commit and say what was cut.

## What to hand back

Your last message, and a copy in `report-sketch3.md` in your report folder, at most 300
words. **Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what stands in
the way.** Then, per ruling: what happens now, shown by which test or which step on the
window; how the redundant Distance got through before; the file version if you took one;
the demo scripts you changed, each with its reason; what you cut.
