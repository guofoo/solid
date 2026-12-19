# removealone1, stage 1: a measurement, no source changed (brief to an agy engineer), 2026-12-18

You are an engineer on Solid, a 3D CAD application in Rust (a workspace of four
crates and a vendored geometry kernel). This stage is a **measurement**: you
change no source that is kept, you commit nothing but (if you wish) the probe
you measured with, and you hand back a report with tables. A decision is made
from it by the architect.

- Your worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/agyE`, on the
  branch `removealone1` (created from `main`; nothing is built there yet).
- Your report folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/removealone1/`.
  Write the report there as `report.md`, with any tables beside it as `.tsv`;
  your last message is the report's text.
- The rules at the end of this brief bind you. Read them before the first command.
- Read `AGENTS.md` and `docs/ARCHITECTURE.md` in the worktree.

## The question

A known fault of `main`, queued by decision N-397 (`docs/DECISIONS.md` of the
main checkout `/Users/edwardtan/git/solid-new`, read only: search for
"removealone1"). `main`'s changelog does not list it yet; the branch
`copysay1`'s does ("Still open on `main` too"):

> a Chamfer, a Fillet, a sketch on a face, a Hole and a Shell on the
> **original** of a pattern or a mirror fail when the repeat is removed alone,
> though the original is still there ("the end of Extrude 1 is gone"). That is
> a part that does not build, not a word.

That is: a body is repeated (a Linear or Circular Pattern, or a Mirror); a
later feature is put on a face or an edge of the **original**, not of a copy;
the repeat's row is then removed by itself; the original is still in the part
exactly where it was, and the later feature says its pick is gone.

Nobody has measured how far this reaches or where it comes from. That is this
stage.

Where to start reading (checked on `main`): a row is removed through
`crates/model/src/document/delete_plan.rs` (`delete_plan`, line 330;
`delete_planned`, line 550) and `crates/model/src/document/deletion.rs`; the
words "is gone" for a lost pick are made in `crates/engine/src/bindings.rs`
(lines 178, 205, 795, 827, 984) and `crates/engine/src/edge_match.rs`; the
model's tests that build repeats are `crates/model/tests/patterns.rs`,
`copywords.rs`, `hole_copies.rs`, `delete_table.rs`,
`delete_with_dependents.rs` and `lasting_faces.rs`.

## What to measure

1. **The table of what fails.** Through the model's document (the way its own
   tests do: commands on a `Document`, then its build), no window:
   - originals: an Extrude that adds (a boss on a plate), an Extrude that cuts
     (a pocket), a Hole, and a whole body (a part that is one Extrude);
   - repeats of that original: a Linear Pattern in one direction and in two, a
     Circular Pattern, a Mirror;
   - a later feature on the **original**, made after the repeat exists: a
     Chamfer and a Fillet of one of its edges, a sketch on one of its faces
     (and an Extrude of that sketch), a Hole on one of its faces, a Shell
     that opens one of its faces, an Extrude whose end is Up to Face on one
     of its faces, a Plane on one of its faces;
   - then the repeat's row removed alone, the way the application's Delete
     does when the later feature is kept.
   For each cell: does the part build before the removal; after it; the whole
   sentence of every row that fails; the same after Undo (must be as before)
   and after Redo; the same after a save and a reopen of the document. Two
   controls per cell: the same later feature made **before** the repeat was
   added (then the repeat added and removed), and the same later feature on a
   **copy** (which rightly loses its pick). Add the cells you find are missing
   from this list and say why.
2. **The cause, per kind of failure.** For each distinct way a cell fails:
   what was saved for the pick when the feature was made (the name, as the
   file holds it); what the original's face or edge is called in the body the
   feature now receives; the first function where the two fail to meet, by
   file and line. Say whether the removal rewires the later feature's input,
   re-makes its saved names, or leaves both.
3. **Neighbours.** The same table's failing cells with the repeat
   **suppressed** instead of removed; with the repeat removed **together with**
   another row that does not hold the pick; and with two repeats chained (a
   Mirror of a Pattern), the outer one removed alone.
4. **What a repair would meet.** Without changing anything: the functions a
   repair would touch, and the honest choices (for example: re-make the saved
   name when the repeat goes; or find a name made under a repeat on the
   original when the repeat is absent). A branch under review, `copysay1`,
   changes how a removed repeat's words are re-made
   (`git diff main...copysay1 --stat`, read only; its files include
   `crates/model/src/file/names.rs`): say which of the functions you name it
   also changes, and whether it changes any cell of your table (by reading,
   not by building it).

## How

- Probes are tests of your own in the worktree, run through the model's or
  the engine's own test crates. If you commit a probe, it is in a file of its
  own named for this measurement; otherwise remove it and keep a copy in your
  report folder.
- Change no source that is kept, and nothing under `vendor/`.
- Every sentence in a table is the whole sentence as the document gives it,
  copied from the probe's output, not retyped. A cell you could not build is
  reported as not built, with why.

## Stop and report, rather than go on, if

- the fault does not reproduce at all on `main` (send what you tried);
- a cell loses work beyond a failed row (a row silently removed, a pick
  landing on another face, a different part built): send it at once, with the
  document.

## Runs

`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before every cargo command;
offline; release. Nothing starts the application in this task: **do not run
the `solid` binary** (it has no `--help`; `solid --help`, a bare `solid` or an
unknown flag opens a real window on the owner's screen).

## The report (`report.md`, and your last message)

The four answers in order, each with its evidence (the table as a `.tsv`
beside the report, file and line, the probe); what you did not measure and
why; `git status --short` and `git log --oneline main..removealone1`. Times
from `date`.
