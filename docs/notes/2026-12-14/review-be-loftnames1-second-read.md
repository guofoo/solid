# Review BE, second read: `loftnames1` round 2 (to the reviewer of round 1), 2026-12-14

Your two findings went back to the engineer under two rules (decision N-334 in
`/Users/edwardtan/git/solid-new/docs/DECISIONS.md`: a Loft side's name is a curve of the
document by its identity, translated by the one place that made the list the facade was
given; what this build writes, it reads). What was asked:
`docs/notes/2026-12-14/loftnames1-round2-message.md`. What came back:
`docs/notes/2026-12-14/loftnames1-round2-handback-opus.md`.

Your worktree `/Users/edwardtan/git/solid-new/.worktrees/audit` is on a new trial merge,
`2eaa804d` (branch `trial/loftnames1`): `main` as it now stands with `loftnames1` at
`81c5c76d` merged in. The merge was clean; git joined two hands in
`crates/engine/src/exact/recipe.rs` (this branch's Loft sections and `finishtie1`'s picks
of a finish, merged to `main` this morning). The round's own source is small:
`git diff 26ca8130..81c5c76d -- crates/engine/src crates/model/src` (`loft_rectangle` and
`Origins::loft_sides` in the engine; `old_loft` in `crates/model/src/file/names.rs`).
Nothing under `vendor/` changed in the round. Same rules as before; evidence in the same
folder under `second/`.

Read and run this:

1. **Your two findings, from your own parts and tests.** The redraw of Line 1: the Fillet
   keeps 3399.051252 and the sketch's extrusion its face; the outline stored right-first
   and the other way round: every side by its own line; equal sections widened to
   unequal; the Loft moved, saved, reopened on hidden windows: the Fillet and the Chamfer
   on the edges they were on, by geometry on a Loft that is not symmetrical; the Shell,
   the one-face Hole and `loft-start`'s notice after a reopen.
2. **The tables** (`crates/model/tests/loftsides.rs`: 320 cells, 8 edits, 11 reopen
   cells). Is the line expected under each side found by the test's own geometry, or by
   the code under test or a copy of its rule (if `loft_rectangle`'s rule is wrong in both
   places, can the table see it)? Make ten cells again yourself from a window: which
   line is under which side.
3. **The put-backs**, each alone: the translation out (the hand-back says 120 of 320 and
   the edits); `old_loft` as it was (5 of 11 and the swap); the section parent out (320
   of 320). Then **clause by clause**: the branch for equal sections (read directly) and
   the branch for unequal ones (through the list) each made wrong alone, and `None` for
   a side no single line lies on made into a guess: each must fail a cell. A clause
   whose removal fails nothing is a finding of its own kind: say it and give the test.
4. **One step to the side of the repair.**
   - Outlines that are a rectangle to the eye and stored otherwise: a side drawn as two
     collinear lines (no single line lies on it: the side has no name, and a reference
     to it says what?); the closing line drawn and not drawn; a rectangle made by the
     Rectangle tool and by a path; the second section stored in another order than the
     first; sections on a face and on an offset plane; three sections.
   - Every edit of your first matrix again, with Undo and Redo: each reference follows
     its own side or is said to be gone, and never lands on another.
   - The file: this build's save reopened and saved again is byte for byte; a name in
     the form of before 2026-12-01 ("side" along a curve with no section, made by
     editing a file) is dropped with the warning as before; the tag's files open and
     save byte for byte; with the two sections exchanged in the file the old name does
     not resolve to the other sketch's line of the same number (your earlier probe did);
     a file saved by this build opened on the tag's binary
     (`/Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.4/`): what it says
     and whether anything is lost beyond the name (reported, not held against the
     branch unless work is lost).
   - The joined file: `finish_ties` and a Fillet and a Chamfer on a Loft's side edge,
     on the trial.
5. **Runs on the trial**: `loftsides`, `loftnames`, `refsay`, `refgone`, `finish_ties`;
   the engine's whole crate; the app's `edge_edit::tests::promises` and `combine`;
   `tools/gate/volumes.sh`; the demos that use Loft or Sweep and `demos/v0.34.sh`. The
   model's whole crate was run by the engineer at `81c5c76d` (891 passed) and the
   facade's at the same head (38); neither again unless something sends you there.
6. **The changelog's piece** and its two "Still open" lines.

Your first line is "Clean by N-101" or "Not clean" and which fault. `report.md` continued
under a heading for the second read, and your last message at most 350 words, with every
probe you did not run, `git status` empty, every window ended with `quit` and seen gone,
nothing of yours running.
