# hole3: a pattern's copy that has nothing to cut, and three small faults of the Hole

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the
Makepad framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first (the rules of the
project), then docs/ARCHITECTURE.md (the four crates and the seam between the window and
the geometry) and decisions N-099 to N-102 at the end of docs/DECISIONS.md.

## Why this matters

A designer with ten years of SolidWorks used the tag v0.34 by hand tonight and marked it
21, 18 and 15 of 25, 25 and 20; the pass mark for the whole product is 90 of 100 and the
grade given was 76. One of the things that failed in an ordinary use was yours to repair
now. The code was written by engineers who are no longer available, so you start from the
code, its tests and the reports, not from anyone's memory. The next batch is repairs only,
and **a repair is reviewed on its branch by an engineer who did not write it before it
merges**: yours will be.

Three review passes today found, each time, that a repair had been made at the instance
and the next fault was one step to the side. So the standing rule (decision N-100): **a
class is repaired at the one place every case passes, and its test is a table generated
from the lists that define the class**, with what is asserted measured on what was built
(a saved file, a built volume against a hand figure), not read from the code under test.
A reviewer will put your fault back and see whether your tests fail.

## What you have

- A git worktree of your own: /Users/edwardtan/git/solid-new/.worktrees/v017 , on the
  branch `hole3`, made from `main`. Edit files only there (tools may write where they
  normally write). Commit on `hole3`; never on `main`; never push.
- The designer's session: docs/notes/2026-12-03/by-hand-8-on-v0.34.md (finding 6 and the
  smaller items), with its parts in docs/notes/2026-12-03/by-hand-8/parts/
  (`sheave-built.solid`, `sheave-claims.solid`: a sheave whose hub has two set-screw
  Holes, tapped M4, drilled straight on the hub's round outside, Up to Next into the
  bore, 7 mm from the hub's free end, one at 90 degrees to the other).
- The Hole on a round face and Up to Next were written in `v034hole` and `hole2`; their
  reports are docs/notes/2026-12-03/reports/v034hole-report.md and hole2-report.md .
  A reviewer's second pass on them: docs/notes/2026-12-03/review-j2-codex-written-repairs.md
  (finding N2 is yours below). The demo `demos/lib/v034-cylinder-hole.py` shows how a
  Hole on a round face and its Circular Pattern are driven on the hidden window.

## What to repair, in this order

**1. A pattern's copy that has nothing to cut.** The designer selected one of the two set
screws and made a Circular Pattern of count 4 about the hub's axis. One copy lands where
the other set screw already is. The whole pattern failed, with the reason "Up to Next
finds no void", which is not true: the void is the hole that is already there. Repeat it
first on the hidden window, on the designer's file, and say what really happens and why.

The ruling: **a copy that has nothing to remove is left out and said; it does not fail
the others, and the reason given is true.** The pattern builds the copies that cut, its
row and its panel say how many of how many cut and which did not and why ("Circular
Pattern 1: 3 of 4 copies cut. The copy at 180 degrees lands in Hole 3 and removes
nothing"), and that stays true through a rebuild: when the part changes so that the copy
has something to cut, it cuts. This is a class, not this case: every repeated feature
that removes material (a Hole of each kind and each depth rule, an Extrude Cut, a Revolve
Cut) under every repeater (Linear Pattern, Circular Pattern, Mirror, a Hole at the points
of a sketch with one point on an existing hole), with a copy that (a) lands wholly in an
existing void, (b) lands partly in one, (c) lands off the part, (d) for Up to Next has no
gap to stop in, (e) cuts normally. Decide and write down, for each of (a) to (d), what is
built and what is said, by one rule in one place; where a copy off the part is a mistake
a designer should hear about rather than a copy to leave out quietly, say so in words
without failing the copies that cut. The volumes of what is built are checked against
hand figures (state the closed form; check it twice).

**2. Letters typed in a Hole's field.** "abc" typed into a Hole's field is answered with
the Hole's previous error, not with words about what was typed. Find the one place a
field's text becomes a number for a Hole (and say whether the other features' fields go
through the same place): text that is not a number or an expression is refused in words
that name what was typed and leaves the value as it was.

**3. Hole pressed first while the part is rolled back** is refused ("Hole needs a
selected flat or cylindrical face ... Click the face, then press Hole"), while with the
face selected first it works. Command first and select first do the same thing in every
state of the part: rolled back, with a suppressed feature, with a failed one.

**4. A 0.5 mm Hole through a cylinder of radius 1000** builds approximate (the window
writes "about") where an Extrude Cut of the same circle is exact (the reviewer's N2).
Find out why the Hole's route differs from the Cut's; repair it if it is in the engine or
the model; **change nothing under `vendor/`**: if the cause is there, write it up in your
hand-back and stop on this item.

Not yours: a Hole that leaves the part in two pieces says nothing (another branch,
`revcut2`, is adding the notice for a cut and will reach the Hole after it lands); the
drill point and thread depth (new capability, held).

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
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/hole3 .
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
most 300 words: what the designer's case really did and why; the one rule for a copy with
nothing to cut and where it lives; the table's size and what it found beyond the
designer's case; the volumes against their hand figures; items 2 to 4 in a line each
(for 4, the cause); what is left; the shared files you touched. Timebox: about two and a
half hours by the clock; item 1 matters most.
