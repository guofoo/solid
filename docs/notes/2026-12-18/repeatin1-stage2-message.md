# repeatin1, stage 2 (the build): the message to its agy engineer, 2026-12-18 (decision N-472)

Your measurement (`report3.md` in your report folder) is read whole and
taken as it stands. This is the ruling and the build. Your report folder
is as before:
`/private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/`.
**Read nothing outside your worktree and your report folder with your file
tool: such a read is refused and ends your run.**

## The law (N-472)

**R (a). The insert writes it down.** Putting a Pattern, or a Mirror that
keeps its original, around a body (`Document::wrap_body`,
`crates/model/src/document/history.rs`) gives, in the same staged group
and so in the same Undo step, the new repeat's `instance 0` to every pick
of every later row that sees the new repeat: your rule as you state it
(which items are repeated; which picks; how deep; the canonical order). A
document edit only: nothing is built inside it. A Mirror that does not
keep its original writes nothing.

**R (b). Nothing that builds today after an insert fails after the
repair.** Your table has 42 cells that build today and would fail under
(a) alone, where every copy merged into one face and the engine names
that face without a mark (`Origins::common_surface`,
`crates/engine/src/exact/names.rs`), and one more among the overlapping
parallel holes (`exact/parallel.rs`). Ruled as you propose, and one step
further: where the engine has named a face without a repeat's mark
**because every instance of that repeat merged into it**, a saved
`instance 0` of that repeat is taken for that face. One way only: a
copy's mark (`instance 1` and up) is never taken off; an unmarked pick is
never taken for an original that stands unmerged under a present repeat;
a Mirror without its original never enters. I have not measured this
part: see the conditions.

**R (c). Review BZ's finding 1.** The engine takes a saved `instance 0`
off when **the body carries no mark of that repeat** (any slot), not when
the repeat is missing from the makers: `marked_repeats` from the faces'
origins, as you propose.

**R (d). The three unheld lines.** T3 goes if (c) supersedes it and the
tests show it. T4 stays as it is, with a unit test in `edge_match` that
fails when the arguments are swapped back. T5 stays, with your
drafted-Extrude tests (a Chamfer and an Up to Face end that say "could not
verify", not "is gone").

**Not in this stage.** A file already saved with broken rows keeps them
(N-464). Changing Whole body or Keep original on a repeat that is already
in is another edit: one table of which cells fail, no repair. No change
to how `parallel::cut` or `common_surface` name a face: if (b) cannot be
had for the overlapping holes without that, stop there with the table.
Nothing under `vendor/`. Nothing in `app/` unless `wrap_body`'s callers
need it (then say why, and the app's modules you touched and its guards
are owed).

## The order

1. **Build (a), (b), (c) in your worktree, uncommitted, and run your
   matrix again** (the 1,449 cells, table C, review BZ's 72 nested cells
   in both orders), with these rows added: three copies of which two merge
   and one stands apart (a Linear Pattern whose spacing changes nothing
   else), a face merged on one side of an edge only (your two half-merged
   cells), a Pattern along a picked edge and about a picked axis, a Mirror
   on a picked face and on a reference plane. Every cell that builds
   carries a hand figure for its volume **and for where the feature
   landed** (its centre of mass, or the midpoint of the edge that was cut):
   a Chamfer that landed on a copy removes the same volume.
2. **Go on to commits only if all of these hold. Otherwise stop with the
   table: the choice is the architect's.**
   - (i) every cell that builds today after the insert (`raw_after_ok`)
     still builds, to the same volume to 1e-9 and at the same place;
   - (ii) every cell of a kept original whose faces did not merge: the
     name the insert wrote equals the engine's own name, and the body is
     the hand figure;
   - (iii) the 45 merged cells build to their hand figures, on the
     original's side of the merged face;
   - (iv) no cell at all lands on a copy or on another edge;
   - (v) table C: pick `a` builds (100995) in each state where the inner
     repeat is off, and `b`, `c`, `d` fail where their copy is absent;
     stage 2 of `removealone1` (160 cells, 166 neighbours, 24 added pick
     kinds, six fixtures, 18 controls) passes unchanged;
   - (vi) on every cell: Undo gives back the document as it was saved
     before the insert, byte for byte; Redo; Save and reopen; the repeat
     removed alone gives back the body before the insert;
   - (vii) `every_tracked_part_round_trips` and
     `every_part_builds_to_the_recorded_table_of_volumes` pass with no
     line of `tools/gate/volumes.txt` changed.
3. **Tests that stay**, generated from the lists (stocks, repeats, later
   rows, kinds of target), of real documents, asserting on the built
   volume and place against the hand figure and on the saved file. Show
   each part failing on content with it taken out: the insert's rewrite;
   the merged allowance; `marked_repeats`; T4; T5.
4. **The real window, hidden and private** (review BZ's item 5): a boss
   with a Fillet, then a Linear Pattern of the boss: "Fillet 1" stands and
   Properties writes 102991.416 (today: "Fillet 1 (failed)", 103000). Then
   Undo, Redo, Save, quit, reopen: the same. `solid` has no `--help`: a
   bare `solid`, `solid --help` or an unknown flag opens a real window on
   the owner's screen; end each window with the remote client's `quit`.
5. **Runs on the final head** (`export CARGO_BUILD_JOBS=4
   RUST_TEST_THREADS=4`, release, offline, one heavy run at a time):
   `cargo test --release --offline -p solid-engine --no-fail-fast`;
   `cargo test --release --offline -p solid-model --no-fail-fast` (the
   whole crate: about two hours here);
   `tools/gate/volumes.sh`; `tools/gate/demos.sh`; the app's guards
   `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`.
   The app's whole crate on the merged tree is the architect's, on another
   machine: do not run it.
6. **The changelog**: your entry under the version in work, in a person's
   words; and what is left, said plainly (a file already saved broken; the
   two later toggles, with what your table shows; the overlapping holes if
   they stay).

## As before

Keep `progress.md` and the tables in your report folder; commit as you go
on `repeatin1`; write nowhere else outside the worktree; do not end a turn
while a command of yours runs. Never a bare `patch`; never `kill` or
`pkill`. `copysay1` (in its sixth round) changes other functions of the
same files, as your table E shows; whichever lands second takes the other
in, and that is not this stage.

## Hand back

`report4.md` in your report folder and your last message the same text:
the first lines (what holds and what does not); the table against the
seven conditions; the commits; the take-outs with their panic lines; the
window's steps and what it showed; the runs (exit, passed, failed,
ignored, seconds); the table of the two later toggles; what you did not
run; `git status --short` (empty). Times from `date`.
