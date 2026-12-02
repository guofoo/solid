Nine findings and the v0.22 neighbours, with Save now checking its own bytes the way Open
would: thank you. That check is the one I most wanted to exist.

Your branch does not merge cleanly into `main`: three things landed while you worked (v0.27
STEP import, "opening a file builds nothing", and the second round of audit repairs), and
`crates/model/src/document.rs` conflicts. The same is true of the other fix branches, and
of each with the others. Sending five engineers through five merge rounds and five gates
would take the rest of the morning. So I am changing how this lands, and I am asking you to
do it, because you have just read all of the document's code and have nothing in flight:
**you integrate the fix release.**

## What that means

One branch, `fixes1`, that holds every fix branch that is ready, merged in turn, with every
side's intent kept, checked once.

1. In your worktree: `git fetch . 2>/dev/null; git checkout -b fixes1 fixhist`. Branch
   `fixhist` (history, outlines, density: the document review's findings 4, 6, 8, 11, 12,
   13, 16, 17, 18) has just finished its own merge with `main`: its tip contains `main` at
   `2ff3c65`. Check that with `git merge-base --is-ancestor 2ff3c65 fixhist`; if it is not
   so, stop and tell me.
2. `git merge fixdoc` (yours), then `git merge fixfiles` (files and export: the geometry
   review's findings 1, 5, 13, 14, 15 and the by-hand choice when a file changed on disk).
   Then `git merge fixview` (the view, fields, Measure, patterns and mass: the geometry
   review's findings 4, 6, 7, 8, 9, 10, 16, and two by-hand faults; it moved Measure's
   closest-point geometry from `app` into the engine).
   Each engineer's hand-back is in `DIR/handbacks/`: read the one for the branch you are
   merging before you merge it. They say what each repair is, which test shows it, and, for
   `fixfiles`, how its author wants the conflicts with STEP import resolved.
3. **The rule for every conflict:** both sides were right about something. A repair is kept
   when its regression test is kept and passes. So: no test of either side is deleted,
   weakened or marked ignored to make a merge pass; if two tests cannot both be true, that
   is a real disagreement between two repairs: stop, write down both, and hand it back to
   me rather than choose.
4. What landed on `main` and what it means for a merge, for the record: `repairs2` made a
   build's state and cause data (`BuildError`, `HistoryRow::failure`, `StepOmission`),
   split what a selection invalidates from what an edit invalidates, and indexed items and
   parents (anything that adds or removes items must keep the index true: v0.27's import
   had to be fixed for exactly that); v0.27 added an imported part and a STEP reader, and
   made Open report unknown fields; `repairs3` (not on `main` yet, it comes with the names
   fixes) makes Open build nothing.
5. Then `git merge main`. It has moved to `dd3a22c`: v0.26 (hole kinds and ribs; file
   version 25; a failed Rib passes its stock on, in `crates/model/src/document/history.rs`)
   and v0.25.1 (a sketch that keeps up: the solver and the sketch editor). The author of
   `fixhist` already looked: four files conflict (`CHANGELOG.md`, `document/history.rs`,
   `crates/model/tests/imported_step.rs`, `crates/model/tests/reference_planes.rs`); in the
   evaluator it is one more pass-through case, for Rib, beside Pattern and a Keep Original
   Mirror, and both test files have additions from each side. Their note is at the end of
   `DIR/handbacks/fixhist.md`.
6. Then, on a release build of `fixes1`: every `demos/*.sh` once, and `cargo test --release
   --offline --no-fail-fast`. `CARGO_BUILD_JOBS=4`. A demo step that times out under load
   is run again and reported as that; any other failure is a failure, and you find which
   merge brought it.
7. One changelog entry for the whole release at the top of `CHANGELOG.md`, titled
   `## Fix release (number given at the merge)`: the four branches' entries joined into
   one, grouped by what a person would notice (files and export; planes and sketches on
   faces; history and outlines; the view, fields and Measure), worst first, in the words of the entries there. Nothing
   else in `docs/`.
8. Commit on `fixes1` only. Hand back in your last message and in `DIR/report-fixes1.md`,
   **leading with "Can this be merged: Yes" or "No"**. Then, per merge: each conflicted
   file, what each side wanted there, and what the result does; the tests of both sides
   that prove it; and anything you found that neither side had seen.

Two more fix branches are still being written (`fixnames`: names on copies, hole positions,
words; `fixshell`: a Shell with the wrong wall). When they hand back I will ask you to merge
them into `fixes1` the same way, so leave it in a state you can come back to. One thing to
watch between `fixhist` and `fixview`: both rule on a part's density (the first keeps it
through edits, the second says whose density a combination takes); decision N-066 in
`docs/DECISIONS.md` is the rule for both.

The environment rules are the ones you were given.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/fixdoc
