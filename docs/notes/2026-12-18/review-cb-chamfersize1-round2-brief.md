# Review CB of chamfersize1 after its round 2 (`1540feb7`): the brief, 2026-12-18 (decision N-470)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You
wrote none of this code and start without its author's context. The author
was an engineer of another kind; the first reviewer (review BY) was a third
session, and you are not it. Read the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

## Where

- The branch: `chamfersize1` at `1540feb7`. Round 1 (`6b11972e`, `f097d509`,
  `82b5e884`, `e890483b`) was read by review BY: not clean, on its finding
  F1. Round 2 is three commits on `e890483b`: `1e668d98` (the facade:
  `vendor/csg_brep_model/src/tess.rs`, `ops.rs`), `363f4209` (tests:
  `vendor/csg_brep_model/tests/chamfer_size.rs`, a unit module in `ops.rs`,
  `crates/engine/tests/chamfer_size.rs`), `1540feb7` (`CHANGELOG.md`).
  Nothing under `vendor/csg_brep` changes.
- The worktree for the read:
  `/Users/edwardtan/git/solid-new/.worktrees/new/agyC` (the author is idle;
  it has a release build). You change no source there: a probe is a file in
  your folder, or a test put in and taken out again; `git status --short`
  is empty when you finish; you commit nothing.
- Your folder: the one named in the prompt that gave you this brief. A
  private copy of the branch or of `main` for a take-out goes there (say
  its commit).
- The main checkout `/Users/edwardtan/git/solid-new` is read only for you.
  There: `docs/DECISIONS.md` (N-445, N-465, N-470); review BY's report
  `docs/notes/2026-12-18/review-by-chamfersize1-report.md`; the round 2
  message `chamfersize1-round2-message.md`; the hand-back
  `chamfersize1-round2-report-agy.md` with its table in
  `chamfersize1-round2-evidence/round2_table.tsv`. Review BY's probes, to
  read and not to trust:
  `/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamfersize1/review-by/`.

## What the branch does

An exact Chamfer blends with a ball. Round 1 made the ball's radius
`Size * tan(a/2)` so that the bevel is Size along each face at any constant
angle `a`, and refused an edge whose angle changes along it (the engine
then builds approximately and says why). It looked at 17 even samples.
Review BY built an edge whose angle changes between two samples (a Sweep
with a narrow bump): built exact, the nearest rail at 1.7498 mm for Size 2,
254.900 mm3 removed where 256.000 is right.

Round 2 (law N-465): (a) where both faces are simple (flat, also flat by
test; cylinder or cone; sphere; torus) the 17 samples stay; (b) otherwise
the samples follow the kernel's piece breaks: the knots of the edge's
curve, of the two trim curves, and of the two surfaces where the trims
cross them, each span getting its two ends and at least 8 samples inside;
(c) where the kernel cannot say the pieces, the edge is refused in the same
sentence. The tolerance (0.001 degree), the right-angle line (1e-12) and the
scaling are unchanged.

## The test of this read

The owner's: **a review is clean when it confirms no loss of work and no
wrong part or number.** Your first line is "Clean" or "Not clean — " and
why. Whatever else you find is listed with its reach and its side (an
approximate body with a true doubt where an exact one was possible is the
safe side; an exact body with a rail that is not at Size is not).

## What to do

1. **Replay F1 by your own build.** The six rows of BY's bump table and at
   least six of your own (other peaks, widths, places, a bump on one face
   only, two bumps): for each, the angle sampled densely by you (4,097 or
   more), what the branch does, and where it builds exact both rails
   measured on the built body and the volume removed against your hand
   figure.
2. **Put each part back out** (your own edits, in a private copy): law (b)
   out; the refusal of law (c) turned into "go on"; `mixed` dropped. The
   tests fail on content. Law (c) has no row in the engineer's table and no
   take-out of its own: say what holds it.
3. **One step to the side: the architect's probes from reading `1e668d98`.**
   - (a) A surface's knot lines are found only where the trim's u or v at
     the two ends of a quarter of a span stand on either side of the knot
     (`collect_surface_knot_crossings`, `SUB = 4`). An edge whose trim
     crosses a knot line and comes back inside a quarter of a span, or runs
     along one: is a bump there seen?
   - (b) Inside one span there are 8 samples (15 when the whole edge is one
     span). What is the narrowest change of angle a single span can carry
     (a high degree, weights, an imported surface of one span), is it over
     0.001 degree unseen, and what is the rail's error then?
   - (c) `EdgeAngle::Unclassified` (a normal of no length at a sample, an
     edge without two faces, a trim that is missing) hands the edge to the
     kernel with the radius Size, unscaled. An edge that ends at a cone's
     apex or at a sphere's pole, at an angle that is not a right angle (a
     cone cut by a plane through its apex and not through its axis): what
     is built, and are its rails at Size?
   - (d) Two simple faces keep 17 samples. The worst edge between two
     simple faces you can construct (a torus and a plane near tangency, two
     cones): is a change of angle ever unseen?
   - (e) The face kinds law (b) takes knots from: a surface of revolution
     and of extrusion over a spline profile with a bump between two of its
     knots, an offset surface (it falls to its base), a STEP surface over a
     simple base. For each you can build: are the breaks the real ones, and
     is a hidden bump refused?
   - (f) The code has no cap on the samples. A face with very many knots:
     the CPU of one Chamfer attempt (CPU or counts, not the clock).
   - (g) What was exact and is now approximate: the engineer's scan of the
     tracked parts is byte for byte as before. Confirm on the volumes and
     by one Chamfer on a free-form side (a Sweep, a Loft) in a hidden
     private window on `main` and on the branch: the body, what Properties
     writes, and the sentence that says why.
   - (h) The STEP test's hand figure, 51274.517835 mm3: by your own
     integration.
4. **The changelog entry** (`CHANGELOG.md`, under v0.34.6): each sentence
   true on the build, the two things round 1 left unsaid included (a saved
   part with an exact Chamfer on an edge that is not a right angle opens
   with a new shape and no word in the window; Save writes the same bytes,
   so an older build still opens the old shape).
5. **Runs** (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; offline;
   release; no deadline on any run):
   `cargo test --release --offline -p makepad-csg-brep-model --test chamfer_size`;
   `cargo test --release --offline -p makepad-csg-brep-model --lib chamfer_verdict_tests`
   (by package, never `--manifest-path`; the crate's whole run holds a test
   that waits idle for 900 s by design and is the engineer's: 55 passed, 10
   ignored); `cargo test --release --offline -p solid-engine --no-fail-fast`;
   the guards
   `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources::`.
   The app's whole crate, the volumes and the demos on the head merged
   with `main` are the architect's, on another machine.

## Rules of the road

- Hidden private windows only: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file
  path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`; each ended with the
  remote client's `quit`, never `kill` or `pkill`. **The `solid` binary has
  no `--help`: `solid --help`, a bare `solid` or an unknown flag opens a
  real window on the owner's screen.** Never press Open, Import STEP, Save
  As or an Export, and never Save a document that has no path.
- No short bare words as commands (the shell has about 550 aliases): `git
  apply` or `/usr/bin/patch` (never a bare `patch`), `/bin/cp`, `/bin/mv`,
  `/bin/rm`, `/bin/mkdir`; `command cargo`.
- A run of more than a minute is one you can stop. No wait on the clock.
- Nothing under `vendor/` is changed by you. Local only: nothing is pushed.

## Hand back

Write `report.md` in your folder, and make your last message the same
text. The first line; the findings, each with its body, its steps, the
figure by hand and the figure that came; what held; the take-outs with
their panic lines; the probes (a) to (h) one by one; the runs (exit,
passed, failed, ignored, seconds); the windows started and that each ended
with `quit`; **every probe you did not run**; `git status --short`
(empty). Times from `date`.
