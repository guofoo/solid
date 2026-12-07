# Review AG, third read: `refgone` at `bd24d89e` (decision N-162)

To reviewer AG, resumed in /Users/edwardtan/git/solid-new/.worktrees/audit , detached at
`bd24d89e`. You read this branch twice and wrote none of it. The delta is
`git diff 7092b947..bd24d89e` (the head you read, `c551a069`, then two merges of `main`
ending at `7092b947`, then the N-162 commit `362c1663` and a changelog line): 16 files,
439 lines in and 38 out, in the app (`patterns.rs`, `edge_edit.rs`), the engine
(`edge_match.rs`, `part_reference/solve.rs`, `bindings.rs`, `edge_set.rs`) and the model
(`document/finish_edges.rs`, `tests/refgone.rs`, `cells.txt`). Nothing under `vendor/`.
The engineer is making the whole runs meanwhile. Clean means: no loss of work, no wrong
part or number, no false sentence. You change and commit nothing.

## Read first

**Decision N-162** in /Users/edwardtan/git/solid-new/docs/DECISIONS.md : my answer to
your second read. Your G1 and G2 stand as built (an edge that became whole is found);
what does not stand is the silence.

## What is claimed

- The engine's answer for an edge it found now carries **the stored ends that no longer
  stand at it** (`edge_match::unheld`: an end of the stored name that named a face
  beside the edge's own two, none of which stands at the edge found).
- A Fillet's or a Chamfer's **row** reads "Fillet 1 (ends elsewhere)"; its **panel** and
  the **status** say "Fillet 1: Extrude 1 edge (Line 4 / Line 5) no longer ends at the
  top of Box 2 where it was picked; it is rounded from end to end, 100 mm": the end
  named and the length now. A **sketch** that follows such an edge says the edge's
  length now, under the sketch's own row, read from a body built on it. The **Edges
  panel** says "N ending elsewhere". A row with a count and this says both. A failed or
  suppressed row says only its failure.
- It is the engine's answer, so a reopened file says it, and it stands until the edge
  is picked again.
- The table records each cell's notice (four cells say it); with the notice out the
  unit test, two cells of `refgone`, four table cells and the app's test fail.
- The changelog: "Not on a piece that was not picked" is out; listed as not said: a
  Hole placed by two edge distances and a pattern's edge, when their edge ends
  elsewhere; a sketch that no feature is built on.
- Runs by the engineer: `refgone` 20 of 20; the Delete table; the model's crate 849; the
  engine, the app, the volumes and every demo are being run now.

## What is asked, in this order

1. **Your G1 and G2 by your own steps on the hidden window**
   (`docs/notes/2026-12-07/review-ag-2-parts/`: copies only), the bracket of the twelfth
   by-hand session (Length 1 to 60), and the hole deleted: the row, the panel, the
   status and the Edges panel word for word; the length said against a hand figure; the
   same after Save, quit and reopen; after Undo and Redo; and **gone after the edge is
   picked again** (Edit the Fillet, pick the edge, Return): does a re-picked edge stop
   saying it, and does the file then hold the whole edge's name?
2. **Is every sentence true of its case?** The words name an end "no longer ... where it
   was picked" and say "rounded from end to end". Find cases where that is false or
   misleading: the edge did not grow but **its end face was made again under another
   name** (N-151's excused end: a profile line redrawn): is the edge still the same
   length and does the row then say "ends elsewhere" of an edge that ends where it
   always did?; an edge that became **shorter**; an edge where **both** stored ends are
   gone; a closed rim (a circle) that became whole; a Chamfer ("chamfered", not
   "rounded"); two edges of one Fillet, one of them unheld (which is named?); the end's
   name when the face it named was deleted with its feature (does it say a name that
   is no longer in the tree?).
3. **Cases that must say nothing:** a piece still a piece between two cuts that both
   stay; an edge picked whole; a healthy Fillet after an edit elsewhere; every part
   under `docs/notes/` and `demos/` that opens without a change of yours: does any row
   of a part nobody edited now read "ends elsewhere"? (A notice on a part that is as it
   was drawn is a false alarm: the count over the corpus, please, by a loop over the
   tracked parts with the hidden app or a test of your own.)
4. **The sketch.** G2 (the hole 16 mm away): what Sketch 4's row and panel say; the
   feature built on it; a sketch on such an edge that **no feature is built on**
   (listed as silent: confirm, and is the listing's sentence true?); a sketch read by
   two features.
5. **What is listed as not said, and whether it is harmless:** a Hole placed **by two
   edge distances** whose edge now ends elsewhere: does the hole move at all (the
   distance to a line does not depend on its ends: is it measured from the line or from
   an end)? A pattern along such an edge: do its copies move or change count? If either
   moves without a word, that is the finding, with the saved file and the figure.
6. **The status.** What the bar says after the edit that makes an edge end elsewhere,
   after the next unrelated edit, after a selection, after reopening: said once, every
   time, or not at all? (On `main` the bar's notices follow N-139; another branch in
   review is changing that. Report what this branch does; a notice the tree and the
   panel hold but the bar drops after one edit is not a finding here; a notice the bar
   gives to the wrong row is.)
7. **A row with both** a count and this notice ("3 of 4 cut, ends elsewhere"): build
   one; the row, the panel, the bar.
8. **The table and the rule out**: the eight changed lines of `cells.txt`, each old and
   new; the notice out by you (`unheld` returning nothing): which tests and cells fail,
   against the engineer's count. The 96 cells otherwise as at your last read; no test
   lost by name against `c551a069`.
9. **The cost**: `unheld` is asked of every edge found at every build: process CPU of
   one edit on the largest part you have (the enclosure of `by-hand-11/parts/`), this
   head against `7092b947`.
10. **The changelog's section** as it stands on the head, each sentence against what you
    ran; G3 of your last read.
11. **Runs**: the model's `refgone` and the Delete table; the engine's unit tests for
    `edge_match`; the two file tests. The engineer's whole crates, volumes and 34
    demos are relied on: say so. Do not make a whole run of the app's crate: the
    machine is slow.

## Rules that are not negotiable

As in every brief before, all of them: the app is started by hand only as
`MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours> SOLID_LOCK_DIR=<yours> <binary> --remote
<a COPY of a file, or a new path, in your scratch folder> > app.log 2>&1 &` and stopped
with `solid-remote N quit` (pgrep that it has gone). **The binary has no `--help`: `solid
--help`, a bare `solid` or any unknown flag opens a real window on the owner's screen.
Never start it in any other form.** Never kill, pkill or TaskStop a running app; never
touch a `solid` process you did not start. Never press Open, Import STEP, Save As, Export
STL or Export STEP in a window; never Save a document with no path. **Never type
`patch`** (`git apply` / `git apply -R` or `/usr/bin/patch`), nor `log`, `ni`, `ns`,
`nrb`, `nrd`, `myip`, `myip2`. No network requests, no installs. `../mp/makepad`,
`../mp/relax`, `../solid` are read-only. Nothing is changed in the shared checkout or
under `docs/notes/`; never bare `git stash`; your worktree's `git status --short` is
empty when you finish; private copies, logs, parts and pictures go in
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/r3 . Offline builds,
`CARGO_BUILD_JOBS=6`; the machine is shared with four other workers: one heavy run at a
time. If the permission check refuses a command, do not work round it: list the probe
as not run and say what was refused. If I say "stand still", finish the command you are
in and start no build, test or app until "go on". Times from `date`. Every figure comes
from a command's own output; list every probe you did not run.

## What to hand back

About ninety minutes. Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/review-ag-refgone-3.md . Your
final message, at most 300 words, leads with **Clean** or **Not clean**, then items 1 to
10 each in a line or two, findings worst first with steps an engineer can repeat and the
saved file, the runs with counts, what you did not run.
