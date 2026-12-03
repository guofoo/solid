# v0.31 "Hole positions", second phase (the window): hand-back of branch `v031` (2026-12-02, about 15:44)

By the same Claude engineer (Opus) as the first phase. This is the architect's record of the
engineer's report, which was delivered as a message.

**Can this be merged: Yes.** `v031` at `548af6c`, with `main` merged in. Release build:
`demos/v0.31.sh` five times of five, the thirty other demo scripts once, and the whole suite
(1,582 passed, 0 failed, 5 ignored).

## The demo script, step by step (`demos/v0.31.sh`)

1. On a 100 x 60 x 10 box: Sketch on Face, the new **Point** tool for four points, Dimension
   from point to edge eight times, all 10 mm. Finish says "Sketch 1: 4 points. Press Hole to
   drill at each". (Sketch 1, not 2: the box comes from a file, not from a sketch.)
2. The sketch selected, Hole: "Created Hole 1: at the 4 points of sketch 1"; the panel reads
   "At the 4 points of Sketch 1". Counterbore M5 gives exactly
   60000 - 4 pi (2.75^2 10 + (5^2 - 2.75^2) 5.4); one row in the tree.
3. **Edit points** adds a fifth point at the origin; one 10 changed to 15 leaves the volume
   right for five holes.
4. The plate at 140: the volume is right and the rims are where their dimensions to the
   edges put them.
5. A boss with a dimension to the left edge; on its top a point snapped to the centre of its
   rim; Hole, Tapped M4, 8 deep. After the boss moves from 50 to 40 the hole is still on its
   axis.
6. Delete the point: four holes, the others' rims in place. Saved at file version 30,
   reopened, the same volume.

## How a person finds the points from Hole

Hole with a sketch selected drills at its points. Every Hole's panel has **Sketch points**
beside From two edges: it turns the hole into a new sketch on its face whose first point is
that hole, and opens the Point tool. Hole with nothing selected says "... flat face, or a
sketch with points".

## More than 32 holes

They are cut in exact groups of 32, one after another, and the volumes match the formula.
Forty blind holes: 3.7 s of CPU (8.8 s on a busy machine). A hundred through holes: 8.2 s
(12.4 s busy, on the 15 s retry).

## Known problems

A hundred blind holes run out of time and stay approximate. The kernel lost every face name
of a part drilled by one extrusion of five circles; named holes up to 32 now get a cutter
each, but groups beyond 32 still use extrusions.

## Changed

Demo scripts: the new `v0.31.sh`. Tests changed: `exact_limits` (33 bolt holes are now
exact), and the sketch toolbar's list in `commands/tests.rs` (one line).

Files: `app/src/{actions,combine,commands,dimensions,features,fields,layout,patterns,refresh,replacement,replies,sketch_tools,sketch_ui}.rs`,
`finish.rs`, `finish/{edge_hole,hole_points}.rs`, `sketch_tools/relations.rs`,
`exact/{recipe,names}.rs`, `hole_shape.rs`, the model's `sketch_holes.rs`, the test
`many_holes.rs`, `CHANGELOG.md`, `README.md`. `layout.rs` got two lines for buttons.

To try first to break it: a sketch on a reference plane; Sketch points on a single hole
whose face is not exact yet; more than 32 holes after the part is resized.
