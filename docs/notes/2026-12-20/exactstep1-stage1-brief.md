# `exactstep1`, stage 1: where an exact Shell's volume goes out of its step (a measurement)

Brief of 2026-12-20 from the architect to a fresh engineer (Codex, decision N-648; first
written for an Opus engineer, N-647, who was not started). You wrote none of this
code. This stage measures and proposes; it repairs nothing. Go through to the end whatever
you find: there is no result at which you stop early.

## The fault

On `main` an exact Shell can be written to 0.001 mm³ and be off by up to 0.508 mm³. The
engineer of `shellwalls1` found it in round 3 and did not repair it (decision N-642, that
report's finding 3; the report is `docs/notes/2026-12-20/shellwalls1-round3-report-opus.md`, lines
26 to 30 and 84 to 90):

- 63 of 421 exact rows of that engineer's sweep (`MeshEngine::new()`, the exact kernel) at scales 1e2
  and 1e3, for the L, the T, the hexagon and the chamfered block, mostly with both ends
  open, write the volume to 0.001 and miss the hand figure.
- Worst: L, both ends open, 0.05 mm wall, scale 1e3, 10 lengths out: written
  559999600.508, by hand 559999600.000.
- The same 63 rows read the same on `main`.

A figure written to a step it does not keep is a wrong number (decisions N-101, N-635 b:
a Shell is refused or right).

## Where you work

- Worktree `/Users/edwardtan/git/solid-new/.worktrees/new/runE`, branch `exactstep1`
  (`c4ca8912`: `main` at `cd916a44` with `shellwalls1` round 3, `1806f58e`, merged in,
  because the table is that round's). Work only there. Never edit the shared checkout
  `/Users/edwardtan/git/solid-new` in place, never another worktree. Commits stay local;
  nothing is pushed.
- Scratch folder for programs, logs and tables:
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/exactstep1/` (make it). Nothing
  goes in `/tmp`.
- That engineer's scratch folder, to read and copy from, not to write in:
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/shellwalls1-r3/`
  (`zz_r3_sweep.rs` is the sweep, `sweep-branch-new.exact-out.txt` and
  `sweep-main-new.exact-out.txt` the 63 rows, `py/` the analysis).
- The committed table: `crates/engine/tests/shell_flat/` (`places.rs`, `stocks.rs`,
  `hand.rs`: the hand figures are worked out edge by edge as trapezoids, so nothing
  cancels at any scale). It leaves out the exact route below scale 1e4 because of this
  fault.
- The stated error: `crates/engine/src/digits.rs`, `Mesh::volume_error` (line 271 on the
  branch): `EXACT_VOLUME_ERROR * integrated_area * size + EXACT_ROUNDING * summed +
  fitted.volume`. `summed` allows for what the kernel adds up along z about the middle of
  the body's box; `integrated_area` counts faces that are not flat or have curved trims.

## What to find out

1. **The 63 rows again**, on the branch: stock, openings, wall, scale, place; the raw
   volume in full digits; the stated error; the step written; the hand figure; the miss
   in mm³ and in stated errors. Then the same columns for every exact row of the sweep,
   so that the rows in step are beside the rows out of it.
2. **What the miss goes with.** One table each of the miss against the place (0, 1, 10,
   100 lengths out and what else separates), the scale, the wall, the stock and the
   openings, the others held. Say which of them it follows and by what law.
3. **Which of these it is.** They are candidates, not findings; a table that refutes one
   is worth as much as one that confirms it.
   - (a) *The body itself.* An inside wall stands at `x - t` with `x` about 1e6 mm and
     `t` 0.05: the nearest double is up to 1.1e-10 mm away, and over 1e10 mm² of wall
     that is about 1 mm³. Then the body as built is not the body by hand, and no
     integral can be better. Test: walls and coordinates that are exact in binary (a
     wall of 0.0625, places and sizes that are sums of powers of two) against their
     neighbours that are not; and the built body's own corners against the hand's.
   - (b) *The sum.* A thin rim's area is the difference of two outlines of about
     1e10 mm² each, taken at coordinates far from the origin; `summed` allows for z
     alone. Test: the same body at place 0 and far out, exact in binary in both, so
     that (a) is out of it; and the kernel's own area of the rim face against the hand's.
   - (c) *The hand figure.* Check it for the worst three rows by a second way (the
     outline's area by exact rational or integer arithmetic times the height).
   - (d) Anything else the tables show.
4. **Where the code is.** Name the function and lines where the lost digits are lost
   (the engine's bound, the facade, the kernel's mass properties). You may read
   everything under `vendor/`. You change nothing under `vendor/` in this stage.
5. **What a repair would be, and what it would move.** Propose the smallest repair that
   makes every exact row true: a bound that states what is lost, or a sum that does not
   lose it (the kernel is repaired in the kernel where the fault is the kernel's,
   decision N-109). Then measure, without committing a change of product code, what the
   proposal would move: how many of the sweep's exact rows change their written step;
   whether any of the 39 parts of `tools/gate/volumes.txt` would be written differently
   (`tools/gate/volumes.sh` prints them); which figures pinned in `demos/*.sh`, in the
   app's `mass_properties::` tests (`app/src/mass_properties.rs` and its folder) and in
   `crates/model/tests` would move. A search of the whole repository for a figure that
   moves is part of this (decision N-595). Read the app's tests for this; do not run them.

## Rules of the house

- Every cargo command has `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. A program you write
  to measure keeps to four threads. Builds are offline (`--offline`), release.
- A check that a body is exact asks with the last allowance: `MeshEngine::build_within`
  with 120 s of CPU (decision N-638).
- No run of the app's tests and no window in this stage. Do not start the app at all:
  the `solid` binary has no `--help`, and `solid`, `solid --help` or an unknown flag
  opens a real window on the owner's screen.
- A test takes its temporary folder from `TempPlace`, never `temp_dir()`, `/tmp` or
  `TMPDIR`. No sleep as a wait, no assertion on elapsed time; speed is CPU time or counts.
- A run of more than a minute is a background task you can stop. No loop that waits on
  an output file.
- This shell has about 550 aliases: `patch` fetches from npm (use `git apply`), `grep`
  is another program (use `/usr/bin/grep`), `cc` is `cargo clean`. Use full paths for
  `/bin/cp`, `/bin/mv`, `/bin/rm`, `/bin/mkdir`, `/bin/cat`, `/usr/bin/diff`; name no
  helper with a short bare word. In zsh write `"${var}:path"`, never `$var:path`.
- Never `git stash`, never `git add -A`; `git add <paths>`. Never rewrite history.
- No web request. No install, no new crate. `../mp/makepad`, `../mp/relax` and
  `../solid` are read-only.
- Add no file under `docs/`. Your report is your last message, and it is the only copy.
- You may commit measuring programs as tests on the branch only if they are fit to stay
  (they wait for nothing but their own work and hold a figure); otherwise they stay in
  the scratch folder.
- Times in the report come from `date`.

## The hand-back (your last message)

- The cause, in two or three sentences a person who knows SolidWorks can read, then the
  evidence: the tables of 1, 2 and 3 (short forms in the message, whole files by path).
- The function and lines of 4.
- The proposal of 5 with what it moves, in counts and with the figures named.
- Every run: the command, when it started, its exit, passed / failed / ignored, seconds.
- What you did not run or could not decide.
- `git status --short` of the worktree, the branch's head, and that nothing of yours is
  still running.
