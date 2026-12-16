# copysay1, round 4: a record never undoes its pick, and a sentence you wrote comes back whole (message to the Codex engineer), 2026-12-16

Your round 3 (`8659fe71`) was read a third time (review BP, 283 hidden windows, 227
distinct files on three builds). Its first line: **"Not clean"** (a wrong part, a lost
reference and a false name). Everything made by ordinary removals held: both
nestings, the whole-body repeat, the names that contain the mark, the grid, the nine
holders, three repeats deep, a group with a rename, a row removed twice; your five
take-outs fail on content by its hand; 80 ordinary Save, reopen, Save pairs are
equal byte for byte; the 84 files of your comparison give the same bodies on three
builds, and so do its own 185 but for the findings. The whole run of your head
merged with `main` was green on another machine (the app's crate 1,426 passed, 0
failed, 2 ignored; 39 volumes; 34 demos). What it found is all in the new record's
edges: what the reader does with a record it cannot use, and what comes back from
an older build.

Read first, in the main checkout (`/Users/edwardtan/git/solid-new`, never edited):
- `docs/notes/2026-12-16/review-bp-copysay1-report3.md`: the report, whole. Findings
  1 to 3; "Additional checks"; "What the tables prove".
- `docs/DECISIONS.md`, row N-421: the ruling this message carries out.
- The reviewer's parts and readings: `docs/notes/2026-12-16/review-bp-evidence-third/`
  (parts as `.solid.unchecked`); its windows in
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-copysay1/third/`
  (`drawings/Sketch-extra.solid`, `drawings/Plane-extra.solid`, `extra-head-Sketch/`,
  `lost-head/`, `hit-head-{ok,absent,bogus}-in.solid`, `old-{main,tag}-{collision,entire}/`).

Same worktree (`/Users/edwardtan/git/solid-new/.worktrees/new/trialA`, `copysay1` at
`8659fe71`), same folder; this round's report is `report-round4.md` in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/copysay1-r2/`.
**This is your third round on this branch. Three things, all in the record's edges.**

## The findings

1. **A record that is not the pick's, and Solid then writes a file it cannot read
   back.** A file altered by hand: a sketch's pick given `[2,"Extrude 1"]` in
   `removed_owners` and `[2,"Extrude 1","mirror"]` in `removed_repeats`, though row 2
   is in the document and is no repeat of that pick. This build opens it without a
   word. Rename Extrude 1, delete its part "only", Save: the file now holds
   `removed_owners` `[2,"Raised"]` beside `removed_repeats` `[2,"Extrude 1","mirror"]`.
   Reopen: the two disagree, the reader gives up on the pick, "Sketch 2 uses its
   saved plane because its face name could not be read", and Extrude 2, which was
   waiting on a failed sketch, builds 48 mm³. With a Plane in the sketch's place,
   Save itself is refused ("This Solid document is damaged"). `main` keeps the
   sketch failed and the dependency whole through the same steps. The reviewer
   found no way to the first file by ordinary tools; the second file Solid wrote.
2. **A record that cannot be read moves a Chamfer.** One spelling changed by hand
   (`"linear_row"` to `"spiral"`): `names::read` fails, the catch in `file.rs` (about
   line 992) empties every name of the holder, "Chamfer 1 uses its stored point for
   a pick whose name could not be read", and where another bore now passes through
   that point the Chamfer cuts it: 47,841.873 mm³ for 47,849.204, and Save drops the
   pick's name for good. On the same bytes `main` and `v0.34.5` keep the Chamfer
   failed. The same for a name that differs, an id not listed, an id twice, an entry
   of two or four parts, a string where the list belongs: eight of eight.
3. **A sentence you wrote comes back from an older build and is taken apart.** By
   ordinary edits: a pattern named "Rails (owner removed) East" removed here, Save;
   opened on `main`'s build or `v0.34.5`, a feature renamed, Save (the older build
   drops `removed_repeats` and says so; it keeps `removed_owners` and the sentence);
   opened here again: "copy 3 of Rails East (removed) wall (owner removed)". Rails
   East is the sketch. With an ordinary name the same road gives "copy 3 of Locating
   lugs (removed) wall (owner removed)": the mark twice. With no record of the kind,
   `face_words` gives up, and `saved_pick` (N-254: the mark taken out wherever it
   stands) cleans a sentence that was never an old one.

## The laws of this round (N-421)

**Law M (b): a record never undoes its pick.** `removed_repeats` is an optional
record about words. Whatever is wrong with it, the pick keeps its names, its faces
and its place, and the part is the part it was.
- *Reading.* An entry that cannot be read (a kind this build does not know, a wrong
  shape, an id twice) or that is not the pick's (its id is not a repeat in one of
  the pick's slots; its name differs from `removed_owners`'; it has no entry there)
  is **left out by itself**. Everything else of the pick is read as if the entry
  were not there, and the words fall back as they do for a file that never had it.
  The opening says so in the words openings already use for what they could not
  keep, and Save does not write the entry back. A key that is not a list at all:
  the same, for the whole key. Nothing in `removed_repeats` reaches the catch that
  empties a holder's names.
- *Writing.* **What this build writes, this build reads back whole.** The two keys
  are kept in step at every change (a loss, a rename, an Undo, a Redo, a second
  loss, a stale entry for a row that is still in the document and then leaves): no
  Save produces a pair its own reader leaves out.
- Not this round's: what the catch does for the other, older fields of a name (a
  pick falls to its stored point and the opening says so). That is `main`'s and is
  said.

**Law M (c): a sentence this build wrote is said as it was saved.** Where no record
of a repeat's kind is left (an older build saved the file) but `removed_owners`
still names a row that has left and the saved sentence says that name followed by
"(removed)", the sentence is this build's own: it is said whole, nothing cut out
of it and no second mark added. The old cleaning (N-254) stays for the sentences it
was made for: those of files in which a row left before any record was kept. How
you tell the two apart is yours; it is decided from the records and from the name
found whole in the sentence, never by cutting the sentence at a mark.

**For the file from here (N-418):** a new kind of repeat is a new spelling an older
build cannot use; by (b) it now loses only the words, not the pick. Whoever adds
one still raises the file's version.

## The tables

Tables first, on the unrepaired code, red counted; then the repair.

1. **The reader, entry by entry.** For each of the nine holders with a pick on a
   copy, and each way an entry can be wrong (the reviewer's eight, an id of a row
   still in the document, an id that is no slot of the pick, a right entry beside a
   wrong one): open, read every sentence, read **the bodies** (failures, exactness,
   volume) against the same file without the key, Save, reopen. The bodies equal
   those of the file without the key in every cell; the right entry beside a wrong
   one still gives its words. The reviewer's `hit-head-bogus-in.solid` is one cell:
   47,849.204 and the Chamfer failed.
2. **Written is read.** In your sequence table (the 88,002), every distinct file a
   sequence leaves is saved, read back and saved again: no opening note, records
   equal, bytes equal. Then the same from a stale start: the reviewer's two altered
   drawings, through rename, "only", Save, reopen: the sketch still failed, Extrude
   2 still waiting, the Plane saved.
3. **Back from an older build.** An older build's Save is this build's file with
   `removed_repeats` left out and everything else kept: make that in the test (drop
   the key from the written file) for every final file of the nine names by the
   eight chains, reopen, and read every sentence: whole, the name intact, one mark.
   Then a further loss and a rename on the returned file: what is said. The
   reviewer's four `old-*` files are cells of it, read from the notes.
4. **What the tables did not have** (its "What the tables prove"): three repeats
   deep; a mirror of a mirror; the original's and the copy's picks side by side.
   One chain of each in the sequence table, or say why not.
5. **Take-outs**, each alone, failing on content: the entry left out alone (let it
   fail the whole read again); the slot check; the keys kept in step; the sentence
   said whole (send it through the old cleaning).

## Also

- The changelog: what happens to a file whose record cannot be used; a file that
  has been through an older build; "the names stay intact" said as it is true.
- `extrusion_end::cap::a_through_nick_in_a_sphere_…` in the engine's crate failed
  once in the reviewer's whole run and passed alone on both builds. It is `main`'s
  (it asserts a body exact at once, on a loaded machine) and is queued apart. If it
  fails in your run, run it alone and report both.
- Hidden windows at the end: the three findings by the reviewer's own steps, the
  older builds' part done on your private builds of `main` and `v0.34.5`: the bar,
  the rows, the volume, the saved file.

## Runs (yours)

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release.

- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid-model --no-fail-fast` (the whole crate:
  the reader of every file changed; once, at the final head, a task you can stop)
- `cargo test --release --offline -p solid-engine --no-fail-fast`
- `cargo test --release --offline -p solid -- patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources::copy_words:: refresh::tests::health_table:: file_commands:: working_files::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `tools/gate/volumes.sh` and `tools/gate/demos.sh` (all)

Not yours: the app's whole crate, on your head merged with `main` on another machine
when you hand back.

## Hand back

Your last message is the report in full, the same text in `report-round4.md`: the
cause of each finding as you measured it; what changed, by law; how a sentence of
this build's is told from an old one; each table with what was red on `8659fe71`;
the take-outs with their failing lines; the hidden windows with the bodies and the
saved records; the runs as a table (command, exit, passed, failed, ignored,
seconds); what you did not run; the tree clean, every window ended with `quit` and
seen gone, nothing of yours running. Times from `date`.

## Rules (unchanged; the ones that bite)

- Commit on `copysay1` only: the tables first, red, then the repair. Nothing outside
  this worktree and your folder is changed. No push. Nothing under `vendor/`. The
  file's version is not raised.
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
