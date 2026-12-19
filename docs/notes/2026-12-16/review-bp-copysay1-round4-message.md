# Review BP, fourth read: copysay1, round 4 (message to the Codex reviewer), 2026-12-16

Your third report ("Not clean": a record that is not the pick's and a file Solid
then cannot read back; a record that cannot be read moving a Chamfer to another
bore; a sentence this build wrote taken apart on its way back from an older build)
went to the engineer as decision N-421, with two clauses of law M. Its round 4 is
in: `copysay1` at `86f62933`, two commits on the `8659fe71` you read. Read it again,
in the same worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/trialA`, clean
at `86f62933`), with your folder as before; this read's report is `report4.md` in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-copysay1/`.

Read first, in the main checkout (`/Users/edwardtan/git/solid-new`, never edited):
- `docs/DECISIONS.md`, row N-421 (the two clauses) and row N-430 (this round in).
- `docs/notes/2026-12-16/copysay1-round4-message.md`: what the engineer was asked.
- `docs/notes/2026-12-16/copysay1-round4-handback-codex.md`: what it says it built,
  its tables with what was red before, its take-outs, its windows, its runs. Its
  evidence is in
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/copysay1-r2/round4/`.

## The clauses you are judging against (N-421)

**Law M (b): a record never undoes its pick.** An entry of `removed_repeats` that
cannot be read, or that is not the pick's, is left out by itself; the pick keeps
its names, its faces and its place, and the part is the part it was; the opening
says so and Save does not write the entry back. And what this build writes, this
build reads back whole: the two keys are kept in step at every change.

**Law M (c): a sentence this build wrote is said as it was saved.** Where no
record of a repeat's kind is left but `removed_owners` names a row that has left
and the saved sentence says that name followed by "(removed)", the sentence is
said whole: nothing cut, no second mark. The old cleaning (N-254) stays for the
files it was made for.

## What the engineer says it built

- *M (b):* `removed_repeats` is read apart, after the live rows, the faces and the
  ends are known. An entry stands only with a slot of the pick whose row has left,
  a name equal to `removed_owners`' and a kind this build knows. An id twice loses
  both entries; a key that is not a list loses the key; the other entries stay.
  The opening names the holder; Save leaves the unusable entries out. A loss now
  replaces the owner's entry and writes the repeat only for a slot of the pick,
  clearing a stale one. The file's version is unchanged.
- *M (c):* where a slot's row has left, its kind is not on record and its recorded
  name stands whole in the sentence (at the start or after a space) followed by
  " (removed)", the sentence is given back as saved, a clause naming a bordering
  face included. It says two limits and lists them in the changelog: once the kind
  is lost, later renames and losses do not change that sentence; and damage to a
  pick's older fields still falls back to a stored point or plane (`main`'s).
- *Tables,* red before: nine holders by 13 bad or mixed records, 117 of 117;
  returned files with only the key dropped, 58,192 of 106,772 readings; your four
  older saves, 6 of 8; three repeats and a mirror of a mirror, 30 of 55 returned
  readings; and every distinct file of the 88,002 sequences opened, compared and
  saved again (33,378 files, none wrong before or after).

## What I ask of this read

1. **Your three findings first, by your own steps, in windows,** the older builds'
   part on your private builds of `main` and `v0.34.5`: the bar, the rows, the
   volume, the saved file's two keys.
2. **Each repair put back** (five take-outs are listed): yourself, each alone, and
   see the tests fail on content.
3. **One step to the side.**
   - *Records the 13 do not have.* An entry whose id is a row of another kind (a
     sketch, a part, a plane); a pick with `removed_repeats` and no
     `removed_owners` at all; `removed_owners` itself damaged beside a good repeat;
     an empty list; an id that is a slot only through a parent, only through an
     end; the same record on two picks of one holder; a record on the pick of a
     row inside a pattern that is itself removed. For each: the bodies against the
     same file without the key (failures, exactness, volume), the opening's words,
     Save, reopen.
   - *Written is read, off the table's road.* A row that leaves, comes back by
     Undo, is renamed and leaves again; two rows lost in one delete; "only" against
     a delete with its children; a rename of the holder; Save between each step
     and reopen: no opening note, the two keys in step, bytes equal on the second
     Save.
   - *The test of "this build's sentence".* It looks for the recorded name whole,
     followed by " (removed)". Try names that are the beginning or the end of one
     another ("Rails" and "Rails East", one removed and one live, then both
     removed); a name that itself holds "(removed)"; a name with a space at its
     end, with two spaces inside, with a bracket; two removed rows of one name; a
     live row named as the removed one was. And a file the older build did more
     to than a rename: the pick replaced there, the holder edited there, a second
     row removed there. What is said here, and is any name in it false?
   - *The frozen sentence.* The engineer says a returned sentence no longer
     follows renames. Rename here a live row that the sentence names (its
     bordering face's row). If the sentence then gives a row a name it no longer
     has, say so, and say what `main` does with a saved sentence in the same place
     (N-322): I need to know whether this is the branch's or the older rule's.
   - *The bodies.* Your 185 files and the engineer's 84 on the three builds, or a
     stated sample of them: the same bodies. The tracked parts:
     `cargo test --release --offline -p solid-model -- every_tracked_part_round_trips`.
4. **What the tables prove.** For the 117 and for the returned-file table: where
   the expected words come from (a hand sentence, a control file, the same code
   run another way); what a cell asserts about the body; what it would not catch.
5. **Your earlier checks that held** (the 13 window cases, 80 Save pairs, the
   older readers' returns): a sample, briefly.

## Runs (yours)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid-model --test copykept`
- the model's round-trip filters of your third read
- `cargo test --release --offline -p solid-engine --no-fail-fast` (the test
  `extrusion_end::cap::a_through_nick_in_a_sphere_…` is `main`'s and fails under
  load now and then: if it fails, run it alone and report both)
- `cargo test --release --offline -p solid -- patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources::copy_words:: refresh::tests::health_table:: file_commands:: working_files::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- the demos of your third read

The model's whole crate was run by the engineer at this head (930 passed, 0
failed, 4 ignored); run it again only if something you find makes you doubt it.
Not yours: the app's whole crate, the volumes and every demo on the head merged
with `main`. That run is made after your read.

## Your report

First line: **"Clean by N-101"** or **"Not clean"** with the class of what you
found (N-284). A review is clean when it confirms no loss of work and no wrong
part or number. You judge this branch (N-322): what `main` does too is listed
apart, with the build you saw it on. A file altered by hand is a fair probe of law
M (b); say of each finding whether ordinary tools reach it. Then: findings, each
with the steps, what was shown and saved, what should have been; what held; the
take-outs with their failing lines; what the tables prove; the runs as a table
(command, exit, passed, failed, ignored, seconds); every probe you did not run;
the windows counted, each ended with `quit` and seen gone; the tree clean. Times
from `date`. Your last message is the report in full, the same text in
`report4.md`.

## Rules (unchanged; the ones that bite)

- You change nothing in the worktree: no commit, no edit left behind. Private
  tests and builds live in your folder or in an archive of the head with a target
  of its own.
- The app is started only hidden and private: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a
  file path, `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of its own. The `solid` binary has no
  `--help`: `solid --help`, `solid` alone or any unknown flag opens a real window on
  the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export
  STEP, and never Save a document with no path.
- End every window with the remote client's `quit` and see it gone; never `kill` or
  `pkill`. Other `solid` processes on this machine are not yours.
- No sleep as a wait. A run of more than a minute is a task you can stop, never
  detached.
- About 550 shell aliases: never type `patch` bare (`git apply` or `/usr/bin/patch`),
  no short bare word as a command or a helper's name; in zsh `"${b}:path"` and quoted
  globs.
- No web request. No installs.
