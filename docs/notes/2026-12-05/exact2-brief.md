# exact2: what a sketch's relations make one, it stores and hands on as one

To the engineer who wrote the diagnosis `exact1` (`exact1-report.md` beside this brief).
Your tables decided this; now you build it. You are no longer read-only: you work on a
branch of your own and commit.

- Worktree `/Users/edwardtan/git/solid-new/.worktrees/v015`: `git checkout -b exact2`
  at your head `93abbb51`. Scratch as before, a folder `exact2` beside `exact1`.
- `main` will hold `93abbb51`'s tree within the hour (the kernel's second repair is in
  its merge check). `git merge main` before your final runs.

## What was decided (decisions N-117 and N-119)

The lever's wrong third decimal and the fillets that build or fail by where a leftover
falls have one cause on our side of the kernel: things a sketch's relations put at one
place, or at one size, are stored as two numbers that agree only to the solver's stop,
and two fixed holds 8e-11 apart are shared out by least squares. The remedy is your
(c), led by (b), with one addition (one pose) and one order (the fixed point wins).

## The rulings

**1. What the relations make one, the adapter solves as one.** Coincident points (and
a distance of 0, which the adapter already treats as Coincident) are one platform
point; a point coincident with a fixed point takes the fixed numbers; Equal circles
share one radius unknown; a circle's typed radius or diameter is the typed number, and
it is the number stored. With the map from rows to relations that this needs, so that
every place that names a relation by its row (`failing`, `redundant`,
`check_added_constraints`) still names the right one: a table over the corpus asserts
the redundant list and the failing list of every sketch are the same relations as
before.

**2. Two fixed things said to be at one place are one place, and nothing is shared
out.** Where a sketch's relations tie together two things that no solve can move (the
origin, a Fix, a held reference from the part), and they lie within the absolute
tolerance (0.000001 mm) of each other, they are one point for that solve: its numbers
are the sketch's own fixed point's if there is one (the origin first, then a Fix),
else those of the reference with the lowest id. Farther apart than the tolerance is
the conflict it is today, in today's words. The lever's boss then sits on the origin's
own numbers.

**3. A solve ends at the floor.** After the adapter's stop it solves on at 1e-15
relative. The tighter pose is kept only if it converged and moved nothing by more than
the absolute tolerance; otherwise the first pose stands (your `lever-trim-refused`
jump of 4.1e-4 is such a case and is a cell). Say how many corpus sketches keep the
first pose and why each.

**4. One pose.** The pose a sketch is solved to is the pose that is stored, drawn,
handed to the kernel and projected into other sketches: there is no second, tighter
pose kept beside the stored one. A file is solved at opening by the same rule as at an
edit; opening does not mark the document changed; a save then writes that pose.
- For a file written before this change, each stored number may move by less than the
  absolute tolerance, and nothing else in the file changes: no freedom, no redundant
  list, no relation, no name.
- A file written by this build opens and saves to the same bytes (solving a tight
  pose again changes nothing: show it, twice over).
- The tracked files that change (your 42) are rewritten in this branch, in one commit
  of their own, with the table of how far each moved.

**5. A reference is refreshed whole or not at all.** Your report notes, in the
designer's `lever-changed.solid`, a held arc whose ends moved to the new tangent
points while its centre stayed, and a held arc and the small boss still at x = 80 when
the web's small end went to 100. Find out what each is (when a held reference's
numbers are taken from the part, from which of the kernel's figures, and what happens
when its source moves or is lost). If the first is the refresh taking some of an
edge's numbers and not others, repair it here: a reference takes all of its numbers
from one reading of its source. The second: say what it is and whether the window
tells the designer; do not repair it here unless it is the same fault.

**6. If there is time, in this order, each in a commit of its own; otherwise list what
is left with its count:** (i) an arc goes to the kernel so that the kernel's circle
has the sketch's centre and radius to the last bit (your "worth knowing"); (ii)
Horizontal, Vertical and typed distances along an axis as classes of one coordinate
(a point's x or y written once for its class after the solve), which the platform's
points cannot share.

## Held by

- **The lever through real documents**, a table from lists: boss radius (your ten and
  16.5), by the two ways the designer could tie the boss (coincident with the origin
  and with the projected edge's centre, as they did; with the projected centre alone),
  by the distance (80, 100) and the fillet (R1, R3): the fillet builds, and the volume
  is within 1e-3 mm3 of the hand figure (say the worst; your simulation had 4.8e-4).
  With rulings 1 and 2 taken out the table fails: the count.
- **The corpus**, every tracked sketch (your 285): the equalities stored as two
  numbers, by kind, before (321 of 1,865) and after; the largest residual by decade
  after; the largest move of any stored number (under 1e-6, the kept-first-pose cases
  apart); freedoms, redundant lists and failing lists unchanged; open and save twice,
  the second save the bytes of the first.
- **The volumes table**: every line that moves, old and new, and why (the flange's
  typed diameter 70 stored as 35.0; the pillows' two sharp edges that close: which
  two, and a picture or the edge list before and after). `tools/gate/volumes.txt` is
  updated in the commit that moves it, and the hand-back lists the lines.
- Nothing in the window's words changes. If a status or a refusal changes, it is
  listed, old and new.

## What else is moving under you

- `trim2` (sketch Trim; a fresh engineer, working now) changes the same adapter:
  a new saved relation, the Tangent at a point, that gives its own point-on equations
  unless the very same equation is already given by another row
  (`crates/engine/src/sketch/solver.rs`). It merges before you if its review is
  clean. When you merge `main` after that, the conflict is yours to resolve with both
  sides in front of you: no side's test is dropped (N-069), and each conflict of
  substance is listed in the hand-back (the file, what each side wanted, what you
  kept). Its record of how files open (`crates/model/tests/opens_as_main.rs`, 537
  files compared with a build of `main` to the byte) will need making again against
  the new `main` by whoever merges second: say which you are.
- `holes6`, `cpaxis`, `fillet2` do not touch the sketch solver.

## Runs, once, at the end, one at a time

Build every target; `SOLID_SKETCH_COMPARE=1 CARGO_BUILD_JOBS=6 cargo test --release
--offline -p solid-model --no-fail-fast`; the engine's tests; the app's whole test
crate; `tools/gate/volumes.sh`; `tools/gate/demos.sh` on every demo (v0.12 opens
`samples/plate.solid`, whose corners become 60.0, -24.5, 50.0).

About three hours. Rulings 1 to 4 hold the merge; 5 is a finding to settle; 6 is
optional. If ruling 1's row map cannot be had without touching the platform, hand back
"No" with what stands in the way.

## Rules that are not negotiable

Work only in your worktree and your scratch folders; never edit the shared checkout
`/Users/edwardtan/git/solid-new` in place; commit on the branch `exact2`, never rewrite
its history, never push. `../mp/makepad`, `../mp/relax` and `../solid` are read-only
(the solver itself is the platform's: everything here is in our adapter and model);
nothing under `vendor/`; no network requests, no installs, no new crates. UI code
reaches geometry only through `engine`; the UI thread never blocks. By hand the app is
started only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours>
SOLID_LOCK_DIR=<a folder of yours> ./target/release/solid --remote <a COPY of a file,
in your scratch folder> > app.log 2>&1 &`, always with a file path, and stopped with
`./target/release/solid-remote <pid> quit` (confirm with pgrep that it has gone);
never kill or pkill; never touch a `solid` process you did not start. Never press
Open, Import STEP, Save As, Export STL or Export STEP in a window, and never Save a
document with no path. A test waits for something it can observe and never on the
clock; a test takes its temporary folder from `TempPlace`. A repair is done when its
test fails with the repair taken out. Times from `date`. Honest reporting.

## What to hand back

By SendMessage to "main" (your one hand-back is spent), at most 350 words, leading
with **"Can this be merged: Yes"** or **"No"** and why: the commits; rulings 1 to 4,
a line or two each, with what fails when each is taken out; the lever's table (cells,
the worst volume, the count with 1 and 2 out); the corpus's before and after in one
line each; the files rewritten and the largest move; ruling 5: what each stale
reference was; what of ruling 6 was done and what is left with counts; the volumes
lines that moved; every expectation and every sentence that changed, old and new; the
runs with counts; whether `main` held `trim2` when you merged, and each conflict of
substance; what is left.
