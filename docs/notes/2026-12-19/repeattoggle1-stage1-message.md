# repeattoggle1, stage 1 (measure, change no source): the message to the repeat-insert engineer, 2026-12-19 (decision N-500)

Your stage 2 of `repeatin1` (`eed457b2`) is taken as it stands and is
with its reviewer now. **Its worktree is closed to you while it is under
review.** Your worktree for this piece is new:

- worktree `/Users/edwardtan/git/solid-new/.worktrees/new/agyF`, branch
  `repeattoggle1`, cut from `eed457b2` (the same commit you left);
- report folder `/private/tmp/claude-501/s/283008210176/scratchpad/agy/repeattoggle1/`;
  your stage 2 report and its toggle table are copied there
  (`stage2-report.md`, `table_toggles.tsv`), with decision rows N-464
  and N-472 (`decisions.md`).

**Read nothing outside these two folders with your file tool, and
nothing under `.worktrees/new/agyE` by any means: such a read is refused
and ends your run.** Every path you remember under `agyE` is the same
file under `agyF`.

**Run every command in the foreground and wait for it in the same turn.**
A long run is one foreground command with its output sent to a file in
your report folder; read the file's last lines when it returns.

## The fault

Your own table: on a repeat that is already in the tree, switching
Whole body on or off breaks the later rows on the rest of the body (14
of 24 cells), and switching Keep original back on after an insert with
it off breaks the rows on the original (7 of 10). A person ticks one box
and loses rows that stood. The insert now says whose the picks are; the
box does not.

The doors, as I found them on your head: `Document::set_whole_body`
(`crates/model/src/document/patterns.rs`), called from
`app/src/actions.rs`; Keep original through `set_keep_original` in
`app/src/patterns.rs`, which ends in `Document::set_mirror`.

## What I think the rule is (law R (e), not ruled until your table is in)

A change of Whole body or Keep original on a repeat already in the tree
re-applies the insert's rule for the new setting, in the same Undo
step: the picks of later rows carry what `wrap_body` would have written
had the repeat been put in with the new setting. Only on rows that
stand before the change; nothing is written on a row that has already
failed; a pick on a copy (instance 1 or later) is never touched; nothing
is inferred when a file is opened (N-464).

## Measure (this stage changes no source and repairs nothing)

The rule lives in your probe, as in `repeatin1`'s stage 1. Tables into
your report folder.

1. **`toggle_base.tsv`: whose fault.** Your 68 rows again on three
   builds: `main` and `e787d107`, each from a private archive under your
   report folder (`git archive <commit> | tar -x -C <a new folder>`,
   built there), and your head. A cell that builds after the toggle on `e787d107` and
   fails on the head is `repeatin1`'s own and I need it at once: put it
   first in your report.
2. **`toggle_rule.tsv`: does the rule give the engine's own names.**
   The stage 1 matrix (the nine stocks, the target kinds, the later
   rows, the four repeats), for each of: Whole body off to on, on to
   off; Keep original on to off, off to on; and each pair done twice
   (there and back). For every cell: built before the toggle; the names
   your rule writes against the engine's own names on the body built
   with the new setting; whether the document equals, pick for pick,
   the one made by inserting with the new setting from the start; the
   volume against a hand figure and the place of the feature.
3. **`toggle_made_after.tsv`: picks made after the insert.** A row
   added after the repeat was put in: on the rest of the body in
   feature mode (unmarked, rightly), on the original, on a copy. Then
   each toggle. What the rule writes, what builds, where it lands. A
   pick on a copy must end on that copy or fail; it may never move to
   the original.
4. **`toggle_keep_off.tsv`: is Keep original decidable.** With Keep
   original off, what the engine names the mirrored body's faces (with
   a mark or without), and what a pick made on it then carries. If a
   pick made on the copy while the original was off cannot be told from
   a pick made before the insert, say so with the cells: then the rule
   cannot write on those and the choice is mine.
5. **`toggle_roundtrip.tsv`.** With the rule in the probe: Undo (the
   document as before the toggle), Redo, Save and reopen, the repeat
   removed alone, on every building cell; and whether each door runs in
   one staged group, so that a rewrite rides in the same Undo step, as
   it does in `wrap_body`. Say what each door is today (one edit, one
   Undo step, or not).
6. **Nested and merged.** Table C's two chains (a Mirror of a Pattern, a
   Pattern of a Mirror) with a toggle on the inner and on the outer;
   the 45 merged cells with a toggle.
7. **Tracked parts.** How many hold a Pattern or a Mirror with a later
   row; none is changed by this stage; the count only.

## Stop

No source file changes; `git status --short` is empty when you hand
back. Do not start the repair. If a build does not start in the new
worktree, stop and say what it printed.

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one
heavy run at a time. Never a bare `patch` (`git apply` or
`/usr/bin/patch`); never `kill` or `pkill` in any form. No window is
needed for this stage; if you start one it is hidden and private and
ends with the remote client's `quit` (`solid` has no `--help`: a bare
`solid`, `solid --help` or an unknown flag opens a real window on the
owner's screen).

## Hand back

`report.md` in your report folder and your last message the same text:
first, any cell that is `repeatin1`'s own; then the seven tables with
their counts; where the rule and the engine differ, cell by cell; what
you would rule and what you could not decide; what you did not run;
`git status --short`. Times from `date`.
