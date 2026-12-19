# copysay1, round 5: two repairs in the model's crate (brief to a fresh Codex engineer), 2026-12-16

You are taking over a branch from another engineer. You wrote none of it and
start from this brief, the branch's commits and the reviewer's report. That is
on purpose (decision N-421: after a fourth read not clean the work goes to a
fresh engineer).

- Worktree, yours for this round: `/Users/edwardtan/git/solid-new/.worktrees/new/trialA`
  (branch `copysay1`, clean at `86f62933`). Work and commit there, on that branch.
- The main checkout `/Users/edwardtan/git/solid-new` is read-only for you.
- Your report folder:
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/copysay1-r5/`
  (report in `report.md`, evidence beside it).

## What the branch is

Solid is a 3D CAD application (Rust, Makepad); read `AGENTS.md` in the worktree.
A finish (a Chamfer, a Fillet, a dimension) picks an edge or a face, and the
pick is saved with the rows it came from and a sentence, `description`. This
branch makes a pick on a pattern's copy say which copy ("copy 3 of Rails", "the
copy in row 2, column 2 of Locating lugs") and keep saying it after the
pattern's row is removed ("… of Locating lugs (removed)"). For that a pick
carries two records in the file: `removed_owners` (an ID and its last name;
older builds keep it) and `removed_repeats` (ID, name, kind of repeat; this
branch's, and an older build drops it on Save, with a warning). The code is the
authority: `crates/model/src/document.rs` (`pick_description`, `saved_pick`,
`has_returned_sentence`, `remember_removed_names`), `crates/model/src/file/names.rs`
(`read_removed_repeats`, the writer near line 103), the tests in
`crates/model/tests/copykept.rs` and `crates/model/tests/copykept/`.

## Read first (main checkout)

- `docs/DECISIONS.md`: rows N-421 (laws M (b) and M (c)), N-430 (round 4 in),
  N-435 (this round, and what is decided and listed).
- `docs/notes/2026-12-16/review-bp-copysay1-report4.md`: the reviewer's fourth
  report, which this round answers. Its evidence: `review-bp-evidence-fourth/`
  beside it (parts under `.solid.unchecked`) and whole in
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-copysay1/fourth/`
  (read only; never write there; its `cuts` folder is a private build, leave it).
- `docs/notes/2026-12-16/copysay1-round4-handback-codex.md`: what round 4 built,
  its tables and how they are generated.

## The laws

**Law M (b), standing (N-421).** A record never undoes its pick: an entry of
`removed_repeats` that cannot be read or is not the pick's is left out alone,
said at opening, not written back; what this build writes it reads back whole.

**Law M (b), the repeated ID, made exact (N-435).** An entry's ID counts as soon
as it can be read (the first field of a list, or a bare number), **whatever else
is wrong with the entry**: its length, its name, its kind. An ID that stands
twice among a pick's entries speaks for nothing: every entry with it is left
out, in either order.

**Law M (c), standing (N-421).** A sentence that comes back from an older build
without its record is said as saved: whole, no cut, no second mark.

**Law M (d), new (N-435). What Save writes is what the window says at that
Save.** For a pick that carries a removed-repeat record, the `description`
written is the sentence the window shows for that pick at that moment, so that
an older build, which drops the record and keeps the sentence, is handed a true
one.

## The two findings (reproduce each first)

**1. A repeated ID survives when one of the two entries has the wrong length.**
`kind-head-mixedlong-input.solid` in the reviewer's `fourth/` folder: a Chamfer
on the last copy of a removed 2 × 2 grid, with
`[[3,"Locating lugs","sketch_points"],[3,"Locating lugs","linear_grid",0]]` in
`removed_repeats`. The second entry has a field too many, so
`read_removed_repeats` (`crates/model/src/file/names.rs:170–180`) skips it
before it has counted its ID, and the first, false entry is believed: the bar
and Properties say "the hole of Locating lugs (removed) at Point 201" on a
sketch of four points with no Hole, and Save keeps it. The same with the order
turned, with one entry cut to two fields, with one entry a bare `3`. Expected:
both entries left out, the opening says so, the pick keeps its saved grid
sentence ("the copy in row 2, column 2 of Locating lugs (removed)").

**2. The sentence written at Save is not the sentence shown.** By ordinary
tools: remove the pattern "Locating lugs" under a Chamfer on Point 4's copy;
rename Box 1 to Base plate, Hole 1 to Ports, then Sketch 1 to the freed name
Box 1; Save. The window says "edge at Base plate top / Ports at Point 4, copy 3
of Locating lugs (removed) wall", and the file's `description` still says "edge
at Box 1 top / Hole 1 at Point 4, copy 3 of …" (`prior-main-edge/saved.solid`).
An older build then drops `removed_repeats` on its Save, and back here law M (c)
replays the stale words: "Bevel: edge at Box 1 top / Hole 1 at Point 4, copy 3
of Locating lugs (removed) wall is gone", where Box 1 is now a sketch and there
is no Hole 1 (`prior-main-edge-older/saved.solid`). The second case in the
report: a Mirror removed, the pattern inside it renamed Live rails, and the
returned sentence says "copy 3 of Linear Pattern 1". **Find the root cause
before you change anything:** where the shown sentence is composed, where the
stored one was last set, why they part at a rename. Say it in the report.

## Do

1. **Tests first, red on `86f62933`,** committed before the repairs:
   - finding 1 as variants of the existing table of bad records (round 4: nine
     holders × 13 variants): add the mixed ones, generated, not hand-picked:
     for the pair {a good-looking entry, an entry of the same ID that is wrong
     in length (two fields, four fields, a bare number, an empty list with the
     ID alone)} × both orders × {the first entry true, the first entry false};
   - finding 2 by its steps, both cases, with the older Save played as your
     harness already plays it (the record arrays taken out, the rest kept);
   - **the table of law M (d):** in the harness of returned files (the 88,002
     prefixes), at every Save of every distinct file, for every pick that
     carries a removed-repeat record: the `description` in the bytes equals the
     sentence the document shows for that pick; and after the older Save and
     the return, what is shown equals what was shown at that Save. If the
     prefixes have no rename between a loss and a Save, add renames (of the
     stock, of a holder inside the sentence, of a live repeat inside a removed
     one, onto a freed name) to the lists the prefixes are generated from.
2. **Repair 1:** the ID is counted before anything else about an entry is
   judged. Nothing else about the reading changes.
3. **Repair 2, at its root cause.** Constraints: the second Save of an untouched
   document is byte for byte the first; Undo and Redo of a rename leave file
   and window in step; a file with no removed-repeat record on any pick is
   written exactly as `86f62933` writes it (show it on the table's distinct
   files); a sentence replayed under law M (c) is written back as it was read.
4. **Each repair alone taken out** fails its tests on content; show the lines.
5. **The changelog** (the branch's entry): the limit "Still open" says today
   that later renames cannot update a saved sentence once the kind is lost; make
   it say plainly that this means renames made **in the older version or after
   coming back**, and that what is handed to the older version is true when
   handed. Add one limit: a record edited by hand that is well formed and false
   (a real kind the removed row never had) is believed.

## Decided, not yours to build (N-435)

- **No new sentence form.** A returned sentence is not put in quotation marks
  or given a "saved as": law M (c) stands as built.
- **A well-formed false record is not detected.** Law M (b) defends a pick and a
  body against a record no build wrote; it does not promise true words from a
  forged one.
- Malformed **older** owner pairs that drop a pick and fall back to the stored
  point are `main`'s and listed.
- Nothing in the app's crate, the engine or under `vendor/` should need to
  change. If you find it must, stop and say why before doing it.

**Stop rule.** If a red test shows a law here against another law of this
branch (M (c) against M (d) is the one to watch: a sentence that is replayed
must not be recomposed), stop, commit nothing more, and hand back what you
found.

## Runs

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` exported first; offline, release.

- `cargo test --release --offline -p solid-model --test copykept`
- `cargo test --release --offline -p solid-model --no-fail-fast` (the whole
  crate: you touch it; about two hours; a task you can stop)
- `cargo build --release --offline -p solid -p solid-remote-client`
- `cargo test --release --offline -p solid -- patterns:: dimensions:: finish:: combine::tests:: history:: edge_edit:: tests::sources::copy_words:: refresh::tests::health_table:: file_commands:: working_files::`
- `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- `tools/gate/volumes.sh`
- `tools/gate/demos.sh` (all)
- hidden windows: finding 1's file opened, read, saved, reopened; finding 2's
  steps to the Save, the file read, the record arrays taken out as an older
  Save does, reopened and read: the bar, Properties and the picked-edge line
  each time (`ui json=1`, whole fields).

## Hand back

Your last message is the report in full, the same text in `report.md`: the
commits; the root cause of finding 2; what changed, by file; each table with
what was red before and the counts; the take-outs with failing lines; the
windows with what was read; the runs as a table (command, exit, passed, failed,
ignored, seconds); what you did not run; the tree clean, every window ended
with `quit` and seen gone, nothing of yours running. Times from `date`.
