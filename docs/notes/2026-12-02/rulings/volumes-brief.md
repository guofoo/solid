# A table of volumes for every part we have (decision N-085)

You are an engineer on "Solid", a SolidWorks-class 3D CAD application in Rust on the Makepad
framework, with an exact B-rep kernel vendored under `vendor/`. Read
/Users/edwardtan/git/solid-new/AGENTS.md first, and decisions N-078 and N-085 in
docs/DECISIONS.md.

## Why

Two engineers are, for the first time, allowed to change the geometry kernel: one to repair
bodies that go approximate, one to make the volume integral faster. The kernel builds every
exact body and works out the volumes that decide whether a body is accepted as exact. The
owner has ruled that the architect reviews every such change itself, and compares the
volumes of every part we have before and after. You build what that comparison is made
with. It must exist on `main` before either of their branches is merged, so this is a
small task with a short clock: about forty-five minutes.

## What must be true

1. **One file, `tools/gate/volumes.txt`**, one line per body, sorted, for every `.solid`
   file under `samples/`, under every `tests/fixtures` folder of the workspace, and under a
   new folder `tools/gate/parts/` into which you copy the designers' parts from
   `docs/notes/2026-12-02/by-hand-4/*.solid` (sixteen files; they are documents saved by
   the app, and several of them are known to be approximate today: that is what they are
   for). Each line: the file; the body's name; `exact`, or `approximate` with the reason
   the build gives; the volume in mm3 to six decimals; the surface area in mm2 to four;
   the number of faces and of edges of the exact body; and, for an approximate body, its
   "about" volume. A file that does not open, or a feature that fails, is a line that says
   so with the words the build gives.
2. **One test that rebuilds every one of them with the exact engine, as the app would, and
   compares the result with that file**, line for line. Where they differ it fails and
   prints the lines that differ, old and new side by side, with the relative difference of
   each number, so that a reader sees at once whether a volume moved in the twelfth digit
   or the third. Put it where it can reach the document and the engine (the tests under
   `crates/model/tests/` build exact bodies from documents today: look at `patterns.rs`
   and `named_files.rs`).
3. **One switch to write the file anew** from the current build (an environment variable,
   say `SOLID_VOLUMES_WRITE=1`), for the architect to use after a difference has been
   explained and accepted. Without the switch the test never writes.
4. **The table is the same on a busy machine as on a quiet one**, and the same on every
   run. A body that is approximate today because its exact build runs out of its allowance
   (the knob with twelve flutes is one) must not flip between runs: find out how the
   allowance works under test (`vendor/csg_brep_model/src/work_time.rs`, decision N-078)
   and either give this test's builds an allowance in CPU time that is the same every time
   and say what it is, or record such a body as `approximate (ran out of time)` without
   numbers and leave it out of the comparison, listed at the end. Say which you did and
   why. Run the test five times, two of them beside another full run of the model's tests,
   and show that the table did not change.
5. **A script, `tools/gate/volumes.sh`**, that runs the test on a release build and prints
   either "volumes: N bodies, all as recorded" or the differences. It waits for facts, not
   for a clock.
6. You change **no product code**: nothing under `crates/*/src`, `app/src` or `vendor/`.
   If the table cannot be made without a change there (a number the engine does not give
   out, such as a face count), stop and tell me what is missing instead of adding it.

Then write the table from today's `main` as it is, and say in the hand-back how many bodies
are exact and how many approximate, and for which reasons.

## Where you work

- Your worktree: /Users/edwardtan/git/solid-new/.worktrees/fixhist , on branch `volumes`, cut
  from `main`. Work only there. The main checkout and every other folder under
  /Users/edwardtan/git/solid-new/.worktrees/ belong to others: never write there.
  ../mp/makepad, ../mp/relax and ../solid are read-only.
- Your scratch folder, the only other place you write:
  /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/volumes

## Rules that are not negotiable

- Builds are offline: `CARGO_BUILD_JOBS=6 cargo build --release --offline ...`,
  `cargo test --release --offline ...`. No network, no installs, no new crates.
- Commit on `volumes` only, with plain `git commit` (no identity overrides). Never touch
  `main`, never push, never rewrite history.
- You need not start the app. If you do: window hidden, `SOLID_DATA_DIR` and
  `SOLID_LOCK_DIR` set to folders of your own, stopped with `./target/release/solid-remote N quit`,
  confirmed with pgrep; never kill or pkill; never press Open, Import STEP, Save As or an
  Export button; never Save a document with no path.
- Leave `docs/`, `AGENTS.md` and `CHANGELOG.md` to the architect.
- Before you hand back: `cargo test --release --offline --no-fail-fast` for the crate your
  test is in, and `tools/gate/volumes.sh` twice. Report honestly: a failure is a failure, a
  skipped check is skipped.

## What to hand back

Your final message, at most 200 words, leading with "Can this be merged: Yes" or "No" (and
if No, exactly what stands in the way). Then: where the test is and how it is run; how many
files and bodies; how many exact, how many approximate and why; what you did about bodies
that run out of time, and the five runs; how long the test takes in CPU time; what the
engine does not give out that the table lacks.
