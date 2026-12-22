# `exactdoubt1`, stage 2: an exact figure's doubt from the kernel's own sums, built and measured

Brief of 2026-12-20 from the architect to a fresh engineer (Codex, decision N-648). You
wrote none of this code. It replaces `exactstep1-stage1-brief.md` (decision N-647), which
was withdrawn before any start: the fault it named is `exactdoubt1`, measured on
2026-12-19, and its cause and its law are already ruled (decision N-649). Go through to
the end whatever you find: there is no result at which you stop early (decision N-543).

## The fault, as known

An exact body's volume can be written to 0.001 mm³ and be off by many of those steps.

- 2026-12-19 (decisions N-541, N-543, N-548): 790 of 3,727 exact builds are outside
  their own stated error and 244 have a written digit wrong, 232 Shells and 12 plain
  frames (a square frame of 30 m with a 0.05 mm wall reads 179999699.983 for 179999700).
  It begins at 20 m: a 20000 mm cube with a 0.1 mm wall, open on three sides, reads
  119999600.003 for 119999600. Area and centre are right.
- 2026-12-20 (decision N-642, `docs/notes/2026-12-20/shellwalls1-round3-report-opus.md`,
  lines 26 to 30): away from the origin it comes at smaller sizes. 63 of 421 exact rows
  at scales 1e2 and 1e3 miss by up to 0.508 mm³; the worst is an L with both ends open,
  a 0.05 mm wall, scale 1e3, ten lengths out: 559999600.508 for 559999600.000.
- **The cause, measured and accepted (N-543):** the kernel's integrator adds each trim
  span's signed share with `+=` (`vendor/csg_brep/src/mass/integrator/properties.rs`, the
  loop `for (total, part) in y.iter_mut().zip(span_y.iter()) { *total += *part; }`, near
  line 478). For a thin rim the shares are the size of the face's bounding rectangle, a
  million times its area, and their rounding is what is lost. The engine's estimate
  (`crates/engine/src/digits.rs`, `Mesh::volume_error`, line 271, and `summed()`)
  reconstructs the size of those sums from each face's area and so misses it.

Read first: decision N-543 in `docs/DECISIONS.md`;
`docs/notes/2026-12-19/shellwalls1-stage1-stop2-report-codex.md`; the tables
`stage1_exact.tsv`, `stage1_controls.tsv`, `stage1_faces.tsv` and the programs
`measure.py`, `hand.py` in `docs/notes/2026-12-19/shellwalls1-stage1-evidence/`.

## The law to build and confirm (N-543, ruled)

The doubt of an exact figure includes the rounding of the sums that made it, measured
where they are made. The kernel reports, with each integral, the sum of the absolute
values of what it added. The facade passes it on. The engine prices rounding from it,
and `summed()` goes. No body and no volume changes: only a figure reported beside them.

## Where you work

- Worktree `/Users/edwardtan/git/solid-new/.worktrees/new/runE`, branch `exactdoubt1`
  (`c4ca8912`: `main` at `cd916a44` with `shellwalls1` round 3, `1806f58e`, merged in,
  because the table of flat Shells at every scale and place is that round's:
  `crates/engine/tests/shell_flat/`). Work only there. Never edit the shared checkout
  `/Users/edwardtan/git/solid-new` in place, never another worktree. Commits stay local.
- Readable, not writable: the sweep of today and its rows in
  `/private/tmp/claude-501/s/283008210176/scratchpad/opus/shellwalls1-r3/`
  (`zz_r3_sweep.rs`, `sweep-branch-new.exact-out.txt`, `py/`); the scratch of the
  2026-12-19 measurement in
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/shellwalls1/`.

## What to do

1. **The change, in commits of their own** (a change under `vendor/` is read by the
   architect, decision N-085, so the kernel's and the facade's commits hold nothing else):
   - *Kernel:* beside each integral the sum of the absolute values of what was added.
     Say at which levels a signed sum is made (the quadrature inside a span, the spans
     of a boundary, the boundaries of a face, the faces of a body) and at which of them
     you take the absolute sum, and why the levels left out lose nothing that matters.
     Say the same for the area and the first moments if they are summed the same way.
     The integrals themselves do not change by a bit.
   - *Facade:* passes it on.
   - *Engine:* `volume_error` prices rounding as a factor times 2^-52 times the reported
     sum, in place of `EXACT_ROUNDING * summed()`; `summed()` goes if nothing else uses it.
   - A test for each, where the logic is: the kernel's on a thin rim whose reported sum
     is a million times its area; the engine's on rows of the tables below. Each fails
     with its repair taken out; show that.
2. **The table that confirms or refutes the law,** at factors 1, 2 and 4, over three sets:
   the class of 2026-12-19 (its 3,727 exact rows, the 54 exact bodies that are not
   Shells and the 12 frames among them); today's 421 exact rows at every place; and the
   rows of `crates/engine/tests/shell_flat/` on the exact route below scale 1e4, which
   that table leaves out because of this fault. For each factor: the misses covered and
   not covered; the rows right today that lose a written digit, and how many digits; the
   rows that gain one. If a factor of 4 does not cover every miss, say which rows are
   left and what the sum at a level you left out would add. Then put the rows the fault
   kept out of `shell_flat` back into it, if the law holds them.
3. **What it moves.** The 39 parts of `tools/gate/volumes.txt`: run
   `tools/gate/volumes.sh` and say whether the table compares anything this changes.
   Search the whole repository (decision N-595) for a written figure that moves: the
   demos (`demos/*.sh`), the app's `mass_properties::` tests (`app/src/mass_properties.rs`
   and its folder), `crates/model/tests`, the README, the changelog. Name each one with
   its old and new reading. Change a pinned figure only where the new reading is the
   coarser true one, and list every such change.
4. **For information, not committed** (a patch file in your folder): the same kernel
   loop with a compensated sum (Neumaier's), or with the shares taken about the face's
   own middle. How many misses come into their step without any wider doubt, and does
   any of the 39 volumes change a bit? This is for a later ruling; decision N-543 chose
   the reported sum because it changes no volume.

## Runs

- Yours: the kernel's tests of the files you touched and the kernel's whole crate once
  (`cargo test --release --offline --manifest-path vendor/csg_brep/Cargo.toml`); the
  facade's tests of what you touched; the engine's whole crate; `tools/gate/volumes.sh`;
  the tests of `crates/model/tests` that hold a figure you moved.
- Not yours: the app's tests (read them for pinned figures; do not run them), the
  model's whole crate, the facade's whole crate, the demos, any window. The architect
  runs those whole on another machine at your hand-back (decision N-648).
- A check that a body is exact asks with the last allowance: `MeshEngine::build_within`
  with 120 s of CPU (decision N-638).

## Rules of the house

- Every cargo command has `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. A program you write
  to measure keeps to four threads. Builds are offline (`--offline`), release.
- Do not start the app at all: the `solid` binary has no `--help`, and `solid`,
  `solid --help` or an unknown flag opens a real window on the owner's screen.
- A test takes its temporary folder from `TempPlace`, never `temp_dir()`, `/tmp` or
  `TMPDIR`. No sleep as a wait, no assertion on elapsed time; speed is CPU time or counts.
- This shell has about 550 aliases: `patch` fetches from npm (use `git apply`), `grep`
  is another program (use `/usr/bin/grep`), `cc` is `cargo clean`. Use full paths for
  `/bin/cp`, `/bin/mv`, `/bin/rm`, `/bin/mkdir`, `/bin/cat`, `/usr/bin/diff`; name no
  helper with a short bare word. In zsh write `"${var}:path"`, never `$var:path`.
- Never `git stash`, never `git add -A`; `git add <paths>`. Never rewrite history.
- No web request. No install, no new crate. `../mp/makepad`, `../mp/relax` and
  `../solid` are read-only.
- Add no file under `docs/`. Times in the report come from `date`.

## The hand-back

- What the kernel now reports and at which levels, in a few sentences, with the commits.
- The table of 2 in short form (whole files by path), and a plain answer: does the law
  hold, and at which factor.
- What moves (3), every figure named with its old and new reading.
- The information of 4.
- Every run: the command, when it started, its exit, passed / failed / ignored, seconds.
- Each test's failure with its repair taken out.
- What you did not run or could not decide.
- `git status --short` of the worktree, the branch's head, and that nothing of yours is
  still running.
