# sweepdoubt1 is committed and on its way to a node and a reader; the guards it owes; then `sweepfaces1`, a measurement (message to the Codex engineer), 2026-12-19 (decision N-558)

The commit round is taken as handed back: head `623ce5a8`, five
commits, both whole crates and the volume gate green on it, two
take-outs red. I redid the handle's hand volume (the section's centre
is 1.954 mm inside the path, so the bend's share is a quarter turn at
16.470: 9π × 101.533356 = 2870.788). The trial with today's `main` is
`trial/sweepdoubt1-main` = `c3f98864`; the node runs the whole suite
and every demo on it, and a reviewer of another kind reads it with
windows.

## Owed first: the guards (my gap, N-460)

My message for the commit round listed the two whole crates and the
volume gate and left out the app's guards. A round that adds or
changes a Rust file under `crates/model/tests` or
`crates/engine/tests` owes them, because they read the test sources.
Yours added `crates/engine/tests/curved_wall_volumes.rs` and
`crates/model/tests/sweep_measures/`. On `623ce5a8`:

    export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
    cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::

Exit, passed, failed, ignored, seconds. If a guard is red on something
this branch added, repair it on the branch in a commit of its own, run
the guards and the two new test files again, and put it first in the
report: the trial is then made again. If it is red on something else,
stop with the output.

## Then: `sweepfaces1`, stage 1 (nothing committed)

Your changelog says it as a person meets it: a Shell, a wall Fillet
or a wall Chamfer on a bent Sweep offers many more faces and edges to
pick than the shape has (a hollowed round bar on a 5 mm quarter bend:
25 faces and 7 edges for 5 and 4; an off-centre rectangle round a
full circle: 92 faces and 179 edges after a Fillet for 5 and 5). It
is `main`'s, and your placing moved some counts both ways.

**The question:** when does a body with a bent Sweep in it offer more
faces or edges than the shape has; where is each extra one made; what
does a person lose by it (a pick that lands on a strip, a later row
that takes a part of a wall, a Fillet that stops at a station); what
would each repair move.

**No stop on what you find** (N-543). Another kind of wrong figure
goes into `stage1_other.tsv`, first in the report, and the stage goes
on. It stops only where it cannot measure.

1. **The class, `stage1_faces.tsv`.** Paths: an arc of 30, 45, 90,
   180 and 360 degrees at radii 5 and 30; line, arc, line; two arcs
   that turn opposite ways; a spline. Sections: round, square, a
   rectangle on and off the path, a ring. Later rows: none (the Sweep
   alone); Shell with one end open and with both; a Fillet and a
   Chamfer on a wall edge, on an end's edge, on the whole chain; a
   Hole through a wall; a Cut across the bend; a Mirror; a Pattern.
   Three routes. For each: faces and edges offered, the count by
   hand, and for every extra one where it lies: at a station, at the
   join of an arc and a leg, at a mitre, along the wall, on an end.
   Straight Sweeps of the same sections as controls.
2. **What a person loses.** For each kind of extra face or edge: a
   pick on it, then a Shell, a Fillet, a Chamfer, a Sketch on it, a
   Hole on it: what is built against the hand figure, on the strip and
   on the whole wall. A later row that takes a strip where a person
   meant the wall is a wrong part: those cells first.
3. **The cause, `cause_faces.txt`.** Where the display groups
   triangles into faces and edges for a body from triangles
   (`crates/engine/src/display.rs`, `display/faces.rs`,
   `topology.rs`), what a Sweep's wall gives it at a station, and what
   a Shell's or a finish's tags change. File and lines, into the
   platform if it ends there (read-only; say where).
4. **The reach.** Every tracked part and demo fixture with a row after
   a bent Sweep: the faces and edges it offers against the count by
   hand; every stored pick on such a body: does it resolve, and to how
   much of the wall.
5. **Private options, priced** as in your earlier tables: extra faces
   → by hand; extra edges → by hand; right counts changed; stored
   picks that resolve today and would not, or would resolve to
   something else; names in saved files changed, and whether a file
   written by `main` still opens as on `main` (N-510); the engine's
   and the model's tests that count faces. Recommend one.

## Rules

As before: the sandbox is on (no window, no demo script, no process
listing). After the guards nothing is committed; a private change
lives in a copy under your folder, and `git status --short` is empty
when you hand back. `git apply` or `/usr/bin/patch`, never the bare
`patch`. One heavy run at a time, four threads. A part you keep is
named `.solid.unchecked`.

## Hand back

`report5.md` in your folder and your last message the same text:
start and end from `date`; the guards; `stage1_other.tsv` first if it
has rows; the class with counts by path, by section and by later row;
what a person loses; the cause with file and lines; the reach; the
options with a recommendation; every probe not run;
`git log --oneline 623ce5a8..HEAD`; `git status --short`.
