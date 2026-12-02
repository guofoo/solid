The audit repairs are merged into `main`: selecting a row among 4,000 boxes went from 53 ms
to 17 µs, a worker that has gone is now a failure a person sees, and the state of a build is
data. With v0.23's recipe and the sketch-speed work that is three of the audit's first five
repairs done. Thank you. The split of `main.rs` and `view.rs` that I promised you has to
wait: nine branches are open against those files tonight.

Meanwhile two reviews and a second by-hand session came back. Fresh engineers are repairing
the reviews' findings in your earlier versions (branches `fixview`, `fixfiles`, `fixdoc`,
`fixhist`, `fixnames`); you will see their work at a merge. The by-hand session is the
designer's second visit, on a build with eight of today's versions: all three parts were
finished, every volume exact, every claim they tried held. Their verdict was still "not
without a guide, though it is close", and what they reached for and did not find is now a
short list of habits. That list is your next version: **v0.30 "Habits"**. Their findings are
in `DIR/by-hand-2.md`.

## In your worktree

You are on a new branch `v030`, cut from `main` (everything tagged so far, v0.27, and your
repairs).

## The bigger picture

The large things a SolidWorks user missed this morning are in: sketches that refer to the
part, planes, end conditions, an exact shell. What is left is smaller and more irritating,
because each one is a thing their hands do without thinking: press Dimension and click what
is to be dimensioned; dimension a hole from the origin; mirror a boss; flip an extrusion
with a button. Each time, Solid makes them stop and find another way. The tester ranked
"Smart Dimension as a command that comes first" third of everything, on every dimension of
every sketch. After your version those four habits work.

## Rulings

1. **Dimension is a tool.** Pressed with nothing picked, it becomes the active tool and
   says what to click. One click on a line gives its length; on a circle its diameter; on
   an arc its radius. Two clicks give the distance between two points, a point and a line,
   or two parallel lines, and the angle between two lines that are not parallel; a click
   on an edge of the part (v0.22) and one on a sketch point or line gives the distance to
   that edge. The new dimension's value is in the field ready to be typed over, and the
   tool stays active for the next one until Escape or another tool. Dimension pressed with
   things already picked does what it does today. No drawing tool draws while Dimension is
   the tool: the tester's next click after Dimension started a new circle.
2. **The origin is a point of every sketch.** It is drawn, a point snaps to it and stays
   on it, and it can be picked for Dimension and for relations like any point. So are the
   sketch's two axes, as lines that take part in distances and in Horizontal, Vertical,
   Coincident and Midpoint, and never in an outline. Proof, the tester's own: a 100 by 70
   rectangle drawn from a corner, dimensioned 50 and 35 from the origin to two of its
   sides: fully constrained and centred. A sketch from an older file gains them without
   changing shape.
3. **A boss can be mirrored and patterned as a feature**, and so can any feature that was
   made from a sketch on its part (a boss, a cut, a rib), as a Hole and a Cut can be
   today. Select the feature (its row, or a face it made), and a plane, edge or axis as
   v0.19 and v0.20 allow; Mirror, Linear Pattern or Circular Pattern repeat the feature on
   the part. Proof: the tester's gusset: select the gusset's Extrude and the plane midway
   between the bracket's ends, Mirror: one part with two gussets, the volume the formula's;
   the bracket made longer; both follow. A row of five bosses on a plate from one.
4. **Reverse Direction.** An Extrude and an Extrude Cut have a switch that turns them to
   the other side of their sketch, in the panel where End and Depth are (v0.23). A negative
   height still works as it does in old files and shows as the switch.
5. **Files.** A new file version only if a document needs one for any of this; take the
   number that is free on `main` when you merge (25 is promised to v0.26).
6. **The demo**, `demos/v0.30.sh`: a sketch dimensioned entirely with the tool, command
   first, each kind of pick once, and Escape; the proof of ruling 2; the gusset and the row
   of bosses of ruling 3; a boss flipped by the switch and back; undo and redo; save,
   reopen, same bodies.
7. **Not in this version:** dimensions placed by dragging their text, dimensions between
   two different sketches, a mirror of several features at once.

If time runs short, cut ruling 4, then the patterns of ruling 3 (keep Mirror). Rulings 1 and
2 are the version.

## How to work

- In the sketch code beside you: v0.25.1 (a sketch that keeps up: the solver and the
  inspection of what is free; it will change how a solve is called, so add the origin and
  the axes as givens the solve is handed, in a file of your own where you can). In the
  pattern and mirror code: `fixview` (the direction of a row along an edge; the sign of a
  mirror's offset) and `fixnames` (what a name means on a copy). Also open: v0.26 (hole
  kinds and ribs, merging), v0.28 (the tree and right-click menus), v0.29 (recovery copies
  and recent files), `fixfiles`, `fixdoc`, `fixhist`. Name every shared file you change.
- Everything else as before: tests with their neighbours; the demo scripts' texts and click
  places (Dimension's button now changes the active tool: search `demos/` for every script
  that presses it); the changelog entry, README lines (the tour's step about Dimension), a
  few lines of `docs/ARCHITECTURE.md`; the release checks before you hand back (your demo
  five times, every other demo once, the whole suite; `CARGO_BUILD_JOBS=4`); about three
  hours; and a hand-back that **leads with "Can this be merged: Yes" or "No"**, in your last
  message and in `DIR/report-v030.md`.

The environment rules are the ones you were given. Commit on `v030` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v019
