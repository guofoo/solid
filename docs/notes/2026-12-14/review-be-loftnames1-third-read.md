# Review BE, third read of `loftnames1` (to the reviewer of the first two reads), 2026-12-14

Round 3 is in. The same job as before, read-only: you repair nothing and commit nothing.

    worktree: /Users/edwardtan/git/solid-new/.worktrees/audit   (now on `trial/loftnames1`, `2350ad46`: `main` with the branch's head `a1ba5a51` merged)
    report: the same `report.md`, a new part headed "Third read"; new evidence under `third/`

The engineer's hand-back is `docs/notes/2026-12-14/loftnames1-round3-handback-opus.md`,
its instructions `loftnames1-round3-message.md` beside it, the ruling decision N-341 (all in
the main checkout, `/Users/edwardtan/git/solid-new`). `git diff 81c5c76d..a1ba5a51` is the
round, with a merge of `main` in it; `git log --oneline 81c5c76d..a1ba5a51` names its
three commits.

## What to settle

1. **Your finding.** By your own steps on hidden windows: the patterned Loft, a Fillet
   and a Chamfer on the 20 mm edge of copy 2, the pattern moved, saved, reopened: the
   finish where it was, nothing said on opening, the second save byte for byte the first.
   The same on a mirror and on joined copies. Your regression is in the branch as you
   wrote it: confirm it is, and that it fails with `old_loft` as it stood at `81c5c76d`.
2. **The rule turned round** (N-341, 1): a name on a Loft is old where no parent of it is
   a "section". Try to break it both ways: a name of this build taken for old (a copy of a
   copy, a Mirror of a Pattern, a Pattern of a part that holds the Loft, an edge whose two
   faces are sides of different copies, an end of an edge); and an old name taken for new
   (files written by the tag v0.34.4 and, if you can make them, by older forms: do they
   still open as the tag opens them, with the sentence about the stored point, and save
   byte for byte?). The engineer says no old form carries a section parent, from reading
   the code's history: check that claim where you can.
3. **The holders.** `crates/model/tests/loftcopies.rs`: the property test (8 bodies, 315
   names: every name the build gives is read back equal) and the table (8 ways a Loft's
   face arrives in a body by 11 kinds of reference, 88 cells). Are the expected places
   found by geometry of their own and not by asking the code under test? Put rule 1 out
   and count. Name a way of arriving that the table lacks, if there is one, and try it.
   Your two unit tests of the unproved side are in (`be_unknown_side_is_never_guessed`,
   `be_collapsed_rectangle_has_no_unique_line`): each fails with its guess put back?
4. **What the engineer left open**, outside its round: where two copies are joined and
   the result cuts a block, a stored end at the copy's side is named without the copy's
   instance (2 of 7 stored-end cells; they reopen right). Can that name be read as another
   copy's side: move the first copy into the block too, save, reopen: does the end land on
   the right side? A wrong part here is a finding; "cannot say" is not.
5. **The changelog's piece** for this branch: true as written, the limits it lists
   included?

## Runs (release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; count and seconds)

- **The app's whole crate on the trial**, once, started at the beginning as a task
  beside your reading (about two and a half hours):
  `cargo test --release --offline -p solid --no-fail-fast`. Since decision N-342 no branch
  that changes an answer the engine gives the window is merged without it; this branch
  changes names. `main` has no test known red today: a failure is the branch's until you
  show the same on `main` (`git worktree add --detach` of your own for the comparison,
  removed afterwards).
- The model's `loftcopies`, `loftsides`, `loftnames`, `refsay`, `refgone`, `finish_ties`
  and `every_tracked_part_round_trips`; the engine's whole crate. The model's whole crate
  was run by the engineer on `a1ba5a51` (900 passed) and is not asked again.
- `tools/gate/volumes.sh`; `tools/gate/demos.sh`, all of it, **as it stands**: the
  scripts are run unmodified (decision N-343: their own liveness test and fallback stop
  are within the rules for the windows they start).

## The report

Its first line is "Clean by N-101" or "Not clean" and which (N-284). Then what you
settled on each of the five, with figures; the put-backs with counts; the runs; every
probe you did not run. This is the third read: a finding of the same class as the first
two (a name of this build not read back, a side given another's name) sends the work to
a fresh engineer (N-103), so say plainly whether a finding is of that class or another.
The piece is for v0.34.6 now (N-344): no tag waits for this read.

Every hidden window ended with the remote client's `quit` and seen gone; never `kill` or
`pkill`; the tree clean and nothing of yours running at the end. The house rules you
were given bind you as before; two lines were added to them today (the app's source
guards; the demo scripts run as they stand).
