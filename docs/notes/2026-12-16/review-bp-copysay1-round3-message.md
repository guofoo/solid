# Review BP, third read: `copysay1` round 3 at `8659fe71` (message to the Codex reviewer of rounds 1 and 2), 2026-12-16

Your second read found `copysay1` not clean at `ad41f66d`: after a first loss a later
loss or a rename was not said ("Locating lugs removed … copy 3 of Linear Pattern 1"),
and a name containing "(owner removed)" lost those words ("Rails East"). Decision
N-410 ruled one law, **law M: a pick's words are made each time they are shown, by the
one maker, from records** (a row in the document by its kind and name now; a row that
has left by the name and kind recorded with the pick when it left, with "(removed)"
where the name stands), and allowed one optional key in the file to hold the record.
The same engineer built round 3. This is your third read. Read it as someone who
expects the record itself to be wrong somewhere.

The first line of your last message is **"Clean by N-101"** or **"Not clean"** with the
class of the fault (N-284). Clean means: no loss of work, no wrong part or number. A
review judges its branch (N-322): a fault `main` has too is listed apart.

## Where

- The worktree you are in, `/Users/edwardtan/git/solid-new/.worktrees/new/trialA`, is on
  `copysay1` at `8659fe71`, clean. Round 3 is `ad41f66d..8659fe71`: `d2f9b3c6` (a merge
  of `main` at `2f35e91b`, which brings the Loft repair `091c1645`), `4671813e` (the
  tables, on the unrepaired code), `fed9bab6` (expectations for a whole part's
  deletion corrected), `09f890f0` (the repair), `8659fe71` (the changelog).
- Read in the main checkout, `/Users/edwardtan/git/solid-new` (never edit it):
  `docs/DECISIONS.md` row N-410; `docs/notes/2026-12-16/copysay1-round3-message.md` (what
  the engineer was asked); `docs/notes/2026-12-16/copysay1-round3-handback-codex.md`
  (what it says it did).
- Your folder as before; this round's report is `report3.md` in it.
- The engineer's records:
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/copysay1-r2/round3/`.

## Law M as built

- Each pick keeps, beside `removed_owners` (id and last name), a new
  `removed_repeats`: id, last name and kind of each repeat that has left
  (`crates/engine/src/names.rs`). `Document::remember_removed_names` adds to both at
  every loss, a loss after an earlier one included, and refreshes the saved sentence
  for older readers. `face_words` takes a repeat from the document if it is there and
  from the record if it is not, and writes "(removed)" after the name.
- The file (`crates/model/src/file/names.rs`): the key `removed_repeats`, a list of
  `[id, "name", "kind"]`, written only when not empty; six spellings for the kinds;
  the version is unchanged. On reading, an entry whose kind is not one of the six,
  whose id has no entry in `removed_owners` with the same name, or whose id comes
  twice, **refuses the file**.
- The saved sentence is used only where the records cannot answer (an older file
  with a repeat gone and no record of its kind), and is then said whole.
- 1,707 earlier expected sentences changed, all by the mark moving from the end of
  the sentence to the name ("copy 3 of Locating lugs (removed) wall").
- Said to be still open: an older file with one repeat of a chain already gone and
  unrecorded keeps its old sentence after a second loss; an old grid can say "copy
  202"; the original's own pick is `removealone1`'s.

## What to do

**1. Replay your two findings** by your own steps and scripts of the second read, on
hidden windows of this build, each saved, reopened and read: both nestings (the
mirror removed, the pattern renamed "Locating lugs" and removed; and the other way
round); the whole-body repeat whose Hole is removed and whose pattern is then
renamed; the pattern named "Rails (owner removed) East", and one named "(owner
removed)" alone. Then the first read's: the grid ("row 2, column 2"), the rename
before removal, Undo and Redo across each, a count lowered.

**2. Take each piece out alone** and see the tables fail on content: the kind
recorded (store another); the second loss's record; the record's use (the saved
sentence used where a record exists); the key ignored on reading; the key not
written. Restore each time.

**3. Read the tables against the law.** 2.2 million readings over 88,002 sequences:
what are the eight chains and the nine names, and what is not among them (a chain
of three repeats; a repeat of a repeat's original and of its copy; a mirror of a
mirror; a pattern across parts; a sketch-driven pattern; a Hole on a copy that is
itself patterned)? Are the expected sentences written by hand from names kept apart
from the document, or made by the maker under test? "Identical complete files
shared panel evaluations": does a shared evaluation hide a row that differs? Do the
readings include the file's bytes after Save, reopen, and Save again?

**4. One step to the side.** Yours to choose; this is where I would look.
- **The file's new key, at its edges.** A file whose `removed_repeats` holds a kind
  this build does not know, a name that differs from `removed_owners`', an id not in
  `removed_owners`, the same id twice, an entry of two or four parts, an empty list:
  each refuses the whole file (as I read the code). What does the window say, and
  is any of them a file **this build can itself write** (a rename, a removal, an
  Undo, a Redo, a second loss, a Save between them, in any order)? A file refused
  that the build wrote is loss of work. And the older builds: a file with the key
  opened on `main`'s build and on `v0.34.5`, changed and saved there (the key is
  dropped, with a warning), then opened here again: every sentence, and nothing
  refused.
- **A repeat that is only a slot.** `remember_removed_names` records a leaving row
  when it is the item of a face or of a face's parent; a repeat is recorded as a
  repeat when it is also in a slot. Is there a pick whose copy names a repeat that
  is in a slot and is the item of no face or parent (an end of an open chain; a
  point of a Hole on a copy; a dimension to a copied bore's rim)? Remove that
  repeat and read the words.
- **Order and group.** Two repeats of one chain removed in one Delete; in one group
  with a rename between; one removed, Undo, the other removed, Redo refused; the
  same row removed, restored by Undo and removed again (one record or two; the name
  of which time); a repeat removed, another row given its old name; a part
  deleted with everything in it (the corrected expectations of `fed9bab6`: is "Pick
  a flat face" still said where a face can be picked?).
- **The sentences that moved.** The 1,707: three chosen from each of the five
  tables, read against the old and the new, each still true of its document. The
  ordinary edge's notice in `refgone`, which the engineer first changed and then
  put back: the same words as on `main` for an edge on no copy.
- **Everything that shows a pick.** The bar, the caption, Properties, the picked
  edge's line of a Fillet and a Chamfer, a failed feature's reason ("… is not there
  because … failed"), a dimension's name, a plane's and a sketch's lost support:
  each for a pick on a copy whose repeat has left, each the same words.
- **Bodies.** The Loft repair came in with `main`: nothing here touches a build, but
  confirm the 84 distinct files of the engineer's comparison against your own
  parts: failures, exactness and volumes the same on this build, on `main`'s and on
  `v0.34.5`.
- The changelog's piece against what you see, its "still open" above all.

## Runs (yours: what this round touched)

Export `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` first; every cargo command offline and
release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- the model's tables of this branch by their test programs (`--test copykept` and
  the others the round touched: your list from `git diff --stat ad41f66d HEAD`), not
  the model's whole crate (the engineer ran it at this head: 923 passed, 0 failed,
  4 ignored, 6,524 s)
- `cargo test --release --offline -p solid-engine --no-fail-fast`
- `cargo test --release --offline -p solid -- patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources::copy_words:: refresh::tests::health_table::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- the model's `every_tracked_part_round_trips` and its file round-trip tests, by
  filter
- the demos that pattern, mirror or drill, by `tools/gate/demos.sh <files>` (your list).

**Not yours:** the app's whole crate, the volumes and the whole demos gate: they are
running on this head merged with `main` on another machine as you read.

## Report

Write `report3.md` in your folder as you go, and make your last message the report in
full: the first line as above; each finding with its steps, what you read, the saved
file's content and what `main` does with the same steps; what held; the take-outs
with their failing lines; your reading of the tables; the runs as a table (command,
exit, passed, failed, ignored, seconds); every probe you did not run; the end state
(`git status --short`, windows started and seen gone, what is still running).

## Rules (as before; the ones that bite)

- Commit nothing. Change nothing outside this worktree and your folder. A take-out is
  restored before the next thing.
- The app is started only hidden and private: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
  file path, and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of its own. The `solid` binary has
  no `--help`: `solid --help`, `solid` alone or any unknown flag opens a real window on
  the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export STEP,
  and never Save a document with no path.
- End every window with the remote client's `quit` and see it gone; never `kill` or
  `pkill`. A driver that may be stopped quits its window on the way out. Other `solid`
  processes on this machine are not yours: leave them.
- No sleep as a wait: wait for something observable, up to `tools/gate/hang-seconds`.
- A run of more than a minute is a task you can stop, never detached.
- This shell has about 550 aliases: never type `patch` bare (use `git apply` or
  `/usr/bin/patch`), and no short bare word as a command or a helper's name. In zsh write
  `"${b}:path"`, never `$b:path`, and quote globs.
- No web request. No installs.
- Times in the report come from `date`.
