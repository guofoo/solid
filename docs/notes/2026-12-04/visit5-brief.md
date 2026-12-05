# visit5: what the person selects while a tool is open is what is selected

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first (the rules of the
project), then docs/ARCHITECTURE.md (the four crates and the seam between the window and
the geometry) and decisions N-099 to N-102 at the end of docs/DECISIONS.md.

## Why this matters

A designer with ten years of SolidWorks used the tag v0.34 by hand tonight and marked it
21, 18 and 15 of 25, 25 and 20; the pass mark for the whole product is 90 of 100 and the
grade given was 76. A reviewer then found three ways to lose work by leaving a command and
pressing Delete, and the repair for that class ("a tool's visit") was built, reviewed and
merged last night. This afternoon a review of the merged whole found one more way to
lose work, at the place where that repair meets another. It holds the tag of the
version. The engineers who wrote the code are no longer available; you start from the
code, its tests and the reports, not from anyone's memory.

Three review passes today found, each time, that a repair had been made at the instance
and the next fault was one step to the side. So the standing rule (decision N-100): **a
class is repaired at the one place every case passes, and its test is a table generated
from the lists that define the class**, with what is asserted measured on what was built
(a saved file, a built volume against a hand figure), not read from the code under test.
A reviewer will put your fault back and see whether your tests fail.

## What you have

- A git worktree of your own: /Users/edwardtan/git/solid-new/.worktrees/fixhist , on the
  branch `visit5`, made from `main`. Edit files only there (tools may write where they
  normally write). Commit on `visit5`; never on `main`; never push. The machine was
  restarted today: build first
  (`CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`).
- **The mechanism**: `app/src/visit.rs` (read it whole, it is short). A tool's visit runs
  from the press of a command that opens a tool to its end by any exit. While a tool is
  open its picks go into the same selection the person's own selection lives in (the two
  are still one set: a known debt). A visit records the selection as it was when the tool
  opened; the one function that ends a visit, `end_visit`, puts it back, plus the rows
  the visit made. `settle_visit` runs after every event and command and ends a visit none
  of whose state is left. `belongs_to_visit` says which commands are part of the open
  visit and which end it. The class is held by a table, `app/src/visit/tests.rs`: tools
  by stages by exits, each cell comparing saved bytes after Delete.
- **The reports**: docs/notes/2026-12-03/reports/fixh3-handback.md (how the visit was
  built, and its second branch for a document replaced while a tool is open);
  docs/notes/2026-12-03/reports/edges3-handback.md (Edges, which is a visit);
  **docs/notes/2026-12-04/review-m-merged-whole.md** (the review that found the fault:
  finding M1, with its probes in docs/notes/2026-12-04/review-m-probes/ : `p2_rowpress.py`,
  `p4_rowcmd.py`, `p4_heading.py`, `p2_names.py`).

## What to repair

**The fault (M1), a loss of work.** A Box with Fillet 1 and Fillet 2. Select Fillet 2,
press Edges, wait for "Click an edge". Press the row Fillet 1 in the tree. The status
says "Selected Fillet 1"; the tree still lights Fillet 2 and Properties shows Fillet 2.
Press Delete: "Removed Fillet 2". The person selected Fillet 1 and lost Fillet 2. With a
second part: Edges open on Fillet 1 of Part 1, press the heading Part 2, Shift+Delete:
"Deleted 1 part: Part 1": a whole part the person did not choose is gone. Where, by the
reviewer's reading: `belongs_to_visit` takes a `Command::Pick` as part of the visit while
Edges is open; the press ends the edge edit; `settle_visit` then sees no state left and
`end_visit` puts back the selection from before the tool, over the one the person just
made. It says the same path is open to a row pressed while Use Pick waits for a face
(`visit.repair`); not run. Repeat it first on the hidden window and say what really
happens.

**The ruling: what the person selects while a tool is open is what is selected.**
- A press on a row or a heading in the tree is the person selecting. If the open tool
  takes that press as a pick (Revolve taking a sketch's row, Mirror or a pattern taking a
  feature's row, where a tool asks for a row), it is a pick: it belongs to the tool and
  is never what Delete removes. If the tool does not take it (Edges, which picks edges in
  the view; a tool waiting for a face; Use Pick waiting for a face), the press ends the
  visit, as another command does, **and the row pressed is the selection afterwards**:
  the visit's end restores the selection from before only where the person has not
  selected something since.
- **One invariant, asserted after every step of every cell of the table**: the rows the
  status says are selected, the rows the tree lights, the row Properties shows and the
  rows Delete would remove are the same. M1 is a state where the four disagree; a state
  like it must fail the table whatever exit produced it. Put this check in the table's
  walk itself, so that it runs after each command and not only at the end.
- The table gains the exit it lacked, for every tool and stage it walks: a row pressed in
  the tree (the tool's own row; another row of the same part; a row of another part; a
  row the tool would take as a pick) and a part's heading pressed (the same part,
  another part); then Delete and Shift+Delete; saved bytes compared with "that row
  selected with no tool open, then Delete". And the view's own way of selecting where a
  tool does not take the click (a click on empty space; on another part's body).
- Say in the hand-back what else the invariant found. I expect more than M1: the status
  and the selection have been two things said in two places.

Do not start the larger change (a tool's picks kept apart from the selection): it is
decided and comes after this version (decision N-103). Keep `end_visit` the one end.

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
  /private/tmp/claude-501/s/283008210176/scratchpad/visit5 .
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Another `solid` process on this machine is the owner's
  own (`./target/release/solid samples/...`): never touch it.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path: they raise the system's file panel on the owner's
  screen.
- A test waits for a fact (up to the seconds in `tools/gate/hang-seconds`), never on the
  clock, and takes its temporary folder from `TempPlace`.
- The machine is shared by five engineers. **Run the tests and the demos of what you
  touch** (the app's whole test crate: the visit's table and the Edges tables are in it;
  `tools/gate/demos.sh` on v0.20, v0.33 and v0.34, which press commands first and edit a
  Fillet's edges), not the whole suite and every demo: the architect runs those once on the merged
  tree. If `tools/gate/volumes.sh` changes a line, list each line with its reason.
- Changelog: add a piece under the heading `## v0.34.1: repairs only` at the top of
  CHANGELOG.md (a bold line naming the piece, then bullets saying what a user can now do;
  known problems go in the one list at the end of that entry). Add no other document.
- Before the hand-back: `git merge main`, then build every target
  (`cargo test --release --offline --no-run`).
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

## What to hand back

Your final message, leading with **"Can this be merged: Yes" or "No" and why**, in at
most 250 words: what M1 really did and why; the rule as built and where it lives; the
invariant and what else it found; the table's new size (tools, stages, exits, cells) and
the cells that fail with the repair taken out; the reviewer's four probes on the hidden
window; the app's test crate and the three demos; what is left. Timebox: about ninety
minutes by the clock.
