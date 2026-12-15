# loftnames1, round 4 (to the engineer of the branch), 2026-12-14

The third read is in: **your repair of the names holds on every count** (the six replays
byte for byte, 315 names, 88 cells, ten more bodies of the reviewer's with 480 names,
your three put-backs, the tag's files). One finding of another kind holds the branch.
The ruling is decision N-349 in `/Users/edwardtan/git/solid-new/docs/DECISIONS.md`; the
report is `docs/notes/2026-12-14/review-be-loftnames1-third-read-report.md`, its evidence
under `docs/notes/2026-12-14/review-be-evidence/third/` and whole in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-loftnames1/third/`
(read and copy; change nothing there).

    worktree: /Users/edwardtan/git/solid-new/.worktrees/reviewB   (branch `loftnames1`, head `a1ba5a51`)

## The finding

Open the reviewer's `grid.solid` (four Lofts, a Linear Pattern in two directions) and
pick the side of the copy in the second row and second column: "Selected the side of
Loft 1, **copy 202** of Linear Pattern 1 along Line 2". The same on its edges and in a
Chamfer's Properties after Save. The engine numbers a grid's copies by a slot, row times
200 plus column (`Repeat::slot`, `crates/engine/src/lib.rs`), and `copy_label`
(`crates/engine/src/pick_words.rs`) prints the slot plus one as an ordinal. `main` says
the same of a cap and of any feature's face in a grid; it could not name a Loft's side or
its edges at all, so on those picks the number arrives with your branch.

## The repair (N-349)

1. **A repeat says how its copies are named.** `RepeatName` (built in
   `crates/model/src/document.rs`, `repeat_name`, and in `crates/engine/src/exact.rs`)
   gains what it needs for a grid, and `copy_label` says **"the copy in row 2, column 2
   of Linear Pattern 1"**: the words the pattern's own panel uses
   (`app/src/patterns.rs`, "The copy in row {}, column {},"). One direction, circular and
   mirror keep their words.
2. **The stored slot does not change and no file changes a name.** Only the words.
3. **One function in the engine knows the stride**: the panel's `slot / 200` and
   `slot % 200` go through it.
4. **For every feature**, the cap included: the function is shared.

## The table

The kinds of repeat (one direction; a grid of 2 by 2, 2 by 3 and 3 by 2; circular;
mirror; a pattern of a pattern; a mirror of a grid) by the picks (a face of an Extrude's
copy; a Loft's cap; its side; an edge between cap and side; an edge between two sides) by
where the words are read (the selection's words; a finish's Properties or row; the
stored description after Save and reopen). Each cell against **words typed by hand from
where the copy stands** (the row and column from the cell's own place in the pattern,
never from the slot). The reviewer's `grid_words.rs` and `gridFailure.rs` are its start
(N-029). Put-back: the ordinal again, and the cells of the grids fail on "copy 202".

## Also

- **A file of the tag with "copy 202" in a stored description** (the reviewer's
  `capV344` folder has one): what does the window show after opening it on your build?
  If the old words stay until the finish is touched, say so in the changelog's limits.
- A recorded line anywhere in the tests that carries a grid's ordinal changes on purpose:
  list each with its old and new words. (`crates/engine/tests/finish.rs` holds
  `copy_label`'s unit cases; I found no "copy 2xx" in the recorded tables.)
- **The changelog's piece:** it gains the grid's words; and the reviewer found two
  sentences untrue of the tag: "before" in the opposite-edge example describes an earlier
  state of this branch, not a release (the tag stores a side finish by a point and can
  jump at the move itself). Say what is true of the tag.
- `git merge main` first (notes and the changelog have moved; keep both sides).

## Runs (release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; count and seconds; each long one a background task you can stop)

- The engine's whole crate; the model's `loftcopies`, `loftsides`, `loftnames`, `refsay`,
  `refgone`, `finish_ties`, `every_tracked_part_round_trips`; the new table.
- Words the engine gives the window (decision N-342): **the model's whole crate and the
  app's whole crate, once each on your final head** (`cargo test --release --offline -p
  solid-model --no-fail-fast`, then `-p solid`; about an hour and a half and three hours
  beside other work; one after the other, not together).
- The guards that read the sources (the house rules give the command; three lines were
  added at the end of `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`
  since your last round: the guards, the demo scripts run as they stand, and this
  shell's aliases, so no short bare word as a command or a helper's name).
- `tools/gate/volumes.sh`; `tools/gate/demos.sh`, all of it, as it stands.
- On a hidden window of the release build: the reviewer's grid picks (`grid.py`,
  `grid_sides.py`) and one finish saved and reopened.

## The hand-back

At most 300 words and the table's counts: the head and commits; `RepeatName` as built and
the one function of the stride; the table (cells; what failed before); the put-back;
the tag's file; the recorded lines that changed; the runs; what was not run; the tree
clean and nothing of yours running. This is the first round on this class and a small
one: the words, in one place, for every feature.
