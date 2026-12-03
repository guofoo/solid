Your sketch repairs are on `main` as v0.33.1 (merge `197654d`), and a designer used them
within the hour: "Sketching and the command-first habits now feel close to SolidWorks."
Their mark for "a SolidWorks user needs no guide" rose from 13 to 15 of 20. A typed outline
took its first resize, a ring of one point made a bolt circle of six and then eight, the
origin under a label was picked, the wheel zoomed at the pointer. Thank you. You are in the
same worktree on a new branch, `sketch4`, cut from today's `main`.

The same designer found what is left in the sketch. The report:
docs/notes/2026-12-03/by-hand-6-on-v0.33.1.md (findings 4, 5, 6 and parts of 8; the list
"Reached for and not found"). The parts: docs/notes/2026-12-03/by-hand-6/
(`clevis-v1.solid`, `clevis.solid`, `hub-v1.solid`, `hub.solid`, `fins.solid`).

## What must be true (the rulings; they say what, not how)

1. **The count of degrees of freedom is true, and what adds nothing is refused whatever
   came before it (finding 4).** In the clevis's ear (a rectangle "30 20", a circle of 30
   on its top, two Trims) the arc had a Tangent to one side only and the sketch read 1
   degree of freedom. After an unrelated change (the base's depth 12 to 16) the outline's
   area went from 953.429 to 953.422 mm2: a sketch that is not fully fixed may move, but
   it must say that it is not, and where. Then: the same Tangent (Arc 1, Line 5) added
   again was accepted with "already implied", and the sketch read "Fully constrained";
   and a Length on the left line was then accepted ("Dimension added. Sketch 2 is fully
   constrained"), against what v0.33.1 says ("a redundant dimension is always refused").
   - A relation that is already there, or that the others already imply, is refused in
     words and changes nothing: not the list of relations, not the count.
   - The count is worked out from what the sketch can still do (the rank of what holds
     it), never from a tally that a duplicate can change. Find how a duplicate Tangent
     made it read "Fully constrained" and how the redundant Length then got through, and
     close both; say in two sentences what the cause was.
   - Where a sketch is not fully fixed, the status says how many degrees of freedom are
     left and names one thing that is free ("Arc 1 can still turn about its centre"), so
     that a person can see what to add. Dragging shows it too, as today.
   - A sketch that is under-constrained does not move when something unrelated changes:
     it is solved from where it was, and what is not held stays where a person left it.
2. **Sketch Mirror takes free-standing points (finding 5)**, as Ring and Row now do: the
   mirrored point is a hole position of its own and follows its seed. Points and curves
   may be mixed.
3. **A dimension across a centreline is a diameter (finding 6).** A turned part is drawn
   as half a profile beside a centreline, and a designer dimensions its diameters: with
   the Dimension tool, a point or a line parallel to a centreline (or to a sketch axis
   that the sketch's Revolve uses) and then that centreline, with the label placed on the
   far side of it, gives a diameter (twice the distance, written with the diameter sign);
   placed on the near side, a radius distance as today. Say how a person chooses without
   knowing the trick (a choice in the dimension's panel: Radius or Diameter), and make an
   older file's distances open as they were. And a chain typed for such a profile: where
   a typed segment ends on or starts from the axis, say what is kept, so that changing the
   bore no longer moves the flange's outside; if that cannot be done thinly, leave it and
   say so.
4. **A feature command pressed while the sketch is still open finishes the sketch and
   goes on (reached for 3 times).** Extrude, Extrude Cut, Revolve, Rib, Sweep or Loft
   pressed in an open sketch: the sketch is finished as Finish Sketch does it (with the
   same refusals: an open outline says so and stays open), and the command runs on that
   sketch. Through the input queue, as everything in a sketch (`app/src/deferred_input.rs`).
5. **Small things in the sketch (finding 8):** the origin is called "Origin" wherever it
   is named, never "Point 7"; the middle of a short side (2 mm) picks the side, not a
   corner: a point wins only within a few pixels of it, whatever the zoom; with Dimension,
   a line clicked and then a second thing clicked gives the distance or the angle between
   them, and a line clicked and then empty space gives its length (today the first click
   dimensions the length at once, and a designer who meant a distance must undo): say
   what you did with scripts that rely on the first click.

For every case you make work, name its neighbours (the same thing one step to the side) and
test them too. If the file format changes, take the next free file version (36 may be
taken today by another engineer for names of faces: read how `crates/model/src/file.rs`
chooses, and say which you took), and files of every older version open to the same
sketches.

## Where others are

Two engineers are at work in other worktrees: one gives faces lasting names through a cut
and a mirror (the engine's `names.rs`, `exact/names.rs`, `bindings.rs`, Sketch on Face in
`app/src/finish/face_sketch.rs`); one repairs words, names of rows and small things in the
window (`app/src/refresh.rs`, `commands.rs`, `tree_menu.rs`, and Plane pressed with nothing
selected). Where you must change a file one of them lives in, make the smallest change and
name it. Change nothing under `vendor/`. The window asks the engine and the document what
a pick is (decision N-089); a test, `app/src/tests/seam.rs`, fails if the window works it
out for itself.

## The rules, as in your brief (read them again)

Edit files only in this worktree and in your report folder
(/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/sketchhabits ).
No network, no installs, no external crates; builds offline with `CARGO_BUILD_JOBS=6`. The
app only with its window hidden and folders of your own; stopped with the remote client's
`quit`, never kill or pkill; never Open, Import STEP, Save As or an Export button; never
Save a document with no path. Commit on `sketch4` only; never `main`; never push; never
rewrite history. A test waits for a fact, never on a clock of its own. The demo scripts
read button names, field order, status texts and click places: if you change any of those,
change the script in the same commit with the smallest change, and list each with its
reason; a script must still check what it checked before, and a person's steps never get
longer. The changelog: a new heading at the very top of `CHANGELOG.md`,
`## v0.33.4: the sketch tells the truth about what holds it (2026-12-03)` (if another
engineer's heading is above it when you merge, yours goes above theirs). Leave `docs/` and
`AGENTS.md` to the architect.

Before you hand back, on a release build: `git merge main`, build every target, tests
included (`cargo test --release --offline --no-run`); `demos/v0.25.sh`, `demos/v0.30.sh`,
`demos/v0.31.sh` and `demos/v0.33.sh` three times each; every other `demos/*.sh` once;
`cargo test --release --offline --no-fail-fast`; the model's tests with
`SOLID_SKETCH_COMPARE=1`; `tools/gate/volumes.sh`; and on the hidden window, with frames
you look at: the clevis's ear drawn as the designer drew it, with the count and the free
thing named, then the second Tangent refused; the hub's profile dimensioned by diameters
and the bore changed; Revolve pressed in the open sketch. Timebox: about three hours.
Order: 1, 3, 2, 4, 5. When time runs short, cut scope, stop at a clean commit and say what
was cut.

## What to hand back

Your last message, and a copy in `report-sketch4.md` in your report folder, at most 300
words. **Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what stands in
the way.** Then, per ruling: what happens now, shown by which test or which step on the
window; the cause of the wrong count in two sentences; how a person chooses Diameter; the
file version if you took one; the demo scripts you changed, each with its reason; what you
cut.
