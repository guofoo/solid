# exact2, a follow-up: the notes are not rewritten; take `main` in

To the engineer of `exact2`, on the same branch and worktree (`.worktrees/v015`, head
`5d48141f`). Your hand-back is with a reviewer who wrote none of it (review Z; it
reads `5d48141f` and is told of this follow-up). Two things come as further commits.

## 1. Nothing under `docs/notes/` is rewritten (decision N-122)

Commit `4a622cc5` rewrote 126 tracked parts, 99 of them under `docs/notes/`
(reviewers' and by-hand sessions' parts). The brief asked for "the tracked files that
change" and the test that every tracked part round-trips forced it: the brief's
error, not yours. But the notes are the record of what a designer's or a reviewer's
file was (the 8e-11 you measured is in one of them), and they are the only real old
files the repository has.

- Put every `.solid` under `docs/notes/` back to what `main` has
  (`git checkout main -- docs/notes`; check that nothing else of yours lives there).
- The product's own files stay rewritten: `tools/gate/parts`, `samples`, and the
  fixtures under `crates/model/tests` that are not kept old on purpose. Say which
  fixtures are kept old on purpose and leave those as `main` has them.
- `every_tracked_part_round_trips` (`crates/model/tests/sketch_file_roundtrip.rs`)
  then holds two rules, by where a file is:
  - a product file opens and saves to its own bytes, as today;
  - **an old file (everything under `docs/notes/`, and the fixtures kept old)**
    opened and saved: every stored number moves by less than 0.000001 mm; nothing
    else in the file differs (compare the two documents field by field with the
    numbers masked, not by eye); the freedoms, the redundant list and the failing
    list are what they were; and a second open and save writes the first save's
    bytes. The test prints how many files of each kind it held and the largest move.
  With ruling 3 or ruling 4 taken out the old-file rule must fail on some file: say
  how many.
- The corpus tests of your own that read the notes' parts: say which expectation, if
  any, moved because the files are old again.

## 2. `git merge main`

`main` now holds `cpaxis` and `fillet2` (if `git log main --oneline | grep "Merge
fillet2"` shows nothing yet, it is minutes away: wait for it rather than merge
twice). `fillet2` brought `crates/model/tests/lever_fillet.rs` with the lever's
volumes held to `LEVER_VOLUME_TOLERANCE` = 0.01 and a comment naming you: turn that
one constant to 0.001 and show the eleven levers hold (the worst, beside its hand
figure). If any does not, say which and by how much; do not loosen it back without
saying. `fillet2` also takes file version 44; you change no version.

## Runs, once, one at a time

Build every target; the model's whole test crate with `SOLID_SKETCH_COMPARE=1`; the
engine's tests; the app's whole test crate; `tools/gate/volumes.sh`;
`tools/gate/demos.sh` on every demo. All the rules of your brief stand.

About an hour. Hand back by SendMessage to "main", at most 200 words, leading "Can
this be merged: Yes" or "No": the commits; the files put back (count) and those still
rewritten (count, by folder); the two rules of the round-trip test with their counts
and the largest move; what fails with ruling 3 and with ruling 4 out; the lever's
eleven at 0.001, the worst; what met in the merge; the runs with counts.
