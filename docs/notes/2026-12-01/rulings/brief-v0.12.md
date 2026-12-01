# Brief: v0.12 "Views and dimensions"

## The bigger picture

"Solid" is a SolidWorks-class 3D CAD application in Rust on the Makepad framework, built
MVP-style: small versions a person can actually use, each shown to stakeholders. Tagged so far:
v0.1 to v0.5 and v0.7 to v0.10.6 (solids, booleans, sketches with constraints, extrude, revolve,
fillet, chamfer, shell, hole, patterns, mirror, section view, measuring, sweep, loft, draft).

Two engineers used v0.10 by hand as a SolidWorks user would and wrote down what they looked
for and did not find. The owner approved that list as the next work. This version is the part
of it about looking and drawing: the sketch view is in perspective, so a body under the sketch
does not line up with what is drawn on it; there are only three of the six standard views; the
section plane can only be moved by typing; a dimension is a bare number floating in the view;
and Measure cannot give the distance from a point to a face.

You build this version whole: view, app, on-window check, demo script, changelog. I am the
architect. The rulings say what must be true afterwards; how is yours. If a ruling is wrong
against the code, or a better small design shows itself once you have read the code, tell me
what you found instead of working around it.

## Where things are

- You are in a git worktree on branch `v012`, cut from `main` (v0.10.6).
- Read first: `AGENTS.md`, `README.md`, `docs/ROADMAP.md` (v0.12), `docs/ARCHITECTURE.md`,
  `docs/DECISIONS.md` (N-028 ways of looking are not saved and not undo steps, N-034 what a
  click prefers), and in `CHANGELOG.md` the entries for v0.5 (dimensions as labels) and v0.9
  (section, display modes, measure).
- Code: `crates/viewport` (the 3D view: it maps and draws only), `app/src/dimensions.rs` and
  `app/src/dimensions/`, `app/src/sections.rs`, `app/src/measurement.rs`,
  `app/src/inspect_view.rs`, the first toolbar row in `app/src/main.rs`. Decisions live in pure
  functions and `State` methods with unit tests; the widget code calls them; no engine-internal
  type in the app or the view.
- **Other engineers are working right now** on other branches: one is putting an exact kernel
  behind the engine interface (`crates/engine`), one is changing patterns, mirror, Hole and
  Sketch Fillet (`crates/model`, `app/src/patterns.rs`, `app/src/finish.rs`,
  `app/src/sketch_tools/`). **Add, do not rearrange**: no reformatting, moving or renaming;
  touch an existing file only where something must be hooked in.
- The platform is Makepad at `../mp/makepad` (read-only; never edit).
- `demos/*.sh` drive the real window and are the regression net. They click at window
  positions and read widget ids, button names, field order, title format and status texts:
  before you change any of those, grep the scripts.

## Rulings

**The sketch view has no perspective**

1. While a sketch is being edited the view is a parallel projection facing the sketch plane.
   **Every point of the sketch plane is drawn at exactly the window position it has today**
   (a plane facing the camera is only scaled by perspective, so this can be exact); only what
   is off the plane moves, to where it belongs: a hole in a body under the sketch sits exactly
   under a circle drawn over it. Every existing script and every habit keeps working.
2. Pointer mapping, snapping, dragging, picking and labels use the same projection: a click
   lands on what is drawn there. Going into and out of a sketch does not make the picture
   jump. Orbiting inside a sketch stays without perspective. Outside a sketch the view is in
   perspective as today.

**Six views**

3. `Back`, `Bottom` and `Left` buttons beside Front, Top and Right, each the opposite of its
   partner, with the same framing rules. The first toolbar row still fits the window at its
   starting size with nothing cut off or pushed out of place: show me a frame.

**The section plane can be moved by hand**

4. With Section on, a handle (an arrow along the plane's normal, at the middle of what is cut)
   is drawn; dragging it moves the plane, the cut following live, and the offset field follows.
5. An `On Face` button: the next click on a flat face puts the plane on that face (its normal
   and a point of it), so a section can be made at any angle. If cutting by a plane that is
   not one of the three base planes is not possible with what the view and engine have today
   without deep work, accept only faces parallel to a base plane, say so in the status when
   another is clicked, and tell me what stands in the way.
6. All of it stays a way of looking (N-028): not saved, not an undo step, and a document saves
   byte for byte the same before and after.

**Dimensions look like dimensions**

7. Each driving dimension in a sketch is drawn the way a drawing shows it: for a length or a
   distance, two witness lines from what is measured and a dimension line with an arrowhead at
   each end, the number at the line; for a radius, a leader with one arrowhead on the arc; for
   an angle, an arc between the two lines with arrowheads. **The number stays exactly where it
   is drawn today** and is clicked as today; the lines and arrows are added around it. They
   are thin and calm: they must not make a sketch with eight dimensions hard to read. Where
   the geometry of the lines is decided is a pure function with tests; the view only draws
   segments and arrowheads it is given.
8. Relation marks and everything else in the sketch look and behave as today.

**Measure from a point to a face**

9. When the second pick of Measure lies on a flat face, the status also gives the distance
   from the first picked point to that face's plane, measured square to it ("12 mm from the
   first point to the face"). The label in the view keeps today's rule (the gap for two
   parallel faces, otherwise point to point); when the faces are not parallel it shows the
   square distance to the second face instead of the slanted one. Nothing else in Measure's
   texts changes, because six demo scripts read them.

**The demo**

10. `demos/v0.12.sh`, in the style of the others, checking every step on the hidden window: a
    plate with a hole, a sketch on its top face with a circle drawn at the hole's position,
    and the circle sitting exactly over the hole on the frame (check pixels, not only numbers);
    a dimensioned rectangle with its lines and arrows on the frame; the six views; Section on,
    the handle dragged and the offset following, the plane put on a face; the height of a boss
    measured from a point on its top to the plate's face; the document saving byte for byte
    the same after all the looking.

## How to work

- One ruling at a time: the test first (named as a sentence, seen to fail for the right
  reason), then the change, then the whole suite.
- This version is judged by eye. Grab a frame after every visual change and look at it; before
  you hand back, look at each of: a sketch over a body with a hole, a sketch with eight
  dimensions, the first toolbar row, the section handle. Say what you saw, including what
  looks wrong.
- Thin first: nothing beyond the rulings (no perspective switch outside sketches, no dragging
  of a dimension's number, no second section plane). If a ruling turns out deep (more than
  about an hour), stop on it, say what stands in the way, and finish the others.
- Never weaken or delete an existing test to get a pass.
- Check with `CARGO_BUILD_JOBS=5 cargo build --release --offline -p solid -p solid-remote-client`,
  `CARGO_BUILD_JOBS=5 cargo test --release --offline`, and
  `for d in demos/*.sh; do "$d" || break; done`.
- Write the v0.12 entry at the top of `CHANGELOG.md` in the style of the entries there, with
  its known problems. Leave `README.md` and `docs/ROADMAP.md` to me.
- Commit as you go on your branch, in steps a reviewer can read.

## Report back (your final message, also written to `REPORT`)

Lead with the state of the branch: can it be merged and tagged as v0.12, yes or no. Then: each
ruling, done, not done or changed, with its test; every text, widget id, button or field you
added or changed; every change to an existing demo script or test expectation; anything added
to the view's or the engine's API; the test command with pass and fail counts; the demo
scripts' results; the paths of the frames I should look at and what you saw on them; known
problems; anything you are unsure about. Do not paste source.
