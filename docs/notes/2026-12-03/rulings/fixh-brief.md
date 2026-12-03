# The repairs for review H: a command that builds on another command's picks, a Hole that will not repeat along a picked edge, and two guards that hold less than they say

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework. Read /Users/edwardtan/git/solid-new/AGENTS.md first, and decisions N-078, N-087,
N-088 and N-089 in docs/DECISIONS.md.

## Why

A reviewer who wrote none of last night's code (v0.33 "Command first", v0.33.1, v0.33.2)
ran it for forty minutes and confirmed seven faults. Six are yours. The review, with the
steps of each: /Users/edwardtan/git/solid-new/docs/notes/2026-12-03/review-h-v0.33-batch.md
(read it whole: findings 1, 2, 3, 4, 5 and 7, the probes' outcomes, and "Tests that should
stay"). Its throw-away scripts and tests: docs/notes/2026-12-03/review-h-probes/ . A probe
is where your failing test starts: each finding gets a test that fails before your repair
and passes after, kept where the logic lives.

## What must be true (the rulings; they say what, not how)

1. **A command never builds on picks that were made for another command (finding 1).**
   Today: press Fillet, click an edge, press Linear Pattern: the whole part is copied three
   times at once (59,738 to 179,215 mm3). Fillet, an edge, Chamfer: a chamfer at once on
   the edge picked to be rounded. Shell, a face, Mirror: the part doubled. And the other
   way: Linear Pattern, Hole 1 picked, Fillet: refused, and no Fillet tool opens.
   - Leaving a command-first tool, by Escape, by pressing it again or by pressing another
     command (decision N-087), drops what was picked inside it, as Escape does today.
   - The command pressed next starts as it does with nothing picked: its tool opens and
     asks for its first pick. Nothing is built, no row is added, the document is unchanged.
   - Select first still works as today: what a person selected with no tool open is the
     new command's input, and a command applies as soon as it has what it needs.
   - The sketch side already does this (`begin_sketch_picks`); the feature side must.
   Hold it with a test over **every pair** of command-first feature commands (Fillet,
   Chamfer, Shell, Mirror, Linear Pattern, Circular Pattern, Rib, Extrude Cut, Hole,
   Plane, Revolve and whatever else `feature_pick_command` knows): tool A with one pick
   held, command B pressed: nothing built, B's tool open and asking. And a feature tool
   left for a sketch command, and a sketch tool left for a feature command.
2. **A Hole with features after it repeats along a picked reference (finding 2).** Plate,
   Hole 1, Fillet 1, Chamfer 1: Linear Pattern of Hole 1 with a picked direction edge,
   Circular Pattern with a picked axis edge, Mirror across a picked flat face or a plane's
   row: each is refused today with "select a part of its own", command first and select
   first alike; with default directions they work. They go in right after the Hole, as
   the unpicked ones do, with volumes against hand figures. For every row that
   `Document::repeats_in_place` accepts: a simple Hole, a counterbore, a Hole at a
   sketch's points, a Hole from a plane with Up to Next, a repeat of a repeat, an Extrude
   Cut and a Rib from a sketch on the part. The refusal that remains (a row that cannot
   be repeated where it stands) says why in words about that row.
3. **A round edge is refused as a Linear Pattern's direction at the click (finding 5).**
   Today it is taken, and refused only at Return, when the tool closes and the picks are
   lost. At the click: the status says it is not a straight edge and what would work, and
   the tool stays open with its other picks. In the engine's `RepeatReferenceKind`
   (`crates/engine/src/repeat.rs`) and in `Document::pattern_on_edge`, not in the window
   (decision N-089). The neighbours: an arc, the slanted rim of a cut cylinder, the same
   for a second direction and for a Sketch Row's direction if it has the same rule.
4. **The same thing clicked twice in a tool (finding 7)**: a second click on a picked edge
   in a command-first Fillet takes it out of the picks (say so in the status); the
   selection never falls to the part's last row ("Selected Chamfer 1"); Return with
   nothing picked answers with one prompt, not two run together; a flat face clicked
   twice in Mirror does not read "Selected 3 objects".
5. **The two guards hold what the decisions say they hold (findings 3 and 4).**
   `app/src/tests/seam.rs` caught one of seven injected lines; `app/src/tests/clocks.rs`
   one of six. For each form the review lists: the guard catches it, shown by a self-test
   that gives the classifier the offending line as text (and look-alikes that are allowed,
   which must pass). Where the type system can hold a rule more cheaply than a scan of
   the sources, prefer it: if a name's text can be made something the window can show but
   not compare, match or search (a type of its own with no `==`, no `as_str`, no `Deref`
   to `str`), the six forms do not compile and need no scan; say what you chose. Where a
   form cannot be held without false alarms, say which and why: the architect will write
   in `docs/ARCHITECTURE.md` exactly what each guard holds, and wants that sentence from
   you. Run both guards on the whole tree afterwards: whatever they now find in product
   code is a finding of its own; list it, and repair it if it is small.
6. **The reviewer's tests that should stay, stay**: numbers 1 to 5, 7 and 8 of its list
   (number 6, every file saving to the same bytes, belongs to another engineer with
   finding 6: leave both).

For every case you make work, name its neighbours (the same thing one step to the side) and
test them too.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v017 , on branch `fixh`, cut from
  `main`. Work only there. The main checkout and every other folder under
  /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never write there.
  ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/fixh
- Three engineers are at work. One builds a Hole straight on a round face (the Hole's code
  in `app/src/finish/`, `crates/model/src/hole.rs`, the engine's hole code). One builds
  Delete with what is built on it and an **Edges** mode on a Fillet's panel (the
  document's delete code, `app/src/tree_menu.rs`, the Fillet's panel, and possibly
  `app/src/commands/picking.rs`, where you work too: keep your change there to the rule
  of ruling 1 and name every function you touched in the hand-back). One finishes lasting
  names of faces (the engine's `names.rs`, `exact/names.rs`, `bindings.rs`,
  `app/src/finish/face_sketch.rs`); it lands within the hour: merge `main` again before
  you hand back.
- **Change nothing under `vendor/`.**

## Rules that are not negotiable

- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- No kernel type appears in `app`, `crates/viewport` or `crates/model`.
- Start the app only with its window hidden and private folders:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm with pgrep that it has gone. Never use
  kill or pkill. Never press Open, Import STEP, Save As or an Export button on a window, and
  never Save a document that has no path.
- A test waits for something it can observe, up to the seconds in `tools/gate/hang-seconds`
  (`GATE_WAIT`); a test `tests::clocks` fails when a test waits on a deadline in literal
  seconds. Speed is measured in CPU time or in counts, never against the clock.
- Commit on `fixh` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- Words a person sees stay as they are wherever a script under `demos/` quotes them; where a
  change alters them, change the script in the same commit with the smallest change and
  list it with its reason. A script must still check what it checked before.
- The changelog: a new heading at the very top of `CHANGELOG.md`,
  `## v0.33.6: the repairs for review H (2026-12-03)` (the architect gives it its number at
  the merge; if another engineer's heading is above it when you merge, yours goes above
  theirs), written for a person who uses the app. Leave `docs/` and `AGENTS.md` to the
  architect.
- Before you hand back, on a release build of the branch: `git merge main` first, then
  build every target, tests included (`cargo test --release --offline --no-run`: two
  branches that merged cleanly as text did not compile together today); every `demos/*.sh`
  once (33 of them); `cargo test --release --offline --no-fail-fast`; `tools/gate/volumes.sh`
  (a recorded table of the volume of every part we have: a body that was exact keeps its
  numbers, every line that differs is explained in your hand-back, and the table is not
  written anew). Report honestly: a failure is a failure, a skipped check is skipped.
- Check rulings 1 to 4 on the hidden window too, with the reviewer's scripts as a start
  (`p4_command_first.py`, `p5_hole_refs.py`, `p6_mirror.py`, `p13_rim.py`, `p19_switch.py`).
- Timebox: about two and a half hours. Order: 1, 2, 3, 5, 4, 6. When time runs short, stop
  at a clean commit and say exactly which are done.

## What to hand back

Your final message, at most 300 words, leading with "Can this be merged: Yes" or "No" (and
if No, exactly what stands in the way). Then, per ruling: what is true now and which test
or step on the window shows it, with the volumes; for ruling 5, what each guard now holds
in one sentence each, what it cannot hold, and what it found in the tree; the functions
you touched in `app/src/commands/picking.rs`; the demo scripts you changed, each with its
reason; what you did not do. Do not hand back while a check is still running.
