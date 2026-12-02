# A pattern of cuts does not run out of time (decision N-081)

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework, with an exact B-rep kernel vendored under `vendor/`. Read
/Users/edwardtan/git/solid-new/AGENTS.md and docs/ARCHITECTURE.md first, and decisions N-040,
N-042, N-052, N-078 and N-081 in docs/DECISIONS.md.

## Why

A designer with ten years of SolidWorks built three parts on Solid today, on a quiet machine
(load 3 to 5). Two of them met this:

- **A knob.** A head 40 dia x 18 on a neck, its top edge filleted 4, a D bore from below.
  One flute: a 6 dia circle centred on the head's rim, cut 18 deep: exact. Circular Pattern
  of that cut, Count 12: "approximate: the exact build timed out", about 22,051 against
  22,036.11 by hand. It tried again and timed out again, and again after save, quit and
  reopen. The part cannot be exported to STEP, and the designer could not finish it.
- **A vented cover.** A plate 180 x 90 x 6 with a rim, a window, and a grid of 6 x 4 round
  holes of 5 dia made as circles in one sketch and one cut Through All. After the edit that
  made the grid 6 x 4: "approximate: the exact build timed out", for more than forty
  seconds. After save, quit and reopen it was exact in about twenty seconds, 90,936.681.

In the program this designer comes from, each of these takes less than a second. Here an
approximate part is locked out of STEP and of every feature that needs an exact body.

The tester's report: /Users/edwardtan/git/solid-new/docs/notes/2026-12-02/by-hand-4-on-v0.30.6.md
(finding F3 and the notes on the cover and the knob). The parts, saved by the tester's app:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-02/by-hand-4/ : `knob2.solid`,
`cover-6x4.solid`, `cover-v1.solid`. Copy them into your tests as fixtures; do not edit them
there. An earlier measurement on this code: a Shell of a pointed cone takes 3.5 to 4.2 s of
CPU on a performance core, "mostly NURBS derivatives in the kernel's mass integrator", and
this machine has 6 performance and 12 efficiency cores, on which builds run when it is busy.

## What must be true (the rulings; they say what, not how)

1. **Measure first, and report the numbers.** For each of the two parts: the CPU time of
   the exact build per feature, and inside the slow feature where it goes (the boolean, each
   acceptance check, the mass integral, names, the triangle preview), in CPU time and in
   counts (how many booleans, how many integrals, over how many faces). `SOLID_ENGINE_TRACE=1`
   exists in `crates/engine/src/mesh_engine.rs`; add what it lacks. And say exactly what
   "timed out" means today: the first allowance, what is tried after it, the last bound,
   and why a reopened file got further than the session that made the edit.
2. **Then the ordinary cases are fast**, by removing work that is repeated or need not be
   done the slow way, whatever the measurement shows: 24 round holes through a plate, 12
   flutes round a filleted head, a hundred holes in a plate, a 5 x 5 grid of square
   pockets. The aim is each inside the first allowance on a performance core; give the CPU
   time of each before and after. **Every acceptance check of the exact path stays.** A
   cheaper way to the same check is welcome (a closed form for the integral over a plane, a
   cylinder, a cone, a sphere or a torus in place of a sampled one; one check after a group
   of copies that do not touch each other in place of one per copy); dropping or loosening
   a check is not. No volume that a test asserts today changes beyond its tolerance.
3. **A part that can be exact does not stay approximate because of time.** When the exact
   build is not done inside its first allowance, it goes on in the background, the row says
   that the exact body is still being built, and the exact body takes the place of the
   approximate one when it is done; the session that made the edit and a file opened again
   end in the same state. A bound stays, in CPU time, generous, for a build that is truly
   stuck, and what a person sees then says so and says what to do. Find out what is there
   today before you add to it, and say what you changed.
4. Speed is measured in CPU time or in counts, never against the clock, and a test waits
   for a fact up to `tools/gate/hang-seconds` (`GATE_WAIT`): decision N-078.

For every case you make fast, name its neighbours and test them too: the flutes at 16 and
24; the grid with one hole that breaks the edge of the plate; holes that touch each other;
a pattern of bosses; a mirror of a patterned cut.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/v017 , on branch `exacttime`, cut
  from `main`. Work only there. The main checkout and every other folder under
  /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never write there.
  ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/exacttime
- Three other engineers are at work. One repairs an extrusion that goes approximate after
  its sketch is edited and a Revolve on its axis (the outline handed to the kernel, the
  Revolve's recipe). One builds a Hole at the points of a sketch, and for it is making more
  than 32 hole entries combine in groups, one group after another (the Hole's code and
  `EXACT_GROUP_LIMIT`): leave the Hole's arm to them and say in your hand-back what of
  yours they should use. One repairs tests and the shutdown in `app/`. Where you must
  change a file one of them lives in, make the smallest change and name it.
- The kernel under `vendor/csg_brep` and its facade `vendor/csg_brep_model` are ours and
  may be changed, with a test beside each change, and the kernel's own tests for every
  module you touched run before and after (say which, and the totals).

## Rules that are not negotiable

- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- No kernel type appears in `app`, `crates/viewport` or `crates/model`.
- Start the app only with its window hidden and private folders:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<scratch>/data SOLID_LOCK_DIR=<scratch>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm with pgrep that it has gone. Never use
  kill or pkill. Never press Open, Import STEP, Save As or an Export button on a window, and
  never Save a document that has no path. Export only from the command line.
- Commit on `exacttime` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- The changelog: bullets under the existing heading
  `## v0.30.7: the repairs for review E and the fourth by-hand session (2026-12-02)`, written
  for a person who uses the app. Leave `docs/` and `AGENTS.md` to the architect.
- Before you hand back, on a release build of the branch: every `demos/*.sh` once and
  `cargo test --release --offline --no-fail-fast`; and on the hidden window, a copy of
  `knob2.solid` and of `cover-6x4.solid` opened, each read as exact with its volume, each
  exported with `solid --export-step`. Report honestly: a failure is a failure, a skipped
  check is skipped.
- Timebox: about two and a half hours. If the time runs out, stop at a clean commit and
  say what is done, with the numbers, and what the next slowest thing is.

## What to hand back

Your final message, at most 350 words, leading with "Can this be merged: Yes" or "No" (and
if No, exactly what stands in the way). Then: the table of CPU times before and after for
the six cases; where the time went, in three lines; what "timed out" meant and what
happens now; each change with the check that shows no result moved; the files you changed
(the kernel's separately, with its tests' totals); what the Hole's engineer should use;
what is still slow and why; the checks you ran; what you did not do.
