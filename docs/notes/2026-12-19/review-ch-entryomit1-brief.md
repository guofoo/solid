# Review CH of entryomit1 (`bde1a4fd`), on its trial with today's `main` (`fdf81b91`): the brief, 2026-12-19 (decision N-515)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You
wrote none of this code and start without its author's context. The
author was an engineer of another kind. Read the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

Your folder:
`/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ch/`
(make it). Your last message is the report and its only copy.

## What the branch is

`entryomit1`, head `bde1a4fd`, eight commits on `main` as it was at
`9b8bf8aa`, in the worktree
`/Users/edwardtan/git/solid-new/.worktrees/new/trialD` (read-only to
you). It changes the model (`crates/model/src/document/projection.rs`,
`history.rs`, a test `crates/model/tests/projection_history.rs`), the
app (`app/src/combine.rs`, `app/src/replies.rs`, tests under
`app/src/editor_entry/tests/`) and the changelog. Nothing in the engine,
the viewport or `vendor/`.

**You read the trial, not the branch's head:**

    trial/entryomit1-main = fdf81b91
      parents: main b270558d, entryomit1 bde1a4fd

`main` has gained five merges since the branch began. Git merged three
files that both sides changed, without a conflict: `app/src/replies.rs`
(the branch's two repairs are there), `app/src/combine.rs` and
`app/src/editor_entry/tests.rs`. The changelog conflicted; I kept both
sides and set the branch's entry as an entry of its own. Take the trial
into a private copy
(`git -C /Users/edwardtan/git/solid-new archive fdf81b91 | tar -x -C <folder>`),
and `main` for comparison the same way (`git archive b270558d`). Nothing
is built in the shared checkout or in the worktree.

**The fault on `main` (decision N-459).** A Box; in another part a
sketch that follows the Box's front edge, with a rectangle tied to it
and an Extrude of that; then a Fillet of radius 200 on the Box, which
fails. The Fillet's own part leaves it out and shows the Box. The other
part's sketch says "Box 1 edge (front / right) is gone. Click the lost
curve, then press Delete to remove it", and the Extrude on it fails.
Nothing is gone; the advice, if followed, destroys the link.

**Law V** (N-459, N-485, N-496):

- (a) Which stock a followed edge is read from is found in one place
  (`Document::projection_stock`), used by the projection, the history's
  walk, `failed_support`, and the app's `evaluated_inputs`.
- (b) A feature that fails on that stock and passes its stock on is left
  out there as in its own part.
- (c) One that cannot pass its stock on makes the sketch wait for it, in
  the waiting sentence.
- (d) "is gone" is said only when the stock was built and the edge is
  not on it.
- (e) The opening of Edit Sketch is not made to distrust the history:
  the count of jobs at an opening does not change.
- (f) What a person reads follows the history: on a row the history
  covers and built, an answer asked before the left-out set was known
  does not say the row failed, in whatever form it comes; at rest the
  row reads the same in every order of the answers.
- (g) An answer asked with a left-out set that is no longer the
  history's is asked again: a sketch that no feature uses and that
  follows a part's edge is refreshed once when that part's history
  arrives with a left-out set, as a sketch on a plane or a face already
  is.

## What to read

- `docs/DECISIONS.md` in the main checkout, rows N-459, N-485, N-496,
  N-515.
- In `docs/notes/`: `2026-12-18/entryomit1-stage1-report-agy.md`;
  `2026-12-19/entryomit1-stage2-report-agy.md` (the model);
  `2026-12-19/entryomit1-round2-stop-report-agy.md` and
  `entryomit1-round2-ruling-message.md` (why (g) exists);
  `2026-12-19/entryomit1-round2-report-agy.md` with
  `entryomit1-round2-evidence/` (what was built last, its tables and
  three take-outs).
- The engineer's folder, for its probes and logs:
  `/private/tmp/claude-501/s/283008210176/scratchpad/agy/entryomit1/`.

## What I ask for

1. **The replay.** The walk-up document by your own steps, on `main`
   and on the trial: in the model against hand figures (the Extrude on
   the followed edge at Box widths 40 and 60), and in hidden windows,
   with the sketch used by a feature and with it free, ten openings
   each, reading the tree's row, the bar and Properties at rest without
   pressing Edit Sketch, then after pressing it.
2. **Each repair put back, alone, in a private copy, and restored:**
   the one helper in each of its readers (projection, history,
   `failed_support`); (f) in `replies.rs`; `evaluated_support_ids` in
   `combine.rs`; (g) in `restored_support`. Each must turn a test red on
   content; say which test and its panic line.
3. **One step to the side.**
   - *Orders.* The engineer's 23 ordered cells come from a list of
     delivery orders. Take the kinds of answer from the code
     (`replies.rs`) yourself and see whether an order is missing. Run
     unordered deliveries on documents of your own: a sketch that
     follows edges of two parts, one with a failure and one without; a
     chain of three parts; two failed features on one stock.
   - *Routes.* The 19 routes by which a feature's result reaches a
     followed edge are "as the model's code lists them". Check the list
     against the code; try a route the table lacks.
   - *(c) and (d).* Other features that cannot pass their stock on than
     the disjoint Intersect. And an edge that really is gone (a feature
     that builds and removes it): "is gone" still said, with advice that
     is right.
   - *(g) does not loop.* A refresh asks again; the answer comes back
     with the same left-out set. Count the jobs: once per history
     answer with a left-out set and not again when its own answers
     return, with two failed features, with the failure repaired and
     made again, across Undo and Redo, and while Edit Sketch is open.
     Recount the 42 counts of jobs at an opening on `main` and on the
     trial (law (e)).
   - *No loss of work.* For the same steps, where `main` was right, the
     trial saves the same bytes. A document `main` saved while it showed
     the false failure opens right on the trial. Release Reference and
     Delete on a curve that truly lost its edge still work.
   - *The tracked parts.* The engineer's two scans of every tracked
     part's rows differed in eleven files, which it puts down to builds
     that ran out of their allowance under load. Scan them yourself on
     `main` and on the trial, waiting for the display worker's final
     answer, and say whether any row differs.
   - *Where today's `main` meets the branch.* Read the three files git
     merged, both sides' hunks. Whether the branch's changelog entry is
     true of the trial.
4. **Runs on the trial** (`export CARGO_BUILD_JOBS=4
   RUST_TEST_THREADS=4`; release, offline; one heavy run at a time):
   `cargo test --release --offline -p solid-model --test projection_history`;
   `cargo test --release --offline -p solid -- editor_entry::tests::law_v:: editor_entry::tests::jobs::`;
   the seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   the demos you judge the branch can reach. **Not yours:** the app's
   and the model's whole crates, the volumes and all demos run on
   another machine on this same commit (`editor_entry:: refresh::
   combine:: history::` alone took the engineer four hours here).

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
a bound and an end you can reach. `patch` in this shell is an alias that
fetches from the network: use `git apply` or `/usr/bin/patch`. A part
you keep is named `.solid.unchecked` unless you opened it on `main`.

If a probe cannot be made without changing the worktree, or a build of
`main` or of the trial does not start, stop and say what you had.

## The report

Your last message (and `report.md` in your folder, the same text).
First line `Clean` or `Not clean — …`: clean confirms no loss of work
and no wrong part or number, **and here no sentence shown that is not
true**, that `main` does not have. Then: the replay; the take-outs with
their panic lines; the orders and routes you added, with counts; the
job counts; the scan; the three merged files; "main has it too", apart;
the runs with exit, passed, failed, ignored and seconds from `date`;
the windows you started and how each ended; every probe you did not
run; `git status --short` of the worktree.
