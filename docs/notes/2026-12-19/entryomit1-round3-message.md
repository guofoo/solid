# entryomit1 round 3: a sketch no feature uses reads what it reads when one does (message to its agy engineer), 2026-12-19 (decision N-524)

Review CH read `bde1a4fd` on its trial merge with `main` and is **not
clean on one finding**; a second has the same cause. The report, whole,
is in your report folder as `review-ch-report.md`; its probes, tables
and parts are in `review-ch/` beside it. Read the report first.

**What held:** the walk-up replays right by hand figure (300.000 at x 10
to 20 and at 20 to 30) and in 20 hidden windows; six take-outs red; 0 of
120 unordered orders wrong at rest where `main` has 120 of 120; the 42
counts of jobs at an opening equal to `main`'s; (g) refreshes once and
does not loop; every save equal to `main`'s byte for byte.

## The two findings

1. A free sketch follows Box 1's front/right edge. A built Cut removes
   that edge; a failing Fillet (r 200, all edges) sits on the Cut.
   `main` says, truly, "… is gone. Press Edit Sketch, click the lost
   curve, then press Delete to remove it". Your branch says "(waiting
   for Fillet 1)" and "Press Use Pick, then click the new flat face".
   With an Extrude on the same sketch your branch says "is gone": one
   row reads two ways. The same with a built Fillet r 1 that rounds the
   edge away and a failing Chamfer 200 above it.
2. A free sketch follows Box 1; Fillet 1 (r 200, fails, passes its
   stock on) is on Box 1; Intersect 1 (disjoint, fails, cannot pass) is
   on Fillet 1. The used row waits for Intersect 1, which is law V
   (c); the free row waits for Fillet 1, which the history left out.

## The cause, as I read it on the trial (check it; if it is otherwise, say so in the table)

`app/src/combine.rs`, `failed_input` and `evaluated_inputs`: for a row
no history covers the app walks on its own. `evaluated_support_ids`
gives the top of the stock chain whatever was left out, and the loop
then goes down to the deepest failed input. The model's own walk,
`failed_support` in `crates/model/src/document/history.rs`, has both
halves the app's lacks: a failed feature the history left out is
stepped through to its stock and never named, and the first failed
feature that was not left out is named (or what its own row waits for).

## Law V (h) (N-524)

- (h1) What a sketch waits for, or that it waits for nothing, is
  answered in one place, the model's, from a history's answer (its rows
  and its left-out set). The history's walk and the app's readers both
  ask it. The app keeps no walk of its own for a followed edge.
- (h2) So a sketch no feature uses reads what it reads when a feature
  uses it: the same state on its row, the same sentence, the same
  advice, at rest and after Edit Sketch.
- (h3) A feature the history left out is never what a row waits for
  (law V (b)).
- Nothing else moves: (f), (g), the counts of jobs at an opening (law V
  (e)), every sentence a test on `main` fixes.

## Measure first (nothing committed)

`round3_routes.tsv` in your report folder: every route of your list
(the 19 and the 3) and these, each used and free, on your head and with
the change:

- walk-ups through Chamfer, Shell, Hole and an empty Cut (the reviewer
  ran them; right today);
- the edge truly gone by a built feature, under a failing feature that
  passes its stock on (the reviewer's two documents) and under one that
  cannot;
- a failure that passes its stock on below one that cannot, and above
  it;
- not run by the reviewer: a rolled-back walk-up (the helper is called
  with an empty rolled set where the projection has the real one: say
  whether that is a third case of this fault); Mirror without its
  original, Pattern, Rib and a repeat as the failing feature.

Per cell: the row's text, the failure sentence, the advice, the bar
after Edit Sketch; the class it must have, stated by hand before the
run (clean / is gone / waits for <name>), and whether it has it; and
whether free equals used.

**Go on only if**, with the change: every free cell equals its used
cell; every cell has its class; the 42 counts of jobs at an opening are
unchanged; (g)'s refresh counts are unchanged; your 120 orders are
still 0 wrong.

**Stop with the table** if a used cell is wrong (that is the model's
history, and I rule it); if the change needs more than the model's one
answer and the app's readers; if a sentence a test on `main` fixes
would change; or if it does not come clean. This is the third round on
this class and there is no fourth mechanism: the reviewer measured that
taking the one line at `combine.rs` back to `main`'s puts both findings
right and leaves three free cells saying what `main` says today, and
that cut is mine to rule on your table, not yours to make.

## Then

- Commits: the model's, the app's, the tests, the changelog (the entry
  made true: a sketch no feature uses reads as one a feature uses).
- The test: a table generated from the route list, used and free,
  asserting free equal to used and each cell's class; the reviewer's
  two documents of finding 1 and the one of finding 2 by name.
- Take-outs: (h) out, the three named cells red; the panic lines.
- One hidden window before and after for finding 1's free sketch, three
  openings each: the row, the sentence, the bar after Edit Sketch.
  Hidden and private (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file
  path, `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` under your folder), ended
  with the remote client's `quit`, never `kill` or `pkill` in any form.
  `solid` has no `--help`: `solid --help`, `solid` alone or an unknown
  flag opens a real window on the owner's screen. Never press Open,
  Import STEP, Save As or an Export.
- Runs on the final head (`export CARGO_BUILD_JOBS=4
  RUST_TEST_THREADS=4`, release, offline, one heavy run at a time):
  **the model's whole crate** (`cargo test --release --offline -p
  solid-model --no-fail-fast`); the app's `law_v::`, `jobs::` and
  `editor_entry::` modules; the seven guards
  (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
  `tools/gate/volumes.sh`. The whole crates on the merged tree are mine.
- Do not merge `main`; I make the trial.

## Hand back

`report5.md` in your folder and your last message the same text: the
table with its counts against the go-on rule; the commits; the
take-outs; the window readings; the runs (exit, passed, failed,
ignored, seconds); what you did not run; `git log --oneline
main..HEAD`; `git status --short` (empty). Times from `date`.

**Run every command in the foreground and wait for it in the same turn;
no background tasks.** If a command is refused by your permission mode,
do not end the turn on it: note it in your report and do the step
another way, or leave it out and list it. Read nothing outside your
worktree and your report folder with your file tool: such a read is
refused and ends your run. No change under `vendor/` or
`crates/engine`. The other rules at the end of your brief bind you as
before.
