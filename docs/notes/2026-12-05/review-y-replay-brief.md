# Review Y, the replay: `trim2` after its fifth round (read-only)

To reviewer Y. Your review held `trim2`'s fourth round on two faults of the class (a
Trim rewrote a Tangent at a point that it did not cut; a Trim where three curves cross
tied the three uncut curves together) and six small findings and observations. On your verdict Trim's
repair left the version in work (decision N-121). The same engineer has done a fifth
round against two rulings written from your report, and says "Can this be merged:
Yes". You replay, read-only as before: you fix nothing and commit nothing.

- The rulings: /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/trim2-round5-brief.md
- The hand-back, with the architect's reading at its end (it names three things you
  are asked about beyond your own findings): `trim2-handback-5.md` beside it.
- Your own report and work: `review-y-trim2.md` and `review-y-work/` there, and your
  scratch folder /private/tmp/claude-501/s/283008210176/scratchpad/reviewY . Put this
  replay's work in `replay/` there.
- **Your worktree has changed**: `.worktrees/reviewB` is another reviewer's now and
  is not to be touched. Yours is /Users/edwardtan/git/solid-new/.worktrees/v016 :
  first `git checkout --detach 3fc56c09` there, then build
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).
  The round is the commits after `2511f9cd`: `99fae069` (a merge of `main`: the
  Tangent at a point takes file version 45), `81670590` (rulings 1 and 2), `61832373`
  (the engine's drag retry), `bb702d86`, `e894846e` (finding 6), `3086b66a`
  (changelog), `3fc56c09`.
- A build of `main` to compare with, frozen:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-5cf94c13/solid (with its
  `solid-remote` beside it): everything the branch has of `main`, nothing of Trim.

**What your verdict decides.** Trim's repair is out of the version in work whatever
you find; if your first line is "Clean" it is the first piece of the next one. It has
been held five times by one class of fault (a relation that a saved document claims
and its geometry does not keep; a Trim that cuts, constrains or changes what the
person did not click; a file that `main` opens read differently). So say plainly, for
each finding, whether it is of that class or small, and whether `main` has it too.

## What to do, in this order

1. **Your eight findings on the new head**, each by the probe that found it, on the
   hidden window or in a test as it was found: one line each, "gone", "still there"
   or "changed to ..." with the figure.
2. **Ruling 1: a Trim writes and rewrites only what its cut made.**
   - The invariant (`tests/support/trim_check.rs`: every relation that names nothing
     of the cut is unchanged field for field; each new relation names a piece or is
     the single tie of its new end; an uncut curve keeps its points and its
     freedoms). Read it. Is it used by every test that trims, and what makes that
     so: can a test trim without it and nothing complain?
   - Attack the invariant, in a private copy, one at a time: a Trim made to rewrite a
     field of an uncut relation; to give an uncut relation a new id; to reorder the
     relations; to drop a relation of an uncut curve without a receipt; to move a
     point of an uncut curve by 1e-9; to add a second tie. Each must fail, in how
     many cells.
   - The engineer's repair out: its figure is 3 of 66 cells and your part. Say
     whether the other 63 cells could fail for any fault at all, or hold nothing.
   - One step to the side of your finding 1: a Tangent at a point the person made on
     a shared end that IS at a new end of the cut; one on the curve cut but far from
     the cut; an arc and an arc; the same after Undo and Redo; after Save and reopen.
3. **Ruling 2: one new end, one tie, to one cutter, by one rule** (the lowest id
   among the curves through the place, `Sketch::cutter`; the receipt names it,
   "... is held on Line 2 only").
   - Your three-crossing part and drag; then two, four and five curves through one
     place; curves that pass within 1e-6 and within 1e-3 of the place without
     passing through it.
   - The rule in a designer's hands: the lowest-id curve is a construction line; a
     reference edge from the part; the curve that is itself being cut (a closed
     curve crossing itself); a curve that is then deleted, trimmed away or made
     construction (what holds the end now, what the person is told); the same sketch
     drawn in another order, so that the ids differ: the same receipt in other
     words, or a different sketch?
   - The freedoms: the engineer counts them on 742 Trims. Take twenty of your own:
     the freedoms before and after by hand (minus one for each new end, nothing
     else).
   - The repair out (the engineer's figures: 30 of 40 cells, 9 of 189 fate cells).
4. **The drag's retry** (`61832373`: a one-step drag at a Tangent at a point of two
   rounds retries from the press in 2, 4 and 8 steps).
   - Where does it run (the worker, never the UI thread)? Is its work bounded: the
     count of solves for a drag that goes at once, for one that goes on the last
     retry, for one that is refused?
   - Does a retried drag end where a single step would have ended had it gone, to
     1e-9, and move nothing else differently? Can it end somewhere the person did
     not drag to (a jump to another solution)? Your 434 drags again, and the window
     (a drag arrives there in small steps: does the retry ever run?).
   - Is the retry really only for this pairing, and does any other drag change
     (line and circle, arc and arc; a sketch with no Tangent at a point at all: the
     same figures as the frozen `main`, to the bit)?
5. **Version 45.** A file with a Tangent at a point, saved by the branch: opened by
   the frozen `main`: refused in which words, and the file on disk untouched? A file
   with none: the bytes `main` writes, and version as on `main`? Version 43: refused
   in which words on both? The four fixtures moved from 43 to 45: read the diff of
   one. Your 61 files of the earlier rounds: what each does now.
6. **A file that `main` opens, this branch opens the same**, by your own tool against
   the frozen `main` (`5cf94c13`): your documents of the last read and every tracked
   part: the same solved figures to 1e-9, freedoms, redundant list, bytes on save.
   (The engineer's record `opens_as_main` was not made again in this round.)
7. **The lever from a blank sketch, by the designer's own steps**, with its trims:
   what is lost, what the receipt says, and the sketch still builds to 2514.416,
   3013.634 and 3474.982 mm2 and 34,749.824 mm3.
8. **The runs**, once, one at a time: the model's whole test crate with
   `SOLID_SKETCH_COMPARE=1`, the engine's tests, the app's whole test crate,
   `tools/gate/volumes.sh`, `tools/gate/demos.sh` on every demo.

## Rules that are not negotiable

Read-only: no product file edited in the worktree, nothing committed; private copies
(`git archive` of the head into your scratch folder, its own target) for faults put
back. `../mp/makepad`, `../mp/relax` and `../solid` are read-only; no network
requests, no installs. Offline builds with `CARGO_BUILD_JOBS=6`; the machine is shared
by five workers: one heavy run at a time. By hand the app is started only like this:
`MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours> SOLID_LOCK_DIR=<a folder of
yours> <the binary> --remote <a COPY of a file, in your scratch folder> > app.log 2>&1
&`, always with a file path, and stopped with `solid-remote N quit` (confirm with
pgrep that it has gone); never kill or pkill; never touch a `solid` process you did
not start. The demo scripts and the tests start the app their own way, and that is
allowed. Never press Open, Import STEP, Save As, Export STL or Export STEP in a
window, and never Save a document with no path. Build nothing and change nothing in
the shared checkout /Users/edwardtan/git/solid-new . A check that a body is exact uses
the display worker's final answer. Times from `date`. **Wait for your own runs in the
foreground of your own turn: do not leave a run in the background and end your
turn.** Honest reporting: a probe not run is listed as not run.

About two hours.

## What to hand back

Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewY/review-y-replay.md , its
first line **"Clean"** (no loss of work, no wrong part or number, nothing a saved file
loses or changes, no relation a document claims that its geometry does not keep, no
honest edit refused) or what holds the merge. Then the findings worst first, each with
its kind, CONFIRMED or SUSPECTED, the steps and the file, whether it is of the class
that held the branch before or small, and whether `main` has it too; your eight, a
line each; the invariant attacked, with counts; the lowest-id rule in a designer's hands;
the retry's bounds; the faults put back with counts; the runs; and every probe you did
not run, and why. Your final message (by SendMessage to "main" if your one hand-back
is spent): at most 300 words, the first line the report's first line, then the
findings in a line each, the counts, and the report's path.
