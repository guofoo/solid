# Review BP, fifth read: copysay1, round 5 (message to the Codex reviewer), 2026-12-18

Your fourth report ("Not clean": a repeated ID surviving a wrong length; a
sentence stale at Save replayed after an older build) went to a **fresh
engineer** as decision N-435 (and N-436, a correction of my brief). Its round 5
is in the same worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/trialA`,
clean, `copysay1` at `37ee6b31`, three commits on the `86f62933` you read). This
read's report is `report5.md` in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-copysay1/`.

Read first, in the main checkout (`/Users/edwardtan/git/solid-new`, never edited):
- `docs/DECISIONS.md`, rows N-435 (law M (b) made exact, law M (d), what is
  decided and listed), N-436 and N-439 (round 5 in).
- `docs/notes/2026-12-16/copysay1-round5-brief.md` and
  `copysay1-round5-message2.md`: what the engineer was asked.
- `docs/notes/2026-12-18/copysay1-round5-handback-codex.md`: what it built, the
  root cause, the app test's changed expectations by line, its tables with what
  was red before, its two take-outs, its windows, its runs. Its evidence is in
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/copysay1-r5/`.

## The laws you are judging against

**Law M (b) (N-421), the repeated ID made exact (N-435).** A record never undoes
its pick. An entry's ID counts as soon as it can be read (the first field of a
list, or a bare number), whatever else is wrong with the entry; an ID that
stands twice among a pick's entries speaks for nothing, in either order.

**Law M (c) (N-421).** A sentence that comes back from an older build without its
record is said as saved: whole, no cut, no second mark.

**Law M (d) (N-435). What Save writes is what the window says at that Save**, for
a pick that carries a removed-repeat record, so that an older build, which drops
the record and keeps the sentence, is handed a true one.

**Decided and listed, not findings by themselves (N-435):** a record that is well
formed and false (a real kind the removed row never had) is believed; a sentence
replayed under M (c) is not reached by renames made in the older build or after
the return, and is not put in quotation marks; malformed older owner pairs that
fall back to the stored point are `main`'s.

## What I ask of this read

1. **Your two findings by your own steps, with your real builds of `main` and of
   v0.34.5** (the engineer only played the older Save by taking the record
   arrays out): `kind-head-mixedlong-input.solid` and its three siblings; the
   rename case and the Mirror case, through the older build's Save and back:
   the bar, Properties, the picked-edge line, the bytes.
2. **Each repair put back** (two take-outs are listed): yourself, each alone.
3. **One step to the side.**
   - *Every road that writes a file.* Save, Cmd-S, the close prompt's Save, the
     conflict's Save Anyway, the working file that recovery reads, a Save while
     a solve runs, a Save of an untouched document (the engineer says it now
     looks at descriptions before it reuses the original bytes): on each, for a
     pick with a removed-repeat record, the bytes' sentence is the shown one.
     Never press Save As or an export.
   - *A file with no such record is written as before:* the engineer compared
     13,894 files byte for byte; take your own sample from `main`'s and
     v0.34.5's files, opened and saved untouched and after an unrelated edit.
   - *M (c) beside M (d).* A pick with one repeat's record present and another
     repeat's lost (a file back from an older build, then a second loss here):
     which words are replayed and which composed, and are they true at Save? A
     returned sentence is written back as read, byte for byte.
   - *The older build edits before it saves.* Renames there are the listed
     limit. But what the older build is handed must be true: Save here, open in
     the older build, read what it shows before any edit.
   - *Undo and Redo around a Save:* window and file in step after each.
   - *Dimensions.* The supports of a dimension to a copied bore: the same law.
   - *The ID rule's edges:* an ID as `3.0`, as `"3"`, negative, larger than any
     row; the same ID three times; a list inside a list; an entry of another
     pick's ID beside a duplicate.
   - *Cost:* Save now composes sentences; on your largest file, counts or CPU
     time of a Save at `86f62933` and at head (never the clock).
4. **What the tables prove**, now that the walk's expectations changed: the
   ledger's sentence for a recorded pick is said to come from its own names and
   hand-written phrases; check that it does not call what it tests.
5. **The changelog** against the build: the handoff, the frozen wording, the
   believed false kind.

## Runs (yours)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid-model --test copykept`
- `cargo test --release --offline -p solid-model --no-fail-fast -- every_tracked_part_round_trips round_trip roundtrip file::`
- `cargo test --release --offline -p solid -- patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources::copy_words:: refresh::tests::health_table:: file_commands:: working_files::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- the demos of your fourth read

Not yours: the model's whole crate (the engineer ran it: 932 passed), the app's
whole crate, the volumes and every demo on the head merged with `main`; I run
that beside your read.

## Your report

First line: **"Clean by N-101"** or **"Not clean"** with the class of what you
found (N-284). A review is clean when it confirms no loss of work and no wrong
part or number. You judge this branch against the laws above (N-322): what `main`
does too is listed apart, with the build you saw it on; what is decided and
listed is listed apart as well. Then: findings, each with the steps, what was
shown and saved, what should have been; what held; the take-outs with their
failing lines; what the tables prove; the runs as a table (command, exit,
passed, failed, ignored, seconds); every probe you did not run; the windows
counted, each ended with `quit` and seen gone; the tree clean. Times from
`date`. Your last message is the report in full, the same text in `report5.md`.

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
