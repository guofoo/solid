# delete5: finish the table that holds Delete's class

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first (the rules of the
project), then docs/ARCHITECTURE.md (the four crates and the seam between the window and
the geometry) and decisions N-099 to N-102 at the end of docs/DECISIONS.md.

## Why this matters

A designer with ten years of SolidWorks used the tag v0.34 by hand tonight and marked it
21, 18 and 15 of 25, 25 and 20; the pass mark for the whole product is 90 of 100 and the
grade given was 76. Three review passes found Delete removing a row it had not named,
moving a body that stayed, or leaving a row standing on one that was gone. The engineer
who wrote Delete has been at this class for five rounds and its table is nearly there;
by the project's rule the work now goes to a fresh engineer, which is you. You start from
the branch, its files and the reports, not from anyone's memory. The next batch is repairs only,
and **a repair is reviewed on its branch by an engineer who did not write it before it
merges**: yours will be.

Three review passes today found, each time, that a repair had been made at the instance
and the next fault was one step to the side. So the standing rule (decision N-100): **a
class is repaired at the one place every case passes, and its test is a table generated
from the lists that define the class**, with what is asserted measured on what was built
(a saved file, a built volume against a hand figure), not read from the code under test.
A reviewer will put your fault back and see whether your tests fail.

## What you have

- The git worktree /Users/edwardtan/git/solid-new/.worktrees/v016 , on the branch
  `delete4` at commit 5f619be7. It is yours now. Edit files only there (tools may write
  where they normally write). Commit on `delete4`; never on `main`; never push. Run
  `git merge main` when you start: several repairs have landed.
- **The table**: `crates/model/tests/delete_table.rs` (about 620 lines): 318 cells, 146
  real (297 answers), 172 that cannot be built (each with its reason). Every cell is a
  document built from named primitives, each row at a move and turn of its own, every
  name and pick taken from a build; after the delete it measures the rows present against
  a hand table, each part's volume and its bounds in the world from the mesh's vertices
  against an **oracle** (the same part built without what went), every row's state, the
  bar's or the receipt's words, and the bytes after Undo. `DELETE_TABLE_CELLS` and
  `DELETE_TABLE_SKIP` choose cells by name. About 350 s of wall time, 2,000 s of CPU.
- **The faults put back**: `crates/model/tests/delete_table_mutations.md`: eleven known
  faults, each a small change, with the cells that must fail. Nine are caught.
- **The product repair that waits with the table**: `Reference::needs_body` counts a
  Boolean's tool (`crates/model/src/document/delete_plan.rs`), found by the first table
  and checked right by hand by a reviewer.
- The reports: docs/notes/2026-12-03/reports/delete3-handback.md (all of the engineer's
  hand-backs for `delete3` and `delete4`, with my readings);
  docs/notes/2026-12-03/review-l-delete4-before-merge.md (the review that found the first
  table hollow, with its method: read it, it is the standard this table is held to; its
  probes are in docs/notes/2026-12-03/review-l-probes/ ). The table at the head of
  `delete_plan.rs` (`enum Reference`) is what the cells walk.

## What is left, in this order

**1. Nine cells where a part and its oracle differ by a move of about 0.078 mm at equal
volume** (the nine "Stock by ..." names in the `FAILING` list at the end of
`delete_table.rs`). The last engineer could not say whether Delete or the oracle is
wrong. This is the question that matters: if Delete leaves a body 0.078 mm from where it
should be, that is a wrong part and it leads your hand-back; if the oracle or the
comparison is wrong, the cells are repaired and pass. Find out which, by measurement.
A hypothesis to test first, because it is cheap: the bounds are taken from the mesh's
vertices, and two builds of the same round body at a turn of its own can be cut into
facets differently, so that their extreme vertices differ by about the sagitta of a facet
while the bodies are the same. If that is it, compare what does not depend on the facets
(the exact body's volume and centre of mass, its faces' planes and axes, or each vertex's
distance to the other body's surface) and say what tolerance is then right and why; if
it is not, find what moved and where.

**2. One cell, "Tool by FinishBetween, StoodOn, Only".** The part's history skips a Cut
whose tool failed, whole (the test `a_failed_tool_skips_its_whole_cut...` holds that
rule); the oracle builds the Cut with the body the failed finish passes on. The rule
stands: a Cut whose tool did not build is skipped and its stock is passed on. The cell's
expectation is written from the rule (the oracle builds what the rule says), so that the
cell passes and holds the rule, and is not left on a list of failures.

**3. The two faults the table does not catch**, T13 and U9 in `delete_table_mutations.md`:
both are about a projection of a part's edge into a sketch that must be re-pointed when
a finish or an Intersect is removed, and no Projection cell builds on the routes
`FinishBetween` and `IntersectTop`. Build those cells (a sketch on a base plane that
projects an edge of the part, with a dimension to it; the third pass's probe
`i3_project_release.rs` in docs/notes/2026-12-03/review-i3-probes/ shows one), put T13
and U9 back, and see them caught.

**4. Run all eleven faults again on the finished table** and write the result of each in
`delete_table_mutations.md`. All caught, or the ones that cannot be reached named with
the reason and with the test that holds them elsewhere.

**5. If time is left**: the 172 cells that cannot be built. Read the reasons; where a
reason is "the builder does not make this" rather than "the document does not allow
this", say how many are of each kind. Do not build more; count them.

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
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/delete5 .
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Another `solid` process on this machine is the owner's
  own (`./target/release/solid samples/...`): never touch it.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path: they raise the system's file panel on the owner's
  screen.
- A test waits for a fact (up to the seconds in `tools/gate/hang-seconds`), never on the
  clock, and takes its temporary folder from `TempPlace`.
- The machine is shared by five engineers. **Run the tests and the demos of what you
  touch** (the model's tests, where the table lives; `tools/gate/demos.sh demos/v0.34.sh`), not the whole suite and every demo: the architect runs those once on the merged
  tree. If `tools/gate/volumes.sh` changes a line, list each line with its reason.
- Changelog: add a piece under the heading `## v0.34.1: repairs only` at the top of
  CHANGELOG.md (a bold line naming the piece, then bullets saying what a user can now do;
  known problems go in the one list at the end of that entry). Add no other document.
- Before the hand-back: `git merge main`, then build every target
  (`cargo test --release --offline --no-run`).
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

## What to hand back

Your final message, leading with **"Can this be merged: Yes" or "No" and why**, in at
most 250 words: for the nine cells, whether Delete or the comparison was wrong, with the
measured numbers; the Tool cell; T13 and U9; the eleven faults in a line each; the count
of cells real, listed as failing (I expect none) and not buildable; the wall and CPU time
of the table; anything the table found in Delete; the shared files you touched. Timebox:
about two hours by the clock; item 1 matters most.
