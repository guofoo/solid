You are a reviewer on Solid, a 3D CAD application in Rust on Makepad. This is review BF:
one repair, `barfit2`, written by another engineer (a Codex agent). You wrote none of it
and you start without its author's context. You read it and run it; you change nothing
for good and commit nothing.

    worktree: /Users/edwardtan/git/solid-new/.worktrees/tester   (branch `trial/barfit2` at `ca9c95de`: today's `main` with `barfit2` merged into it, no conflict)
    evidence folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewBF/

The trial merge is what would land. The branch's own diff is `git diff 3ccd0a9a..9f52daeb`
(8 files under `app/src` and the changelog, 530 lines in, 38 out).

Read first, in this order:

1. `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`: the rules of the
   house. Every line binds you, the ones about starting the app above all.
2. `docs/DECISIONS.md`, rows N-284, N-321, N-322, N-329 and N-330 (in the main checkout,
   `/Users/edwardtan/git/solid-new/`, which you read and never build in or edit).
3. In `docs/notes/2026-12-14/`: `review-az-barfit1.md` (the review that found this, and
   its point 3 on a table whose reference is the code under test), `barfit2-brief.md`,
   `barfit2-stage1-handback-codex.md` (the measurement: 132 cells), `barfit2-stage2-message.md`
   (the ruling the repair was built to) and `barfit2-stage2-handback-codex.md`. The
   engineer's parts, scripts and frames are in
   `/private/tmp/claude-501/s/283008210176/scratchpad/codex/barfit2/` (`parts/`,
   `stage2/`); the parts are also in `barfit2-stage1-evidence/parts/` named
   `.solid.unchecked` (rename a copy in your own folder to open one).

## The fault and the repair

After Finish Sketch the bar shows a status ("Sketch 1: 1 closed outline. Extrude makes a
body from it") and, in the hint's place, a readout about the sketch's constraints. On
`main` and on the tag the readout was a sibling of natural width served first: in a
narrow window it took the whole line, the status was not shown at all, and the readout
was clipped at the window's edge inside a word or **inside a number: "has 1" where the
sketch has 14 degrees of freedom**.

The ruling (N-330): (1) the status has its fit first, in the bar's whole width, up to
three lines; (2) the readout stands beside it on the status's last line where it fits
whole, otherwise on a line of its own below where the status has one or two lines, and
where the status has three, in what is left of the third; (3) the readout is whole, or
ends after a whole word or number with "…", and where not even its first word and the
"…" fit it is not shown; (4) one fit without history: from the status's whole message,
the readout's whole text and the bar's width, nothing last drawn. And: **the view does
not move under a held pointer** (the bar's extra lines are painted over the view's lower
edge); that the painted lines can change during a drag of a constrained point is listed
as open and is not a finding.

## What a review is here

- **Your first line** is "Clean by N-101" or "Not clean" and which fault (N-284). A review
  is clean when it confirms no loss of work and no wrong part or number. Here a wrong
  number is a number on the bar that is not the sketch's (a cut digit), and a loss is a
  status a person was owed and did not see.
- **You judge the branch** (N-322). A fault that is `main`'s by a route this branch does
  not touch is reported apart and does not decide the first line.
- **Replay the known faults, put each repair back out to see its tests fail, go one step
  to the side, and list every probe you did not run.**

## 1. Replay (hidden windows of a release build of the trial merge)

The three "14" documents (`number640`, `number900`, `number1320`) each at 640, 900 and
1320 and back at 640; the first review's route on `w200` (Sketch Front, Line, a closed
rectangle, Finish Sketch) at 640 and 900; `marked` at 900; `tangent` at 1320. For each:
the status's lines and words, the readout's words and where it ends, nothing overlapping,
with frames. Properties says 14 where the bar says anything about the number.

## 2. Put-backs

Each alone, nothing else running in the worktree, put back and `git status` empty before
the next: the old layout (the readout a sibling of natural width); the fit reading the
last drawn width; the cut at any glyph in place of the cut at a whole token. The
engineer reports 173, 7 and 48 failing cells, six of the last turning "14" into "1…".
Say what you got, and that each fails on content.

## 3. The tables' reference

`refresh::tests::bar_fit` (with `bar_fit/readout.rs`) and `refresh::tests::bar_history`:
is what a cell expects independent of the fitting code it judges (review AZ's point 3)?
Say exactly what is measured afresh and what is taken from the code under test.

## 4. One step to the side. These are the ones I most want answered.

a. **Tokens.** What is a "whole number" to the cut: a decimal (22.5), a negative, a
   number with a unit behind it, a number inside a name ("Bracket 14", a sketch named
   "14")? Make names and sketches that put each at the window's edge, as the engineer
   did for "14", and say what the bar ends with. A name cut to another name that exists
   in the part is worth saying too.
b. **Boundaries.** For one document, every window width from 600 to 1400 in steps of 10
   (and of 1 around each width where the readout moves from beside the status to below
   it, or from whole to cut): the status always equal to its fit in a fresh bar of that
   width, the readout always whole tokens, never overlapping the status, never a
   different result on a second draw at the same width, the same going up as coming down.
c. **A status of exactly one full line, of exactly two, of exactly three**, with the
   readout: where it stands and what it shows.
d. **The exits.** With the readout up: another command, a pick, a hover in Edges and
   leaving it, Measure, Save, the close prompt, a file already open elsewhere: the
   readout goes and the next message is whole; nothing of the readout stays behind a
   later status; coming back to the sketch (Edit Sketch, Finish) shows it again whole.
e. **Outside a sketch nothing changed.** The ordinary hint beside the status at 640, 900
   and 1320 (one, two and three status lines): compare frames of the trial merge with
   frames of `main` built in your own copy (not in the main checkout), pixel for pixel
   over the bar. The status label now stands inside an overlay; its ink must be where it
   was.
f. **Clicks and picks under the lifted lines.** With the readout on a line of its own,
   a click in the part of the view it covers: the same as on `main` with a two-line
   status there.
g. **The held pointer.** Through the drag of the constrained point (the engineer's
   `drag.py`), the canvas's rectangle is the same at down, every move and up.

## 5. Runs (serial, release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`)

The app's `refresh::tests::bar_history` and `refresh::tests::bar_fit`, `combine`,
`refresh::tests::sketch_area`, `savehand`, `part_sketch::tests` and `dimensions::tests`
(`-p solid -- <filter>`); `tools/gate/demos.sh demos/v0.11.sh demos/v0.21.sh
demos/v0.22.sh demos/v0.34.sh`. Not the app's whole crate (the engineer ran it less the
three long status modules: 1,277 passed) and not the other demos (the engineer ran all
34): the architect runs everything once on the merged tree.

## 6. The changelog

The paragraph beginning "After Finish Sketch, the bar shows what you drew first" and the
two lines under the piece's "Still open" match what you saw, in a user's words.

## Practical

- The app has no `--help`: `solid --help`, `solid` alone or an unknown flag opens a real
  window on the owner's screen. Start it only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`,
  a file path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`. Never press Open, Import
  STEP, Save As, Export STL or Export STEP; never Save a pathless document. End every
  window with the remote client's `quit` and see it gone. Never `kill` or `pkill`
  anything; other `solid` processes and other agents' runs on this machine are not yours.
- Never type `patch` (in this shell it fetches from npm): `git apply` or `/usr/bin/patch`.
  Quote globs. A run of more than a minute is a background task you can stop. No wait on
  the clock: wait for something you can observe, up to `tools/gate/hang-seconds`.
- A temporary probe (a test file, a log line, a repair taken out) is in the worktree only
  while nothing else of yours runs there and is taken out straight after; `git status` is
  empty at the end.
- The harness may refuse you a report file. Then your final message is the report: the
  first line as above, then what you saw with figures and frames' names, the runs with
  counts and seconds, what is `main`'s apart, and every probe you did not run.
