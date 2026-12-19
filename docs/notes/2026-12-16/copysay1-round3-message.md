# copysay1, round 3: the second read's two findings and one law (message to the Codex engineer of round 2), 2026-12-16

Your round 2 (`ad41f66d`) was read by the reviewer of round 1. Its first line: **"Not
clean"**, false sentences: two ways a copy is attributed to the wrong name. Both of
its first findings now pass ("copy 202" and "Locating lugs"), your five take-outs fail
on content by its hand too, it found no third way for a row to leave, no lost work, no
changed part: 76 files give the same volumes on both builds. What it found is what
happens to the kept words *after* they are written.

Read first, in the main checkout (`/Users/edwardtan/git/solid-new`, never edited):
- `docs/notes/2026-12-16/review-bp-copysay1-report2.md`: the report, whole. Findings 1
  and 2, "Removal paths and further probes", "What the tables establish".
- `docs/DECISIONS.md`, row N-410: the ruling this message carries out. It changes two
  things N-397 said: the file gains one optional key, and a removed repeat is marked
  where its name stands.
- The parts of the findings: `docs/notes/2026-12-16/review-bp-evidence-second/parts/`
  (as `.solid.unchecked`); the reviewer's windows and readings:
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-copysay1/second/`
  (`readings.json` is the index).

You are in the same worktree, `/Users/edwardtan/git/solid-new/.worktrees/new/trialA`,
on `copysay1` at `ad41f66d`. Same folder for your records
(`/private/tmp/claude-501/s/283008210176/scratchpad/codex/copysay1-r2/`); this round's
report is `report-round3.md` there. **Merge `main` into the branch first**: it has
gained a Loft change in the engine (`091c1645`), and nobody has run the model's whole
crate on that engine yet; your final runs will be the first.

## The two findings, in a line each

1. **The second row to leave keeps its old name.** A Hole under a pattern under a
   mirror, a Chamfer on the mirrored copy's rim: remove the mirror, rename the
   pattern "Locating lugs", remove it. "Locating lugs removed … copy 3 of Linear
   Pattern 1, the copy of Mirror 1 wall (owner removed) is gone." The same with the
   nesting reversed. And with one repeat: a whole-body pattern, its Hole removed,
   the pattern renamed while it still stands: the branch says "copy 3 of Linear
   Pattern 1" twice, where `main` says "Locating lugs". `remember_removed_names`
   skips a pick that has already lost an owner, and from then on the sentence saved
   at the first loss is all there is.
2. **A name that holds the mark becomes another row's name.** A pattern named "Rails
   (owner removed) East", removed: "copy 3 of Rails East", which is the sketch.
   `Document::saved_pick` takes every "(owner removed)" out of the saved text, and
   the saved text now holds a name.

One cause under both: once a repeat is gone the pick's words are a *sentence*, kept
whole, and everything that happens afterwards is done to that sentence or not at all.
The code already says how it should be, of a curve: "decided from the face's curve
and the sketch, never from words" (N-223). A removed feature is already said that
way: its name is in `removed_owners` and the words are made now around it ("Hole 1
(removed)"). A removed repeat is not, because its kind went with it.

## The law of this round (N-410)

**Law M: made now, from records.** A pick's words are made each time they are shown,
by the one maker, from the pick's own chain, and each row in the chain speaks for
itself:
- a row that is in the document, with its kind and its name as they are now;
- a row that has left, with the name, and for a repeat the kind, that were recorded
  with the pick when it left, followed by "(removed)" where that name stands:
  "Hole 1 at Point 4, copy 3 of Locating lugs (removed), the copy of Mirror 1
  (removed) wall is gone". This is what `main` already does for a feature; it is now
  the one rule for every row. The trailing "(owner removed)" of round 2's sentences
  goes for these picks.
- The saved sentence (`description`) is never taken apart, searched or changed to
  make words. It is said whole, with "(owner removed)" after it, only for a row that
  left before any record of it was kept: an older file whose repeat was already
  gone, which is N-397's case and stays as it is, "copy 202" included.

By construction:
- **The record.** Beside `removed_owners` the pick keeps, for each repeat of its
  chain that has left, the repeat's name and its kind (`RepeatKind` is six
  variants). It is written where `removed_owners` is written, at the removal, for
  every surviving pick that names the row, whatever else the pick has already
  lost. `face_words` asks the record where it now gives up.
- **The file.** One optional key, written only when it is not empty, read with a
  default. The version number does not change (`VERSION` is the same on `main`, on
  this branch and at the tag `v0.34.5`, and an older build must go on opening the
  file): an older build ignores the key and says what it says today. Before you
  write it, read how `file.rs` and `file/names.rs` treat a key they do not know, and
  show it by opening such a file on `main`'s build and on a private build of
  `v0.34.5`. If an older build refuses the file, stop and report; do not raise the
  version on your own.
- **The saved sentence** is still written by the maker when a pick is made or edited
  and whenever a row of its chain leaves, from the same records, so that an older
  build reads something true at that moment. It is no longer read by this build
  where the records answer.
- **The mark** is a fact from the document, said by the maker. No name is searched
  for it. `saved_pick`'s cleaning stays for the one case above and touches nothing
  else.
- The picked-edge line, the row, Properties and the notice take their words from the
  same call, so the line that "still omits (owner removed)" says the same as the
  failure.

What law M does not reach, and the changelog says: an older file that arrives with
one repeat of a chain already gone and unrecorded; a later rename or removal of
another row of that chain cannot be told in its saved sentence.

## The tables

Tables first, on the unrepaired code, red counted; then the repair.

**1. Sequences.** Chains: a feature under one repeat (each kind of repeat that has a
kind of its own); under a pattern under a mirror; under a mirror under a pattern; a
whole-body repeat with the feature as the pick's owner. Events, from the model's own
lists: each row of the chain renamed; each row removed, by each of the two ways the
model accepts for it. Every order of events the model accepts, up to four events,
renames between removals among them. After each event, and after Undo, Redo, and a
save and reopen at that point: the notice, the failed row's caption, Properties, the
picked-edge line, the dimension's sentence where the holder is a sketch's rim, and the
records in the file.
- Expectations come from the test's own bookkeeping (for each row: here or left, its
  name now or when it left) and from the phrase for each kind written by hand in the
  test. Never from the maker, `RepeatKind::place` or `pick_words_now`.
- Whole sentences are compared. The reviewer found that a fragment search lets extra
  text and a wrong reporting row pass, and that a check which forbids a phrase can
  pass in silence.
- The one property over all of it: every name in every sentence is the bookkeeping's
  name for the row in that place.

**2. Names.** The sequences run with plain names and with: the literal "(owner
removed)" inside a name, alone as a name, and "(removed)" the same ways; a name that
equals another row's name once the mark is taken out ("Rails East" beside "Rails
(owner removed) East"); a colon; a quote; "copy 3"; a long one.

**3. Older files.** The three embedded ones: a repeat already gone, no record: the
saved sentence whole and its mark, as now. Then a second row of the chain renamed and
removed: what is said, read and written down, and listed in the changelog as open.

**4. Across builds.** A file with the new key opens on `main`'s build and on
`v0.34.5`'s and reads there as the same file without the key does. A file with no
removed repeat is byte for byte what `main` writes (the reviewer's twenty resaves).
Volumes: unchanged for every file you use.

**5. Round 2's tables** change their expected sentences by this law, by hand: the
trailing mark becomes the mark at the name. Say how many expectations changed and
show three of them before and after.

**6. Take-outs**, each alone, failing on content: the repeat's kind in the record;
the record written at a second loss; the name taken from the record and not from the
saved sentence; the key read from the file.

## Also

- The check for direct removals: the reviewer passed it with an alias followed by
  `retain`, `Vec::truncate(&mut self.items, 0)` and `self.items = Vec::new()`. It is a
  tripwire and stays one; add these three to what its comment says it cannot see.
- The changelog's piece: the sentences as they now read, the older-file case and its
  new limit, the picked-edge line no longer open if it is not.
- Hidden windows at the end: the reviewer's two findings by its own steps (both
  nestings, the whole-body one, the two colliding names), each with Undo, Redo and a
  save and reopen, every text read whole; then its first read's two.

## Runs (yours), at your final head, after the merge of `main`

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid-model --no-fail-fast` (about 100 minutes:
  once, as a task you can stop, when the head is final)
- `cargo test --release --offline -p solid-engine --no-fail-fast`
- `cargo test --release --offline -p solid -- patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources::copy_words::`,
  and every other module of the app whose tests name "(removed)" or "(owner removed)",
  found by `git grep`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `tools/gate/volumes.sh`
- `tools/gate/demos.sh` (all; `demos/v0.24.sh` names "(removed)")

Not yours: the app's whole crate, on your head merged with `main` on another machine
when you hand back.

## Hand back

Your last message is the report in full, the same text in `report-round3.md`: the
cause of each finding as you measured it; the record and the key, with what an older
build does with the file; each table with what was red on `ad41f66d`; the
expectations changed by law, counted; the take-outs with their failing lines; the
hidden windows; the runs as a table (command, exit, passed, failed, ignored, seconds)
with the head each ran at; what you did not run; the tree clean, every window ended
with `quit` and seen gone, nothing of yours running. Times from `date`.

## Rules (unchanged; the ones that bite)

- Commit on `copysay1` only. Nothing outside this worktree and your folder is changed.
  No push. Nothing under `vendor/`.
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
- A part goes under `docs/` only by the architect. No web request. No installs.
