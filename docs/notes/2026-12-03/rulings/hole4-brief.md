# hole4: a patterned Hole on a flat face, to finish the repair of a repeater's copies

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first (the rules of the
project), then docs/ARCHITECTURE.md (the four crates and the seam between the window and
the geometry) and decisions N-099 to N-102 at the end of docs/DECISIONS.md.

## Why this matters

A designer with ten years of SolidWorks used the tag v0.34 by hand tonight and marked it
21, 18 and 15 of 25, 25 and 20; the pass mark for the whole product is 90 of 100 and the
grade given was 76. One of the things that failed in an ordinary use was a pattern of
Holes. An engineer has repaired most of it in three rounds, each sent back by a reviewer
for a case one step to the side; by the project's rule the rest goes to a fresh engineer,
which is you. You start from the branch, its files and the reports, not from anyone's
memory. The next batch is repairs only,
and **a repair is reviewed on its branch by an engineer who did not write it before it
merges**: yours will be.

Three review passes today found, each time, that a repair had been made at the instance
and the next fault was one step to the side. So the standing rule (decision N-100): **a
class is repaired at the one place every case passes, and its test is a table generated
from the lists that define the class**, with what is asserted measured on what was built
(a saved file, a built volume against a hand figure), not read from the code under test.
A reviewer will put your fault back and see whether your tests fail.

## What you have

- The git worktree /Users/edwardtan/git/solid-new/.worktrees/v017 , on the branch `hole3`
  (commit 8602db93). It is yours now. Edit files only there (tools may write where they
  normally write). Commit on `hole3`; never on `main`; never push. Run `git merge main`
  when you start.
- **The ruling** this branch is built to (it is mine, and it has been sharpened twice by
  what reviewers found): a repeater builds what cuts, says what it left out, and fails
  only when it made nothing. A copy is the seed's cut taken to the copy's place: it
  begins where the seed's begins, moved or turned with the pattern; from there it travels
  along its axis, through air if air is there; a Blind depth is measured from that
  beginning; Up to Next stops at the first void it reaches after it has entered
  material; Through All goes through. **A copy has something to remove if the cut it
  would make removes material: that is decided by the cut, not by where its axis
  starts.** A copy is left out only when its cut removes nothing (or cannot be made, in
  which case the words say truly why), and the row says how many of how many cut and
  which did not and why. If none of the row's own copies cuts, the row is failed with the
  true reason and passes its body on.
- **What the branch has**: `crates/engine/src/hole_copies.rs` (the landing of a copy),
  called from `crates/engine/src/bindings.rs`; the table `crates/model/tests/hole_copies.rs`
  (13 places by repeaters by 3 depth rules, 39 cells, each a volume against a hand figure
  and the count the row says); the count for a patterned Extrude Cut and Revolve Cut;
  three earlier expectations changed where the rule changes their outcome
  (`demos/v0.11.sh`, `crates/model/tests/review_h_grid.rs`, `review_h_edge_grids`).
- **The reports**: docs/notes/2026-12-03/reports/hole3-handback.md (every hand-back);
  docs/notes/2026-12-03/review-l-hole3-before-merge.md and
  docs/notes/2026-12-03/review-l-hole3-second-round.md (the two reviews, with the
  reviewer's method: read them; its probes are in docs/notes/2026-12-03/review-l-probes/ ).

## What is left, in this order

**1. An ordinary Hole on a flat face, under a repeater (a wrong part; it holds the
merge).** Put a Hole on a plate's top face (Blind 6 or Through All), make a Linear
Pattern of 3 at 20, and let copy 3 land over a step 1 mm or 4 mm lower than the face.
The whole row fails with "Hole copy 3 does not land on the part", which is untrue (it
lands on the part, on the lower step), and copy 2, which is on the face, is not built
either. With no step all three build; with copy 3 off the plate it is left out and said.
The changelog on this branch lists "a copy of a Hole on a flat face whose face is not
under it" as left out and said: that is not what happens. Repeat it first and say what
really happens and why.

The reviewer's reading, which I share: **the table has no case of an ordinary Hole on a
flat face**, the most common Hole there is, and such a Hole's copies seem to reach the
build by an older path than the one `hole_copies.rs` lands (the old all-or-nothing
error). So the task is not one more case: it is to bring the flat-face Hole's copies
through the same one function, and to put them in the table. By the ruling: a copy over
a lower step begins at the seed's level, in the air, and drills what is left of its
depth below the step's surface (Blind 6 over a step 1 lower removes 5 deep; over a step
4 lower, 2 deep; Through All goes through; Up to Next from the first material it meets);
a copy over a pocket likewise; a copy whose beginning is INSIDE material (a step that is
higher than the seed's face) cannot be drilled from there: it is left out with true
words that say so; a copy off the part is left out as now. Counterbores and countersinks
need a flat seat: a copy whose seat is not whole is left out with true words, and the
plain cases above are built.

The table gains, generated like the rest: an ordinary Hole on a flat face (simple,
counterbored, tapped) by the places a copy can land (on its face; over a lower step;
over a higher step; over a pocket; over an existing hole larger and smaller; half over
an edge of the plate; off the part) by the three depth rules by the repeaters (Linear
Pattern, Circular Pattern, Mirror, the points of a sketch). Each cell: the built volume
against a hand figure (state the closed form; check it twice) and the count the row
says. Then put the fault back (a copy over a step fails the whole row) and say which
cells fail.

**2. The measuring drill is narrower than the real one.** A copy over an existing hole
0.0001 mm smaller is left out as "removes nothing" where it would remove about 0.005
mm3: the reviewer found the drill used to measure is 1e-4 mm narrower than the one that
cuts. Measure with the drill that cuts; state the tolerance below which a removal is
taken as nothing, and say it in the words when it applies.

**3. Revolve Cut under a repeater** has no test (the reviewer checked it by hand:
"(2 of 3)", the volume right): a cell for it, and for an Extrude Cut's count words.

**Left, not yours in this round**: an Up to Next copy over a smaller hole is left out
with true words (a known limit); a 0.5 mm Hole through a cylinder of radius 1000 reads
"about"; a Hole that leaves the part in pieces says nothing.

## Rules that are not negotiable

- `../mp/makepad`, `../mp/relax` (the platform) and `../solid` (the old project) are
  read-only. No network requests, no installs, no external crates.
- Nothing under `vendor/csg_brep` or `vendor/csg_brep_model` changes in this branch.
- UI code reaches geometry only through `engine`; no kernel type appears in `app` or
  `viewport`. The UI thread never blocks: modeling runs on a worker.
- Offline builds with `CARGO_BUILD_JOBS=6`
  (`cargo build --release --offline -p solid -p solid-remote-client`).
- The app only like this: `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<a folder of yours>
  SOLID_LOCK_DIR=<a folder of yours> ./target/release/solid --remote <file.solid> >
  app.log 2>&1 &` , always with a file path; it prints `[makepad-remote] pid=N`. Drive it
  with `./target/release/solid-remote N <command>` (`help` lists them). Never start it
  any other way: without `MAKEPAD_HIDE_WINDOWS=1` a real window appears on the owner's
  screen. Keep your scratch files in
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/hole4 .
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Another `solid` process on this machine is the owner's
  own (`./target/release/solid samples/...`): never touch it.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path: they raise the system's file panel on the owner's
  screen.
- A test waits for a fact (up to the seconds in `tools/gate/hang-seconds`), never on the
  clock, and takes its temporary folder from `TempPlace`.
- The machine is shared by five engineers. **Run the tests and the demos of what you
  touch** (the engine's, the model's and the app's tests for the files you change;
  `tools/gate/demos.sh` on v0.11, v0.20, v0.31, v0.32 and v0.34, which drill and repeat
  Holes), not the whole suite and every demo: the architect runs those once on the merged
  tree. If `tools/gate/volumes.sh` changes a line, list each line with its reason.
- Changelog: add a piece under the heading `## v0.34.1: repairs only` at the top of
  CHANGELOG.md (a bold line naming the piece, then bullets saying what a user can now do;
  known problems go in the one list at the end of that entry). Add no other document.
- Before the hand-back: `git merge main`, then build every target
  (`cargo test --release --offline --no-run`).
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

## What to hand back

Your final message, leading with **"Can this be merged: Yes" or "No" and why**, in at
most 250 words: what the flat-face case really did and why; whether a flat-face Hole's
copies now go through the one function, and what was left of the old path; the new
cells (how many) with the step, the pocket and the higher-step cases against their hand
figures; the cells that fail with the fault put back; the measuring drill; what
`tools/gate/volumes.sh` prints and its CPU against `main`; the demos v0.11, v0.16, v0.20,
v0.31, v0.32 and v0.34; what is left. Timebox: about two hours by the clock; item 1
matters most.
