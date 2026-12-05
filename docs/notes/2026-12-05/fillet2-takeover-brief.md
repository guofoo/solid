# fillet2, taken over: say what the second round did, take the kernel's repair, finish

You are taking over the branch `fillet2` (a fillet or chamfer at the foot of a boss:
the picks keep their names through edits, and a refusal gives a figure of the exact
body) in the worktree `/Users/edwardtan/git/solid-new/.worktrees/audit`, head
`1246fd28`, clean. You wrote none of it. Its engineer (a Codex session) was stopped by
its provider's usage limit during the final runs of its second round and cannot be
resumed. There is no hand-back: the commits are all there is.

Read first, whole:
- `/Users/edwardtan/git/solid-new/AGENTS.md` (the project's rules).
- The review that held the first round, and the rulings A to E the second round was
  held to: `docs/notes/2026-12-05/review-u-fillet2.md` and
  `docs/notes/2026-12-05/fillet2-round2-brief.md` (both under
  `/Users/edwardtan/git/solid-new/`). The reviewer's probes, hand figures and parts:
  `/private/tmp/claude-501/s/283008210176/scratchpad/reviewU/`.
- What the kernel now does, merged into `main` since the branch last took it:
  `docs/notes/2026-12-05/kernel2-handback.md` and `kernel2-handback-2.md`, and
  decisions N-117 and N-119 in `docs/DECISIONS.md` (N-119 may still be in the notes
  only: `exact2-brief.md` says the same).

Your scratch folder: `/private/tmp/claude-501/s/283008210176/scratchpad/fillet3` (make it).

## Part one, before you change anything: what was done

The second round is the commits `9d852fc4`, `7ea20dc6`, `79ca9438`, `d29cc92a`,
`437d54d8` and `1246fd28` (the first round is `264e026f` and `4d2155b5`). For each of
the rulings A to E say, from the code and the tests and not from the commit messages:
done, partly or not; the table that holds it and its cells; and whether that table
fails with the repair taken out (try it for A and B in a private copy: these two hold
the merge). Twenty lines, at the head of your hand-back's file
(`fillet3/what-was-done.md`). If a ruling was narrowed to the reviewer's examples to
reach its table, say so: that is what held the first round.

## Part two: what is yours

**1. `git merge main`.** It brings the kernel's second repair. The lever's fillet at
the foot of a boss as wide as the web's end now builds: R3 at boss radius 15, 16.5,
17, 17.09, 17.125, 17.25, 17.375, 17.5 and 18. The branch was told to keep "which
radii the kernel builds" as one list in one place: turn it there, and every
expectation that said radius 18 fails. The changelog's known problem about the limit
at 17.125 goes; what is still refused is said as it is (`kernel2-handback-2.md`: the
hair cases; a raw "upstream status 1007" for some offsets, which has no words yet and
gets them in a later piece: list where the window can show it, do not rewrite it).

**2. One measure of a face's width.** The facade now has it:
`makepad_csg_brep_model::query::face_width_beside`, the least distance between the
exact curves, the figure its own sentence gives ("a face beside the selected edges is
3 mm wide"). Ruling A asked this branch for a general exact measure, and `7ea20dc6`
and `79ca9438` built one in the engine. There is to be one: where the engine measures
what the facade's function measures, it calls the facade's and its own goes; what the
engine measures that the facade does not (the height of a boss's wall above the
adjoining face, if that is so) stays, and the hand-back says which is which. A table
cell for each shape of ruling A compares the figure in the engine's sentence with the
facade's to 1e-9 mm where both speak.

**3. The lever's volumes.** Where the fillet now builds, a cell holds its volume
against the hand figure (the ten levers and the one at 16.5 are worked in
`docs/notes/2026-12-05/exact1-report.md`, sections 2 and 6, with the probe that
computes them). Hold them to 0.01 mm3 and say in the test why not finer: the sketch
hands the kernel a boss 4e-11 mm off the web end's centre and the fillet magnifies it
to as much as 6.7e-3 mm3; the branch `exact2` repairs that (N-119) and takes these
cells to 0.001. Put the tolerance in one named constant so that `exact2` turns one
line.

**4. The failure the last commit wrote down as a known problem.** `1246fd28` adds to
the changelog: "Reopening a finishing feature with an older end-qualified pick can add
a migration observer to its plain modeling recipe. A version-27 patterned cut retains
its saved bytes and pick, but its recipe compares unequal after reopening." A failing
test is not a known problem. Find the test, reproduce it, find the cause. The rule:
opening a file changes nothing about what it builds: the recipe of a file reopened is
the recipe of the file as it was saved, for every version the reader takes. Repair
it, with a table over the reader's versions that hold such picks (27 to 44), and take
the changelog's sentence out; or, if the two recipes differ only in something that
builds nothing and the test compares too much, show that and say what the comparison
should be.

**5. Whatever part one finds not done of A and B.** They hold the merge. C, D and E
after them. If A's general measure cannot be finished in the time, hand back "No" with
the shapes it covers.

## Runs, once, at the end, one at a time

Build every target; the engine's tests; the model's whole test crate; the app's whole
test crate; `tools/gate/volumes.sh`; `tools/gate/demos.sh` on every demo.
`CARGO_BUILD_JOBS=6`; the machine is shared by five workers: never two heavy runs
side by side.

About two and a half hours.

## Rules that are not negotiable

Work only in your worktree and your scratch folder; never edit the shared checkout
`/Users/edwardtan/git/solid-new` in place; commit on the branch `fillet2`, never
rewrite its history, never push. `../mp/makepad`, `../mp/relax` and `../solid` are
read-only; **nothing under `vendor/`** (the facade is called, not changed: if it lacks
something, say what); no network requests, no installs, no new crates. UI code reaches
geometry only through `engine`; the UI thread never blocks. By hand the app is started
only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours>
SOLID_LOCK_DIR=<a folder of yours> ./target/release/solid --remote <a COPY of a file,
in your scratch folder> > app.log 2>&1 &`, always with a file path, and stopped with
`./target/release/solid-remote <pid> quit` (confirm with pgrep that it has gone);
never kill or pkill; never touch a `solid` process you did not start. Never press
Open, Import STEP, Save As, Export STL or Export STEP in a window, and never Save a
document with no path. A test waits for something it can observe and never on the
clock; a check that a body is exact uses the display worker's final answer; a test
takes its temporary folder from `TempPlace`. A repair is done when its test fails with
the repair taken out. Times from `date`. Honest reporting: a failure is a failure, a
check not run is not run.

## What to hand back

At most 350 words, leading with **"Can this be merged: Yes"** or **"No"** and why:
part one in five lines (A to E: done, partly, not); the commits after `1246fd28`;
the radii list and what turned; the one measure (what goes through the facade, what
stays in the engine, the cells); the lever's volumes, the worst against its hand
figure; the recorded failure: its cause and the repair or the reason; what of A and B
you finished; every sentence and expectation that changed, old and new; the runs with
counts; what is left. The reviewer who read the first round reads your head.
