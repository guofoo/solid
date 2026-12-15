# Review BE, sixth read of loftnames1 (message to the same Codex reviewer), 2026-12-15

Round 6 is in, by a fresh engineer (an Opus one, who had none of the branch's context),
on your finding of the fifth read ("copy 5 of Hole 1" for the second of two bores on a
Loft's side) and on the ten red `patterns::tests`. The rulings are decisions **N-367**
(the law and the four things to be closed by construction; the timebox) and **N-375**
(what came back and what is taken) in `/Users/edwardtan/git/solid-new/docs/DECISIONS.md`.
The hand-back is
`/Users/edwardtan/git/solid-new/docs/notes/2026-12-15/loftnames1-round6-handback-opus.md`.
Read all three first.

## Where you read

    /Users/edwardtan/git/solid-new/.worktrees/new/trialA     branch `trial/loftnames1-port`, head `bb4b8fb5`

The same place as your fifth read. On top of what you read: `19b01bfb` (the table, red),
`e3d3ea3f` (the repair), `d283638b` (the guard), `50e39aa1` (the changelog), `2db1ccf3`
and `b55c3f94` (two tests that expected the old words), `0804d795` (the v0.31 demo), and
`bb4b8fb5`, my merge of `main`: since your read `barfit4` was merged into `main` (the
status bar's words, decision N-369; it changes `app/src/main.rs`, `refresh.rs`,
`fields.rs`, `sketch_ui.rs`, `picks.rs`, `selection.rs`, `state.rs`, `health.rs` and adds
a "(notice)" mark in the tree's rows). The merge had no conflict; the changelog was
changed by both sides and merged by itself: check that no piece of either is lost.
Round 6 changed nothing under `vendor/`. Work there (your session's own directory is the
old trial: start every command with
`cd /Users/edwardtan/git/solid-new/.worktrees/new/trialA &&`); it is the tree that
merges. Your files go in your folder as before; the report is `report6.md`.

## What this read is for

**1. Your finding, replayed** on hidden windows of this build: the two points on the
Loft's side, the Hole, each rim's words on the bar, Chamfer's Properties, the file, the
file opened again, a second Save (bytes), the volume against your hand figure. The same
on a Box with three points (your "copies 2, 3 and 202"). Then the ten tests
(`patterns::tests::`).

**2. Each repair taken out alone**, failing on content: the bore's arm back to a count
(the engineer: 1,596 of 1,760 cells, `rim_words`, the old file, the engine's table);
Uncounted given a number; the point's label back to its place among the points; the
recipe not reading the one maker (696 cells, 16 of 68 `patterns::tests`); the preview
not reading it (16 of 68); a literal put where the guard forbids it.

**3. The construction, against N-367's four clauses.** Is `Kind::repeat_kind` the only
place a feature's kind becomes a kind of repeat, a match with no default arm over the
model's closed list of kinds, so that a kind added tomorrow does not compile until it is
placed? Do the committed recipe, the preview's tag and the words read that one value and
nothing else (a flag kept beside it, a label compared, a second match)? Is
`instance_words` one match with no default arm, and does every arm that says a number
say one the window shows under the same name? Does the guard find what it should: put a
second maker of such words in the engine, in the model and in the app, in a form the
guard's patterns do not spell ("copy #{}", a number joined by `format!` in two steps, a
`to_string` of a slot) and say which it misses.

**4. The table** (`crates/model/tests/copywords.rs`, the engine's in
`crates/engine/tests/finish.rs`): are the expected words written by hand; which lists
make the cells, and are they the program's own closed lists? N-367 asked for the five
picks and the four readings before and after reopening, on documents made by the
commands the window runs. The engineer says what it left out: two picks of the five; no
Undo and Redo among the readings; no case for a Mirror's kept original (slot 0 of a
feature mirror of a Hole); the 202-point Box and the nested case read by selection
only. **Probe each of these by hand**: they are where the class would still be.

**5. One step to the side.**
- *A sketch's point by one name.* The Delete message and a Hole's refusal now say the
  point's id where they counted its place ("Deleted Point 13", "Point 9 of Sketch 1 is
  not over the part"). On a window: is the name the same in Edit Sketch's selection,
  Properties, the relations list, the Delete message, Undo's and Redo's words, the
  Hole's notice, a Hole's refusal, a Dimension's words to a point, and a lost
  reference's notice? Is any sentence left that counts a point another way (a construction
  point, a point made by a Mirror, a Row or a Ring of the sketch, the ends of a line
  taken from a face)? `demos/v0.31.sh` was changed to read "Point 13 at (0, 0)" and
  "Deleted Point 13" (N-375 takes it): run it, and say whether the two lines are what
  the window shows.
- *Ids that move.* A point deleted and another added; Undo and Redo of each; the sketch
  edited after the Hole exists; a file saved before round 6 with a bore's stored words
  ("copy 5 of Hole 1"), opened, read, picked again, saved (words and bytes); a file of
  v0.34.5 with three bores.
- *A bore under each repeat*, nested twice (a Hole at points, in a Linear Pattern, in a
  Mirror), and a pattern's count lowered below the picked copy with a bore's pick on it.
- *The kinds with no number:* a Circular Pattern of 201 copies and of 200; anything said
  "a copy of": can a person find which copy is meant from the window (the highlight, the
  notice), or are two picks on different copies now said in the same words where they
  were told apart before? List these; say for each whether `main` told them apart.
- *The merge:* a pick's words on the status bar through `barfit4`'s new closing and its
  "(notice)" mark (a long name of a bore under a nested repeat at 760 points wide: what
  gives way?).
- *Listed, not held (N-322), for `copysay1`:* the Hole's own sentences, and a pattern
  deleted alone. Say whether the changelog's lines about them are true.

**6. The runs on the trial**, each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
offline, as tasks you can stop: the build; `copywords`, `gridwords`, `loftcopies`,
`loftsides`, `loftnames`, `refsay`, `refgone`, `finish_ties`, `sketch_holes`,
`lasting_faces`; the engine's `finish` and `names` tests; `patterns::tests::` and
`dimensions::tests::` of the app; the guards that read the sources
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
`tools/gate/volumes.sh`; `tools/gate/demos.sh` (all 34: the engineer ran them a commit
before the demo's change and `v0.31` alone after it).

**Not asked for, and list them under what you did not run:** the engine's, the model's
and the app's whole crates (the architect runs all three once at `bb4b8fb5` on another
machine, decisions N-342 and N-374; you will be told if one is red); the facade (nothing
under `vendor/` changed since you ran it).

## The report

`report6.md` in your folder and its substance as your last message. **Its first line is
"Clean by N-101" or "Not clean"**, and if not clean, whether by this class (an impossible
number in what the window says of a pick: N-367's timebox then ends the rounds on words),
by the merge with `main`, or by another class (decision N-284). A review judges its
branch (N-322). Then: what you replayed and its words; each take-out's failing cells; the
construction as you read it; the table's lists; each step to the side with the exact
steps and the words on the window; each run's command, passed, failed and ignored,
seconds; **every probe you did not run**; the tree clean, every hidden window you started
ended with `quit` and seen gone, nothing of yours running. The rules of your first brief
hold: the app only hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private
`SOLID_DATA_DIR` and `SOLID_LOCK_DIR`), ended with `quit`; the binary has no `--help`; no
bare short word as a command; you change no file of the trial and commit nothing. One
rule is new since your first brief (decision N-364): read a value from the window whole
with the node's `json=1` form, never from the compact tree, which cuts a value at 40
characters.
