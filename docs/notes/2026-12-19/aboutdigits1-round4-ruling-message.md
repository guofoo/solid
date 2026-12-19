# aboutdigits1 round 4, the ruling on its two stops: the message to its engineer, 2026-12-19 (decision N-495)

Your hand-back is read whole and taken as it stands
(`/Users/edwardtan/git/solid-new/docs/notes/2026-12-19/aboutdigits1-round4-report-opus.md`).
Items 1 and 4 are done. You were right to stop on items 2 and 3: the
tables are what the go-on rules were for. This is the ruling on them and
the rest of the round. Worktree and folder as before
(`/Users/edwardtan/git/solid-new/.worktrees/new/trialB`, branch
`aboutdigits1` at `568c0184`;
`/private/tmp/claude-501/s/283008210176/scratchpad/opus/aboutdigits1-r4/`).

## The ruling (N-495)

**Laws S1 and D (f) are withdrawn as checks. Neither is wired in.**

- S1 (a Shell keeps its stock's outside) compared exactly refuses 209
  approximate builds that are right today, for rounding of 3.55e-15 to
  2.75e-8 mm, and separating them from the wrong ones (0.05 mm and more)
  takes a tolerance. That would be the fourth number tried on this
  branch.
- D (f) (a cavity the doubt can see) refuses three documents that are
  right today, and one of them however the doubts are combined.
- **The faults they were to catch are repaired at their cause on another
  branch.** `shellmesh1` (decisions N-486 and N-493; reviewed clean
  tonight) rebuilds the triangle route's Shell with several faces open.
  On its head, by its reviewer's table
  (`/Users/edwardtan/git/solid-new/docs/notes/2026-12-19/review-ce-shellmesh1-evidence/head.matrix.tsv`,
  beside `main.matrix.tsv`), on both routes:
  - `box_2K5000000T0.057`, `box_3K5000000T0.057` and `box_3K5000000T0.05`
    (your item 2, the report's finding 1) are **refused**; `main` returned
    7.2e23 mm³ for 2.19e15, 1.78e15 and 1.56e15;
  - `flat_3K4000T0.49` (your item 3) **builds**: 9784273900.8125 mm³ and
    39936109759.0396 mm² against 9784273900.8 and 39936109759.0396 by
    hand; `main` returned the stock's 368639999999999.94;
  - `flat_3K37T0.5` (the report's finding 4, which was never yours) is
    853812 and 3418059, as by hand.

A guard behind a repaired cause, with a number of its own, is not added.
If a Shell that moves its outside is met again after `shellmesh1`, S1
comes back with your table as its start: the right ones are within
2.75e-8 mm, the wrong ones 0.05 mm and more.

## What is left of the round

1. **Take the others in.** In your worktree, merge `main` as it is when
   you start. Then, for each of `shellexact1` (`6d65471f`; review clean,
   N-491) and `shellmesh1` (`c06b16f3`; review clean, N-493) that `main`
   does not hold yet (`git merge-base --is-ancestor <branch> main`), merge
   that branch. Both are waiting for their whole runs on another machine;
   merging the branches themselves keeps the history plain when they
   reach `main`.
   What I measured today, without a checkout:
   - with `main`: one conflict, one line of `app/src/fields.rs` (a struct
     built with `refused_hidden_row: None` on `main`'s side and
     `stock: None` on yours: both fields stay);
   - with `shellexact1`: none. It changes 53 lines of
     `crates/engine/src/digits.rs`, a file of yours, in other places
     (flat faces that are not planes, and the gap between an edge and its
     face): read them, and say in the hand-back whether its rule and
     yours can disagree on one body;
   - with `shellmesh1`: the changelog only. Its `shell.rs` leaves your
     `check_volume` and `shell/closure.rs` alone.
   No side's test is dropped or weakened.

2. **Measure the merged head before anything else is kept**
   (`round4_merged.tsv`): your 700 rows again (the five named documents,
   your 188, the reviewer's 48, every tracked Shell item; both routes),
   with what was written at `568c0184`, what is written on the merged
   head, and the hand or the reviewer's figure where there is one.
   **Go on only if** the three Boxes are refused, `flat_3K4000T0.49` and
   `flat_3K37T0.5` are written within their step of the hand figures,
   `flat_3K500100T0.05` (your item 4) still builds within its step, and
   **no figure that is right at `568c0184` is wrong or refused on the
   merged head**. Otherwise stop with the table.

3. **Hold them.** A fault of a class is held by a table of real
   documents. If any of the five named documents is in no test's table
   on the merged head (look in `crates/engine/tests/shell_openings.rs`
   and your own `mass_properties::about::walls`), add it to yours,
   asserting on what is built: the refusal's sentence for the three, the
   written figure against the hand figure for the two.

4. **The changelog made true for the merged head.** Your "Still open on
   `main` too" list has three lines that `shellmesh1` closes: the
   three-section Loft Shells, the 100 km Box whose sides move, the
   no-cavity Shell. They go; `shellmesh1`'s own entry says what it
   repairs. What stays open and is said: the three Boxes are refused with
   the advice "Try a thinner wall", where for the Box at 0.05 a wall of
   0.06 builds and nothing thinner does (queued as a piece of its own,
   `shellsay1`; do not change the sentence here).

5. **Runs on the final merged head** (`export CARGO_BUILD_JOBS=4
   RUST_TEST_THREADS=4`; release; offline; one heavy run at a time; no
   deadline on any run): the engine's whole crate with `--no-fail-fast`;
   the app's modules of both sides
   (`cargo test --release --offline -p solid -- mass_properties:: measurement:: finish:: features:: patterns:: refresh:: health:: parts:: fields:: selection:: bar_answers::`);
   the guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   `tools/gate/volumes.sh`;
   `tools/gate/demos.sh demos/v0.21.sh demos/v0.4.sh demos/v0.16.sh demos/v0.23.sh demos/v0.26.sh demos/v0.28.sh`.
   The whole crates and every demo on a trial are mine.

## Stop rule

If the merge has a conflict in code beyond the one line of
`app/src/fields.rs`, if the table of item 2 does not meet its go-on
rule, or if anything here needs a new number or a change under
`vendor/`, stop and hand back with what you have.

## Rules, as before

Hidden private windows only (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file
path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`), each ended with the
remote client's `quit`; never `kill` or `pkill` in any form, signal 0
included. The `solid` binary has no `--help`: `solid --help`, a bare
`solid` or an unknown flag opens a real window on the owner's screen.
Never Open, Import STEP, Save As or an Export on a window; never Save a
document without a path. No short bare words as commands: `git apply` or
`/usr/bin/patch`, never a bare `patch`; `/bin/cp`, `/bin/mv`, `/bin/rm`,
`/bin/mkdir`. No wait on a file or a process without a bound and an end
you can reach. Never rewrite history; never a bare `git stash`; nothing
is pushed.

## Hand back

Your last message is the report and the only copy that is kept: the
merges (which branches, the conflicts and how each was resolved); what
you found reading `shellexact1`'s lines of `digits.rs`; the table of
item 2 with its counts; the tests added, if any, each with its
take-out's panic line; the changelog's lines; the runs (exit, passed,
failed, ignored, seconds); the windows started and that each ended with
`quit`; what you did not run; `git log --oneline 568c0184..HEAD`;
`git status --short` (empty). Times from `date`.
