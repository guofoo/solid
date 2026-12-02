# A part that can be exact stays exact: an edited profile, and a Revolve on its axis (decision N-081)

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework, with an exact B-rep kernel vendored under `vendor/`. Read
/Users/edwardtan/git/solid-new/AGENTS.md and docs/ARCHITECTURE.md first, and decisions N-040,
N-042, N-049, N-050, N-052 and N-081 in docs/DECISIONS.md.

## Why

A designer with ten years of SolidWorks built three parts on Solid today. Two findings from
that session are the worst the product has, because in both an ordinary thing leaves the
part "approximate", and an approximate part cannot be exported to STEP and makes the
features after it fail:

- **F1. An ordinary edit stops the part.** A pillow block: one fully dimensioned profile of
  lines and tangent arcs, extruded. Change the base's length from 120 to 160 (or 150) by its
  dimension, or the boss's centre height from 45 to 60, and Extrude 1 reads "about 217581
  mm3 ... approximate: the exact kernel could not verify this shape"; the Fillet, the slot
  cut and its sketch, the Mirror and the Chamfer after it fail with "could not verify
  Extrude 1 edge (Line 1 / Line 2) on its input". Base 160 placed off centre is exact. The
  bore 35 to 40 and the depth 50 to 70 are exact. The same 160 profile drawn from new is
  exact. So it takes an edit of a dimensioned sketch.
- **F2. A Revolve whose profile has an edge on the axis is never exact.** A knob: a closed
  path through (0,0) (12.5,0) (12.5,6) (20,6) (20,24) (0,24), a centreline on the Y axis,
  Revolve: "approximate: the exact kernel could not verify this shape", about 25,532 against
  25,564.710 by hand. The same solid made from two extrusions is exact. Every turned part
  touches its axis.

The tester's report, with the exact steps: /Users/edwardtan/git/solid-new/docs/notes/2026-12-02/by-hand-4-on-v0.30.6.md
(findings F1 and F2). The parts that show the faults, saved by the tester's app:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-02/by-hand-4/ : `pillow-v1.solid` (exact,
before the edit), `pillow-160-approx.solid`, `pillow-h60-approx.solid`,
`knob-revolve-approx.solid`. Copy them into your tests as fixtures; do not edit them there.

## What must be true (the rulings; they say what, not how)

1. **A plain extrusion of a closed outline of lines and arcs is exact at any size, however
   the sketch came to that size**: drawn at it, or brought to it through its dimensions.
2. **Find the cause before you change anything, and repair it where it starts.** Open the
   saved part in a test, find which acceptance check of the exact path refuses it and on
   what, and find what differs between the edited sketch's outline and the freshly drawn
   one (ends that do not meet exactly, an arc whose centre, radius and ends disagree by a
   hair, a tangency that is off, a curve of almost no length, an order or a direction).
   Write the cause in your hand-back in two sentences. The repair is not a looser check:
   every acceptance check of the exact path stays, and a body is never called exact that
   was not verified. If the cause is that the sketch's solver leaves a residue, the outline
   handed to the kernel is made consistent from the solved sketch (one point where two
   curves meet, an arc defined once), and the sketch a person sees does not move.
3. **A Revolve whose profile touches its axis is exact**: along an edge (the knob, a shaft
   with steps), at a point (a cone's tip), and with an arc that ends on the axis (a half
   circle gives a ball). Volumes against the formula. A profile that crosses the axis is
   refused in words, as it is today or better.
4. **What follows works**: on the repaired pillow block the Fillet, the slots, the Mirrors
   and the Chamfers build at 160 and at 60; on the knob a Fillet on the top edge and a Hole
   down the axis build; each part exports with `solid --export-step` and reads back to the
   same volume (the tests have a reader for that: `crates/engine/tests/step.rs`).
5. What still cannot be exact says why in the words the build-state row uses today, and is
   shown as "about".

For every case you make work, name its neighbours and test them too. For F1: the base at
every 10 mm from 100 to 200, centred and off centre; the boss at 45 to 80; the same after
Undo and Redo; a slot, a profile after Trim, and a profile after a Sketch Fillet, each
resized through a dimension; an older file opened and resized. For F2: one step, three
steps, a taper, a profile with a fillet arc, a partial angle if Revolve has one.

Order: F1 first, to the end, then F2. They are probably two causes.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v016 , on branch `exact1`, cut
  from `main`. Work only there. The main checkout and every other folder under
  /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never write there.
  ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/exact1
- Three other engineers are at work. One measures and repairs the time that a pattern of
  cuts takes (the grouping of copies in `crates/engine/src/exact.rs`, the kernel's mass
  integral). One builds a Hole at the points of a sketch (the Hole's code, `app/`). One
  repairs tests and the shutdown in `app/`. Stay out of those places where you can; where
  you must change a file one of them lives in, make the smallest change and name it in
  your hand-back.
- The kernel under `vendor/csg_brep` and its facade `vendor/csg_brep_model` are ours and
  may be changed, with the smallest change that repairs the cause, a test beside it, and
  the kernel's own tests for the module you touched run before and after.

## Rules that are not negotiable

- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- No kernel type appears in `app`, `crates/viewport` or `crates/model`; the UI reaches
  geometry only through `crates/engine`.
- Start the app only with its window hidden and private folders:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm with pgrep that it has gone. Never use
  kill or pkill. Never press Open, Import STEP, Save As or an Export button on a window, and
  never Save a document that has no path. Export only from the command line.
- A test waits for something it can observe, up to the seconds in `tools/gate/hang-seconds`
  (`GATE_WAIT`), never on a clock of its own; speed is measured in CPU time or counts.
- Commit on `exact1` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- The changelog: bullets under the existing heading
  `## v0.30.7: the repairs for review E and the fourth by-hand session (2026-12-02)`, written
  for a person who uses the app. Leave `docs/` and `AGENTS.md` to the architect.
- Before you hand back, on a release build of the branch: every `demos/*.sh` once and
  `cargo test --release --offline --no-fail-fast`; and on the hidden window, the tester's
  own steps for F1 on a copy of `pillow-v1.solid` (Edit Sketch, 120 to 160, 60 to 80,
  Finish) with a grabbed frame that you look at. Report honestly: a failure is a failure, a
  skipped check is skipped.
- Timebox: about two and a half hours. If the time runs out, stop at a clean commit with F1
  done and checked, and say exactly what stands in the way of F2 with the smallest case
  that shows it. An honest "this much, and here is the wall" is worth more than a body that
  is exact only in name.

## What to hand back

Your final message, at most 350 words, leading with "Can this be merged: Yes" or "No" (and
if No, exactly what stands in the way). Then: the cause of F1 in two sentences and the
repair in one; the cause of F2 likewise; per ruling what is true now and which test shows
it, with the volumes; what still stays approximate and why; the files you changed
(the kernel's separately); the checks you ran and their results; what you did not do.
