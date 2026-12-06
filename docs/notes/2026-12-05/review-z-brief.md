# Review Z: `exact2` before its merge (read-only)

You are a reviewer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. You wrote none of this branch and you start without its author's
context. The branch `exact2` changes how every sketch is solved and stored: what a
sketch's relations make one is solved and stored as one, two fixed things said to be
at one place are one place, a solve goes on to the floor, and there is one pose. Its
engineer says "Can this be merged: Yes". You read it and run it, and you try to break
it. You fix nothing and commit nothing.

Read first, whole:
- /Users/edwardtan/git/solid-new/AGENTS.md (the project's rules).
- Why: decisions N-117 and N-119 in /Users/edwardtan/git/solid-new/docs/DECISIONS.md ,
  and the diagnosis they came from,
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/exact1-report.md .
- The rulings: `exact2-brief.md` in the same notes folder.
- The hand-back, with the architect's reading at its end (it names what you are asked
  to settle): `exact2-handback.md` there. The engineer's logs and probes are under
  /private/tmp/claude-501/s/283008210176/scratchpad/exact2/ .

Setup:
- Your worktree /Users/edwardtan/git/solid-new/.worktrees/reviewB : first
  `git checkout --detach 5d48141f` there (the work is the commits after `93abbb51`),
  then build
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).
- Your scratch folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewZ (make
  it; probes in `probes/`, parts in `parts/`).
- A build of `main` to compare with, frozen:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-b9f1f85e/solid (with its
  `solid-remote` beside it): everything the branch has of `main`, nothing of this work.
  To have the OLD files (the branch rewrote 126 tracked parts): `git archive 93abbb51`
  into your scratch folder.

**What is being decided.** This changes the stored numbers of every sketch that is
opened, and it goes into the version in work only if you find it clean: no loss of
work, no wrong part or number, nothing a saved file loses or changes but numbers by
less than 0.000001 mm, no sketch that solved before and does not now, no sentence
that became false. Say plainly which findings are of that kind and which are small.

## What to do, in this order

1. **An old file, opened and saved.** For every tracked part as it was at `93abbb51`
   (`tools/gate/parts`, `samples`, `crates/model/tests/fixtures`, `demos/fixtures`,
   and the parts under `docs/notes/`), with a tool of your own and not the
   engineer's table: opened by the branch and saved, against the old file: every
   stored number moves by less than 1e-6 mm (say the largest and where); nothing else
   differs (relations, their order and ids, names, versions, features, picks); the
   freedoms, the redundant list and the failing list are what the frozen build of
   `main` gives; a second open and save writes the first's bytes. Then the reverse:
   a file the branch saved, opened by the frozen `main`: does it open, with the same
   lists, and what does `main` save?
   (The architect has ruled that the parts under `docs/notes/` are NOT to be
   rewritten in the repository; the engineer is taking that part of commit `4a622cc5`
   back in a follow-up. You check the rule on old files, which is the same check.)
2. **Opening changes the pose and does not mark the document changed** (ruling 4), on
   the hidden window: open an old file and quit: is the file on disk untouched, and
   is anything asked? Open, Save: the bytes. Open, one edit, Undo: is the document
   clean or changed, and what would Save write? A crash after opening (the remote
   client's `crash`): what recovery offers. A sketch that does not reach the floor
   (`lever-trim-refused.solid` in the ninth by-hand session's parts): it keeps its
   first pose: the bytes.
3. **Two systems for one sketch.** The pose comes from a system in which coincident
   points are one point; the freedoms, the redundant list and the failing list come
   from the system as it was. Can they disagree? Try: the same Coincident given
   twice; a ring of three (A to B, B to C, C to A); a Coincident between two fixed
   points 0.5 mm apart (a conflict: in `main`'s words?); a Coincident implied by two
   dimensions; a point coincident with a fixed point and dimensioned from it at 5 mm
   (a conflict); Equal between a circle with a typed diameter and one with another
   typed diameter; a typed diameter of 0. For each: the words and the lists on the
   branch and on the frozen `main`, and the saved bytes after a refusal.
4. **Two fixed things at one place** (ruling 2): a point tied to the origin and to a
   reference from the part 9e-7 mm away, and 1.1e-6 away; to a Fix and a reference;
   to two references: which numbers the point takes, what the relations then read,
   what the person is told. The designer's lever
   (`docs/notes/2026-12-04/by-hand-9/parts/lever-changed.solid`, the OLD file): the
   boss's centre after opening, to the last digit.
5. **The floor** (ruling 3): does going on ever move what the person placed? An
   under-defined sketch (free points, a free circle): every free number before and
   after opening, to the bit. A sketch with two solutions near each other (a line
   tangent to a circle from a point near the circle; an arc nearly a half turn): the
   branch chosen before and after. Counts, not the clock: iterations and CPU of the
   solve stage per edit on the largest tracked sketch, branch against `main`.
6. **Drags and edits** (the last two commits, `5a1be3b5` and `5d48141f`: an edit
   settles with its temporary holds where the floor allows, else without): on the
   hidden window and in the model: drag a point that is one of three coincident; a
   point coincident with a fixed one (refused as on `main`?); the rim of a circle
   with a typed diameter; an end of a tangent arc; a drag that ends where the floor
   cannot be reached with the holds: what the person sees, and is the point where
   they left it (to the pixel) or somewhere else? After each: saved, reopened, the
   same bytes on a second save.
7. **The four sentences that changed** (the hand-back lists them: a channel at 12
   over and under, the tangent equal circle, the block that opens solved). Work each
   case by hand: is the new sentence true? Was the old one false, or was it also
   true and is this a change of behaviour nobody asked for? The same case on the
   frozen `main`.
8. **The lever, through the window**: the old `lever-changed.solid`, by the
   designer's steps (the web's Radius, the boss's Diameter, the fillet at the boss's
   foot R1 to R4) at boss radius 15, 16.5, 17.03, 17.125 and 18: built, and the
   volume beside its hand figure (the diagnosis's sections 2 and 6 have them): the
   worst. Reviewer U's hair files
   (/private/tmp/claude-501/s/283008210176/scratchpad/reviewU/replay/hair/): what
   each does now. And the case reviewer U met on `main`: Sketch 1 Radius 18 to
   17.125, then Sketch 2 Diameter 36 to 34.25: does the small boss still drop out
   ("Extrude 1 edge (Arc 2 / top) is gone")? The hand-back says a sketch that stands
   on a moved edge is built where the edge now is and stored where it was: show
   whether any number the window writes is wrong because of it, on the branch and on
   `main`.
9. **The volumes table's seven lines**: each old and new figure against a hand figure
   where the part has a closed form (the flange, the cap, the knob); the pillows'
   sharp edges 76 to 74: the two edge lists, a picture of each, and whether every
   pick of the pillow's Chamfer still finds its edge.
10. **Each ruling taken out, alone, in a private copy** (the engineer took 1 and 2
    out together and never 3 alone): which tests fail, with counts: ruling 1; ruling
    2; ruling 3; ruling 4's flag; ruling 5's repair. A ruling that fails nothing when
    taken out is a finding.
11. **The runs**, once, one at a time: the model's whole test crate with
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
&` (it prints `[makepad-remote] pid=N`; drive it with `solid-remote N <command>`,
`help` lists them; the demo scripts under `demos/` and `demos/lib/` show how rows are
pressed, fields typed and points dragged), always with a file path, and stopped with
`solid-remote N quit` (confirm with pgrep that it has gone), or with `crash` only for
the recovery check of step 2; never kill or pkill; never touch a `solid` process you
did not start. The demo scripts and the tests start the app their own way, and that
is allowed. Never press Open, Import STEP, Save As, Export STL or Export STEP in a
window, and never Save a document with no path. Build nothing and change nothing in
the shared checkout /Users/edwardtan/git/solid-new . A check that a body is exact uses
the display worker's final answer. Times from `date`. Wait for your own runs to end.
Honest reporting: a probe not run is listed as not run.

About two hours.

## What to hand back

Write the report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewZ/review-z-exact2.md , its
first line **"Clean"** or what holds the merge. Then the findings worst first, each
with its kind, CONFIRMED or SUSPECTED, the steps and the file, whether it holds the
merge or is small, and whether `main` has it too; the old files against the branch
(how many, the largest move, anything but a number); the four sentences, a line each;
each ruling taken out with its count; the runs; and every probe you did not run, and
why. Your final message: at most 300 words, the first line the report's first line,
then the findings in a line each, the counts, and the report's path.
