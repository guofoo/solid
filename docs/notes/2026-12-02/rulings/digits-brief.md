# A number is shown only to the digits that are true (decision N-088)

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework, with an exact B-rep kernel vendored under `vendor/`. Read
/Users/edwardtan/git/solid-new/AGENTS.md and docs/ARCHITECTURE.md first, and decisions N-040,
N-081, N-085, N-086 and N-088 in docs/DECISIONS.md.

## Why

The grade this product is held to gives 25 of 100 points for "it tells the truth: sizes and
volumes are right". A designer built three parts this evening and checked every volume by
hand. All matched to 0.001 mm3 but one:

- **N7.** A knob: a profile revolved about its vertical axis, exact, 25,564.710 mm3
  (pi x 8137.5). Edit the sketch: Length 3 from 7.5 to 12.5. Revolve 1 reads "volume
  38288.16 mm3", exact by its label; pi x 12187.5 = 38,288.271. The saved points are exact
  to 1e-13, so the sketch is right. Every later volume carries the 0.11 mm3 (the finished
  part 33,409.439 against 33,409.553).

Earlier today a patterned flute read 24,544.406 against 24,544.39 by the designer's own
numerical integral, and a reviewer found a half Revolve accepted as exact at 62,831.845
for 62,831.853 (that one is repaired: a partial Revolve is now checked against the faces
and the moment of its section).

The architect's guess, which you must test and not believe: the body is right, and the
number is not. The window's volume comes from an integral over the body's faces to a
"display accuracy" (`vendor/csg_brep_model/src/query.rs`, `volume_centre` with
`DISPLAY_ACCURACY`; the acceptance checks use `volume(k, body, 1e-9)`), which is exact for
planes and cylinders and not for a torus, a cone or a sphere; and the window then writes
three decimals whatever that accuracy was.

The report: /Users/edwardtan/git/solid-new/docs/notes/2026-12-02/by-hand-5-on-v0.32.md
(finding N7). The part: /Users/edwardtan/git/solid-new/docs/notes/2026-12-02/by-hand-5/knob.solid
(and `knob-v1.solid`, its first state). Copy them into your tests as fixtures.

## What must be true (the rulings; they say what, not how)

1. **Find the cause first, with the designer's part**, and write it down in two sentences:
   is the body right and the number wrong, or is the body wrong? Check the body itself
   against the formula with the integral at 1e-9, against Pappus from the sketch's section,
   and by reading it back from STEP with the independent reader
   (`crates/engine/tests/step.rs`). If the body is wrong, stop there and report: that is a
   different and worse fault.
2. **A volume, an area, a mass and a centre of an exact body are shown only to the digits
   that are true.** Either the number is integrated to the digits the window writes (a
   volume in mm3 to three decimals needs an absolute accuracy of 0.0005, which for a body
   of 40,000 mm3 is a relative 1e-8), or it is written with as many digits as its accuracy
   gives ("38,288.3 mm3" where it is known to 0.1) and made finer in the background, the
   last digits appearing when they are true. Say what each costs in CPU on the knob, the
   cover (`tools/gate/parts/cover-v1.solid`), the enclosure and a Shell of a tapered body
   (the integral is the slow part of an exact build today: an earlier measurement found a
   Shell of a pointed cone taking 3.5 to 4.2 s, mostly here), and choose: a number that is
   true at once with fewer digits and exact later is better than a number that waits, and
   both are better than a digit that is not true. The same rule for Measure's readings
   and for the mass.
3. **An approximate body's number says how far it can be off.** "about 22051 mm3" for a
   body built from triangles is written with the digits its triangles give (their chord
   tolerance bounds the error), not with five figures of which two are noise.
4. **The table of volumes** (`tools/gate/volumes.txt`, decision N-085) records volumes to
   six decimals and areas to four. If your change makes the recorded numbers more
   accurate, every line that moves is explained by how far and why, and you put the
   re-written table in a commit of its own that touches only that file, for the architect
   to accept by reading the diff. A body that was exact stays exact.
5. **Prefer a repair outside the kernel.** A change under `vendor/csg_brep` or
   `vendor/csg_brep_model` (a constant of accuracy is one) is a commit of its own that
   touches nothing else, with a message that says what it changes and why; the architect
   reads it line by line before the branch is merged (decision N-085). For each: the hash,
   the files, what the code did before and does now in plain words, which acceptance
   checks it bears on (none may be loosened), and the facade's own tests' totals before
   and after (`cargo test --release --offline -p makepad-csg-brep-model -- --test-threads=1`).
   No closed form is added without a test that compares it with the sampled integral on
   at least twenty trimmed faces of each kind, and a fall-back to the sampled integral for
   a face it does not recognise.
6. Every acceptance check of the exact path stays; a body is never called exact that was
   not verified.

For every case you make work, name its neighbours and test them too: a torus (a fillet's
face), a cone, a sphere, a spline face (a loft), each alone and cut; a very large part (a
4 m cube with a 10 mm3 pocket) and a very small one (a 0.5 mm ball).

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v016 , on branch `digits`, cut
  from `main` (tag `v0.32` and its notes). Work only there. The main checkout and every
  other folder under /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never
  write there. ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/digits
- Four other engineers are at work. One makes commands work command first and gives patterns a second direction (`app/src/commands.rs`, `actions.rs`, `sketch_ui.rs`, `sketch_tools*`, `patterns.rs`, `features.rs`, `field_choices.rs`, `layout.rs`). One moves the UI thread's heavy work to workers (`crates/viewport`, `app/src/dimension_edit.rs`, `replies.rs`, the save path). One makes a new feature's row appear at once and build in the background (`crates/engine/src/display_worker.rs`, `mesh_engine.rs`, `app/src/replies.rs`): you will meet them where the exact build's result is published; keep your change to what is integrated and how it is written, and name every file you share. One repairs small things (Revolve's axis, a Hole's side from a plane).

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
- Commit on `digits` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- Words a person sees stay as they are wherever a script under `demos/` quotes them; where a
  change alters them, change the script in the same commit with the smallest change and
  list it with its reason. A script must still check what it checked before.
- The changelog: bullets under a new heading at the very top of `CHANGELOG.md`,
  `## v0.32.1: the repairs for the fifth by-hand session (2026-12-02)` (create it if it is
  not there; another engineer may have: then add yours). Leave `docs/` and `AGENTS.md` to
  the architect.
- Before you hand back, on a release build of the branch: `git merge main` first, then
  build every target, tests included (`cargo test --release --offline --no-run`: two
  branches that merged cleanly as text did not compile together today); every `demos/*.sh`
  once (32 of them); `cargo test --release --offline --no-fail-fast`; `tools/gate/volumes.sh`
  (a recorded table of the volume of every part we have: a body that was exact keeps its
  numbers, every line that differs is explained in your hand-back, and the table is not
  written anew). Report honestly: a failure is a failure, a skipped check is skipped.
- Timebox: about two and a half hours. Order: 1, then 2 for the volume, then the rest.

## What to hand back

Your final message, at most 300 words, leading with "Can this be merged: Yes" or "No" (and
if No, exactly what stands in the way). Then: the cause, in two sentences, with the three
checks of ruling 1 and their numbers; what the window writes now and when the last digits
appear; the CPU cost on the four parts before and after; any kernel or facade commit by
its hash, with what it changes; the lines of the table of volumes that moved, by how much;
the files you share with others; what you did not do.
