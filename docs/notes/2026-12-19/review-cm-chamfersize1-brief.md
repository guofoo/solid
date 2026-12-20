# Review CM of chamfersize1 (round 4 with its owed tests, `4b718598`), on its trial with today's `main` (`8b93921e`): the brief, 2026-12-19 (decision N-547)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You
wrote none of this code and start without its author's context. The
engineer was of another kind, and so were the reviewers of the three
reads before yours: you are fresh on purpose. Read the common rules
first: `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

Your folder is named in the lines above this brief (make it). Your last
message is the report and its only copy.

## What the branch is

`chamfersize1`: an exact Chamfer's Size is the distance along each
face beside the edge, at any angle (law C). On `main` it is a rolling
ball's radius, which is Size only at a right angle. The branch (a)
gives each edge the ball `Size · tan(a/2)`; (b) refuses early where
the angle varies along the edge; (d) measures the rails of the bevel
it built and refuses **only on what it measured** (a gap over 1e-6
across a curved face, or a distance off Size by more than 1e-6), never
on what it could not measure (N-511). A refused exact Chamfer is built
by the triangle route and shown as approximate.

It touches the facade (`vendor/csg_brep_model`: `ops.rs`, `tess.rs`,
`engine.rs`, `ops/shell_round.rs`, a test), the engine (`exact.rs`,
`display.rs`, `lib.rs`, a test), one test of the model
(`crates/model/tests/loft_grids.rs`) and the changelog. The kernel
(`vendor/csg_brep`) and the table of volumes (`tools/gate/volumes.txt`)
are untouched.

**You read the trial:**

    trial/chamfersize1-main3 = 8b93921e
      parents: main 06bb9c83, chamfersize1 4b718598

No conflict, and `main` has gained only notes since the branch took it
in. Take the trial into a private copy
(`git -C /Users/edwardtan/git/solid-new archive 8b93921e | tar -x -C <folder>`)
and `main` the same way (`git archive 06bb9c83`). The engineer's
worktree (`.worktrees/new/agyC`) is read-only to you.

## Read first

In `/Users/edwardtan/git/solid-new` (never edited):

- `docs/DECISIONS.md`, rows **N-412, N-445, N-477, N-511, N-522,
  N-529, N-530, N-547.**
- The reads before yours: in `docs/notes/2026-12-18/`,
  `review-by-chamfersize1-report.md` and
  `review-cb-chamfersize1-round2-report.md`; in
  `docs/notes/2026-12-19/`, `review-cb-chamfersize1-report2.md` with
  `review-cb-chamfersize1-read2-evidence/`.
- Round 4, in `docs/notes/2026-12-19/`: `chamfersize1-round4-brief.md`,
  `chamfersize1-round4-report-agy.md` (`chamfersize1-round4-evidence/`),
  and the owed tests: `chamfersize1-round4-owed-report-agy.md`
  (`chamfersize1-round4-owed-evidence/owed_rows.tsv`).

## What I have read myself, and two things I ask you to try

A facade change is read by the architect (N-085). I read round 4's
commits (N-530) and the last one, `a12bfc85` (N-547): inspection
before the blend and measurement after it now run on clones of the
body, so the body that is built is `main`'s blend of an untouched body
with the per-edge radii; nothing else. Two notes from N-530, neither
repaired, both yours to try:

1. `is_fully_measured` does not count a figure that is not finite as
   unmeasured in the verdict itself. Find whether a NaN or an infinite
   rail figure can reach `evaluate_chamfer_rail_stats`
   (`vendor/csg_brep_model/src/ops.rs`), and what the Chamfer then is.
2. The count of unmeasured targets is 0 over a Shell's whole-round
   path (`ops/shell_round.rs`): is that a measure made, or none?

**The engineer did not run its round 4 table again after `a12bfc85`**
(122 cells, 235 tracked parts). The clones carry the faces' ids from
one body to another: if they did not, targets would silently go
unmeasured and the Chamfer would stand as on `main`. So:

## What I ask of this read

1. **The count of measured targets, before and after the clones.**
   Over the engineer's 122 cells and over cells of your own: the number
   of targets measured, unmeasured and refused on `9c3f1dfd` (round 4,
   `git archive`) and on the trial. They are equal, or it is a finding.
2. **The second read's findings by its steps,** in hidden windows of
   the trial and of `main`: a Chamfer of 3 after a Fillet of 3 on a
   cube is exact at 7794.235 (8000 − 20·9·(1 − π/4) − 9·17 − π·27/6);
   a straight edge split by a vertex is exact at 7960. And the first
   reads': the flat cut along a cylinder at Size 2, the degree-17 face
   and the returning trim are refused, each on a measured rail or the
   curved-face reason, and what a person then sees says approximate.
3. **The measure by your own hand,** on at least twenty cells of your
   own: wedges from 30 to 150 degrees, both rims of a cone and of a
   tapered Loft, a Chamfer after a Fillet and after a Chamfer, on a
   Shell's rim, on a Hole's rim, on a mirrored copy, three edges
   meeting at a corner, a closed loop, a tangent chain. For each: the
   two distances along the faces measured by you from the built body
   against Size, and the volume against a hand figure whose arithmetic
   you state.
4. **Each repair put back, alone, and restored:** refusing on a target
   that could not be measured (the 16 right cells go approximate
   again); the per-edge radius out (the Loft's rims go back to
   17115.181897 and 17068.435913, or are refused); the clones out
   (`chamferend`'s `finishes_up_to_a_wall` red on 22 rows). Panic lines.
5. **One step to the side.**
   - *Tracked parts:* every tracked part with a Chamfer, on `main` and
     on the trial: exact or approximate, and the volume. They differ
     only where an edge is not at a right angle; list those with a hand
     figure.
   - *Cost:* the CPU a Chamfer takes on `main` and on the trial on a
     body with many faces (CPU time or counts, never elapsed time).
   - *Wrong both ways:* look for a right body refused (it becomes
     approximate, which is another part) and for a body off Size
     passed as exact. Either is the finding this branch has had three
     times.
6. **The changelog against the build,** the sentence about saved parts
   among them.
7. **Runs you owe** (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
   release, offline, one cargo run at a time, in your private copy):
   the engine's whole crate and the model's whole crate
   (`--no-fail-fast`; the model's takes about an hour and a half:
   start it early in the background and work beside it);
   `cargo test --release --offline -p makepad-csg-brep-model --test chamfer_size`;
   the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   `tools/gate/volumes.sh`;
   `tools/gate/demos.sh demos/v0.4.sh demos/v0.6.sh demos/v0.9.sh demos/v0.14.sh demos/v0.16.sh demos/v0.21.sh demos/v0.26.sh demos/v0.28.sh demos/v0.34.sh`
   (the scripts that make a Chamfer).
   **Not yours:** the facade's whole crate, the kernel's tests, the
   app's whole crate and all demos run on another machine on this same
   commit.

## Decided, not a finding by itself

A saved part with an exact Chamfer on an edge that is not at a right
angle (the rim of a tapered Loft or of a Cone) is built to the new
size when it is opened, and the app says nothing; the changelog does
(N-445, N-467, N-474; the owner has been asked). The two Loft rims of
`loft_grids.rs` now expect 17108.249129 and 17086.942806; I redid the
first by hand (17132.151938 − 23.902808).

## Rules

The worktree is read-only to you: changed sources live in private copies
under your folder, and you commit nothing. The app is started only
hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private
`SOLID_DATA_DIR` and `SOLID_LOCK_DIR`) and ended with the remote
client's `quit`; never `kill` or `pkill` in any form, signal 0 included.
The `solid` binary has no `--help`: `solid --help`, `solid` alone or an
unknown flag opens a real window on the owner's screen. Never Open,
Import STEP, Save As, Export STL or Export STEP on a window, and never
Save a document without a path. No wait on a file or a process without
a bound and an end you can reach. A part you keep is named
`.solid.unchecked` unless you opened it on `main`. `patch` in this
shell is an alias that fetches from the network: use `git apply` or
`/usr/bin/patch`. Nothing under `vendor/` is changed outside a private
copy.

If a probe cannot be made without changing the worktree, or a build of
`main` or of the trial does not start, stop and say what you had.

## The report

Your last message (and `report.md` in your folder, the same text).
First line `Clean` or `Not clean — …`. A review is clean when it
confirms no loss of work and no wrong part or number (N-101). **Here a
finding is an exact Chamfer that is not at Size along both faces; a
right body refused and shown as another part; a target that the clones
left unmeasured; a tracked part changed that the law does not change.**
Then: the counts of point 1; the replay; your cells with their hand
figures; the take-outs with their panic lines; the two notes; the
tracked parts; the cost; the changelog; "`main` has it too", apart;
the runs with exit, passed, failed, ignored and seconds; times from
`date`; every probe you did not run.

**The timebox (N-511):** round 4 was the last on the measure. If you
find another right body refused, say so plainly: the measure's refusal
then comes out of the branch and is queued by itself, and the radius
rule and the early refusal go in without it.
