You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework, with an exact B-rep kernel vendored under `vendor/`. You are in a git worktree of
the project, on a branch of your own, `fixf`, cut from today's `main`. Read `AGENTS.md` and
`docs/ARCHITECTURE.md` first, and decisions N-040, N-050, N-076, N-078, N-081, N-085 and
N-086 in `docs/DECISIONS.md`.

## Why

A reviewer who wrote none of this afternoon's code ran probes against it and confirmed
eleven faults. Four of them are in the engine's exact path and its notices, and they are
yours. The review, with the steps of each finding:
`docs/notes/2026-12-02/review-f-afternoon-of-v0.31.md` (findings 3, 6, 7 and 9; read the
whole review once, the probe outcomes too). Its throw-away tests:
`docs/notes/2026-12-02/review-f-probes/` (`review_more.rs`, `review_edges.rs`). A probe is
where your failing test starts: each finding gets a test that fails before your repair and
passes after, kept where the logic lives.

## What must be true (the rulings; they say what, not how)

1. **A body is never called exact with a face missing (finding 3).** A Revolve of a
   rectangular section from radius 0.000002 to 10, 400 high, through 180 degrees, is shown
   as exact at 62,831.845 mm3 where the sector formula gives 62,831.853, and it has lost its
   inner cylindrical face; a quarter turn likewise; a full turn keeps both cylinders. The
   error grows with the height (0.020 at 1,000). **Find the cause first** (where the inner
   face goes: the engine's recipe at `crates/engine/src/exact/recipe.rs:473`, the facade's
   revolve, or the kernel; `crates/engine/src/exact.rs:194` is where it is accepted) and
   write it down in two sentences. Then: a partial Revolve whose profile comes nearer its
   axis than the smallest length the exact kernel builds faithfully, without touching it,
   is either built with every face it should have and the formula's volume, or built from
   triangles with the reason given ("about"), never accepted as exact. And **the acceptance
   check that let it through is tightened so that it could not pass again**: say which
   check should have caught a missing face and a volume off by 1.3e-7 of the whole, and
   why it did not. The neighbours: inner radii of 1e-6 (snapped to the axis by today's
   repair), 2e-6, 1e-5, 1e-4, 1e-3 and 0.05; 360, 180 and 90 degrees; heights 4, 400 and
   4,000; the designer's knob (`tools/gate/parts/knob.solid`), which must stay exact at
   25,564.710219.
2. **A repeat that needed its copies combined one at a time stays exact when a feature
   follows it (finding 6).** On `crates/model/tests/fixtures/bracket-slots.solid`, Mirror of
   Cut 1 about the underside is exact at 94,200.398495 (a repair of today: when the kernel
   cannot join a feature's copies into one cutter, the exact build combines the part with
   each copy in turn). Add an unrelated blind Hole of 3 x 2 on the underside at (30, 0, 0):
   the part goes approximate at 94,189.930986 and can no longer be exported to STEP;
   without the Mirror the same Hole is exact at 94,186.261328. The retry is chosen by the
   outermost operation only (`crates/engine/src/exact.rs:111`,
   `crates/engine/src/repeat.rs:175`). It must hold wherever the repeat stands in the
   history: under a Hole, a Fillet, a Shell, another Mirror, a pattern of the Mirror, and
   while rolled back. Every acceptance check still runs.
3. **A loose piece is reported whenever a repeat makes one (finding 7).** Three separate
   cubes; a boss that bridges the first gap; a pattern of that boss that joins another gap
   and leaves one copy standing free: `separate_pieces` is false, because the count of
   pieces after equals the count before (`crates/engine/src/combination.rs:50`). The notice
   (decision N-076) is about pieces the repeat made: a copy that touches nothing is
   reported whatever else the repeat joined. Decide it per copy, not by a count. The same
   for Combine's "The bodies do not touch", which today follows the same count.
4. **The window says why a build stopped (finding 9).** An exact build has 120 s of CPU and
   a watchdog by the clock of three times that. When the watchdog ends it, the row says
   that it "did not finish in two minutes of processor time" and to simplify the part,
   though it may have used little CPU (a machine that was asleep, a process that was
   stopped). The two are different facts, and the row says which happened, with what to do
   in each case (for the watchdog: it is tried again, or says how to). Decision N-078: a
   wait ends on a fact, and what a person is told is that fact.
5. Every acceptance check of the exact path stays, and a body is never called exact that
   was not verified. No kernel type appears in `app`, `crates/viewport` or `crates/model`.

For every case you make work, name its neighbours (the same thing one step to the side) and
test them too.

## The kernel

**Prefer a repair outside the kernel.** A change under `vendor/csg_brep` (the kernel) or
`vendor/csg_brep_model` (its facade) is reviewed by the architect itself, line by line,
before your branch is merged (decision N-085). If the cause of finding 3 or 4 is there:
the change is a commit of its own that touches nothing else, with a message that says what
it changes and why; for each such commit your hand-back (or a file `kernel-changes.md` in
your report folder) gives the hash, the files, what the code did before and does now in
plain words, which acceptance checks it bears on, and the totals of the facade's own tests
(`cargo test --release --offline -p makepad-csg-brep-model -- --test-threads=1`) before
and after. `tools/gate/volumes.sh` rebuilds every sample, fixture and by-hand part and
compares with `tools/gate/volumes.txt`: a body that was exact keeps its numbers, and every
line that differs is explained. Do not write the table anew.

## Where others are

Five engineers are at work in other worktrees. One repairs Up to Next where a cut nicked a
spherical wall (`crates/engine/src/extrusion_end*`). One builds holes on round faces and
repairs the Hole at sketch points (`crates/engine/src/sketch_holes.rs`, the Hole's code,
`app/src/finish/`). One repairs an "about" volume that is wrong for two touching holes
(the mesh engine's cut and join, with a check of the result's volume against its stock and
tool) and how a dimension is stored. One finishes small true-ups. One repairs the held Quit
and the test of the table of volumes (`crates/model/tests/volumes.rs`: leave it to them).
Where you must change a file one of them lives in, make the smallest change and name it.

## Your environment (read this twice)

You run with the sandbox off, by the owner's approval. You can build, test, launch the app's
window, run the demo scripts and commit. The rules the sandbox used to enforce are yours:

- Edit files only in this worktree and in your report folder:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/fixf
  Tools may write where they normally write: cargo's `target/`, git's metadata for this
  worktree, the app's socket under /tmp/makepad-501. Do not wrap commands in sandbox-exec.
- `../mp/makepad` and `../mp/relax` (the platform) and `../solid` (the old project) are
  read-only. The main checkout and the other worktrees under `.worktrees/` belong to other
  engineers: never write there.
- No network requests of any kind. No installs. No external crates.
- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline -p solid -p solid-remote-client`,
  `cargo test --release --offline ...`.
- Start the app only with its window hidden and folders of your own:
  `MAKEPAD_HIDE_WINDOWS=1 SOLID_DATA_DIR=<report folder>/data SOLID_LOCK_DIR=<report folder>/locks ./target/release/solid --remote <file>`
  (it prints `[makepad-remote] pid=N`). Stop every app you start with
  `./target/release/solid-remote N quit` and confirm that it has gone. Never use kill or
  pkill. Never press Open, Import STEP, Save As or an Export button on a real window, and
  never Save a document that has no path. Leave no process behind when you finish.
- Commit on `fixf` only, with plain `git commit` (the configured identity, no overrides).
  Never check out, merge into or commit on `main`. Never push. Never rewrite history.
- A test or a demo script waits for something it can observe, up to the seconds in
  `tools/gate/hang-seconds` (`GATE_WAIT`, `demos/lib/gate.sh`), never on a clock of its
  own; a test `tests::clocks` fails when a test waits on a deadline in literal seconds.
- Words a person sees stay as they are wherever a script under `demos/` quotes them; where a
  change alters them, change the script in the same commit with the smallest change and
  list it. A script must still check what it checked before.
- The changelog: bullets under the heading
  `## v0.31.2: sketch habits and small true-ups from the fourth by-hand session (2026-12-02)`
  at the top of `CHANGELOG.md`, written for a person who uses the app. Leave `docs/` and
  `AGENTS.md` to the architect.
- Honest reporting: a failure is reported as a failure, a skipped check as skipped.

## Before you hand back

On a release build of your branch: every `demos/*.sh` once (31 of them);
`cargo test --release --offline --no-fail-fast`; `tools/gate/volumes.sh`; and the facade's
tests if you touched it.

Timebox: about two and a half hours. Order: 2, 3, 1, 4. When time runs short, stop at a
clean commit and say exactly which are done, and for finding 3 the cause even if the repair
is not.

## What to hand back

Your last message, and a copy in `report.md` in your report folder, at most 350 words.
**Lead it with: "Can this be merged: Yes" or "No", and if No, exactly what stands in the
way.** Then, per ruling: what is true now and which test shows it, with the volumes; for
finding 3 the cause and the check that was tightened; any kernel or facade commit by its
hash; the lines of the table of volumes that differ and why; the files you share with
others; the demo scripts you changed; what you did not do.
