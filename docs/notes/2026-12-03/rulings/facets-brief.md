# facets: the volume written for a body built from triangles

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first (the rules of the
project), then docs/ARCHITECTURE.md (the four crates and the seam between the window and
the geometry) and decisions N-099 to N-102 at the end of docs/DECISIONS.md.

## Why this matters

A designer with ten years of SolidWorks used the tag v0.34 by hand tonight and marked it
21, 18 and 15 of 25, 25 and 20; the pass mark for the whole product is 90 of 100 and the
grade given was 76. One of the five marks is "it tells the truth: sizes and volumes
are right", and a reviewer has just found a volume on the window that is 5 % from the
truth. The engineer who wrote this code has been on the digits for four rounds today; by
the project's rule the rest goes to a fresh engineer, which is you. You start from the
branch, its files and the reports, not from anyone's memory. The next batch is repairs only,
and **a repair is reviewed on its branch by an engineer who did not write it before it
merges**: yours will be.

Three review passes today found, each time, that a repair had been made at the instance
and the next fault was one step to the side. So the standing rule (decision N-100): **a
class is repaired at the one place every case passes, and its test is a table generated
from the lists that define the class**, with what is asserted measured on what was built
(a saved file, a built volume against a hand figure), not read from the code under test.
A reviewer will put your fault back and see whether your tests fail.

## What you have

- The git worktree /Users/edwardtan/git/solid-new/.worktrees/v019 , on the branch
  `digits4` (commit a7cdff5b). It is yours now. Edit files only there (tools may write
  where they normally write). Commit on `digits4`; never on `main`; never push. Run
  `git merge main` when you start (the other half of this branch, a repair of how a body
  on the Right plane is built, is being merged to `main` from a branch of its own; the
  merge will bring the same content and should not conflict: if it does, take `main`'s
  side for `recipe.rs`, `plane_frames.rs`, `turned_extrusions.rs`, `mirrored_parts.rs`,
  `bracket_digits.rs` and `tools/gate/`).
- Background, in `CHANGELOG.md` under v0.33.17 and v0.34.1: the window writes a body's
  volume only to the digits it can vouch for. An exact body is measured by the geometry
  kernel. A body the kernel could not build exactly is built from triangles, is written
  with "about", and its volume is the triangles' volume plus an **estimate of what the
  facets fall short of the round faces they stand for**, with a **bound** that decides how
  many digits are written (`crates/engine/src/digits.rs`: `FacetSide::shortfall`,
  `FACET_SPREAD`, `FACET_SPREAD_EVEN`, `shown_volume`, `shown_step`;
  `app/src/mass_properties.rs` writes the numeral).
- The review that found the fault: docs/notes/2026-12-03/review-l-digits4-before-merge.md ,
  with its probe `l_facets.rs` in docs/notes/2026-12-03/review-l-probes/ .
- The last engineer's work in progress, on this branch: commit `eb09326c` ("a flat
  face's triangles stand off nothing, and a facet's estimate is held to what its
  neighbours show") and its table `crates/engine/tests/facet_table.rs`, fourteen bodies
  with their closed forms; and its account in
  docs/notes/2026-12-03/reports/digits3-handback.md (the last sections).

## What to repair

**The fault.** A box 40 x 20 x 30 with every edge filleted at radius 2, built from
triangles, holds 23,701.69 mm3. Its triangles hold 23,700.92. On `main` the estimate adds
855 that is not there, the bound does not contain the truth, and the window writes
"about 25000". The cause the last engineer found: the estimate counted triangles of the
flat faces as round, because they share averaged corner normals with the fillets, and
long slivers reaching into the corners where three fillets meet carry normals averaged
across several regions. Its repair so far: triangles of a flat face add nothing, and each
facet's estimate is capped by the bend angles to its neighbouring facets; where a facet's
normals claim more than that, both its claim and the cap go into the bound. With it the
table reads true in thirteen cells and **fails in one: a box with one edge filleted at
radius 5 is written 23784.864 +/- 0.431 where the truth is 23,785.40.**

**The ruling.** "About" does not excuse a figure whose bound does not hold the truth.
For every body built from triangles: the true volume lies inside the value and bound the
engine gives, the window writes only digits that bound vouches for, and it writes no
more than two places coarser than the body bears. Where the estimate cannot be trusted
(facets whose normals disagree with their neighbours, slivers, a body that is mostly
flat), the honest bound is wider, up to the whole of the estimate or the whole of what
the facets could at most stand off; a narrower bound is used only where the table shows
it holds. Prefer a rule you can state in a sentence and measure over one tuned to
fourteen bodies: the next body a designer builds is not in the table.

**The acceptance.** The table, made bigger and not tuned to: the fourteen bodies; the
reviewer's (`l_facets.rs`); each at three sizes (a tenth, one, ten times) and at two
facet densities if the engine can be asked for them; and ten bodies you choose to be
unlike the others (a thin washer, a long thin rod, a ball with a hole, a torus with a
flat cut, a plate with forty small holes, a filleted and shelled box, a cone's tip, a
block with one tiny fillet, a part that is two bodies, a body with a face of a kind the
kernel fits). For each: the truth by closed form (state it; check it twice), what the
triangles hold, the estimate, the bound, and the numeral the window writes
(`BodyMeasures::from_mesh(...).size_and_volume()`, as the test
`the_volume_the_window_writes_is_true_to_its_last_digit` in
`app/src/mass_properties.rs` does for exact bodies). Every cell: the truth inside the
bound, the written numeral true to its last digit, and no cell written more than two
places coarser than the bound it would need. Then put the fault back (count flat faces'
triangles as round; narrow the bound to a tenth everywhere) and say which cells fail.

Do not change what an EXACT body is written to: `the_volume_the_window_writes_is_true_
to_its_last_digit` and `tools/gate/volumes.sh` stay as they are.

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
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/facets .
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Another `solid` process on this machine is the owner's
  own (`./target/release/solid samples/...`): never touch it.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path: they raise the system's file panel on the owner's
  screen.
- A test waits for a fact (up to the seconds in `tools/gate/hang-seconds`), never on the
  clock, and takes its temporary folder from `TempPlace`.
- The machine is shared by five engineers. **Run the tests and the demos of what you
  touch** (the engine's tests, where the tables live, and the app's `mass_properties` tests;
  `tools/gate/volumes.sh`; `tools/gate/demos.sh demos/v0.20.sh demos/v0.34.sh`), not the whole suite and every demo: the architect runs those once on the merged
  tree. If `tools/gate/volumes.sh` changes a line, list each line with its reason.
- Changelog: add a piece under the heading `## v0.34.1: repairs only` at the top of
  CHANGELOG.md (a bold line naming the piece, then bullets saying what a user can now do;
  known problems go in the one list at the end of that entry). Add no other document.
- Before the hand-back: `git merge main`, then build every target
  (`cargo test --release --offline --no-run`).
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

## What to hand back

Your final message, leading with **"Can this be merged: Yes" or "No" and why**, in at
most 250 words: the rule for the bound in a sentence; the table (how many cells, the
worst cell's margin inside its bound, the coarsest cell and by how much); what the two
filleted boxes and a ball are now written as; which cells fail with each fault put back;
what is left. Timebox: about ninety minutes by the clock.
