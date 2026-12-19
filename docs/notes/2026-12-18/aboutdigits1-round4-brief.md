# aboutdigits1, round 4: the brief to a fresh engineer, 2026-12-18 (decision N-473)

You are an engineer on Solid, a 3D CAD application in Rust on Makepad. You
are **new to this branch**: its first engineer made three rounds, and its
reviewer's third read is not clean. You are briefed from that reviewer's
report and you take over the branch. Read the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

## Where

- Your worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/trialB`,
  on the branch `aboutdigits1` at `12d24a41` (it has a release build). You
  commit there, on that branch.
- Your folder:
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/aboutdigits1-r4/`
  (tables, logs, private copies for take-outs). Your last message is the
  report: it is the only copy that is kept, so make it whole.
- Read only, in the main checkout `/Users/edwardtan/git/solid-new`:
  `docs/DECISIONS.md` (N-412, N-419, N-425, N-440, N-443, N-458, N-473);
  the reviewer's third report
  `docs/notes/2026-12-18/review-bu-aboutdigits1-third-read-report.md`
  (read it whole before anything else); the parts it names, in
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-aboutdigits1/r3/parts/`
  (copy the ones you use into your folder; change nothing there).

## What the branch is

An approximate body (one built of triangles because the exact kernel could
not build it) gets its figures written with the digits its doubt allows
and no more (law D), and the status bar names the body that Properties
measures (law H). A Shell's wall is 0.05 to 100000 mm on both routes
(N-443). Three reads found faults each time; the third found that what the
branch set out to do holds on 3,163 figures of 188 documents and on 453
more, that no saved work is lost, and four things that are yours:

## The four items of this round, and nothing else

1. **The name in the bar when the click comes before the failure** (the
   report's finding 2; law H (c), for the third time). `Between.solid`,
   ordinary route: click Chamfer 1 while its row is still plain; wait for
   both failed marks, the last failure, 5760 in Properties and the end of
   the exact check; do not click again. The bar stays "Selected Chamfer 1.
   Chamfer 1 and Fillet 1 failed. Showing Hole 1" while Properties
   measures Loft 1 (5760; Hole 1 is 5458.407). 12 of 12 replays
   (`Between`, `TwoBetween`; 483, 760, 1320 points). The reviewer's cause:
   `app/src/selection.rs` (about line 210) records the failed selection
   only if the failure is already known at the click, and
   `app/src/health.rs::selected_stock` needs that record. **Ruled:** the
   record is made where the failure arrives, at one place, so that a click
   before and a click after give the same bar. The test starts without the
   history and lets it arrive after the selection; it fails with the
   repair out.
2. **A Shell that does not keep its stock's outside is refused** (finding
   1; law S1, new). `box_2K5000000T0.057.solid` (a Box of 100000000 x
   120000000 x 60000000 mm, wall 0.057, both Y ends open) writes "about
   99999999.886 x 120000000.114 x 59999999.886 mm": the outside has moved
   by twice the wall on each axis. `main` builds the same wrong material
   and writes the stock's sizes. **Ruled:** a Shell hollows; it never moves
   the outside. On the triangle route a Shell is refused, in plain words,
   when (i) any of its points lies outside its stock's bounds, or (ii) on
   one of the six sides it does not reach the stock's bound, unless the
   stock reaches that bound only by an opened face that is not flat. The
   stock is shown and the saved feature stays, as for the other refusals.
   **Measure first:** a table (`round4_outside.tsv`) of this check, not yet
   wired in, over the three documents of finding 1, the engineer's 188
   documents and the reviewer's 48 boundary documents on both routes, and
   every tracked part with a Shell: the six differences of bounds, the
   kinds of the faces at each bound, and whether the check would refuse.
   **Go on only if** it refuses the three and no document whose figures
   are right today; otherwise stop with the table.
3. **A cavity is one the doubt can see** (finding 3, the part of it that is
   one line). `crates/engine/src/shell.rs::check_volume` takes
   `material < volume(source)` for a cavity: `flat_3K4000T0.49.solid`
   holds 368639999999999.94 against a stock of 368640000000000 and is
   shown as a Shell with no inner wall at all. **Ruled:** the stock's
   volume less the Shell's must be more than the doubt law D already
   gives those two volumes; no new number. The sentence must not tell the
   person to reduce the thickness when that is not known to help. Table
   first (`round4_cavity.tsv`: the same documents as item 2, the
   difference, the doubt, refused or not); the same go-on rule.
4. **A right Shell that the branch refuses and `main` builds** (the
   report's "fourth refusal"). `flat_3K500100T0.05.solid`: by hand
   15606240563988 mm3 and 624249626360279.99 mm2; `main` is within its
   step; the branch says "The shell walls do not close" because
   `shell/closure.rs` meets a collapsed triangle that the display drops.
   **Ruled:** closure is asked of the triangles the display keeps. The
   reviewer's private weld probes (a missing triangle, a gapped T, a
   reversed face, a fin, an open third sheet) still fail after it: show
   that.

And the changelog entry made true: its sentence that the bar names the
measured body with several failures; and, under what is still open on
`main` too, the two things this round does not repair (below), with the
reviewer's figures.

**Not yours, and not to be touched:** the report's finding 4 and the rest
of finding 3: Shells of a three-section Loft whose area is wrong by 3 per
cent (`flat_3K37T0.5`: 3516006.3 mm2 where 3418059 is right) or whose
volume is out by 1.8 to 8.6 steps. `main` has them. They are a piece of
their own (`shellmesh1`, N-473): the cause is found first. No new wall
threshold, no new ratio: three were tried on this branch and each failed
within the hour (N-440, N-441, N-443).

## Stop rule

If an item needs a change outside the place named for it, a new number,
or more than its table shows, stop and hand back with the table. If the
tree does not match this brief, stop and say so.

## Done means

Each repair's test fails on content with the repair taken out (shown by a
run in a private copy with its own target). The tests are tables of real
documents asserting on what was built (a written figure against a hand
figure, a refusal's sentence, the bar's text).

## Runs on the final head

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; release; offline; one
heavy run at a time; no deadline on any run.
`cargo test --release --offline -p solid-engine --no-fail-fast`;
`cargo test --release --offline -p solid -- mass_properties:: measurement:: finish:: features:: patterns:: refresh:: health:: parts:: fields:: selection:: bar_answers::`
(about two and a half hours here); the guards
`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`;
`tools/gate/volumes.sh`; `tools/gate/demos.sh demos/v0.21.sh demos/v0.4.sh demos/v0.16.sh demos/v0.23.sh demos/v0.26.sh demos/v0.28.sh`
(the demos with a Shell: v0.21's narrow neck is a Shell the exact kernel
cannot build and must still read "about 4104 mm3").
The app's whole crate and every demo on the head merged with `main` are
the architect's, on another machine.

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
- Nothing under `vendor/` changes. Local only: nothing is pushed. Never
  rewrite history; never a bare `git stash`.

## Hand back

Your last message is the report (a `report.md` in your folder as well if
your tools let you write it): for each
of the four items its table before and after, the commit, the test and its
take-out's panic line; the runs (exit, passed, failed, ignored, seconds);
the windows started and that each ended with `quit`; what you did not run;
`git log --oneline 12d24a41..HEAD`; `git status --short` (empty). Times
from `date`.
