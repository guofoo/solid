# entryomit1 round 2, the ruling on its stop: the message to its agy engineer, 2026-12-19 (decision N-496)

Your stop is right and your three tables are taken as they stand
(`report3.md`, `round2_orders.tsv`, `round2_free.tsv`,
`round2_readers.tsv` in your report folder). My guess for the free
sketch was half of it, as you say. This is the ruling. Worktree and
report folder as before. **Read nothing outside your worktree and your
report folder with your file tool: such a read is refused and ends your
run.**

**Run every command in the foreground and wait for it in the same turn.**
A long run is one foreground command with its output sent to a file in
your report folder; read the file's last lines when it returns.

## The ruling (N-496)

**Law V (g): an answer asked with a left-out set that is no longer the
history's is asked again.** A free sketch that follows an edge of a part
has no history of its own to put it right, so its question is asked
again when the history of the part it follows arrives with a left-out
set. The app already does exactly this for a sketch on a reference plane
and for a sketch attached to a face (`restored_support`,
`app/src/replies.rs:177`). It gains the third case. This is your option
2, and all three parts are this round's:

- **(a)** `app/src/replies.rs:198`: on a row the history covers, an `Ok`
  mesh that carries a `sketch_error` is dropped as an `Err` is (law V
  (f)). Your wording of the condition is accepted.
- **(b)** `State::evaluated_inputs` (`app/src/combine.rs`, about line
  260) takes the stock from the one helper, `Document::projection_stock`,
  through the public door the app's projection already uses; no second
  walk is written (law V (a), (c)). The two
  cells whose failed feature cannot pass its stock on then read
  "Sketch 1 (waiting for Intersect 1)", which is true.
- **(c)** `restored_support` is also true when the document holds a
  sketch with no parent that has projected part references. Narrow it
  to a sketch whose followed stock is a row of that history if
  `projection_stock` gives you the owner without a new helper; if it
  does not, keep the condition as you wrote it and say so.

*Not chosen:* your option 1 (fifteen free sketches left saying a failure
that is not one, and one of them moved from "is gone" to "waiting for
Fillet 1"); clearing the failure records of left-out features (a fourth
mechanism, and other readers use those records).

## After the three, measure again before any commit

The same three tables as `round2_after_orders.tsv`,
`round2_after_free.tsv` and the count below. **Go on only if all of
this holds; otherwise stop with the tables:**

1. Orders: in every order of answers, for the used and the free
   sketches, the row at rest carries no false failure. The 50 unordered
   runs, twice: 0 of 50 for each document.
2. Free: of the 22 `on` cells, the 20 whose failed feature passes its
   stock on are clean (the 5 that are clean today and your 15, the two
   false "waiting for Fillet 1 / Hole 1" among them); the 2 that cannot
   pass it on wait for the failed feature in the waiting sentence. The
   19 `off` cells are unchanged.
3. No cell that is right today changes. The 42 `jobs_at_opening` cells
   are unchanged.
4. A count, asserted in a test and not on the clock: for (c) the
   document is refreshed once for a history answer that carries a
   left-out set, and not again when the answers it asked for come back.

**Stop** if one of the fifteen is not clean after (a), (b) and (c) (do
not add a fourth mechanism), if a sentence would have to be changed in
`crates/engine`, or if anything needs a new number.

## Then

- **Tests that stay**: a table from the lists (your routes, on and off,
  used and free, the orders of answers), asserting on the tree's and the
  bar's text at rest. Each of (a), (b) and (c) taken out in turn makes a
  test fail on content: show the three panic lines.
- **Hidden windows**: the same ten of `walkup-window.solid` after the
  repair (7 of 10 said "is gone" before), and ten of one free-sketch
  document from your fifteen cells, before and after. `solid` has no
  `--help`: a bare `solid`, `solid --help` or an unknown flag opens a
  real window on the owner's screen; each window is private
  (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, its own
  `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`) and ends with the remote
  client's `quit`. Never `kill` or `pkill` in any form.
- **Runs on the final head** (`export CARGO_BUILD_JOBS=4
  RUST_TEST_THREADS=4`, release, offline, one heavy run at a time), the
  ones the round 2 message lists and you did not reach: the app's
  `editor_entry:: refresh:: combine:: history::`; the seven guards
  (`tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
  the model's `projection_history`; `tools/gate/demos.sh`.
- **The changelog**, in a person's words: a sketch that follows an edge
  no longer says the edge is gone when the feature that failed after it
  is left out, whether or not a feature uses the sketch.

Never a bare `patch` (use `git apply` or `/usr/bin/patch`). Commit as
you go; write nowhere outside the worktree and your report folder.

## Hand back

`report4.md` in your report folder and your last message the same text:
the three changes with their lines; the tables after, with their counts
against the go-on rule; the tests and the three take-outs' panic lines;
the windows, before and after; the runs (exit, passed, failed, ignored,
seconds); what you did not run; `git log --oneline 95290bca..HEAD`;
`git status --short` (empty). Times from `date`.
