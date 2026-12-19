# chamfersize1 round 4: brief for a fresh engineer, 2026-12-19 (decision N-511)

You take over a branch from another engineer after three reviews that
were not clean (decision N-103: fresh eyes). You wrote none of it. The
branch repairs the size of an exact Chamfer; its last layer, a
measurement of the built bevel, now refuses bodies that are right.

- Worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/agyC`, branch
  `chamfersize1` at `baffe04f`. It is yours now; the earlier engineer is
  off the branch. First `git merge main` (measured: no conflict; `main`
  changes the same facade file, `vendor/csg_brep_model/src/ops.rs`, in
  `loft`, the branch in `blend`, `chamfer` and below). The trial the
  reviewer read, `59d142ac`, is that merge.
- Your report folder is named in the message this brief came with.

## Read first

- `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.
- The reviewer's report, whole:
  `docs/notes/2026-12-19/review-cb-chamfersize1-report2.md`, its files
  in `review-cb-chamfersize1-read2-evidence/` (the part
  `fil3_3.solid.unchecked`, `why.log`, `slots.log`).
- `docs/DECISIONS.md`, rows N-412 and N-445 (the size along each face;
  the radius rule), N-465 and N-477 (the angle samples; **law C: the
  built rails are measured**), N-497, N-501, N-509 (the rounds of the
  measure), N-511 (this round).
- The earlier engineer's reports, for what was measured and how:
  `docs/notes/2026-12-19/chamfersize1-round3-report-agy.md` and
  `chamfersize1-round3c-report-agy.md`, tables in
  `chamfersize1-round3-evidence/`.

## The branch in three layers

- **A, the radius rule** (`ops.rs`): the rolling ball's radius is
  `size * tan(a / 2)`, so that a Chamfer on an edge that is not square
  has its Size along each face. Held since round 2.
- **B, the early refusal** (`ops.rs`, `tess.rs::inspect_chamfer_edge`):
  an edge whose angle varies along it is refused before the blend.
- **C, the measure** (`tess.rs::snapshot_chamfer_faces`,
  `measure_chamfer_rails`, `matches_old_face`, `measure_one_rail`):
  after the blend, every new bevel's two rails are measured against the
  edge they left, 33 samples a span, and the Chamfer is refused if a
  rail is not at Size.

When the exact Chamfer refuses, the engine builds the part by its
triangle route and the window writes "about". **That route's bevel is
not the same part in every case**: it does not follow a tangent chain,
and on a curved face it can be off by more than the doubt it writes.
That is `main`'s and is not yours to repair (queued as `chamferabout1`),
but it is why a refusal is not safe.

## The finding (review CB, second read, "Not clean")

A cube of 20, a Fillet of 3 on the edge through (10, 0, 20), then a
Chamfer of 3 picked at (20, 10, 20). The pick is expanded to its tangent
chain: a straight of 17, the Fillet's arc, a straight of 17. `main`
builds it exact, 7794.235 mm³, which is right by hand
(8000 − 20·9·(1 − π/4) − 9·17 − π·27/6 = 7794.2345). The trial builds
the same body, measures four rails at 3, finds no rail for the third
target (on the flat side the arc's bevel rail has shrunk to a point),
refuses the whole feature, and the window shows **about 7937**: the
triangle route's part, 143 mm³ off, with the corner (20, 20, 20) still
there. The same at Size = Radius = 1 and 2.

A second shape in the same report: a straight edge split by a vertex.
The engine passes both pieces; the blend makes one bevel of them; the
measure refuses; `main` is exact at 7960 and the trial reads "about
7960". The facade's own test passes one piece and is green: **it does
not build what the app builds.**

And one in the measure's arithmetic: `merge_rail_stats` merges a
measured (2, 2, 0) with a piece whose samples could not be dropped
(three NaN) into (2, 2, 0).

## Law C (d), ruled (N-511)

**The measure refuses on what it measured, never on what it could not
measure.**

- (d1) A rail that exists is measured, and a rail that has shrunk to a
  vertex is one: the vertex's distance to the edge it left.
- (d2) Picks that the blend made one bevel of are measured as that one
  bevel.
- (d3) A target whose rail cannot be found or cannot be measured (no
  rail, a sample that cannot be dropped, a carrier the measure does not
  know) **does not refuse**. The Chamfer stands as it does on `main`.
  The measure hands its caller the count of targets it did not measure
  (for your tables and tests; nothing is shown to a person for it in
  this branch). A NaN is "not measured"; it is never merged into a
  measurement.
- N-497's refusal of an edge that does not lie between two faces with
  surfaces stands, if your table shows what the earlier take-out showed:
  the blend fails on such an edge anyway.
- A refusal that stays needs positive evidence: a measured rail off
  Size. Every case the reviewer's first read found (the cylinder cut
  along its axis, the degree-17 face) is refused that way and stays so.

Not in this branch, each queued: the triangle route's Chamfer
(`chamferabout1`); a face that bumps between the edge and the rail and
returns at the midpoint (the report's finding 2, `chamfermid1`; `main`
writes the same exact number).

## Measure first (nothing committed)

`round4_population.tsv`, generated from lists and **built through the
engine's door, as the app builds**: a `Solid` with a Chamfer as the
model makes it, through `MeshEngine`, so that the edges reach the facade
as `crates/engine/src/exact.rs` passes them (a pick expanded to its
tangent chain). Not the facade called by hand.

- Stocks: a box; a box with a Fillet on the neighbouring edge (radius
  1, 2, 3, 5); with a Chamfer on the neighbouring edge; an edge split by
  a vertex (a notch elsewhere on the face; a split face); an L (a
  concave edge); prisms of 60, 120 and 150 degrees; a cylinder's rim; a
  Hole's rim; a slot; a shaft with a flat (the edge along the axis); a
  feature under a Pattern and under a Mirror; the reviewer's own parts.
- Picks: one edge; an edge on a tangent chain; several edges in one
  feature, good ones and a bad one together.
- Size: under, at and over the neighbouring radius; under, at and over
  the width of the face beside it.
- For each cell, on `main`, on the head and with your change: exact or
  not, the volume, the hand figure, the count of unmeasured targets,
  and a verdict: `kept` (exact and right on `main`, exact and equal
  here), `caught` (wrong exact on `main`, refused here), `lost` (exact
  and right on `main`, not exact here), `wrong` (exact here and off the
  hand figure).

**Go on only if** `lost` is 0 with your change, nothing the head
catches by a measured rail is let through, and the 235 tracked parts
scan as they do on the head (the earlier engineer's scanner and its
`tracked_n501_final.tsv` are in the round 3 evidence). Otherwise stop
with the table. Do not tune a tolerance to a cell: the numbers in the
measure (1e-6 mm, 1e-5, 0.99999, 33 samples) stay as they are unless
the table shows one is the cause, and then you stop and say so.

## Then

- Commits: the facade's as commits of their own (I read every change
  under `vendor/csg_brep_model` myself before the review); nothing under
  `vendor/csg_brep`; tests; the changelog.
- **Tests through the engine's door** for the Fillet chain at Size
  under, at and over the radius and for the split edge: built volume
  against the hand figure, exact. For each facade test of a continued
  or split bevel, say whether the app can pass those edges that way.
- Take-outs with their panic lines: (d1), (d2), (d3), each alone.
- The changelog made true: it claims that every exact rail is at Size
  and that an approximate Chamfer is within its written doubt; say what
  is measured and what stands unmeasured, and list under still-open the
  triangle route's limits and the midpoint case.
- Runs on the final head (`export CARGO_BUILD_JOBS=4
  RUST_TEST_THREADS=4`, release, offline, one heavy run at a time):
  `cargo test --release --offline -p makepad-csg-brep-model --test chamfer_size`
  and `--lib chamfer_verdict_tests`; the engine's whole crate
  (`--no-fail-fast`);
  `cargo test --release --offline -p solid-model --test volumes --test named_files`;
  `tools/gate/volumes.sh` (no line of `tools/gate/volumes.txt` changes);
  the facade's whole crate last
  (`cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast`;
  it holds a test that waits idle for 900 s by design).
- A window only if you need one: hidden and private, ended with the
  remote client's `quit`; `solid` has no `--help` (a bare `solid`,
  `solid --help` or an unknown flag opens a real window on the owner's
  screen). Never `kill` or `pkill` in any form. Never a bare `patch`
  (`git apply` or `/usr/bin/patch`).

## The timebox

This is the last round on the measure. If its review finds another
right body refused, the measure's refusal comes out of the branch and
is queued by itself, and the branch goes in with layers A and B.

## Hand back

Your last message, and `report.md` in your folder if you can write one:
the population table with its counts against the go-on rule; the
commits, the facade's first; the tests; the take-outs; the runs (exit,
passed, failed, ignored, seconds); what you did not run;
`git log --oneline baffe04f..HEAD`; `git status --short` (empty). Times
from `date`.
