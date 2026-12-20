# chamfersize1 round 4, what it still owes: two model tests the node found red on round 3's head (message to its agy engineer), 2026-12-19 (decisions N-522, N-529)

Your round 4 is taken as it stands on its own table: 0 lost, nothing
caught on head let through, the tracked parts byte for byte. I am
reading your facade commits now. One thing is owed first, and the gap
was in my brief, not in your work: its run list for the model had two
binaries.

**What the node found.** The whole run of round 3's head on `main`
(the Mac mini, with the kernel's tests) is red in the model's crate on
two tests that neither round 3's engineer nor its reviewer had run.
`main`'s own code passes both on the same box. The excerpts are in your
report folder: `node-l2091-model-failures.txt`.

1. `crates/model/tests/chamferend.rs:404`, `finishes_up_to_a_wall`: of
   116 rows of removed volume, 24 Chamfer rows on a conical Loft or a
   torus arc differ from the recorded table in the sixth decimal (for
   example 5.655766 against 5.655767, 90.575731 against 90.575736,
   2.035175 against 2.035182), every one still exact.
2. `crates/model/tests/loft_grids.rs:696`,
   `old_points_finish_their_own_rim_and_a_fixed_sketch_stays_fixed`: a
   Chamfer of 1 at (−8, 0, 0) on a Loft's rim, expected exact at
   17115.181897 mm³; round 3's head gives 17108.249129, and the log
   does not say whether it is exact.

## Do, in this order

1. On your head: `cargo test --release --offline -p solid-model --test chamferend --test loft_grids`
   (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`). Say what is red
   now.
2. **A table, `owed_rows.tsv`,** one row per differing figure: the hand
   figure (by your own arithmetic or quadrature, said how, converged to
   more digits than the row shows); `main`'s figure; your head's
   figure; which is nearer; and which part of the branch moves it,
   found by taking each out alone in a private copy (the ball's radius
   for an edge that is not at a right angle; the rail measure; (d1),
   (d2), (d3)).
3. **The Loft's rim** apart: the angle between the two faces along the
   rim; the hand figure for a Chamfer of 1 measured along each face;
   whether 17115.181897 is the right-angle figure, which is the fault
   this branch repairs; whether your body is exact; and if it is not
   exact, which rule refuses it and what a person then gets.

## The rules for what you find

- A recorded figure changes only with its hand figure beside it, in
  the test's own comment and in the report, and only towards the hand
  figure. A row that moves away from it is not re-recorded: stop with
  the table.
- If the rim's Chamfer was exact and right on `main` and is not exact
  now, it is a lost cell of your own go-on rule: recover it within
  (d1) to (d3) as ruled, add it to your population, or stop with the
  table. No tolerance changes.
- If the rim's figure on `main` was the wrong one and yours equals the
  hand figure, the test's expectation is corrected with the hand
  arithmetic beside it, and the changelog says in a person's words
  that a saved Chamfer on such a rim now builds to another size (it is
  the case N-445 named).

## Then

- Commits: a facade change, if there is one, as commits of its own
  first; then tests; then the changelog.
- Runs on the final head: **the model's whole crate**
  (`cargo test --release --offline -p solid-model --no-fail-fast`);
  and, only if the facade or the engine changed again, the engine's
  whole crate, `tools/gate/volumes.sh` and the facade's whole crate
  last.

## Hand back

`report-owed.md` in your folder and your last message the same text:
what was red on your head; the table; the rim; what you changed and
why; the runs (exit, passed, failed, ignored, seconds); what you did
not run; `git log --first-parent --oneline 9c3f1dfd..HEAD`;
`git status --short` (empty). Times from `date`.

**Run every command in the foreground and wait for it in the same turn;
no background tasks.** If a command is refused by your permission mode,
do not end the turn on it: note it in your report and do the step
another way, or leave it out and list it. Read nothing outside your
worktree and your report folder with your file tool. Under `vendor/`
you change only `vendor/csg_brep_model`. The other rules at the end of
your brief bind you as before.
