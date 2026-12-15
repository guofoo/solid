# Review BK: rectsize1, a typed size in a sketch (to a fresh Opus reviewer, high effort), 2026-12-14

You are a reviewer on Solid, a 3D CAD application in Rust on Makepad (a SolidWorks-class
part modeller; read `AGENTS.md` first, then `docs/ARCHITECTURE.md`). You did not write
the branch you read and you start without its author's context. **You change no file of
the trial and commit nothing.** A repair merges only after a review that confirms no
loss of work and no wrong part or number (decision N-101 in `docs/DECISIONS.md`); this
is that review.

    the trial: /Users/edwardtan/git/solid-new/.worktrees/new/reviewP   (branch `trial/rectsize1-port`, commit `3953a760`: `main` after the port with `rectsize1` at `fc41bf49` merged; build and run here)
    your folder: /private/tmp/claude-501/s/283008210176/scratchpad/reviewBK/   (parts, scripts, outputs, pictures, `report.md`)
    `main` for comparison: the binaries `/Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-0ff26606/solid` and `solid-remote` (the tree before this branch, on the same platform)

A worktree under `.worktrees/new/` builds against the platform as it stands (the port is
merged, decision N-354). The trial's build is warm from another branch; it rebuilds what
changed. The merge was automatic (`app/src/features.rs` merged by itself); outside the
changelog the trial's change against `main` is the branch's own 10 files:
`git -C <trial> diff main...HEAD -- . ':!docs' ':!CHANGELOG.md'` is what you read.

**The rules of the house are in `/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.
Read them before anything else; every line binds you.** Three in my words again. **The
binary has no `--help`: `solid --help`, `solid` alone or any flag it does not know opens
a real window on the owner's screen.** The app is started only hidden:
`MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<yours> SOLID_LOCK_DIR=<yours> <path>/solid
--remote <a file path>`, driven with `solid-remote <pid> ...`, ended with its `quit` and
seen gone with pgrep; never `kill` or `pkill`. **Never Open, Import STEP, Save As,
Export STL or Export STEP, and never Save on a document without a path.** Every cargo
command has `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in its environment and `--offline`,
and a run of more than a minute is started as a task you can stop. This shell has about
550 aliases: never a short bare word as a command or as a helper's name (`whence -w
<word>` tells).

## What the branch repairs

The sixteenth by-hand session (`docs/notes/2026-12-14/by-hand-16-report.md`, finding 1;
parts in `by-hand-16-parts/`, named `.solid.unchecked`: copy and rename to open one): a
rectangle of 40 by 20 drawn from the origin, its Width typed as 60 in Properties: the
width became 50, the bar said "Updated outline"; typed again, 55, then 57.5. The
measurement (decision N-352; `docs/notes/2026-12-14/rectsize1-stage1-handback-codex.md`)
found a class of 184 cells: 43 missed in silence, and 14 reached their value by deleting
the relation and the dimensions that held the sketch. Three laws were ruled:

1. A typed value never removes a relation, a dimension or a datum, and never replaces a
   point or a curve.
2. The value is reached, or nothing changes and the bar says the value it stays at and
   what holds it.
3. A size (Width, Height, Diameter) reaches what is free: it is held for that one solve
   and nothing of the hold is stored. A Centre is a rigid move. Corners are a whole
   tuple.

And one ruling after the repair (N-358): a typed coordinate of a point that the solver
can reach is reached, also where a rectangle whose ties the person removed stops being a
rectangle; the receipt says so.

The engineer's hand-backs: `docs/notes/2026-12-14/rectsize1-stage2-handback-codex.md`
(with `rectsize1-stage2-evidence/`: the grid's table and the three put-back diffs) and
`rectsize1-stage2b-handback-codex.md`. Its counts on the old platform: 103 cells reach,
16 reach with a sentence (11 a centre that moved, 5 a rectangle that became a path), 65
are refused unchanged, none silent, no hold lost; the model's whole crate 889 and the
app's 1,362 passed. Take none of it on trust.

## What to do

**1. Replay the fault, by hand on hidden windows of the trial's release build**, and the
same steps on `main`'s binaries beside it: the origin rectangle's Width 60, three times;
Height; the tester's saved parts; a circle with a point of its rim held, Diameter typed.
The saved file after each, the bar's words, Properties, one Undo.

**2. Law 1.** The fourteen cells where a typed Centre moves a rectangle by exactly its
own extent: on `main` the coincidence with the origin and the Lengths go; on the trial?
Compare relations, dimensions and identities in the saved files before and after.

**3. Law 2.** For refusals: the saved file byte for byte the file before, the undo list
unchanged, the bar's sentence. Is the sentence true: are the constraints it names
related to the refusal, and does "stays" give the value the file holds? **And is any
refusal one too many:** for a sample of the 65 across every kind (a Centre, a circle's
Centre, a point's coordinate, Corners, a slot, a span, a radius), place a Dimension of
the typed value by hand instead: if the solver reaches it with nothing else lost, the
field refused what could be reached. Say which, with figures.

**4. Law 3.** After a size is reached: nothing of the hold in the file (no dimension, no
relation, no datum that was not there; the next thing drawn gets the identity it gets in
a control that typed nothing). The sentence about the centre: is the place true to the
digit shown.

**5. Each law's repair taken out alone** (the engineer's three diffs are in the
evidence; make your own cuts from the code as you read it): the grid's failing cells, on
content.

**6. The grid itself** (`app/src/fields/tests/size.rs`): are its expected figures hand
figures or made by the code under test; does it enter where the window's input enters
(the field's Return through `commit_fields`), or does any cell set the state behind that
place (decision N-348 says what such a table misses)?

**7. One step to the side**, on hidden windows and saved files:
- what the grid does not hold: a slot's and an arc's sizes, a path's Corners with a
  different count, a sketch on a face of a part with converted edges, a sketch under
  Roll Back, a sketch that a Linear Pattern or a Mirror copies, a large sketch (the
  engineer says large edits run on the sketch worker: type a value and a second one
  before the first answers);
- values at the edge: 0, a negative, a very large one, the present value typed again
  (is an undo step made), text that is not a number, a value with its unit;
- what follows the sketch: the Extrude of the rectangle after Width 60 (its volume
  against 60 by 20 by its depth, by hand), a sketch on that body's face, Save, reopen;
- what else calls the changed functions (`edit_sketch_checked`, the ordered matching in
  `crates/model/src/document/sketch/loops.rs`, `sketch_ui.rs`'s change): a path drawn
  again over itself, Sketch Row's Apply, a drag by the pointer (said to be unchanged:
  compare a drag's file on the trial and on `main`);
- Undo and Redo after a reach, after a refusal (nothing to undo), after a reach with a
  sentence.

**8. The runs on the trial**, at four threads, as tasks you can stop: the build; the
grid; the app's modules the branch touches (fields, dimensions, sketch tools, features,
dimension edit, sketch UI); **the model's whole crate** (the model is what changed, and
this is its first run on the new platform:
`cargo test --release --offline -p solid-model --no-fail-fast`, about 75 minutes); the
guards that read the sources
(`cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`);
`tools/gate/volumes.sh`; `tools/gate/demos.sh` (all 34).

Not asked for on this trial: the app's whole crate. The engineer ran it on the old
platform at `a0aa572b` (1,362 passed, none failed; not again after the small commit
`fc41bf49`), and by decision N-353 (point 2) a branch written before the port takes the
new `main` with the set above; the whole workspace runs once on the merged tree before
the next tag. List it under what you did not run, and run it if what you find gives you
a reason.

## The report

Your last message is the report (I keep it word for word), and `report.md` in your
folder if you can write it. **Its first line is "Clean by N-101" or "Not clean"**, and
if not clean, by which law or by what other class (decision N-284). A review judges its
branch: a fault of `main`'s by a route the branch does not touch is reported and does
not hold it (N-322). Then: what you replayed, with words and figures; each cut's failing
cells; the refusals you tried against a Dimension; each run's command, passed, failed
and ignored, seconds; **every probe you did not run**. Every hidden window ended with
`quit` and seen gone; the trial's tree clean (`git status --short` empty); nothing of
yours running.
