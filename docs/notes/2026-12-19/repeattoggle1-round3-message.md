# repeattoggle1 round 3: Suppress and Resume put no mark on and take none off (message to its agy engineer), 2026-12-19 (decision N-525)

Review CG's second read of `21b741ee`, on its trial merge with `main`,
is **not clean on one finding**, and it is a loss of work `main` does
not have. The report, whole, is in your report folder as
`review-cg2-report.md`; its tables, probes and parts are in
`review-cg2/` beside it (the parts are named `.solid.unchecked`: copy
one to a name ending `.solid` in your own folder before you open it).
Read the report first.

**What held:** the first read's two sets, all five rows each, for
Linear and Mirror, to hand figures and by sections; 140 inserts (50
built on `main`, 133 on the trial, the 50 unchanged in volume and
place); 640 toggles with one-step Undo, Redo, Save and reopen; 387
tracked repeat parts; your six take-outs red; your two stage-2 tables
row for row.

## The finding

With the repeated feature suppressed, changing Whole body loses picks
that work, and the damaged pick is saved.

- Shortest: `review-cg2/results-bad73086-seedhole.solid.unchecked`. A
  plate 100 × 100 × 10; Hole 1 Ø10, 4 deep; Linear Pattern 1 of the
  whole plate, twice at 88; Hole 2 Ø3, 4 deep on Hole 1's floor.
  Suppress Hole 1, untick Whole body, enable Hole 1. `main`: 100000 −
  209π = 99343.407 mm³, floors at 6, 2, 6. The trial: 99371.681 and
  "Hole 2: the floor of Hole 1 is gone", with the floor there. The
  saved files differ only in Hole 2's pick: `instance 0` is gone from
  it.
- Round trip: `review-cg2/results-bad73086-pause-pre-line23.solid.unchecked`.
  Suppress Union 1, tick Whole body, untick it, enable Union 1: the
  Chamfer on Extrude 2 is lost (102304 where 102303; Mirror 101536
  where 101535).
- Of the reviewer's 96 documents `main` builds 96 after re-enabling,
  the trial 48: the same eight rows in each of six arrangements
  (`review-cg2/review2-pause.tsv`).

## The cause, as I read it on your head (check it)

`crates/model/src/document/history.rs`, `repeated_items_for_insert`:
in feature mode the walk returns an empty set at a suppressed row
(line 609), where whole mode takes the subtree whatever is suppressed.
So `rewrite_picks_for_whole_body_toggle` sees the suppressed feature
leave the repeat's reach and strips its mark. Line 436 also reads
`suppressed`, on the repeat itself, at an insert.

## Law R (f) (N-525)

This is N-502's own rule, which I gave you for another case: **a rule
of the document cannot depend on which rows stand.**

- (f1) What a repeat reaches is read from what the repeat repeats, as
  if every row were on. Whether a row is suppressed, rolled back,
  failed or left out is never a condition of a mark.
- (f2) So Suppress and Resume put no mark on and take none off: **the
  document after Suppress, a change of the repeat, Resume is the
  document after that change alone, byte for byte.**
- The rest stands: a pick with a copy's mark is never touched; nothing
  is inferred on reopen; one step of Undo.

## Measure first (nothing committed)

`round3_off.tsv` in your report folder. Documents: the reviewer's 96,
its two named above, and your own stage-2 documents. For each:

- the row that is off: the repeated feature; a row under it in its
  chain; the repeat itself; the later row that carries the pick; and
  the same four rolled back instead of suppressed;
- the change made while it is off: Whole body on to off, off to on, on
  to off to on; Keep original off to on and on to off (Mirror); the
  repeat inserted while the row is off; the repeat removed alone;
- then the row on again.

Per cell, on your head and with the change: whether the saved document
equals, byte for byte, the one made by the same change with nothing
off; volume and place after the row is on again against that
document's, and against `main`'s where `main` builds (the reviewer's
tables give `main`'s). Also every place in the reach and in the
rewrite that reads a row's state, with its line, and what it becomes.

**Go on only if**, with the change: every cell is byte-equal to its
document with nothing off; every cell `main` builds is built to the
same volume and place; your two stage-2 tables are unchanged row for
row; one step of Undo restores each.

**Stop with the table** if a cell cannot be made equal without knowing
which rows stand; if anything outside `crates/model` must change; if a
sentence a test on `main` fixes would change.

## Then

- Commits: the model's change, the tests, the changelog (the Whole
  body sentence made true with a suppressed feature).
- Tests: the two replays by name, to the hand figures above and to the
  floors by sections; the table generated from the list of rows off and
  changes, asserting the bytes.
- Take-out: the `suppressed` test back at the walk, the named cells
  red; the panic lines.
- Runs on the final head (`export CARGO_BUILD_JOBS=4
  RUST_TEST_THREADS=4`, release, offline, one heavy run at a time):
  **the model's whole crate** (`cargo test --release --offline -p
  solid-model --no-fail-fast`); the engine's `absent_original_instance`
  and `exact`; the app's `patterns::` and the seven guards
  (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
  `tools/gate/volumes.sh`. The whole crates on the merged tree are mine.
- A window only if you need one: hidden and private, ended with the
  remote client's `quit`, never `kill` or `pkill` in any form. `solid`
  has no `--help`: `solid --help`, `solid` alone or an unknown flag
  opens a real window on the owner's screen. Never press Open, Import
  STEP, Save As or an Export.
- Do not merge `main`; I make the trial.

## Hand back

`report4.md` in your folder and your last message the same text: the
table with its counts against the go-on rule; the commits; the
take-out; the runs (exit, passed, failed, ignored, seconds); what you
did not run; `git log --oneline main..HEAD`; `git status --short`
(empty). Times from `date`.

**Run every command in the foreground and wait for it in the same turn;
no background tasks.** If a command is refused by your permission mode,
do not end the turn on it: note it in your report and do the step
another way, or leave it out and list it. Read nothing outside your
worktree and your report folder with your file tool: such a read is
refused and ends your run. No change under `vendor/`, `crates/engine`
or `app/src` beyond a test. The other rules at the end of your brief
bind you as before.
