v0.17 "Outlines" is merged and tagged: seventeen demo scripts and the whole suite pass on
`main`. Your merge round resolved four real conflicts and added the tests that neither
version had alone. Thank you. As promised, your next version: **v0.25 "Sketch more"**, with
one repair from a code audit in front of it.

## In your worktree

Start a new branch from `main`: `git checkout -b v025 main` in this worktree.

## First, a repair from the audit (one commit, with its measurement)

An engineer who wrote none of this code audited it at v0.14.5 and measured the sketch path:
a sketch of 200 lines sharing points takes 46 ms a solve, and 480 ms when it is held
together by coincidence relations, all on the UI thread; and the sketch's state (its
degrees of freedom) is worked out again, separately, by the panel
(`app/src/dimensions.rs:276`), by the drawing (`app/src/sketch_ui.rs:175`) and by the
display's triangulation (`app/src/dimensions/display.rs:176`), each copying the geometry
and calling `inspect` (`crates/model/src/document/sketch.rs:408`). The audit's first step,
and the one for this round: **work the state out once per change of the sketch and reuse
it** for drawing, dimensions and the panel. Keep the rule that only a converged edit enters
undo. Measure the two 200-line cases and an ordinary sketch of 20 lines, per edit, before
and after, on the hidden window, and say what is left. Moving the solve itself off the UI
thread is not for this round.

## The bigger picture of v0.25

A designer with ten years of SolidWorks built three real parts in Solid by hand. In the
sketches they worked around the same few gaps again and again: five vent slots drawn one by
one because a sketch has no pattern; four boss circles placed by sums because it has no
mirror; every circle typed as a radius worked out from a diameter; a box drawn from its
corner when the drawing gave its centre; an O-ring groove as two circles with typed radii
because there is no Offset; and no Trim at all. None of these stopped them. Together they
are most of the time a person spends in a sketch. v0.17 made a sketch editable like a
drawing; this version gives it the tools a SolidWorks user's hands already know.

## Rulings

1. **Diameter.** A circle is sized by its diameter: the tool's size field, and Dimension on
   a circle, which is drawn with the diameter sign. An arc stays a radius. Older files open
   to the same sketches: a radius dimension on a circle stays one and is drawn as one.
2. **Centre Rectangle.** Click the centre, then a corner, or type the two sizes. It stays
   centred on its point when a size is changed. For that it needs a **Midpoint** relation (a
   point at the middle of a line), which is also offered by itself among the relations.
3. **Mirror in a sketch.** With curves picked and a centreline, Mirror draws their mirror
   images, tied to the originals: change one side and the other follows.
4. **Pattern in a sketch.** A row (count, spacing, along X, Y or a picked line) or a ring
   (count, about a picked point) of copies of the picked curves, which follow the original's
   shape. The count and the spacing can be changed afterwards if that is thin enough;
   otherwise the copies are tied by relations and dimensions and you say so.
5. **Offset.** A picked chain or outline, a distance, a side: a second chain that stays that
   far from the first when the first changes.
6. **Trim.** Click a piece of a curve between two crossings: that piece goes, the crossings
   become shared points, and the outlines are found again (your v0.17). Lines, circles and
   arcs. Dimensions and relations that still make sense stay; the rest go and are counted
   in the status. Say which piece keeps the curve's identity, so that a face named after it
   (N-042) survives where it can. Proof: a circle and a rectangle trimmed into a keyhole and
   extruded; the volume is the formula's.
7. **Every one of these is one undo step with a name,** refuses with words when what is
   picked does not fit it, and leaves the sketch solved (N-024).
8. **Files.** The next file version, written only when a document needs it. Take the number
   that is free on `main` when you merge (18 is promised to v0.20, and v0.22 will need one):
   keep it in one place.
9. **The demo**, `demos/v0.25.sh`: a 100 by 70 rectangle from its centre, its width changed
   and still centred; a circle typed as a diameter and dimensioned; five vents from one by
   a pattern, and the count changed if you built that; four boss circles from one by two
   mirrors, and the first one moved; a groove from a circle by Offset, and the circle
   resized; the keyhole; undo and redo through all of it; save, reopen, same bodies.
10. **Not in this version:** polygons, ellipses, splines, text, Extend, and anything that
    refers to the part's edges (that is v0.22, below).

If time runs short, cut from the bottom of this list: Offset, then a pattern's count that
can be changed afterwards, then Trim on arcs. Rulings 1, 2, 3 and Trim on lines and circles
are the version.

## How to work

- **v0.22 "Sketch on the part" is being built in the sketch code at the same time**, by the
  engineer of v0.15: converted edges as sketch curves that follow the part, points snapped
  to the part's corners and edges, dimensions from a sketch to an edge. It adds kinds of
  relations and a kind of curve; so do you. Keep each new tool and relation in a file of its
  own where you can, add to shared lists at their ends, and name every shared file you
  change. Whoever lands second merges.
- Also in work: v0.16 (history; merging now), v0.18 (STEP export), v0.20 (mirror across a
  face, Measure between edges), v0.21 (an exact Shell).
- Everything else as in your first brief: tests with their neighbours; the demo scripts'
  texts and click places (ruling 1 changes what the circle's field means: every script that
  types a circle's size changes, with the smallest change, listed); the changelog entry,
  README lines, a few lines of `docs/ARCHITECTURE.md`; the release checks before you hand
  back (your demo five times, every other demo once, the whole suite; `CARGO_BUILD_JOBS=4`);
  the timing table; about three hours; and a hand-back that **leads with "Can this be
  merged: Yes" or "No"**, in your last message and in `DIR/report-v025.md`.

The environment rules are the ones you were given. Commit on `v025` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017
