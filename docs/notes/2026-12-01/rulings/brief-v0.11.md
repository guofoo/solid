# Brief: v0.11 "Repeat and place"

## The bigger picture

"Solid" is a SolidWorks-class 3D CAD application in Rust on the Makepad framework, built
MVP-style: small versions a person can actually use, each shown to stakeholders. Tagged so far:
v0.1 to v0.5 and v0.7 to v0.10.6 (solids, booleans, sketches with constraints, extrude, revolve,
fillet, chamfer, shell, hole, patterns, mirror, section view, measuring, sweep, loft, draft).

Two engineers used v0.10 by hand as a SolidWorks user would and wrote down what they looked
for and did not find. The owner approved that list as the next work. This version is the part
of it about features: a SolidWorks user drills one hole and patterns it; here a pattern only
copies whole bodies. They place a hole by numbers; here it lands where they clicked and cannot
be moved. They round four corners with one radius; here that makes four radius dimensions.

You build this version whole: document, engine, app, on-window check, demo script, changelog.
I am the architect. The rulings say what must be true afterwards; how is yours. If a ruling is
wrong against the code, or a better small design shows itself once you have read the code,
tell me what you found instead of working around it.

## Where things are

- You are in a git worktree on branch `v011`, cut from `main` (v0.10.6).
- Read first: `AGENTS.md`, `README.md`, `docs/ROADMAP.md` (v0.11), `docs/ARCHITECTURE.md`,
  `docs/DECISIONS.md` (N-014 inputs under their result, N-019 picks are points, N-020
  modifiers, N-027 patterns and placement, N-030 limits, N-033 and N-034 how a sketch edit and
  a refusal behave), and in `CHANGELOG.md` the entries for v0.4 (Hole), v0.7 (patterns and
  mirror) and v0.8 (Sketch Fillet).
- Code: `crates/model` (the document: `Kind::Pattern`, `Kind::Mirror`, `Kind::Hole`,
  `solid_of`, the sketch calls), `crates/engine` (the seam), `app/src/patterns.rs`,
  `app/src/finish.rs`, `app/src/sketch_tools/`. Decisions live in pure functions and `State`
  methods with unit tests; the widget code calls them; the view maps and draws only; no
  engine-internal type in the app.
- **Other engineers are working right now** on other branches: one is putting an exact kernel
  behind the engine interface (new modules in `crates/engine`, no change to the seam's
  meaning), one is changing the viewport's projection, the views, the section plane and how
  dimensions are drawn (`crates/viewport`, `app/src/dimensions*`, `app/src/sections.rs`,
  `app/src/measurement.rs`, the first toolbar row). **Add, do not rearrange**: no reformatting,
  moving or renaming; touch an existing file only where something must be hooked in.
- The platform is Makepad at `../mp/makepad` (read-only; never edit).
- `demos/*.sh` drive the real window and are the regression net. They read widget ids, button
  names, field order, title format and status texts: before you change any of those, grep the
  scripts.

## Rulings

**A pattern or a mirror can repeat a feature instead of the whole part**

1. When the item given to Linear Pattern, Circular Pattern or Mirror is a Hole, a Cut or a
   Union, the new item's properties have a check box `Whole body`. For a Cut or a Union the
   first input is the body and the others are the features.
   - Off: the feature is repeated on the same body. A Hole is drilled again at each place. A
     Cut's tools are cut again at each place; a Union's tools are added again. The result is
     one body.
   - On: copies of the whole part, as today.
2. The box starts **off** for a Linear or Circular Pattern of a Hole or a Cut (what a
   SolidWorks user means by patterning a hole), and **on** for a pattern of a Union and for
   every Mirror (half a part mirrored into a whole one is the classic use, and it must keep
   working as it does). The status after the command says which was done and how to switch
   ("Linear Pattern 1: Hole 1 repeated 2 times on Box 1. Tick Whole body to copy the part").
3. Changing the box is one undo step and rebuilds; count, spacing, axis and the rest stay.
   The item's own position and rotation mean the same with the box on or off, and the tree
   keeps its shape (the pattern with its input under it).
4. A copy of a hole that lands off the body fails the item as other features fail ("(failed)",
   the last good body stays), with a reason that names the copy. The limit on copies (N-030)
   counts feature copies too.
5. A file saved by an earlier version opens as it was built: its patterns and mirrors are of
   the whole body. If something new is stored, the file version goes up by one and every
   older version still opens.
6. Prefer composing what the engine already has (a pattern of a tool, cut from the body; a
   hole drilled at a moved point) over a new kind in the engine. If the seam needs an
   addition, keep it additive and list it.

**A Hole can be placed by numbers**

7. A Hole's properties show `X` and `Y`: where its centre is on its face, in millimetres from
   the middle of the face (the middle of the face's extent), along the two directions a sketch
   started on that face would call horizontal and vertical. Typing a number moves the hole:
   one undo step, the body rebuilds, and a pattern of the hole follows. A position off the
   face behaves as a refused size edit does.
8. A `Centre` button in the Hole's properties puts it at the middle of its face. On the round
   top of a boss that makes it concentric.
9. The pick stays stored as a point and a normal in the body's frame (N-019): the two numbers
   are read from it and written back to it.

**One Sketch Fillet for several corners**

10. With several corners picked, Sketch Fillet rounds all of them with one radius: the first
    gets the radius dimension and the others are made Equal to it, so changing the one
    dimension resizes all. One undo step, all or nothing: a refusal names the corner that
    cannot be rounded and leaves the picks as they were. Nothing else in the sketch moves
    (N-033).
11. A single corner behaves exactly as today.

**The demo**

12. `demos/v0.11.sh`, in the style of the others, checking every step on the hidden window: a
    plate with one drilled hole; the hole repeated as a row of four in the same plate (one
    body, its volume the plate's minus four holes'); the count changed to five; the hole moved
    by typing and the row following; `Whole body` ticked and unticked; a boss with a hole
    centred on it; a rectangle with all four corners rounded by one Sketch Fillet and the one
    radius changed; a circular pattern of a cut on a flange; an older file with a pattern
    opening unchanged.

## How to work

- One ruling at a time: the test first (named as a sentence, seen to fail for the right
  reason), then the change, then the whole suite.
- Run it on the real window as you go, and look at frames you grab: a number in a status line
  is not proof that the picture is right.
- Thin first: nothing beyond the rulings (no drag of a hole, no pattern of a fillet, no
  variable spacing). If a ruling turns out deep (more than about an hour), stop on it, say
  what stands in the way, and finish the others.
- Never weaken or delete an existing test to get a pass. A test or a demo line that pins the
  old default for a pattern of a Hole or a Cut changes with ruling 2: change the expected
  text only, and list each.
- Check with `CARGO_BUILD_JOBS=5 cargo build --release --offline -p solid -p solid-remote-client`,
  `CARGO_BUILD_JOBS=5 cargo test --release --offline`, and
  `for d in demos/*.sh; do "$d" || break; done`.
- Write the v0.11 entry at the top of `CHANGELOG.md` in the style of the entries there, with
  its known problems. Leave `README.md` and `docs/ROADMAP.md` to me.
- Commit as you go on your branch, in steps a reviewer can read.

## Report back (your final message, also written to `REPORT`)

Lead with the state of the branch: can it be merged and tagged as v0.11, yes or no. Then: each
ruling, done, not done or changed, with its test; every text, widget id, button or field you
added or changed; every change to an existing demo script or test expectation; anything added
to the engine's or the view's API; the file version; the test command with pass and fail
counts; the demo scripts' results; what you saw on the frames; known problems; anything you
are unsure about. Do not paste source.
