# draft2: a typed value belongs to the field as it was when typed

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first (the rules of the
project), then docs/ARCHITECTURE.md (the four crates and the seam between the window and
the geometry) and decisions N-099 to N-102 at the end of docs/DECISIONS.md.

## Why this matters

A designer with ten years of SolidWorks used the tag v0.34 by hand tonight and marked it
21, 18 and 15 of 25, 25 and 20; the pass mark for the whole product is 90 of 100 and the
grade given was 76. A reviewer then found the fault below in a repair of the
same day. The code was written by engineers who are no longer available, so you start
from the code, its tests and the reports, not from anyone's memory. The next batch is repairs only,
and **a repair is reviewed on its branch by an engineer who did not write it before it
merges**: yours will be.

Three review passes today found, each time, that a repair had been made at the instance
and the next fault was one step to the side. So the standing rule (decision N-100): **a
class is repaired at the one place every case passes, and its test is a table generated
from the lists that define the class**, with what is asserted measured on what was built
(a saved file, a built volume against a hand figure), not read from the code under test.
A reviewer will put your fault back and see whether your tests fail.

## What you have

- A git worktree of your own: /Users/edwardtan/git/solid-new/.worktrees/v015 , on the
  branch `draft2`, made from `main` (run `git merge main` when you start: four repairs are
  landing there now). Edit files only there (tools may write where they normally write).
  Commit on `draft2`; never on `main`; never push.
- The repair this follows: v0.33.14, "what you typed is what is saved" (the changelog's
  entry; the engineer's report docs/notes/2026-12-03/reports/draft1-report.md ). A field a
  person is typing in is left alone by every refresh, through one function,
  `publish_panel_text`, and the typed text is a draft bound to a property.
- The finding: docs/notes/2026-12-03/review-j2-codex-written-repairs.md , N4, with its
  test `review_j2_typed_end_and_delete` in docs/notes/2026-12-03/review-j2-probes/ .
  The held-answer tests of `draft1` (beside `publish_panel_text`, and in
  `app/src/finish/tests.rs`) show how a build's answer is held back and released at a
  chosen moment.

## What to repair

**The fault (N4).** On an Extrude Cut that is Blind, type a depth of 7 and do not commit
it; change End to Through All in the list; press Return in the depth field, which still
has focus and still shows 7. End goes back to Blind ("Blind depth 7 mm") and that is what
is saved. The draft survives the change of End because it keeps the same binding
(`Property(id, Size(1))`), and committing a depth sets Blind
(`crates/model/src/document/extrusions.rs`, `set_extrusion_depth`). The status says so and
one Undo brings it back, so it is not silent; but the choice the person made last is
undone by a key that means "finish". Repeat it first, on the hidden window, and say what
really happens.

**The ruling: a typed value belongs to the field as it was when typed.** When another
control changes what a field means, or whether it applies at all, the draft in it is
dropped and the field shows what is now true (or is hidden or disabled where it no
longer applies); a later Return or a move of focus commits nothing stale and never undoes
the other control. This is a class, and its lists are: (a) every field of a panel whose
meaning or presence depends on another control of that panel, and (b) that control. Find
them all by reading the panels, and write them down in the test: at least an extrusion's
depth and its End (Blind, Up to Next, Through All, Mid Plane, Up to a face or a plane); a
Hole's sizes and its kind (simple, counterbore, countersink, tapped) and its depth rule;
a Hole's From end and Other end; a pattern's second direction's count and spacing and the
control that turns the second direction on; a dimension's value and "Measure as" (radius,
diameter); a Fillet's or a Chamfer's size and anything that changes its meaning; a
Revolve's angle and its axis. For each pair: type into the field, change the control,
then (1) press Return, (2) move the focus away, (3) press Escape; with a build's answer
held and released before and after; then save and reopen. What is asserted is read from
the saved file: the control's new value stands, and the field's saved value is the one
the document had (or the new default the control implies), never the stale typed text.
A new field or control cannot be added to a panel without a row: generate the table from
the panel's own description of its fields if there is one, and say if there is not.

Keep `draft1`'s guarantee whole: its tests still pass, and a draft typed while a build
answers is still what is saved when nothing changed the field's meaning.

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
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/draft2 .
- Stop every app you start with `solid-remote N quit` and confirm with pgrep that it has
  gone. Never use kill or pkill. Another `solid` process on this machine is the owner's
  own (`./target/release/solid samples/...`): never touch it.
- Never press Open, Import STEP, Save As, Export STL or Export STEP in a window, and
  never Save a document with no path: they raise the system's file panel on the owner's
  screen.
- A test waits for a fact (up to the seconds in `tools/gate/hang-seconds`), never on the
  clock, and takes its temporary folder from `TempPlace`.
- The machine is shared by five engineers. **Run the tests and the demos of what you
  touch** (the app's and the model's tests for the files you change; `tools/gate/demos.sh`
  on v0.14, v0.23, v0.32, v0.33 and v0.34, which type into fields and change End), not the whole suite and every demo: the architect runs those once on the merged
  tree. If `tools/gate/volumes.sh` changes a line, list each line with its reason.
- Changelog: add a piece under the heading `## v0.34.1: repairs only` at the top of
  CHANGELOG.md (a bold line naming the piece, then bullets saying what a user can now do;
  known problems go in the one list at the end of that entry). Add no other document.
- Before the hand-back: `git merge main`, then build every target
  (`cargo test --release --offline --no-run`).
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

## What to hand back

Your final message, leading with **"Can this be merged: Yes" or "No" and why**, in at
most 250 words: what the reviewer's case really did; the one place a draft is dropped
when its field's meaning changes; the pairs found (how many, which panels) and what the
table found beyond the reviewer's case; that `draft1`'s tests still pass; what is left;
the shared files you touched. A reviewer will take your repair out and check that your
tests fail: do that yourself first and say so. Timebox: about ninety minutes by the clock.
