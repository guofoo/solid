# Review AZ: `barfit1`, the status bar's fit (to the reviewer of AX, Opus 5.5, high)

A third job for you, of the same kind as the two looks at `savehand1`: a read-and-run review of
a repair you wrote none of. The case you found at 640 (the Save receipt cut to its first line
with two lines free) is case 6 of this repair's brief.

The rules are the ones you have worked under: `.worktrees/keep/common-rules.md` (read it again;
it is short). In particular: four threads (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`) for every
cargo command and gate script; the app is started only with `MAKEPAD_HIDE_WINDOWS=1`,
`--remote`, a file path, and private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`; the binary has no
`--help` (`solid --help`, `solid` alone or an unknown flag opens a real window on the owner's
screen); a window you started is ended with the remote client's `quit`, never `kill`; never
press Open, Import STEP, Save As, Export STL or Export STEP, and Save only on a document that
has a path inside your own scratch folder; `patch` is not typed in this shell (`git apply` or
`/usr/bin/patch`); nothing is pushed; you commit nothing.

## What to read

- The brief: `docs/notes/2026-12-13/barfit1-brief.md`.
- The engineer's hand-back: `docs/notes/2026-12-14/barfit1-handback-codex.md`, with
  `barfit1-failures.tsv` and `barfit1-count.txt` beside it. Its working folder, which you may
  read, is `/private/tmp/claude-501/s/283008210176/scratchpad/codex/barfit1/` (`replay.py`,
  `ruleout.sh`, `ruleouts.txt`, `runs.txt`, `frames/`, `ink.txt`, `calibrate.txt`,
  `nofit.diff`, `nohover.diff`).
- The branch: one commit, `8eedb9fa`, on `barfit1`, from `main` at `179ec335`. `main` has moved
  since only under `docs/`, so the branch's head is the tree that would be merged.
  `git diff 179ec335 8eedb9fa`.

Your worktree is `/Users/edwardtan/git/solid-new/.worktrees/v017`, which I have put at
`8eedb9fa`, detached. Build there. Put what you write in a folder of your own under the
scratchpad (`.../scratchpad/reviewAZ/`).

## What the repair claims

1. One mechanism, `App::refit_bar` (`app/src/refresh.rs`), fits the status from the whole
   message, the hint's words and the bar's own inner width, and gives the hint what the status
   leaves. Neither label's last drawn width is an input any more. `status_fitted` is the pair
   (width, hint words); a status write clears it.
2. A hover over a part in a picking tool keeps the status's pieces (the receipt, the rows, what
   comes after), so the words come back with their row boundaries when the pointer leaves
   (`app/src/parts.rs`, `PickHover.base`). A status written since the hover began discards the
   kept base.
3. A table, `refresh::tests::bar_history` (1,575 cells: seven makers of a status by what
   happens to the hint or the width, at 640, 900 and 1320, with zero, one and three rows, at
   five lengths), fails 145 cells on `main`, 89 with the old fit alone put back, 60 with the
   old hover alone put back, and none at the head.
4. Case 5 (a selected row's receipt keeps "beside an edge" after the panel has the edge's name)
   is not a fault of the fit: the stale words are in `EditStatus.row` before any fitting. It is
   left as it is and listed in the changelog.

## What I ask of you

Begin your report with one line: "Clean by N-101" or "Not clean", and which (N-284). A review
is clean when it confirms no loss of work and no wrong part or number; for this branch add: no
status that says less than the three lines allow, and no words on the bar that are not the
message's.

1. **Replay the known faults.** Cases 1, 2, 3, 4 and 6 of the brief on hidden windows, at the
   widths the hand-back's table gives, before widening, wide, and back: the lines shown each
   time, three times each for case 6 as in your own look. Case 5: confirm it is as on `main`
   and that the stale words are there before the fit.
2. **Put each repair back** (the two diffs in the engineer's folder, or your own) and see the
   table fail on content, not on a count: name one cell of each and say what it showed against
   what the message was.
3. **The table's reference.** Is what a cell is compared against made independently of
   `fit_bar`? If the reference calls the code under test, say so, and say what the table then
   cannot catch. Are its lists the ones that define the class (every maker of a status that
   reaches the bar: `status`, a field's answer, a Save receipt, a selected row, a hover on and
   off, a worker's answer after a receipt), or is a maker missing? Look for one in the code.
4. **One step to the side**, each on a hidden window, with the frame and the label's text:
   - the wrap boundary: at each of 640, 900 and 1320, the longest message that fits one line
     and the first that needs two, drawn: is every word there, is nothing clipped at the right
     edge, does the hint get what is left and no more (the engineer changed the allowance from
     "label less six" to "the bar's inner width less one", on a calibration run; check it on
     the real window, not from that run);
   - in a sketch, where the readout (`sketch_status`) takes the hint's place: draw a line at
     640 so a length is read out while a long status is on the bar, and after a resize;
   - Measure, where the hint is hidden: a long status at 640, then leaving Measure;
   - a status that arrives while the pointer rests on an edge in Fillet's Edges (a build's
     answer, or a field's answer by the keyboard), then the pointer leaving: the newer status
     must be what comes back, whole, with its rows;
   - two statuses of the same words and different rows, one after the other, with a hover
     between;
   - the Select Other tip: said once in a session, after the other pieces, and not again;
   - the hint changing its words under one status (orbit hint to a picked edge's hint and
     back): the fit must follow, with no resize;
   - a status written before the first frame is drawn and with no window (the bar's width not
     yet known): the whole message is kept; say how the code holds that (`refit_bar` computes a
     share from a rectangle that is empty then);
   - the close prompt's status ("Save, Don't Save, Cancel") with a hover in hand.
5. **Picks under the paint.** A status of three lines is drawn over the bottom of the view.
   The engineer did not repeat review AS's sweep of picks there. Do a small one: with a
   three-line status up at 640 and at 1320, pick an edge and a face whose points lie under the
   lifted lines and just above them, and say what was picked.
6. **The one-line ink.** The hand-back says the selected row's one-line status is drawn on the
   same pixel rows as before the repair, and that the tag (v0.34.4) differs from both in 828
   pixels at each width. Say what those 828 pixels are, and whether they come from this branch.
7. **The changelog.** The untagged entry on the branch: does every sentence it changed match
   the build? Case 5 must be listed as it behaves.
8. **Runs**, serial, release, offline, four threads: `refresh::tests::bar_history`,
   `refresh::tests::bar_fit`, `visit::tests::savehand` (the 265 recorded cells must be
   unchanged), `refresh::tests::approx1`, and `tools/gate/demos.sh` for v0.12, v0.21, v0.32,
   v0.33 and v0.34. The app's whole crate is not asked again: the engineer ran it less the
   three long status modules (`health_table`, `orders`, `meanings`), and the merged tree gets
   the whole suite once. List what you did not run.

One look is the timebox. Findings that are of `main` and not of this branch are listed apart,
as you did before. If you cannot write a report file, your message is the report.
