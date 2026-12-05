# Review U: `fillet2` before its merge (the lever's fillet that fails after a change of size)

You are a reviewer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. A Codex engineer has diagnosed and partly repaired one finding of a
designer's session, on the branch `fillet2`, and says it can merge "after independent
review". You are that review: a Claude engineer who wrote none of it. You read and run
the branch, **read-only**: you fix nothing and commit nothing. Read
/Users/edwardtan/git/solid-new/AGENTS.md first.

- The engineer's brief, with the rulings it worked to:
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/fillet2-brief.md
- Its hand-back, with the architect's reading at the end:
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/fillet2-handback.md
  Its logs and its diagnosis are in
  /private/tmp/claude-501/s/283008210176/scratchpad/fillet2/ (`diagnosis.txt`,
  `repair-removed.log`, `table*.log`, `engine-model.log`, `volumes.log`, `demos.log`):
  read them, and take nothing from them on trust.
- The designer's own steps for the lever: lines 55 to 65 of
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/notes-running.md ; the
  parts are in /Users/edwardtan/git/solid-new/docs/notes/2026-12-04/by-hand-9/parts/
  (`lever-built.solid` before the change, `lever-changed.solid` after it).
- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/reviewA . First
  `git checkout --detach 0c2cf9c6` there (the branch's head; its two commits are
  `264e026f` and `4d2155b5`, the rest are merges of `main`), then build
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewU
  (make it). Your report goes there as `review-u-fillet2.md`, your probes in `probes/`.
- A build of `main` to compare with: the frozen copy at
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin/solid (with `solid-remote`
  beside it). Build nothing and change nothing in the shared checkout
  /Users/edwardtan/git/solid-new .

## What the branch says it does

1. The 0.002 mm and 0.004 mm of the old refusals were distances measured on the
   display's triangles, not in the body: the boss's wall and the web's end are one
   cylinder, flush. The refusal no longer says them.
2. The two halves of the boss's junction edge carried the same name and were kept by a
   point; each is now named by the face it ends at, so the pick follows a change of
   boss diameter, centre distance and web thickness.
3. Where a fillet fails at the foot of a round boss, the refusal says how far the boss
   stands above the face and what the fillet needs ("The boss stands 1 mm above the
   adjoining face. A 3 mm fillet needs 3 mm.").
4. **Not repaired, and said so:** on the resized lever (boss radius 18, step 4 mm) the
   kernel cannot close the corner where the R3 fillet ends, and the row still fails,
   now in the kernel's words. Every radius-15 case builds and every radius-18 case
   fails. The part keeps its unfilleted volume, 31,661.841 mm3.

## What to do, in this order

1. **Replay the designer's steps on the hidden window**, from a copy of
   `lever-built.solid`, on the branch and on `main`'s frozen build: the change of size
   (centres 80 to 100 and Radius 15 to 18 in the web's sketch, diameter 30 to 36 in
   the boss's sketch, the web's Depth 10 to 8), one edit at a time. After each: does
   Fillet 1 keep its edges (no "lost", no "no longer at the stored point"), what does
   its row say, what do Properties and Edges say. One line each, the words quoted,
   branch beside `main`. Save, reopen, and say again.
2. **Is each sentence true where it is said?** This is the heart of the review.
   - "The boss stands N mm above the adjoining face. A R mm fillet needs R mm": find
     where it is decided (`crates/engine/src/exact/boss_fillet.rs`) and try it where it
     might be said and be false, or be true and not said: a step of exactly R (does the
     fillet build?), a hair under and a hair over; a boss whose top is not a flat cap
     (a chamfered or filleted rim, a domed or drilled top); a boss on a sloping face; a
     conical boss; a square boss; a pocket's floor (a concave rim that is no boss); a
     fillet that fails for another reason on a boss tall enough (the sentence must not
     blame the height then); two bosses of different heights picked together (which
     height is said?).
   - "The exact kernel reports that ...": read it on the window for the resized lever.
     Is it a sentence a designer can use, does it name the place, and is anything in it
     not so?
   - The old sentence ("The distance to the next edge across the face is ... mm"): the
     engineer says the figure was measured on triangles. Where is it still said? Find
     one case where it is still said and the figure is not a distance in the exact
     body, or say that you looked and where. A figure that is not true of the body is a
     finding, whoever's branch it is on; say whether `main` says the same.
3. **The names.** A file with Fillet 1's picks saved by `main` (the designer's
   `lever-built.solid` and `lever-changed.solid` are two): does the branch open it,
   build as `main` builds it, and save it as the same bytes if nothing is edited? A
   file saved by the branch with the new names: does `main`'s frozen build open it, and
   what does it do with the picks (a file the last release cannot read is a finding
   unless the file's version says so)? The pick after: Undo and Redo of each edit,
   Suppress and Unsuppress of the boss, Roll Back before the Union and forward, a Mirror
   of the part, the bottom side's junction (reach it by Select Other).
4. **Put the repair back** (N-103): each of the two commits' repairs taken out alone in
   a private copy (the names; the measured height; the outward-facing test of
   `4d2155b5`), and the tests that fail counted. One that fails nothing is a finding.
   The engineer's figures: 48 naming cells and 9 flush-wall cells pass; 32 large-boss
   cells fail with the repair out.
5. **One step to the side.** The class is "a junction edge keeps its name through a
   change of size" and "a refusal says the true obstacle". At least: a boss that is not
   flush with the web's end (a full circle of junction, one closed edge); a boss flush
   on one side only; a rectangular boss; a boss made by Extrude from a sketch on the
   face (no Union); the same lever built with the web's Depth changed first; the
   fillet's Radius changed to 1 on the resized lever (does a small one build at radius
   18? at which radius does it stop?). Volumes against hand figures worked twice where
   a fillet builds.
6. **The hand figures**: 24,206.536787 (the built lever with the large boss's fillet)
   and 31,661.841 (the resized lever without it), each worked by you independently.
7. **The kernel's case, for the engineer who will repair it** (ten minutes, no more):
   the smallest document you can save that shows it (two extrusions, their union, one
   R3 pick), as a part in your scratch folder, with the boss radius at which it first
   fails between 15 and 18 if a quick bisection shows one.
8. **The runs**: the engine's and the model's tests, **the app's whole test crate (the
   engineer did not run it)**, `tools/gate/volumes.sh`, `tools/gate/demos.sh` on every
   demo. Every expectation of a test or a demo that the branch changed
   (`git diff main...0c2cf9c6`): is each what a ruling asks, and does any check less?

## What a finding is

Loss of work, a wrong part or a wrong number first; then a sentence that is not true;
then a pick that does not follow; then the code (`boss_fillet.rs` is a special case for
one shape: say whether it is the right place and the right size for what it does, or a
patch that the next shape will fall through). Each finding: CONFIRMED on the window or
by a test, or SUSPECTED by reading, with the steps and the file. Say for each whether
`main` does the same.

## Rules that are not negotiable

Read-only: no product file edited in the worktree, nothing committed; private copies
for repairs taken out. `../mp/makepad`, `../mp/relax` and `../solid` are read-only; no
network requests, no installs. Offline builds with `CARGO_BUILD_JOBS=6`. By hand the app
is started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours>
SOLID_LOCK_DIR=<a folder of yours> ./target/release/solid --remote <a COPY of a file, in
your scratch folder> > app.log 2>&1 &`, always with a file path, and stopped with
`solid-remote N quit` (confirm with pgrep that it has gone); never kill or pkill; never
touch a `solid` process you did not start (the owner and four other workers have their
own). The demo scripts and the tests start the app their own way, and that is allowed:
run `tools/gate/demos.sh` against `./target/release/solid` itself, wrapped in nothing.
Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and never
Save a document with no path. A check that a body is exact uses the display worker's
final answer: the machine is busy. Times from `date`. Wait for your own runs to end
before you hand back. Honest reporting: a failure is a failure, a probe not run is
listed as not run.

About an hour and a quarter.

## What to hand back

Your final message, at most 300 words: its first line **"Clean"** (no loss of work, no
wrong part or number, no sentence that is not true) or what holds the merge; then the
findings worst first, a line each; the replay beside `main`; the repairs taken out and
what failed; the runs; the path of your report, which lists every probe you did not run
and why.
