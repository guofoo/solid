# Review BZ of removealone1 stage 2 (`e787d107`): the brief, 2026-12-18

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You
wrote none of this code and start without its author's context. The author
was an engineer of another kind. Read the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

## Where

- The branch: `removealone1` at `e787d107`, four commits on `6cf517db`:
  `96392482` (the engine: `crates/engine/src/names.rs`, `bindings.rs`,
  `edge_match.rs`, `face_plane.rs`, `legacy_picks.rs`, `part_reference.rs`,
  `part_reference/solve.rs`), `d63352f3` (the model:
  `crates/model/src/document/delete_plan.rs`), `d9368cef` (tests:
  `crates/engine/tests/absent_original_instance.rs`,
  `crates/model/tests/removealone1.rs` and its `main_fixtures.rs`),
  `e787d107` (`CHANGELOG.md`). Nothing under `vendor/`, `app/` or
  `crates/viewport/` changes.
- The worktree for the read:
  `/Users/edwardtan/git/solid-new/.worktrees/new/agyE` (the author is idle;
  it has a release build). You change no source there: a probe is a file in
  your folder or a test put in and taken out again; `git status --short`
  is empty when you finish; you commit nothing.
- Your folder:
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bz/`.
- The main checkout `/Users/edwardtan/git/solid-new` is read only for you.
  There: `docs/DECISIONS.md` (N-448, N-464), the author's hand-back
  `docs/notes/2026-12-18/removealone1-stage2-report-agy.md` and its logs in
  `removealone1-stage2-evidence/`.

## What was ruled (N-448)

A repeat (Linear or Circular Pattern, Mirror) marks its original as
`instance 0`. A pick made on the original while the repeat exists saves
that mark. When the repeat is removed, or only switched off, the body no
longer carries the mark and the names were compared for equality: every
later row on the original failed with "is gone", and Delete asked about
rows that do not depend on the repeat. **Ruled: a pick on the original is
the original's when its repeat is not in the body.** The rule is one-way:
a pick without the mark never matches an original while its repeat is
present, and a pick on a copy never becomes the original's.

## The test of this read

The owner's: **a review is clean when it confirms no loss of work and no
wrong part or number.** Your first line is "Clean" or "Not clean — " and
why. Whatever else you find is listed with its reach and the side of the
law it is on (a refusal or a failed row with a true sentence is the safe
side; a feature that silently lands on another face, a wrong volume, or a
Delete that takes rows it did not name is not).

## What to do

1. **Replay the fault by hand**, in hidden private windows, on a private
   `main` build (in your folder; say its commit) and on the branch: a
   Box with a boss, a Linear Pattern of the boss, a Chamfer on an edge of
   the original boss; delete the Pattern alone. What the tree, the bar and
   Properties say on each; then Undo, Redo, Save, reopen on the branch. The
   volume against your own hand figure.
2. **Put each repair back out** and see the tests fail on content (yours,
   not the author's script): the engine's rule (`same_saved_faces`), the
   model's change in `named_items`, and one of your own choosing.
3. **The unsafe direction, one step to the side**, by your own hand figures:
   - a pick on a **copy** (instance 1 or more) after the repeat is removed:
     it must fail with its sentence, never land on the original;
   - two repeats, one inside the other (a Mirror of a Pattern, a Pattern
     of a Mirror): remove the inner alone, the outer alone, both; a pick on
     the outer copy of the inner original;
   - a repeat removed and another put on the same feature afterwards; a
     repeat suppressed, rolled back, and with the roll bar above and below
     the later row;
   - one row holding picks on the original and on a copy; a Hole between
     two edges, a Shell's opened face, an Up to Face end, a plane on a
     face, a sketch on a face and a followed edge: each on the original,
     then the repeat removed;
   - Delete: it asks nothing when only picks on the original stand on the
     repeat, and still asks and names every row that stands on a copy;
   - two faces that could compare equal once the mark is stripped: look
     for a body where stripping makes a saved name match a face it was not
     made on. That would be a wrong part.
4. **Files:** one of the six documents saved broken by `main`
   (`crates/model/tests/removealone1/main_fixtures.rs`) written to a file
   and opened on the branch in a hidden window: it builds, and its bytes
   are unchanged until Save. Every tracked part still opens and builds as
   recorded: `cargo test --release --offline -p solid-model -- every_tracked_part_round_trips every_part_builds_to_the_recorded_table_of_volumes`.
5. **The other side, known and not a finding of this read** (the author's
   section 0: a repeat put in before a row that already stands on the
   original breaks that row, 36 of 36 cells in the model, on `main` too).
   Replay one cell **in the real app**, hidden: a boss with a Fillet, then
   Linear Pattern of the boss by the ordinary command. Say what the tree
   and the bar show on `main` and on the branch. It is the next piece
   (`repeatin1`); your account is its first independent sight.
6. **Runs** (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; offline;
   release): `cargo test --release --offline -p solid-engine --no-fail-fast`;
   `cargo test --release --offline -p solid-model --test removealone1`;
   the two corpus tests of 4; and the app's guards, which read the folders
   this branch adds files to:
   `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources::`.
   The model's whole crate (two hours; the author ran it: 919 passed), the
   app's whole crate, the volumes and the demos on the head merged with
   `main` are the architect's, on the node.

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
- Local only: nothing is pushed.

## Hand back

Your last message is the report (a write of `report.md` in your folder may
be refused; try it, and keep the tables there). The first line; the
findings, each with its document, its steps, the figure by hand and the
figure that came; what held; the take-outs with their panic lines; 5 as
you saw it; the runs (exit, passed, failed, ignored, seconds); the windows
started and that each ended with `quit`; **every probe you did not run**;
`git status --short` (empty). Times from `date`.
