# finishsay1 with main in it (`289d4095`): the whole run is red in three tests where it meets gatefew1; the message to the engineer, 2026-12-18

The whole run of the merged head on the node
(`docs/notes/2026-12-18/node-whole-finishsay1-1fb6c961.md` in the main
checkout, `/Users/edwardtan/git/solid-new`; decision N-461): the app's
crate 1,485 passed, **3 failed**, 2 ignored; build, 39 volumes and 34
demos as they should be. The three are tests that `gatefew1` brought to
`main`, in `app/src/editor_entry/tests/`, and each fails on something
`finishsay1` added. Neither side is wrong alone; they have not met.

The branch is `finishsay1` in
`/Users/edwardtan/git/solid-new/.worktrees/new/port1`. Commit there, as
commits of their own on top of `289d4095`.

## 1. A new bar writer that main's table does not know

`editor_entry::tests::endings::every_end_as_shown` and
`every_end_with_every_bar_reply` panic at `endings.rs:147`: "new bar writer
hidden_row_answer". The table takes its list of bar writers from the code
and drives each one; `finishsay1` added `hidden_row_answer`
(`app/src/refresh.rs:228`, called from `app/src/picks.rs:145`), which says
"Show <heading> to select its rows". The second test then counts 200
replies where it expects 190, 10 of them red.

**The law is main's (N-429, N-452): every end of an Edit Sketch request
keeps its words beside whatever reply the bar gets.** So:

- give the table the writer's driver (a hidden part of the test's document
  and its heading), and let the table's own count follow its list;
- run the two tests. If the ten cells pass, this is a change of tests
  only. **If any is red on content** (the ending lost, or in the wrong
  order, or the fit at 483, 760 or 1320 points broken), the product is
  repaired where `publish_with_target` (`refresh.rs:233`) meets the entry's
  end, the way main's other writers do it; show the cell red before and
  green after, and say which it was.

## 2. A longer sentence where main's table expects the old one

`editor_entry::tests::transition::waiting_words_last_exactly_as_long_as_the_request`
(`transition.rs:341`), the cell `Finish(SketchOnFace)`, not live: got
"Sketch 3 is a sketch. Click a flat face or a plane to start a sketch on
it. Edit Sketch cancelled. Another tool is active", expected the same
without its first sentence. The first sentence is `finishsay1`'s
(`app/src/finish/support.rs:48`: the tool names a selection it cannot use).

**Both laws hold: the tool says what it says on `finishsay1`, and the
ending follows it.** The cell's expectation becomes the whole sentence.
Then, because the reply is now longer:

- the fit: that reply with that ending at 483, 760 and 1320 points keeps
  the beginning of the reply and the whole ending, by the judge the table
  already has;
- one step to the side: the other tools that `finishsay1` makes name a
  selection (every arm of the `match` at `support.rs:48`), started while an
  Edit Sketch request waits: one cell each, the same two checks. If the
  table's list of tools is generated, say why these were not in it.

## 3. Runs you owe (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; offline; release)

- `cargo test --release --offline -p solid -- editor_entry:: edit_gate::`
  (the modules of main's side: they were not in the first integration's
  runs, which is how this passed it);
- `-- bar_answers:: bar_fit:: bar_history:: finish:: tests::toolbar_wrap::`;
- the guards `-- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`.

The whole crate on the node is the architect's again.

## Rules

- No test of either side is dropped or weakened (N-069): a changed
  expectation is named with the law that changes it.
- Stop and report instead of deciding if the two laws cannot both hold in
  some cell, or if the product change is more than the meeting of
  `publish_with_target` with the entry's end.
- The `solid` binary has no `--help`; no window is needed for this.
- `git add` with paths, never `-A`. No short bare words as commands
  (`git apply`, `/usr/bin/patch`, `/bin/cp`, `/bin/rm`).

## Hand back

Your last message is the report: first line "Repaired, nothing dropped" or
"Stopped:"; for 1, whether it was tests only or the product, with the red
and the green; for 2, the cells and the fit; the runs (exit, passed,
failed, ignored, seconds); what you did not run; `git log --oneline
289d4095..HEAD` and `git status --short` (empty). Times from `date`.
