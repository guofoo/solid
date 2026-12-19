# chainend1, stage 2: the table of turns first, then the kink split on a branch of its own (message to the agy engineer), 2026-12-19 (decision N-556)

Run every command in the foreground and wait for it in the same turn;
no background tasks. If a command is refused by your permission mode,
do not end the turn on it: say what was refused and go on with what
you can.

Stage 1 is taken as measured: the chain comes from the platform's
`feature_edges` (an edge under 30° is not seen, a vertex of two edges
turning under 35° is passed through, a regular polygon of twelve sides
or more is called a circle); a person keeps a wrong part in 2 cells of
648, the preview shows one in 68, and no tracked part or demo fixture
keeps one. Option (iv), the split of kinks in
`topology::sharp_chains`, is the form of the repair: it is ours to
change, it keeps the highlight and the cut in step, and with it the
cutter's repair of `loftmatch1` gives the hand figure to six places.

**One thing stands between it and a commit: its two numbers.** 12° on
a closed circle and 9° on an open curve sit between what the makers
of curves emit and the smallest corner of your class, and your own
comment says how little room there is: 8.7° chords on one side, a 10°
corner on the other. A part of a 36-segment circle that is no longer
closed (a torus or a sphere cut by a plane, 10° a segment) is an open
curve, and 9° would break it into its facets. No control of stage 1
had one. I do not take a number I have not seen measured (N-443).

## Part A: the table (nothing committed)

`stage2_turns.tsv`. Every maker of an edge the triangle route can
meet, in the engine and in the platform (read-only; file and line):
a sketch's arc, circle, ellipse, spline and slot end, extruded and
cut; a Revolve, around its axis and along its profile's arcs; a Sweep
along an arc and along a spline; a Loft between circles; a Hole's rim
and a countersink; a Draft on a round; a Shell's inside rounds; a
Fillet's arc and the edge where it meets a flat; a Mirror and a
Pattern of these; **the curve where two curved bodies meet in a
Boolean** (cylinder with cylinder, a sphere cut off-centre, a torus
cut by a plane, a cone cut aslant); a body from an imported STEP file
where it comes as triangles. For each: the constant or rule that sets
its segments, whether the count depends on the size, and **the largest
turn between two neighbouring segments of one edge**, measured on
bodies at radii of 0.1, 1, 10, 100 and 1000 mm, closed and cut open.
Beside it, from the other side: the smallest turn at a corner between
two flat faces that the class says must end a chain.

**Go on to Part B only if** every open curve's largest turn is below
the open threshold and every closed circle's below the closed one,
with the margins stated, **and** the full reach (all 562 rows, under
the option) changes no row's chain except toward the exact route's
own tangent run. Otherwise stop with the table: then a maker's edges
need a mark of their own, and I rule.

## Part B: the commits, on `chainend1`

A branch of its own, made from `6df5f7f8` in your worktree
(`git switch -c chainend1`). `chamferabout1` is not touched: it waits
for its trial and its read.

- **The split,** as your `opt4_kink.diff`, with the two thresholds as
  named constants beside the segment counts they depend on, and a
  sentence at each saying what it must stay above and below.
- **Tests that fail with it out.** A table generated from the lists
  that define the class (stocks, picks, sizes, Fillet and Chamfer):
  the chain a pick gives is the picked edge, or the exact route's own
  tangent run where there is one. A table generated from Part A's
  list of makers: each maker's edge stays whole, closed and cut open.
  The corner of the replay: after the first Chamfer, the second pick's
  chain ends at the corner and does not take in the 19.29 mm edge that
  nobody picked.
- **The cutter's repair (`item1_repair.diff`) is not committed here.**
  It is `loftmatch1`'s ground and waits for that branch. Keep your
  combined table as evidence that the two fit.
- **The changelog,** on `chainend1`: what a pick on an edge of a body
  from triangles now takes; that a Loft through three or more sections
  has a real corner at each inner section, so a pick on its side edge
  takes one span; still open: a corner flatter than the threshold
  between flat faces is still passed through (name the angle).

**Stop rule.** If a test of the engine that passes today fails, or a
tracked part's or a demo fixture's finish row changes what it builds,
stop with the cells before committing.

**Done means.** The split taken out, its tests red, panic lines,
restored. Runs (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
release, offline, one at a time): the engine's whole crate; the
model's whole crate (`--no-fail-fast`), because the branch changes how
a body is built; the app's `finish::` and the seven guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`)
if you touch a Rust file under `app/`, `crates/model/tests`,
`crates/engine/tests` or `tools/remote`; `tools/gate/volumes.sh`.
Exit, passed, failed, ignored, seconds.

## Also from your stage 1, ruled

- The four cells you put first (a written figure more than half a step
  from the hand figure): by N-538 a written approximate figure is
  right within one step, and all four are; the hand figure is inside
  the doubt shown. What is wrong in them is smaller and real: the
  facet correction adds a bulge to flat rails that meet under 30°,
  where the raw figure was the hand figure to six places. Queued as
  `flatbulge1`; nothing to do here.
- The Loft cut refused by `finish::fit`, and the Loft between unlike
  rectangles: both are `main`'s sections, and `loftmatch1` changes
  them. Noted for that branch's reviewer.

## Rules

As in your earlier stages. The app is not needed: do not start it
(`solid --help`, `solid` alone or an unknown flag opens a real window
on the owner's screen). `patch` in this shell fetches from the
network: `git apply` or `/usr/bin/patch`. Commit on `chainend1` only;
nothing is pushed; `git status --short` empty at the hand-back.

## Hand back

`chainend1/report2.md` in your folder and your last message the same
text: start and end from `date`; a stop first if there was one; Part
A's table with the margins; the reach under the option; the commits
with their files; the take-out; the runs; every probe not run;
`git log --oneline 6df5f7f8..HEAD`; `git status --short`.
