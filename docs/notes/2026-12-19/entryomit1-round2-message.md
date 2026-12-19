# entryomit1, stage 2, round 2: law V as a person reads it. The message, 2026-12-19 (decision N-485)

Your stage 2 (`95290bca`, five commits) holds law V in the model: one
helper (`Document::projection_stock`) for the projection, the history's
walk and `failed_support`; the walked-up Fillet left out with the hand
figures (300 mm3 at both widths, the edge at 20 and at 30); the feature
that cannot pass its stock on waited for in the waiting sentence; "is
gone" kept where the stock was built and the edge is not on it; the
opening unchanged; every tracked part's rows as they were. Your three
take-outs are red on content. That part is accepted as it stands.

Your report also names two places where a person still reads the false
sentence. Both are this piece's, and both come before its review: the
reviewer would find them in a window, and I would rather you did.

## What you reported, and what is ruled

**(1) The late answer.** In your first `editor_entry::` run the cell
`walkup_entry_follows_recovered_stock` failed once: a nested build of
Sketch 1, asked before the Fillet's failure was known (nothing left out),
answered after the history of Extrude 1 was installed. The answer is an
`Ok` that carries the sketch's error ("... is gone"); the line that drops
a nested failure for a row the history covers
(`app/src/replies.rs`, the line under the comment "The part's history
came first and is final for this row (refreshflake)") tests
`result.is_err()` and lets it through. Until Edit Sketch is pressed the
tree then says that Sketch 1 lost its edge, with the advice to delete the
curve, while Extrude 1 stands on it at 300 mm3. You moved the cell's
assertion from `build_failure(sk)` to `history.row(sk)` so that it
passes. On `main` the history's own row hides this order (the row fails
and the answer is skipped); the repair uncovers it.

**Law V (f).** What a person reads follows the history. On a row the
history covers and built, an answer asked before the history's left-out
set was known does not say that the row failed, in whatever form it
comes. At rest the row reads the same in every order of the answers.

**(2) The sketch no feature uses.** A free sketch has no row in the
history. With a feature on its followed stock that fails and cannot pass
its stock on (your disjoint Intersect), it still says "... is gone",
before and after. The app has readers of its own
(`evaluated_inputs`, `failed_input`, `input_being_built` in
`app/src/combine.rs`) and `evaluated_inputs` takes a sketch's supports
from `Document::support_ids`, the stored author of the edge, where the
projection follows the walked-up stock.

**Law V (a) and (c) hold in the app too.** The stock a followed edge is
read from is found in the one helper by every reader, the app's
included; a feature there that cannot pass its stock on makes a free
sketch wait for it, in the waiting sentence, as it does a used one.

My guess, which is a guess: (2) is `evaluated_inputs` reading the stored
author, so `failed_input` never meets the Intersect; and (1) needs no
more than the guard reading an `Ok` with a sketch's error as the failure
it is. Show each, or show it wrong.

## Measure first, before any source is kept

Tables in your report folder; a probe that is not kept is fine.

1. **`round2_orders.tsv`.** The walk-up document and the transitive one,
   in the app's tests with the deliveries ordered (the `testtime`
   feature's `delivered` hook, as `jobs_at_opening` uses it): every order
   in which the app can take the history's answer for the following part
   and the nested answers for the sketch (asked with nothing left out;
   asked with the Fillet left out), for a used sketch and a free one. Per
   row: the order, `build_failure(sk)` at rest, the tree row's sentence,
   the Extrude's volume, and what clears a false failure (Edit Sketch, the
   next rebuild, nothing). Then the same document unordered, 50 times:
   how many end with the false failure at rest (a count, not a time).
   *Go on if* the false failure at rest occurs only in orders where an
   answer asked with the older left-out set is taken after the history.
   *Stop with the table if* it occurs in any other order.
2. **`round2_free.tsv`.** The free sketch by all 19 routes, `on` and
   `off`, the transitive case and the feature that cannot pass on: the
   sentence at rest, what `failed_input` returns, and the walked-up stock
   against what `evaluated_inputs` lists. *Go on if* the only cells that
   are wrong are those where a feature on the walked-up stock failed and
   cannot pass its stock on. *Stop if* a cell that is right today would
   change, or if the sentence is made in `crates/engine` and cannot be
   put right from the app's readers: the engine is not this round's.
3. **`round2_readers.tsv`.** Every reader of a sketch's supports in
   `app/src` (file, line, what it decides) with one word each: takes the
   helper, or keeps the stored author and why (your stage 2 list did
   this for the model; the delete plan keeps the author).

## Then the repair

- (f) held where the answer is taken, or where it is asked: your choice,
  said with its reason. If where it is asked: the counts of
  `jobs_at_opening` do not change (law V (e); the needless checks are
  stage 3's and are not moved about in this round).
- (a), (c) in the app: its readers take the stock from the model's
  helper. If that makes a function of the model public, it is one
  function, with the sentence that says what it answers.
- The cell's assertion goes back to `build_failure(sk)` at rest, and a
  table generated from the list of orders holds (f): each order, the
  row's sentence and the Extrude's 300 mm3. A cell for the free sketch
  that waits. Each fails with its part of the repair taken out; show the
  panic lines.
- One hidden window, before (`95290bca`) and after: the walk-up document,
  the failing Fillet added, the tree's sentence for Sketch 1 read without
  opening it, ten times each: how many say "is gone".

## Stop and report instead of deciding

- a sentence that a test on `main` fixes would change;
- a recorded volume or a built row of a tracked part changes;
- (f) cannot be held without sending a job more at an opening;
- anything under `vendor/` or `crates/engine/` would have to change.

## Runs (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; offline; release)

`cargo test --release --offline -p solid -- editor_entry:: refresh:: combine:: history::`;
the seven guards
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
`cargo test --release --offline -p solid-model --test projection_history`;
`tools/gate/demos.sh`. If a file under `crates/model/src` changes, say
so in the first line of the report: the model's whole crate on the
merged tree is then mine, on the node, and you need not spend the
hundred minutes again. `main` has moved (the status bar's wording branch
is in): do not merge it in; the meeting is made after this round.

## Hand back

`report3.md` in your report folder and your last message the same text:
the three tables' summaries and whether each go-on condition held; what
(1) and (2) were, against my guess; the repair and where; the commits;
the tests and each take-out's panic lines; the window's two counts; the
runs (exit, passed, failed, ignored, seconds); what you did not run;
`git status --short` (empty). Times from `date`.

## As before

Keep `progress.md` and the tables in your report folder; commit as you
go; write nowhere else outside the worktree. The app's binary has no
`--help`: a bare `solid`, `solid --help` or an unknown flag opens a real
window on the owner's screen; hidden private windows only
(`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, `SOLID_DATA_DIR` and
`SOLID_LOCK_DIR` of your own), each ended with the remote client's
`quit`. Never a bare `patch`; never `kill` or `pkill`.

**Run every command in the foreground and wait for it in the same
turn.** A cargo run started as a background task and then "waited for"
ends your whole run and stops the task. A long run is one foreground
command with its output sent to a file in your report folder; read the
file's last lines when it returns.
