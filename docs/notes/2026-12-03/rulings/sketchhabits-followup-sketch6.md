`sketch5` is on `main` as v0.33.7 (merge `a2fdd0e7`, file version 39, the table commit
`dbc4733c` read and accepted line by line). Finding the race behind `demos/v0.11.sh` was
worth more than the round: two engineers had seen that script stall tonight. Since you
last merged, `main` also has v0.33.6 (`snaprel`: a point placed on a line, a centreline,
an arc, a circle or a sketch axis is tied to it in the same step; Fix pressed first; Undo
stays in an open sketch; Hole in the sketch toolbar): the first half of the finding
below is done, and its changelog entry says in its known problems exactly what is left
for you. One thing first, in a line of your hand-back and no code unless it is a fault
of the product: your last report said "an earlier v0.14 run missed the checking state
after the box became exact; its final run passed". What does `demos/v0.14.sh` wait for
there, and can a state that passes quickly be missed again?

A designer used `sketch4` (v0.33.4) an hour after it landed: the ear "started at 1 degree
of freedom, with free curves drawn blue"; a repeated Tangent, an implied Parallel, an
implied Horizontal and a Length that adds nothing were each refused in words; two points
mirrored and one Hole drilled four; "Diameter 1 = dia 20 mm" with the label across the
axis; Revolve pressed inside the sketch. Their mark for "a SolidWorks user needs no guide"
rose to 16 of 20. Thank you. And they found the worst thing of the night in the same
sketch, which is why "it tells the truth" fell from 21 to 19: a diameter edit silently
made a tube of a shaft. You are in the same worktree on a new branch, `sketch6`, cut from
today's `main` (your `sketch5` is in it if it was merged before this reached you; if
not, say so in your first line and stop).

The report: docs/notes/2026-12-03/by-hand-7-on-v0.33.5.md (findings 1 and 5, and the list
"Reached for and not found"). The parts: docs/notes/2026-12-03/by-hand-7/
(`axis-drift-before.solid`, `axis-drift-after.solid`, `shaft-v1.solid`, `shaft.solid`,
`bracket-v1.solid`).

## 1. A dimension edit does not move the centreline (finding 1, decision N-093)

`axis-drift-before.solid`: a centreline from (-40, 0) to (40, 0); a rectangle of lines
(-20, 0), (-20, 10), (20, 10), (20, 0) on it; Horizontal and Vertical on the lines; one
`diameter_to_line` of 20 from the top line's point to the centreline. No relation ties
the rectangle's bottom to the centreline (another engineer is making a clicked point be
tied to the curve it lands on: `app/src/sketch_tools/`, branch `snaprel`; leave that to
them). The diameter set to 30: the solver moved the **centreline** to y = -5 and left the
profile; the Revolve about it is a tube of 30 with a bore of 10, 25,132.741 mm3 where a
solid is 28,274.334. Nothing was said.

What must be true:

1. **When a dimension is changed, what the dimension is measured to stays where it is,
   and what was dimensioned moves**, wherever the sketch leaves that open: the centreline
   of a diameter; the second pick of a distance; a sketch axis; the part's edge of a
   dimension to the part. **Construction geometry (a centreline) is the last thing to
   move**: it moves only when nothing else can satisfy the sketch. Say how you made the
   solver prefer this (weights, an order of what is held, a first try with those held),
   and that a fully fixed sketch solves exactly as before: the solver comparison
   (`SOLID_SKETCH_COMPARE=1`) and the round-trip test of every file must not change.
2. **The designer's file gives a solid**: `axis-drift-before.solid`, the diameter to 30:
   the centreline stays at y = 0 and the top line goes to y = 15. But the profile's
   bottom is still not tied to the centreline, so a later edit could part them: when a
   Revolve's profile has an edge that lies along its axis within tolerance and no
   relation holds it there, the sketch says so where it says what can still move ("Line 5
   lies on the axis Line 1 and is not tied to it"), and offers nothing silently.
3. **A Revolve never becomes hollow without a word**: if, after an edit, a profile that
   touched its axis before no longer touches it (the part gains a bore it did not have,
   or loses one), the feature's row says so in its status once, as a notice, not a
   failure. Say where you decide that (the document knows the profile and the axis
   before and after; no kernel type in `app` or `model`).

## 2. A sketch refers to the part wherever the sketch lies (finding 5)

4. **A sketch on a reference plane, or on a base plane, can refer to the part**, as a
   sketch on a face can since v0.22: Convert of an edge, a snap to a corner or an edge,
   a Dimension to an edge, each to the edge's projection onto the sketch's plane, each
   following the part by the edge's lasting name. The designer's gusset on a plane 10 mm
   in from the bracket's end could not be tied to the wall or the base and had to be
   Fixed; when the wall grew the gussets stayed. Which part? The one whose edge was
   clicked; a sketch may refer to more than one.
5. **Seen edge on, a round edge or a flat face is a straight reference.** In a sketch on
   Front, the end of a shaft that lies along X is a line: Dimension from a point or a
   line to it gives the distance along the shaft, and it follows when the shaft is made
   longer. In `sketch5` I ruled that a rim seen from the side is refused: that ruling is
   withdrawn. The shaft's cross hole and its flats are dimensioned from the shoulder and
   the end, and stay there when the middle section goes from 50 to 70.
6. **A distance to the sketch's own Horizontal or Vertical axis can be a diameter**
   (**Measure as**), as to a centreline.
7. Older files open as they were; a new kind of reference takes the next free file
   version when you merge (others are taking numbers today: read how
   `crates/model/src/file.rs` chooses and say which you took).

The neighbours, each tested: the centreline at a slant; two diameters to one centreline,
each changed in turn; a diameter changed where the profile is fully tied (nothing else
moves); a sketch on a plane that refers to an edge which a later feature removes (the
reference says what it lost, the sketch stays); a sketch on a plane inside the part; the
same reference through a Mirror; a rolled-back part in which the edge does not exist yet.

## Where others are

`snaprel` (a clicked point is tied to its curve; Fix pressed first; Undo inside an open
sketch; Hole pressed in a sketch: `app/src/sketch_tools/`, `app/src/sketch_ui/`); the
names of faces (`names3`: the engine's `names.rs`, `bindings.rs`, `face_sketch.rs`); a
Hole on a round face; Delete with what is built on it and a Fillet's Edges mode; the
status while a part is checked (`app/src/refresh.rs`). Where you must change a file one
of them lives in, make the smallest change and name it. Change nothing under `vendor/`.

## The rules, as before (read them again)

Edit files only in this worktree and in your report folder
(/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/sketchhabits ).
No network, no installs, no external crates; builds offline with `CARGO_BUILD_JOBS=6`. The
app only with its window hidden and folders of your own; stopped with the remote client's
`quit`, never kill or pkill; never Open, Import STEP, Save As or an Export button; never
Save a document with no path. Commit on `sketch6` only; never `main`; never push; never
rewrite history. A test waits for a fact (the hang limit is now 900 s) and takes its
temporary folder from `TempPlace` (decision N-092). Demo scripts: the smallest change in
the same commit, listed with its reason; a script still checks what it checked. The
changelog: a new heading at the very top of `CHANGELOG.md`,
`## v0.33.8: a sketch refers to the part, and a centreline stays put (2026-12-03)` (the
architect gives it its number at the merge). Leave `docs/` and `AGENTS.md` to the
architect.

Before you hand back, on a release build: `git merge main`, build every target, tests
included; `demos/v0.22.sh`, `demos/v0.25.sh`, `demos/v0.30.sh` and `demos/v0.33.sh` three
times each; every other `demos/*.sh` once; `cargo test --release --offline --no-fail-fast`;
the model's tests with `SOLID_SKETCH_COMPARE=1`; `tools/gate/volumes.sh`; and on the
hidden window, with frames you look at: the designer's diameter edit; the shaft's cross
hole dimensioned from a shoulder and the middle made longer; the gusset tied to the wall
and the wall made higher. Timebox: about three hours. Order: part 1 whole (it alone is
worth handing back), then 5, 4, 6. When time runs short, cut scope, stop at a clean
commit and say what was cut.

## What to hand back

Your last message, and a copy in `report-sketch6.md` in your report folder, at most 300
words. **Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what stands in
the way.** Then: how the solver now prefers what stays, in two sentences, and that fully
fixed sketches solve as before; per ruling what happens now, shown by which test or step
on the window, with the volumes; the file version; the demo scripts you changed, each
with its reason; what you cut.
