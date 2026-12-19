# Review CI of mirrorframe1 (`fc9d8086`), on its trial with today's `main` (`50dc3c9c`): the brief, 2026-12-19 (decision N-527)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You
wrote none of this code and start without its author's context. The
author was an engineer of another kind. Read the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

Your folder is named in the lines above this brief (make it). Your last
message is the report and its only copy.

## What the branch is

`mirrorframe1`, head `fc9d8086`, four commits on `main` as it was at
`8dc13e17`, in the worktree
`/Users/edwardtan/git/solid-new/.worktrees/new/frameM` (read-only to
you). It changes the engine (`crates/engine/src/names/frames.rs`, new;
`names.rs`, `bindings.rs`, `repeat.rs`, `radial_hole.rs`,
`face_plane.rs`, `hole_placement.rs`, `lib.rs`), the model's file
(`crates/model/src/file.rs`, `file/names.rs`, `document.rs`), a test
`crates/model/tests/copy_frames.rs` with three parts beside it, and the
changelog. Nothing in the app, the viewport or `vendor/`.

**You read the trial, not the branch's head:**

    trial/mirrorframe1-main = 50dc3c9c
      parents: main a02923a5, mirrorframe1 fc9d8086

No conflict; git merged the changelog. Take the trial into a private
copy (`git -C /Users/edwardtan/git/solid-new archive 50dc3c9c | tar -x -C <folder>`)
and `main` for comparison the same way (`git archive a02923a5`). Nothing
is built in the shared checkout or in the worktree.

**The fault on `main` (decision N-507).** A boss mirrored across Right
with its original kept; a circle sketched at (5, 0) on the copy's top
and extruded. Unticking Keep original moves the Extrude to (−5, 0) and
the part from 105141.593 to 104141.593 mm³ with no warning; ticking it
back restores it; a file saved in the moved state reopens moved. On
`main`, a sketch, a Hole or a Plane put on a mirrored or patterned copy
lands in a wrong place with no word in 106 measured cells, 44 of them by
the Keep original box alone, 62 by an edit of the repeat.

**Law F** (N-507, as replaced in part by N-510):

- (a) What a later row saves on a face of a copy is read in the maker's
  frame carried by the transform of the copy its pick names: it stays
  put when Keep original is toggled and goes with its copy when the
  repeat is edited.
- (b') A row without the mark is read by the code as it stands on
  `main`, kept beside the new reading. Nothing is guessed on open: no
  list given, no number rewritten, no mark written to a row this build
  did not make. A document with no new row on a copy saves byte for
  byte as `main` saves it.
- (c) A marked row is resolved by its mark, whatever the boxes say now;
  no edit rewrites a mark or a number.
- (d') A row an earlier build put on a copy behaves as on `main` (it
  still jumps, it still stays behind) until its face is picked again.
  That is known, accepted, and in the changelog; its repair is queued
  (`mirrorframe2`). It is not a finding. A row of an earlier build that
  behaves **otherwise** than on `main` is one.
- The file's version rises (to 46) only for a document that holds a
  marked row; `main` refuses such a file with its sentence about a
  newer version.

## What to read

- `docs/DECISIONS.md` in the main checkout, rows N-507, N-510, N-527.
- In `docs/notes/2026-12-19/`: `mirrorframe1-stage1-report-codex.md`
  (the measurement on `main`); `mirrorframe1-stage2-stop-report-codex.md`
  and `mirrorframe1-stage2b-ruling-message.md` (why (b') exists: a rule
  of mine moved 15 saved results); `mirrorframe1-stage2b-report-codex.md`
  with `mirrorframe1-stage2b-evidence/` (what was built, five tables,
  six take-outs).
- The engineer's folder, for its probes and logs:
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/`
  (never search it recursively; it holds builds).

## What I ask for

1. **The replay.** The boss document by your own steps, on `main` and
   on the trial, in the model against hand figures and in hidden
   windows: the Extrude made on the copy, Keep original unticked and
   ticked, saved and reopened in each state; the same with a Hole and
   with a Plane on the copy; and with the copy travelling (the Mirror's
   offset, a Pattern's pitch and count). Place by sections or by the
   material's bounds, not by volume alone: a row on the wrong side has
   the right volume.
2. **Each repair put back, alone, in a private copy, and restored:**
   the new capture at a pick; the travel; the nested travel; the legacy
   lookup; the legacy Keep reflection. Each must turn a test red on the
   place of the material; say which test and its panic line.
3. **One step to the side.**
   - *Nothing moves on open.* Every tracked part with a row on a copy,
     and documents of your own saved by `main` in each state (Keep on,
     Keep off, moved, nested): opened on the trial, each row where
     `main` drew it, and saved back byte for byte. This is what stage 2
     first got wrong; try the cases its tables do not have: a Hole by
     feature under a Mirror under a Pattern, a Mirror of a Mirror, a
     copy whose maker is itself on a face, a circular Pattern about a
     picked axis, an imported body.
   - *New rows.* Made on the trial on each kind of copy: through Keep
     original both ways, an edit of the repeat, Suppress and Resume of
     the repeat and of the maker, the repeat removed alone, Undo and
     Redo of each, Duplicate of the part, Save and reopen at every step.
     None lands elsewhere without a word; where the named copy is gone
     the row fails with a sentence that is true.
   - *A row both builds touch.* A document with an old row and a new
     row on the same copy; an old row whose face is picked again (it
     becomes a new row: does it stay where the person sees it at that
     moment?); a new row whose pick is changed to the original.
   - *The file.* A marked file with the mark damaged, emptied, naming a
     repeat that is not there, naming an instance out of range: opened
     with a true notice or refused, never opened moved. `main` refusing
     a marked file. A marked document from which the last marked row is
     deleted: its version and its bytes.
   - *The cut.* The report says no kind of copy was cut. Check it
     against the code: where a copy's placement is not at hand, what a
     new row there gets.
   - *Where today's `main` meets the branch.* `names.rs` is also changed
     by a branch in review that marks which copy a pick names
     (`repeattoggle1`, not in this trial): say whether the two would
     meet in one function. Whether the changelog entry is true of the
     trial, and what a person with an old file is told.
4. **Runs on the trial** (`export CARGO_BUILD_JOBS=4
   RUST_TEST_THREADS=4`; release, offline; one heavy run at a time):
   `cargo test --release --offline -p solid-model --test copy_frames --test imported_step`;
   the engine's whole crate (`--no-fail-fast`);
   `cargo test --release --offline -p solid -- patterns::` and the
   seven guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   the demos you judge the branch can reach. **Not yours:** the model's
   and the app's whole crates, the volumes and all demos run on another
   machine on this same commit.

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
a bound and an end you can reach; every command in the foreground. A
part you keep is named `.solid.unchecked` unless you opened it on
`main`. `patch` in this shell is an alias that fetches from the
network: use `git apply` or `/usr/bin/patch`.

If a probe cannot be made without changing the worktree, or a build of
`main` or of the trial does not start, stop and say what you had.

## The report

Your last message (and `report.md` in your folder, the same text).
First line `Clean` or `Not clean — …`: clean confirms no loss of work
and no wrong part or number that `main` does not have, **and here that
no saved document moves on open**. Then: the replay; the take-outs with
their panic lines; what you added, with counts; the file; the cut;
"main has it too", apart; the runs with exit, passed, failed, ignored
and seconds from `date`; the windows you started and how each ended;
every probe you did not run; `git status --short` of the worktree.
