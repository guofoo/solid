# Review CC of loftmatch1 stage 2 (`6ac97f5b`): the brief, 2026-12-18 (decision N-474)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You
wrote none of this code and start without its author's context. The author
was an engineer of another kind. Read the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

## Where

- The branch: `loftmatch1` at `6ac97f5b`, three commits on `main`'s
  `4ff31a9e`: `c6f68db1` (`crates/engine/src/sections.rs`, the only source
  changed), `7c43d91b` (a unit test there and
  `crates/engine/tests/loft_joining.rs`), `6ac97f5b` (`CHANGELOG.md`).
- The worktree for the read:
  `/Users/edwardtan/git/solid-new/.worktrees/new/agyB` (the author is idle;
  it has a release build). You change no source there: a probe is a file
  in your folder or a test put in and taken out again; `git status --short`
  is empty when you finish; you commit nothing.
- Your folder:
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-loftmatch1/`.
  A private copy of the branch or of `main` for a take-out goes there (say
  its commit).
- The main checkout `/Users/edwardtan/git/solid-new` is read only for you.
  There: `docs/DECISIONS.md` (N-465's F2, N-467, N-471, N-474); the
  measurement `docs/notes/2026-12-18/loftmatch1-stage1-report-opus.md`; the
  stage 2 brief `loftmatch1-stage2-brief.md`; the hand-back
  `loftmatch1-stage2-report-opus.md`. The author's tables and logs:
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/loftmatch1/`.

## What the branch does

A Loft that the exact kernel does not build is built of triangles
(`sections.rs`). On `main` the two outlines are joined by fractions of
their perimeters from a start point, so a square lofted to the same square
turned by a few degrees joins corners to points on the other's sides: a
solid that is not the Loft a person means (up to 13 per cent too much at
45 degrees), and where an exact body exists the triangles are a different
solid (40x20 to 20x20: 14861.111 from triangles, 15000 exact). Law N-467,
"one Loft, one solid": two neighbouring sections that are closed chains of
straight lines with the same number of corners are joined corner to
corner, corner i to corner i+k counter-clockwise, k the shift of least
turn (the least sum of squared distances between joined corners with the
centroids brought together); a tie goes counter-clockwise; joined sides
are sampled side to side; three or more sections pair by pair; a pair with
an arc or with different corner counts keeps `main`'s rule. `digits.rs`,
`display.rs`, the exact recipe and `vendor/` are untouched.

## The test of this read

The owner's: **a review is clean when it confirms no loss of work and no
wrong part or number.** Your first line is "Clean" or "Not clean — " and
why. Say of each finding whether `main` has it too: a fault of `main`'s
that the branch leaves as it was is listed apart from what the branch
makes worse or new.

## What to do

1. **The solid by your own arithmetic.** Turned squares and rectangles
   (centred and off centre; 1e-9, 1e-5, 1, 10, 30, 44, 45, 46, 60, 89
   degrees), rectangles of different proportions, three and four sections:
   the corner-to-corner ruled solid's volume by hand, the figure `main`
   writes, the figure the branch writes, and whether each written figure
   holds its own step. One turned Loft in a hidden private window on both
   builds: the picture and Properties.
2. **Put each part back out** (your own edits, a private copy): `main`'s
   joining; the tie reversed; the cuts of twisted cells removed. The tests
   fail on content.
3. **One step to the side: the architect's probes.**
   - (a) Review CA's row (N-471): a Loft from 32 x 16 to 60 x 30 over 80
     with the upper rectangle turned by 0.00001 degree. The ruled solid is
     87253.333333; `main` writes "about 87253.317". What does the branch
     write, here and at 1e-9, 1e-7 and 1e-3 degree?
   - (b) The author's own new row: Rect 100 x 4 to 2 x 2, from triangles,
     is written "about 3386.9" where 3386.667 is right (the triangles are
     now exact and the doubt's arithmetic adds 0.258). Where can a person
     see that figure: only until the exact body arrives, or as a last
     answer (a later feature that is approximate, a part opened while the
     exact build is refused)? What did `main` write in the same place? A
     last answer that is out of its step and was within it on `main` is a
     finding of the branch's.
   - (c) **Saved work on a Loft's sides.** Files saved by `main` with a
     later row that stands on an approximate Loft (a Fillet and a Chamfer
     of a side edge, a sketch on a side and its Extrude, a Hole in a side,
     a Shell that opens an end, an Extrude Up to a side, a Plane on a
     side; a Loft between turned squares and between rectangles of
     different proportions), opened on the branch: does every row still
     stand, on the same side, and to what figure? A row that says its
     pick "is gone" is a loss of work.
   - (d) A saved part opens with another shape and no word in the window
     (the changelog says so). Confirm what the window shows, that the
     bytes are unchanged until Save, and that Save writes the same bytes.
   - (e) `corners` takes a point for a corner when the sine of its turn is
     over 1e-9. A rectangle with a fifth point on one side, moved off the
     side by 1e-12, 1e-8 and 1e-4 mm: where the count becomes five against
     four the old rule comes back. The figures on both sides of that step,
     and whether each written figure holds.
   - (f) **The preview and the exact body are one solid.** Where the exact
     recipe builds (two rectangles with parallel sides), it pairs corners
     by its own rule (`crates/engine/src/exact/recipe/loft.rs`, `aligned`).
     Scan rectangles W x H to W' x H' across the proportions where the
     least turn changes its shift (and off centre): is there a pair where
     the triangles and the exact body differ? The author's grid ran every
     fifth cell (1,700 of 8,550); run the rest or say what you ran.
   - (g) The tie: squares at 45 degrees and within 1e-7 degree of it on
     either side, a regular hexagon at 30 degrees, a rectangle against
     itself turned by 90 and 180 degrees. One solid on each side of the
     band, and the same solid from the preview and from a reopened file.
   - (h) Outlines drawn clockwise, a section on a plane that faces the
     other way, a middle section with an arc (one pair by the old rule,
     the next by the new), sections of five and six corners.
   - (i) A steep twist: a square turned 44 degrees over a height of 1 mm
     and of 0.1 mm. The bands are raised "to that need, at most 64": is the
     surface within the sketch chord, how many triangles, and the CPU of
     the build (CPU or counts, not the clock).
   - (j) A turned Loft under a Union, a Cut, a Pattern, a Mirror and a
     Shell: it builds, and each figure holds its step or says "about" with
     a doubt that holds.
4. **The changelog entry**: each sentence true on the build.
5. **Runs** (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; offline;
   release; no deadline on any run):
   `cargo test --release --offline -p solid-engine --no-fail-fast`;
   `cargo test --release --offline -p solid-model --test loft_grids --test loftnames --test loftsides --test loftcopies --test sweep_loft_draft`;
   `cargo test --release --offline -p solid-model -- every_tracked_part_round_trips every_part_builds_to_the_recorded_table_of_volumes`;
   the guards, all seven (the author ran four):
   `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`.
   The model's and the app's whole crates, the volumes and the demos on
   the head merged with `main` are the architect's, on another machine.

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
text. The first line; the findings, each with its document, its steps, the
figure by hand and the figure that came, and whether `main` has it; what
held; the take-outs with their panic lines; the probes (a) to (j) one by
one; the runs (exit, passed, failed, ignored, seconds); the windows
started and that each ended with `quit`; **every probe you did not run**;
`git status --short` (empty). Times from `date`.
