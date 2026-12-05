# hole5: the last round on a repeater's copies: true words, and copies that land on each other

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first (the rules of the
project), then docs/ARCHITECTURE.md (the four crates and the seam between the window and
the geometry) and decisions N-099 to N-102 at the end of docs/DECISIONS.md.

## Why this matters

A designer with ten years of SolidWorks used the tag v0.34 by hand tonight and marked it
21, 18 and 15 of 25, 25 and 20; the pass mark for the whole product is 90 of 100 and the
grade given was 76. One of the things that failed in an ordinary use was a pattern of
Holes. Two engineers have repaired it in five rounds, each sent back by a reviewer for a
case one step to the side, and four reviews have read it. What is left is small and is
named below; the machine was restarted since, so the work goes to a fresh engineer, which
is you. You start from the branch, its files and the reports, not from anyone's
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
  (commit 128c7107). It is yours now. Edit files only there (tools may write where they
  normally write). Commit on `hole3`; never on `main`; never push. Run `git merge main`
  when you start. The machine was restarted: build first
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).
- **The ruling** this branch is built to: a repeater (Linear Pattern, Circular Pattern,
  Mirror, a Hole at the points of a sketch) builds every copy that has something to
  remove, says how many of how many cut and which did not and why in true words, and
  fails only when none of its own copies cuts (it then passes its body on). A copy is the
  seed's hole taken to the copy's place; whether it has something to remove is decided by
  the cut it would make, not by where its axis starts. A copy that lies under or over the
  seed's own face is on that face and drills from it at the seed's depth; over a
  different, lower face or a pocket it begins at the seed's level and travels through
  air; under a different, higher face it begins inside the part and is left out with true
  words. A Hole at the points of a sketch drills each hole from the surface its point is
  over (decision N-083): a second rule by design.
- **What the branch has**: `crates/engine/src/hole_copies.rs` (`begins`, `on_seed_face`,
  the landing of a copy), called from `crates/engine/src/bindings.rs`; the tables in
  `crates/model/tests/hole_copies.rs` and beside it (several hundred cells, each a built
  volume against a closed form and the count the row says); the count for a patterned
  Extrude Cut and Revolve Cut; earlier expectations changed where the rule changes their
  outcome (`demos/v0.11.sh`, `crates/model/tests/review_h_grid.rs`, `review_h_edge_grids`).
- **The reports**: docs/notes/2026-12-03/reports/hole3-handback.md (every hand-back, with
  the rulings between them); the four reviews, of which the last is the one to work from:
  the section for `hole3` at the end of
  docs/notes/2026-12-03/review-k-repairs-before-merge.md (its probes are in
  docs/notes/2026-12-03/review-k-probes/: `zzk_h3.rs`, `zzk_h3_sheave.rs`,
  `zzk_h3_coincide.rs`, `h3_sheave_window.py`, `h3_coincide_window.py`). The designer's
  file is docs/notes/2026-12-03/by-hand-8/parts/sheave-built.solid .

## What is left, in this order

**1. Untrue words on the designer's own case.** On the sheave, a Circular Pattern of 4 of
Hole 3 reads "Circular Pattern 1 (3 of 4 cut)", 53,772.33 mm3: the count and the volume
are right. The panel says: "The copy turned 270 degrees lands in the wall of Hole 2, and
from there Up to Next finds no void to stop in: it removes nothing". That copy is Hole
2's twin and would stop where Hole 2 stops; "finds no void" is the very phrase the
designer called false last evening, and it has come back, in the NO_VOID branch of
`bindings.rs` (about line 1134 at this commit). The rule: **the reason given for a copy
is the reason that copy has, read from what was measured**: it lands in an opening that
is already there (named: "in Hole 2") and removes nothing. "Finds no void" is said only
of a copy that drills solid material and reaches no gap. Find every place a reason is
chosen for a copy, make it one function that takes what was measured and gives the words,
and test the words: for each kind of place a copy can land (the cells you have), the
panel's sentence is asserted, not only the count and the volume. Check it on the hidden
window on the designer's file.

**2. Copies that land on each other are counted as cut.** A plate 100 x 10 x 60, a Hole
dia 4 Through All, a Linear Pattern of 3 along X by 2 along Y at 12: six copies, three
bores (59,623.009 = 60,000 less three bores), and the tree reads "Linear Pattern 1" with
nothing left out. A Linear Pattern of 2 along Y alone does say "The copies remove no
additional material". The changed expectation in `review_h_edge_grids` ("Y") asserts the
silent case. By the ruling a copy has something to remove if its cut removes material:
**a copy that lands where the seed or an earlier copy of the same row has already cut
removes nothing more, and is not counted as cut.** The row reads "(3 of 6 cut)" (count
the seed as the ruling's count does today: be consistent with the rows you have, and say
which convention it is), and the panel says which copies land on which. The copies are
taken in their own order, so it is the later one that is left out. Partly overlapping
copies (two holes that intersect) both cut and are both counted. Cells for it: every
repeater with two of its own copies coinciding, a copy coinciding with the seed (a
Circular Pattern of 2 at 360 degrees, if the document allows it), a grid whose second
direction lands on its first, and partly overlapping copies; `review_h_edge_grids` "Y"
is then asserted by the rule. Put the fault back (coinciding copies counted as cut) and
say which cells fail.

**3. A counterbore across a slot** is left out with "no face at the seed's level", though
half its seat is on the face. The words say what is true: its seat is not whole (part of
it is over the slot), so it is left out. One sentence, asserted in a cell.

**Left, not yours**: an Up to Next copy over a smaller hole is left out with true words
(a known limit); a 0.5 mm Hole through a cylinder of radius 1000 reads "about"; a Hole
that leaves the part in pieces says nothing.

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
  /private/tmp/claude-501/s/283008210176/scratchpad/hole5 .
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
most 250 words: the one function that gives a copy's words and the places that chose
words before; the sheave's panel sentence now, as read on the hidden window; the rule
for coinciding copies, the count convention, the new cells and the cells that fail with
the fault put back; the counterbore's sentence; what `tools/gate/volumes.sh` prints (and
any changed line, quoted); the demos v0.11, v0.16, v0.20, v0.31, v0.32 and v0.34; the
app's whole test crate (the words live in the app); what is left. Timebox: about ninety
minutes by the clock.
