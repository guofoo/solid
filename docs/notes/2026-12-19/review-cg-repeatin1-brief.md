# Review CG of repeatin1 (`eed457b2`): the brief, 2026-12-19 (decision N-498)

You review a branch you did not write. Its engineer was an agy agent in
another session; you share nothing with it. You change nothing in its
worktree and you commit nothing. Everything you make goes into your
folder.

## What the branch is

`repeatin1`, head `eed457b2`, four commits on `removealone1`'s head
`e787d107` (`git log --oneline e787d107..eed457b2`). Worktree:
`/Users/edwardtan/git/solid-new/.worktrees/new/agyE` (read-only to you).

The fault it repairs is whole and everyday on `main`: a person has a
Fillet, a Chamfer, a Hole or a sketch on a boss or a body, then puts a
Linear Pattern, a Circular Pattern or a Mirror of that boss or body in
front of it. The original's faces then carry the repeat's `instance 0`,
the later row's saved pick does not, and the row fails with "is gone.
The saved pick needs a replacement" (36 cells of 36, decision N-464).

The repair is law R (decision N-472):

- (a) The insert (`Document::wrap_body`,
  `crates/model/src/document/history.rs`, with
  `qualify_picks_for_inserted_repeat` below it) writes the new repeat's
  `instance 0` on every pick of every later row that sees the repeat, in
  the same Undo step. A document edit; nothing is built. Only for a
  Pattern and for a Mirror that keeps its original.
- (b) Nothing that builds today after an insert fails after the repair:
  where the engine names a face without a repeat's mark because every
  instance merged into it, a saved `instance 0` of that repeat is taken
  for that face (`Makers::is_merged_original`,
  `crates/engine/src/edge_match.rs`; recorded in
  `crates/engine/src/exact/names.rs` and `exact/parallel.rs`). One way
  only: a copy's mark is never taken off, and an unmarked pick is never
  taken for an unmerged original under a present repeat.
- (c) A saved `instance 0` is taken off when the body carries no mark of
  that repeat in any slot (`Makers::marks_repeat`,
  `SurfaceName::resolve_for_makers` in `crates/engine/src/names.rs`),
  not when the repeat is missing from the makers. This is review BZ's
  finding 1.
- (d) T3 is removed as superseded; T4 and T5 stay with tests.

Not in this branch, by decision: a file already saved broken keeps its
failed rows (nothing is inferred at open, N-464); changing Whole body or
Keep original on a repeat already in the tree is measured only.

## What to read

- `docs/DECISIONS.md`, rows N-448, N-464, N-466, N-472.
- The engineer's report: `docs/notes/2026-12-19/repeatin1-stage2b-report-agy.md`;
  its logs and tables: `docs/notes/2026-12-19/repeatin1-stage2-evidence/`.
- Its measurement before the build: `docs/notes/2026-12-18/repeatin1-stage1-report-agy.md`.
- Review BZ's report on the branch below it:
  `docs/notes/2026-12-18/review-bz-removealone1-report.md` (finding 1,
  finding 4, item 5).
- The diff: `git diff e787d107..eed457b2`.

Read the engineer's report as a claim. Its tables are its own; yours
are what the review stands on.

## What I ask for

Three builds, each from a private archive in your folder (`git archive`),
never the shared checkout: `main` as it is today (what a person has),
`e787d107` (the branch below), `eed457b2` (the head).

1. **Replay the fault by hand**, in hidden private windows, on `main`
   and on the head: a plate with a boss, a Fillet on a boss edge, then a
   Linear Pattern of the boss. On `main` the Fillet fails with its
   sentence; on the head it stands, on the original's edge, with the
   volume you work out by hand. Then Undo (one step, the document as it
   was), Redo, Save, reopen in a fresh window, and the pattern removed
   alone. Then, each at least once in a window and the rest through the
   model: Chamfer, Hole, a sketch on a face with its Extrude, Shell,
   Extrude Up to Face and a reference Plane as the later row; Circular
   Pattern and Mirror (Keep original on); by feature and by whole body.

2. **Each repair taken out** in a private copy, one at a time, with the
   panic line: the insert's rewrite; the merged allowance; the body's
   marks (c); T4; T5. And one of your own choosing in (a): the mark
   written on the faces of a pick but not on its ends or on the piece
   beside it, or the reverse. Say which test caught it, or that none
   did.

3. **The unsafe direction, by your own documents and your own figures.
   This is the centre of the review.** A pick must never land on a copy,
   on another edge or on another face, and a Chamfer on a copy removes
   the same volume as on the original, so every building cell needs a
   place as well as a volume.
   - *(b), the merged allowance.* Two of three copies merged; a grid
     where some merge; a face merged on one side of an edge only; two
     different repeats that both merge into one face (is the saved mark
     taken only for its own repeat); a nested pair where the inner
     merges and the outer does not, and the reverse; a pick made on a
     copy (instance 1 or later) of a merged family, which must still
     fail or ask.
   - *(c), the body's marks.* A repeat whose copies all fall off the
     body, are cut away by a later row, or are swallowed whole; a repeat
     switched off, removed, or failed; a repeat of count one. Where the
     mark is taken off, is the face it then names the same face.
   - *(a), which picks the insert writes on.* The repeat's own picks
     (a pattern along a picked edge of the original, a mirror about a
     picked face of the original) must not get its own mark; a later
     row on another body; a sketch attached to the original's face, its
     projected edges, a reference plane on it; a pick between the
     repeated part and the rest; a second repeat put in before the
     first, in both orders (the marks and their order against the
     engine's own name on the built body).
   - *The other doors of `wrap_body`.* It is also called for a finish
     and for two kinds of Hole (`app/src/finish.rs`,
     `app/src/finish/hole_points.rs`, `app/src/finish/radial_hole.rs`).
     A Fillet or a Hole put in before later rows: the document written
     by the head equals, byte for byte, the one `e787d107` writes.

4. **"Nothing that builds today fails."** Your own sweep, not the
   engineer's matrix: documents of your making, each with a repeat put
   in before later rows, built on `e787d107` and on the head. Every cell
   that builds on `e787d107` builds on the head to the same volume at
   the same place. Give the count and every cell that differs.

5. **Old files and tracked parts.** A document saved by `main`'s build
   in the broken state (an unmarked pick under a present repeat), opened
   on the head: the same failed row and the same sentence, and Save
   writes the same bytes. The engineer changed `removealone1.rs`'s
   Control 2 so that it puts the unmarked picks back with
   `set_pick_names` after the insert: say whether the control still
   proves what it proved, against a file `main` really saved. Every
   tracked part that holds a Pattern or a Mirror, on `e787d107` and on
   the head: the same rows failed and standing, the same volumes; the
   count, and each that differs.

6. **Undo.** The engineer reports the document after Undo equal byte for
   byte except `next_id`, which stays raised. On `main`, does Undo of
   any other insert (a Fillet, a Hole) leave `next_id` raised the same
   way? If `main` lowers it, this is a finding. After Undo, a new row of
   another kind takes the next id: no saved mark may point at it.

7. **The toggles.** `repeatin1-stage2-evidence/table_toggles.tsv`:
   Whole body and Keep original changed on a repeat already in. They are
   measured, not repaired, and the changelog lists them as still open.
   Run each on `e787d107` too: a cell that builds after the toggle on
   `e787d107` and fails on the head is a finding. Read the changelog's
   entry against what you saw: every sentence, every count.

8. **One step to the side.** A body with an inserted repeat duplicated
   or copied; the repeat removed alone and another kind put in (a stale
   mark and a new one on one pick); the repeat's count or spacing
   changed after the insert; the repeat put in, the part saved, reopened
   and the repeat then removed; an insert refused half-way (a pattern
   the app refuses): the document unchanged.

9. **Runs on the head** (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`,
   release, offline, one heavy run at a time): the engine's whole crate
   with `--no-fail-fast`;
   `cargo test --release --offline -p solid-model --test repeatin1 --test removealone1 --test named_files --test sketch_file_roundtrip`;
   the app's guards
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`)
   and `cargo test --release --offline -p solid -- patterns:: finish::`;
   `tools/gate/volumes.sh`. The model's whole crate takes two and a half
   hours and the whole crates on the merged tree are mine: do not run
   them.

## Rules

The worktree is read-only to you: changed sources live in private copies
under your folder, and you commit nothing. Nothing is built in the
shared checkout. The app is started only hidden
(`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private
`SOLID_DATA_DIR` and `SOLID_LOCK_DIR`) and ended with the remote
client's `quit`; never `kill` or `pkill` in any form, signal 0 included.
The `solid` binary has no `--help`: `solid --help`, `solid` alone or an
unknown flag opens a real window on the owner's screen. Never Open,
Import STEP, Save As, Export STL or Export STEP on a window, and never
Save a document without a path. No wait on a file or a process without
a bound and an end you can reach. `patch` in this shell is an alias that
fetches from the network: use `git apply` or `/usr/bin/patch`. A part
you keep is named `.solid.unchecked` unless you opened it on `main`.

If a probe cannot be made without changing the worktree, or a build does
not start, stop and say what you had.

## The report

`report.md` in your folder and the same as your last message. First line
`Clean` or `Not clean`: clean confirms no loss of work and no wrong part
or number that `main` does not have. Then: the replay; the take-outs
with their panic lines; the unsafe direction, with your counts and every
cell that landed anywhere but on the original; your sweep's counts on
the two builds; old files and tracked parts; Undo; the toggles on the
two builds; the changelog against what you saw; the side probes; "main
has it too", apart; the runs with exit, passed, failed, ignored and
seconds from `date`; the windows you started and how each ended; every
probe you did not run; `git status --short` of the worktree.
