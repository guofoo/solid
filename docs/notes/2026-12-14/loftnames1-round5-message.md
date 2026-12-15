# loftnames1, round 5 (message to the same Opus engineer), 2026-12-14

The fourth read of your branch is in. Everything of the third read holds on the new
platform (your 555 cells pass against words made by hand; the ordinal put back fails 285
of them; the six finish replays match the old platform's files byte for byte). **It is
not clean, by one finding: the impossible number comes back when a grid loses its
second direction.** The ruling is decision N-359.

Read first, in the main checkout (the trial does not hold them):

    /Users/edwardtan/git/solid-new/docs/DECISIONS.md                                              the row N-359, at the end
    /Users/edwardtan/git/solid-new/docs/notes/2026-12-14/review-be-loftnames1-fourth-read-report.md   the report
    /Users/edwardtan/git/solid-new/docs/notes/2026-12-14/review-be-evidence/fourth/               `toggle.rs` (the reviewer's regression), `toggle.out`, `switch.out`, `switch.py`, two parts (named `.solid.unchecked`: copy and rename to open one), four pictures

## Where you work now: a new place

The port to the updated platform is merged into `main` (decision N-354), and your branch
has been merged with that `main` on a trial, which is now **the branch that merges**:

    /Users/edwardtan/git/solid-new/.worktrees/new/trialA     branch `trial/loftnames1-port`, head `7cae589f`

**Work and commit there.** Your old worktree `.worktrees/reviewB` builds against the old
platform's copy, and a branch that holds the port does not build in it: leave it as it
is. The trial's `target/` is warm (the reviewer built it). Its changelog has your piece
under "v0.34.6 (in work, untagged)"; the tagged v0.34.5 entry is not yours to change. Do
not merge `main` into it: I do that.

## The finding

On a grid of 2 by 2 (Lofts of 10 by 10 by 20, pitches 30 in X and 24 in Y), Chamfer 1 mm
on the edge at (35, 24, 20): Properties rightly says "Loft 1, the copy in row 2, column 2
of Linear Pattern 1 edge (section cap / Line 2)", 7995 mm3. Then, in Linear Pattern 1,
**Second direction is turned off.** The second row goes, the Chamfer rightly fails, and
the bar says "... Chamfer 1: Loft 1, copy 202 of Linear Pattern 1 edge (section cap /
Line 2) is gone. The saved pick needs a replacement"; Properties says the same; Undo
gives the right words back, Redo the wrong ones; the file opened again says "copy 202" in
its opening notice and in Properties, while the words stored in the file still say row
2, column 2. The same on the outer grid of a Mirror, of a pattern of one direction and
of a grid.

The cause as I read it: `Document::repeat_name` (`crates/model/src/document.rs`) gives
the words' maker the pattern's **present** kind, and `copy_label`
(`crates/engine/src/pick_words.rs`) then reads a slot of the second row through the arm
for a pattern of one direction.

## The law (N-359)

**The words for a copy come from the copy's own slot, never from what the pattern is
now.** In a Linear Pattern:

- a slot of the second row or beyond is "the copy in row R, column C of <pattern>"
  whether the pattern has its second direction now or not. (Such a copy, in a pattern of
  one direction, can only be one that is gone, and the sentence already says so. The
  same words: no second form.)
- a slot of the first row is "copy N" in a pattern of one direction and "row 1, column
  N" in a pattern of two. Both are true whichever way the pattern has since been edited.

The rule is the Linear Pattern's, not every repeat's: do not read every number of 200 or
more as a grid's place (a Hole on a sketch counts its points past 200; a Circular
Pattern and a Mirror keep their words). How the maker of the words is told that the
repeat is a Linear Pattern is yours to design; keep the stride inside the engine.

## The table

The class is: **the words of a copy after the pattern that owns it has been edited.** It
is held by `crates/model/tests/gridwords.rs`, grown from its own lists:

- your arrangements (the eight, the nested ones included) and your picks;
- **by the edits of the pattern after the pick:** second direction off; off and on
  again; on, for a pattern of one direction (a pick on copy 3 is then row 1, column 3);
  the count of each direction lowered below the pick's place, so that the copy is gone;
  each count raised; the pattern renamed;
- **by the readings:** the notice the build gives for a pick that is gone, the words
  Properties is fed, and the words after the document has been written and read back;
- against **words made by hand from the row, the column and the edit**, as your table
  does now: never from `grid_place` or from the function under test;
- and where the copy is still there, that the finish still builds on it.

The table states its own size (so a table that shrinks fails), and you say the number of
cells. Take the reviewer's `toggle.rs` in as it is or folded into the table.

## Measured and listed, not repaired here

`crates/engine/src/bindings.rs` words a Hole's copies itself ("copy {slot + 1}", "point P
of copy N"; and `copy_misses` in `finish.rs`). That is `main`'s and your branch does not
touch it. **Measure it on a grid** (a Hole repeated by a pattern of two directions, a
copy that does not land on the part or whatever makes those sentences appear) and report
the words. Do not repair it: it belongs to the next piece of work, on what a pattern's
notices say (`copysay1`), and it is listed in the changelog's "Still open" if it says an
impossible number.

## What to do, in order

1. The table's new rows first, red on the present code: say how many cells fail and with
   what words.
2. The repair. Then the repair taken out again alone: the cells that fail, on content.
3. On hidden windows of the trial's release build: the reviewer's sequence (the toggle,
   Undo, Redo, Save, the file opened again), and one nested case. The bar's and
   Properties' words, the saved file's bytes on a second Save.
4. The changelog: your v0.34.6 piece says what a copy in a removed row is called.
5. Runs, each with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, as tasks you can
   stop: the release build; `gridwords`, `loftcopies`, `loftsides`, `loftnames`, `refsay`,
   `refgone`, `finish_ties`; **the engine's whole crate and the model's whole crate**
   (you add to the model's `tests/`, decision N-130; it is also this branch's first whole
   run of the model on the new platform:
   `cargo test --release --offline -p solid-model --no-fail-fast`); the guards that read
   the sources
   (`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
   `tools/gate/volumes.sh`; `tools/gate/demos.sh`.

**Not yours this round:** the app's whole crate (the reviewer runs it on this trial at
its fifth read, decision N-342), and the facade (`vendor/` is not touched: if you find
you must touch it, stop and tell me, decision N-085).

## Hand back

Your last message is the report: the head; the words before and after; the table's
cells, how many were red before the repair and how many with it taken out; the Hole's
sentences on a grid, as measured; each run's command, passed, failed, ignored and
seconds; what you did not run; every hidden window ended with `quit` and seen gone; the
trial's tree clean; nothing of yours running.

The rules of your brief and of
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md` hold: the app only
hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, private `SOLID_DATA_DIR` and
`SOLID_LOCK_DIR`), the binary has no `--help`, never Open or Save As or an export, never
`kill`; no bare short word as a command; `git add <paths>` and never `git add -A`; you
touch no other worktree and never the main checkout.
