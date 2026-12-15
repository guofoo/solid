# Review BE, fifth read of loftnames1 (message to the same Codex reviewer), 2026-12-15

Round 5 is in, by the same engineer, on your finding of the fourth read (a grid that
loses its second direction said "copy 202" of a pick that is gone). The ruling it
answers is decision N-359 in `docs/DECISIONS.md` of the main checkout
(`/Users/edwardtan/git/solid-new/docs/DECISIONS.md`): **the words for a copy come from
the copy's own slot, never from what the pattern is now**, for a Linear Pattern only. The
hand-back is
`/Users/edwardtan/git/solid-new/docs/notes/2026-12-15/loftnames1-round5-handback-opus.md`.

## Where you read

    /Users/edwardtan/git/solid-new/.worktrees/new/trialA     branch `trial/loftnames1-port`, head `9853c6b7`

The same place as your fourth read, three commits on: `c624761c` (the repair and the
table), `1643f267` (the changelog), and `9853c6b7`, my merge of `main` into it: since
your read another branch was merged into `main` (`rectsize1`, a typed size in a sketch,
decision N-362; it changes `app/src/fields.rs`, `features.rs`, `dimension_edit.rs`,
`sketch_ui.rs` and the model's `document/sketch*`). The merge had one conflict, the
changelog, which I resolved (both pieces stand under "v0.34.6 (in work, untagged)").
Nothing under `vendor/` differs from the trial you read. Work there (your session's own
directory is the old trial: start every command with
`cd /Users/edwardtan/git/solid-new/.worktrees/new/trialA &&`); it is the tree that
merges.

The round's change, as the engineer says it: `RepeatName` gains `linear` (set by
`Document::repeat_name` and `tag_for` through `Kind::linear_pattern()`, and by
`NodeTag.linear` in the engine), and `copy_label` (`crates/engine/src/pick_words.rs`)
says row and column for `grid || (linear && row > 0)`.

## What this read is for: narrow, and one long run

**1. Your finding, replayed** on hidden windows of the trial: the grid of 2 by 2, the
Chamfer on the copy in row 2, column 2, Second direction off; Undo, Redo, Save, the
file opened again, Save again (bytes). And your three nested cases.

**2. The repair taken out alone** (`|| (linear && row > 0)`): the cells that fail, on
content. The engineer counts 260 of 3,340 and your `toggle` test.

**3. The table's new rows** (`crates/model/tests/gridwords.rs`, 3,340 cells, the size
stated in the test): are the expected words made by hand; do the lists hold the edits of
a pattern after the pick that N-359 names (second direction off; off and on again; on,
for a pattern of one direction; each count lowered below the pick's place; each raised;
a rename); which arrangements have which edits, and is anything of the class left out?

**4. One step to the side, among a pattern's edits:**
- a count lowered below the pick and raised again; the second direction off, the first
  count changed, the second direction on again; two edits in one Undo run;
- a pattern of one direction given its second direction with a pick on copy 3 ("row 1,
  column 3"), and taken off again;
- a grid inside a grid with the outer turned off, with the inner, with both;
- the pattern deleted, and Undo; the pattern renamed while its pick is gone;
- **what `linear` is not:** a Circular Pattern of more than 200 copies, if the window
  takes one (the engineer pins "copy 202 of Circular Pattern 1" by a test: is that the
  count a person would count?); a Mirror; a Hole on a sketch of many points;
- a file saved by v0.34.5 and by the trial of your fourth read with a stored "copy
  202": opened, read in Properties, saved (the words, the bytes);
- the engineer's measurement of a Hole's own sentences on a grid ("is 0.0001 mm from
  copy 201"): confirm it on a window if you can. **It is listed, not held:** that
  sentence is made in `crates/engine/src/bindings.rs`, which this branch does not touch
  (N-322), and its repair is the next piece of work (`copysay1`). Say whether the
  changelog's line about it is true.

**5. The runs on the trial**, each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
offline, as tasks you can stop:
- the build; `gridwords`, `loftcopies`, `loftsides`, `loftnames`, `refsay`, `refgone`,
  `finish_ties`; the engine's whole crate; the guards that read the sources
  (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
  `tools/gate/volumes.sh`; `tools/gate/demos.sh`;
- **the app's whole crate, once:** `cargo test --release --offline -p solid --no-fail-fast`
  (about two hours at four threads). This is the run decision N-342 asks for before a
  change of an engine answer to the window merges, and it is the first whole run of the
  app with this branch and `rectsize1` together. Start it early and do the windows
  while it runs. A failure is reported with its test's name and message, and whether it
  fails on `main` too if you can tell from the test.

Not asked for: the facade (nothing under `vendor/` changed since you ran it: 46 passed)
and the model's whole crate (the engineer ran it at `1643f267`: 907 passed, 4 ignored,
none failed; `rectsize1`'s reviewer ran it on that branch's trial: 892 passed). List
both under what you did not run.

## The report

`report5.md` in your folder and its substance as your last message. **Its first line is
"Clean by N-101" or "Not clean"**, and if not clean, whether by this class (an
impossible number in what the window says of a pick), by the merge with `main`, or by
another class (decision N-284). A review judges its branch (N-322). Then: what you
replayed and its words; the cut's failing cells; the table's lists as you read them;
each step to the side; each run's command, passed, failed and ignored, seconds; every
probe you did not run. The rules of your first brief hold: the app only hidden
(`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private `SOLID_DATA_DIR` and
`SOLID_LOCK_DIR`), ended with `quit`; the binary has no `--help`; no bare short word as
a command; you change no file of the trial and commit nothing.
