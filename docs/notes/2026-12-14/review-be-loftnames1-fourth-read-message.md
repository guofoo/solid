# Review BE, fourth read of loftnames1 (message to the same Codex reviewer), 2026-12-14

Round 4 is in: branch `loftnames1`, head `7937a914` (`bc64ddfe` the repair and its table,
`7937a914` the changelog). A copy in a grid is now called "the copy in row 2, column 2 of
Linear Pattern 1" for every feature; the stored slot and the names are unchanged; one
function of the engine knows the stride. The engineer's hand-back is
`/Users/edwardtan/git/solid-new/docs/notes/2026-12-14/loftnames1-round4-handback-opus.md`
(in the main checkout: it was committed after the trial was made); the ruling it answers
is decision N-349.

## Where you read: a new place

Since your third read the port to the updated platform has been merged into `main`
(decision N-354). The trial for this read is on that `main`, and it is the first time
this branch is built on the new platform:

    /Users/edwardtan/git/solid-new/.worktrees/new/trialA     branch `trial/loftnames1-port`, commit `7cae589f`

**Work there, not in `.worktrees/audit`.** Your session's own directory is the old trial
on the old platform's copy: start every command with
`cd /Users/edwardtan/git/solid-new/.worktrees/new/trialA &&` (or give the path), and keep
your scratch in your folder as before. The trial's `target/` is cold: the first build is
a full one. The old trial in `.worktrees/audit` and its binaries stay as they are, and
you may run them hidden to compare the two platforms.

The merge was automatic in six files (`CHANGELOG.md`, `crates/engine/src/exact/names.rs`,
`crates/engine/src/exact/recipe.rs`, `crates/engine/src/lib.rs`,
`crates/model/src/document.rs`, `vendor/csg_brep_model/src/names.rs`). Outside the
changelog the trial's change against `main` is the branch's own 22 files. The facade's
change is the branch's own line for line (I have read it), beside one arm the port added
to `describe`. In the changelog the piece stands under "v0.34.6 (in work, untagged)".

## What this read is for

**1. The class you found.** Your `grid_words` on the trial. The engineer's table
(`crates/model/tests/gridwords.rs`, 555 cells: 8 kinds of repeat by every copy by 5 picks
by 3 readings): are its expected words typed from where the copy stands, or made by the
function under test? The put-back (the ordinal restored: the engineer counts 285 failing
cells). Then to the side, on hidden windows and saved files:
- a grid of one row or of one column (which words, and are they the panel's);
- the largest count each direction takes, and a count at or past the stride (`GRID_STRIDE`
  in `crates/engine/src/lib.rs`): can a window make a slot that reads as another row;
- a grid's copy of a mirrored feature and a grid of a pattern's copies (the words of a
  copy of a copy);
- a Circular Pattern and a Mirror: their words unchanged from your third read;
- the hover line, the selection, a finish's Properties, the words saved with a pick,
  after a reopen;
- **a file saved by v0.34.4 that holds "copy 202"** (the engineer made one: a Hole on the
  end face of the copy in row 2, column 2): opened on the trial, is the Hole where
  v0.34.4 shows it, to the digit of its position and of the part's volume? The engineer
  reports that the window shows no face words for it and that Save writes the old words
  back. Say whether anything is lost or lands elsewhere, at the open, after an edit
  upstream, after a Save and reopen.

**2. Everything your third read held, on the new platform.** The six replays byte for
byte (the Fillet's centre y 9.980, the Chamfer's 9.988), the 315 names, the 88 cells, the
ten more bodies and their 480 names: the same here as on the old platform? A difference
is a finding; say whether it comes from the branch, from the port, or from the two
together.

**3. The runs on the trial**, each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
offline, as tasks you can stop:
- the build of the app and the remote client;
- the engine's whole crate;
- the model's tests of this branch (`gridwords`, `loftcopies`, `loftsides`, `loftnames`,
  `refsay`, `refgone`, `finish_ties`) and `sketch_file_roundtrip` with
  `every_tracked_part_round_trips`;
- **the facade by its package** (`cargo test --release --offline -p makepad-csg-brep-model`,
  never by `--manifest-path`): its file merged with the port's;
- the guards that read the sources:
  `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `tools/gate/volumes.sh` and `tools/gate/demos.sh` (all 34).

Not asked for on this trial: the app's whole crate. The engineer ran it at this head on
the old platform (1,355 passed, none failed), and by decision N-353 (point 2) a branch
written before the port takes the new `main` with the set above; the whole workspace
runs once on the merged tree before the next tag. List it under what you did not run.

## The report

`report4.md` in your folder and its substance as your last message. **Its first line is
"Clean by N-101" or "Not clean"**, and if not clean, whether by the class of this round,
by a difference between the platforms, or by another class (decision N-284). A review
judges its branch: a fault of `main`'s by a route the branch does not touch is reported
and does not hold it (N-322). Then: what you replayed and its figures; each put-back's
failing cells; each run's command, passed, failed and ignored, seconds; every probe you
did not run. The rules of your first brief hold: the app only hidden
(`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private `SOLID_DATA_DIR` and
`SOLID_LOCK_DIR`), ended with `quit`; the binary has no `--help`; no bare short word as a
command; you change no file of the trial and commit nothing.
