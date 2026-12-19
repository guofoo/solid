# Review CA of shellexact1 stage 2 (`7f9ee8b8`): the brief, 2026-12-18 (decision N-469)

You are a reviewer on a Rust CAD application (`solid`, on Makepad). You
wrote none of this code and start without its author's context. The author
was an engineer of another kind. Read the common rules first:
`/Users/edwardtan/git/solid-new/.worktrees/keep/common-rules.md`.

## Where

- The branch: `shellexact1` at `7f9ee8b8`, six commits on `fe2d784f`:
  `8be67f3f` (the kernel: `vendor/csg_brep/src/offset/offset_executive/p2.rs`),
  `793bde96` and `923d1974` (the facade: `vendor/csg_brep_model/src/ops.rs`,
  `query.rs`, `engine.rs`, `ops/shell_round.rs`), `b509c165` (the engine:
  `crates/engine/src/digits.rs`, `exact.rs`, `lib.rs`), `d4ac7a51` (tests:
  `crates/engine/tests/shellexact1.rs`, `crates/engine/src/tests.rs`,
  `app/src/tests/sources.rs`), `7f9ee8b8` (`CHANGELOG.md`).
- The worktree for the read:
  `/Users/edwardtan/git/solid-new/.worktrees/new/agyD` (the author is idle;
  it has a release build). You change no source there: a probe is a file
  in your folder or a test put in and taken out again; `git status --short`
  is empty when you finish; you commit nothing.
- Your folder:
  `/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-shellexact1/`.
  A private copy of the branch or of `main` for a take-out goes there (say
  its commit).
- The main checkout `/Users/edwardtan/git/solid-new` is read only for you.
  There: `docs/DECISIONS.md` (N-446, N-469), the author's hand-back
  `docs/notes/2026-12-18/shellexact1-stage2-report-agy.md` and its tables
  and logs in `shellexact1-stage2-evidence/`.

## What the branch does

A Loft between two rectangles of different size has four flat side walls
that the kernel holds as bilinear spline surfaces, not as planes. A Shell
of such a Loft wrote a volume in the window that was low by about 1e-3 mm3
while claiming a step of 0.001: seven cases, 4.1e-4 to 3.6e-3 low.
(1) The facade's `ops::loft` now puts every flat face of a new Loft onto a
plane (the kernel's own `put_planar_face_on_its_plane`, on a copy of the
body, all faces or none). (2) Where a flat face is still not a plane, the
engine counts it as a face the integral cannot take exactly and takes the
measured gap between its trim curves and its edges into the doubt, so the
window writes fewer digits. A switch for tests only,
`set_promote_loft_planes`, turns (1) off so that (2) can be seen; a source
guard keeps it to one test file.

## The test of this read

The owner's: **a review is clean when it confirms no loss of work and no
wrong part or number.** Your first line is "Clean" or "Not clean — " and
why. Whatever else you find is listed with its reach and the side it is on
(fewer digits than could be shown is the safe side; a digit shown that is
not true is not).

## What to do

1. **The seven Shells, by your own arithmetic.** For each tapered Loft
   Shell of the author's Table 1 (and the Cut across a tapered wall, Table
   3): the closed-form volume, area and centre by your own hand, the
   figure the window writes on `main` (a private build; say its commit),
   and on the branch. One of them in a hidden private window on both
   builds: what Properties shows.
2. **Put each part back out** (yours, not the author's script): (1) out
   with (2) in; (2) out with (1) off; and one of your own choosing. The
   tests fail on content.
3. **The architect's probes from reading the kernel and facade commits:**
   - (a) `ops::loft` works on `copy_body(k, &brep, 1)` and returns the
     copy. Does everything that stood on a Loft still stand: the names of
     a Loft's faces and sides, picks saved on them (a Fillet, a Chamfer, a
     Hole, a sketch on a side wall, a Shell's opened face) in files saved
     by `main` and opened on the branch, Boolean with another body, a
     Pattern or Mirror of a Loft. Volumes by hand before and after.
   - (b) `double-fillet-corner` moved by -1.29e-2 mm3 and
     `double-chamfer-corner` by -4.4e-3 with promotion on. The author
     checks the Chamfer against its own triangle mesh, and gives no hand
     figure for the Fillet. Which value is right, by your arithmetic?
   - (c) The planarity test is at 1e-12. A Loft whose side is flat only to
     1e-9 or 1e-6 (a section moved or turned by a hair): is it left alone,
     and does (2) then hold its digits? A side that is not flat at all (a
     twisted Loft, if the exact route builds one) is never promoted: show
     one.
   - (d) `query::trim_gap` samples five points in each knot span and
     returns the largest gap seen: an estimate from below, used as a
     bound. Find how far below it can be on the seven bodies and on one
     of your own (sample it densely yourself), and whether any written
     digit rests on the difference.
   - (e) In `engine.rs` the facade calls `face_area` on each such face and
     throws the result away before `trim_gap`. What is it for? With that
     line out, are the gaps unmeasured (then `ASSUMED_FIT` is used: is the
     doubt wider or narrower)?
   - (f) (2) is not about Lofts alone: any flat face that is not a plane
     now costs digits. Which bodies have one (an imported STEP body with
     flat spline faces, a Sweep's ends or sides, a Shell's walls after
     `shell_round`)? For one of each you can build: the digits before and
     after, and that each figure written is true to its last digit by
     your hand.
   - (g) The switch is one `AtomicBool` for the whole process. Can
     anything but the one test file flip it; do the four tests of
     `crates/engine/tests/shellexact1.rs` hold their lock on every path
     (a panic inside); is the guard in `app/src/tests/sources.rs` able to
     see a call written another way (an alias, a `use`, a function
     pointer)?
4. **Files.** Every tracked part still opens and builds as recorded:
   `cargo test --release --offline -p solid-model -- every_tracked_part_round_trips every_part_builds_to_the_recorded_table_of_volumes`.
   One part saved by `main` with a Shell of a tapered Loft, opened on the
   branch in a hidden window: what the window shows, and that the bytes
   are unchanged until Save.
5. **Runs** (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; offline;
   release; no deadline on any run): `cargo test --release --offline -p solid-engine --no-fail-fast`;
   the facade's Loft and Shell tests by package (`-p makepad-csg-brep-model`,
   never `--manifest-path`; the crate holds a test that waits idle for
   900 s by design, so name the test files you need); the guards
   `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources::`.
   The kernel's whole tests, the model's and the app's whole crates, the
   volumes and the demos on the head merged with `main` are the
   architect's, on another machine.

## Rules of the road

- Hidden private windows only: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file
  path, private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`; each ended with the
  remote client's `quit`, never `kill` or `pkill`. **The `solid` binary has
  no `--help`: `solid --help`, a bare `solid` or an unknown flag opens a
  real window on the owner's screen.** Never press Open, Import STEP, Save
  As or an Export, and never Save a document that has no path.
- No short bare words as commands (the shell has about 550 aliases): `git
  apply` or `/usr/bin/patch` (never a bare `patch`), `/bin/cp`, `/bin/mv`,
  `/bin/rm`, `/bin/mkdir`; `command cargo`.
- A run of more than a minute is one you can stop. No wait on the clock.
- Nothing under `vendor/` is changed by you. Local only: nothing is pushed.

## Hand back

Write `report.md` in your folder, and make your last message the same
text. The first line; the findings, each with its document, its steps, the
figure by hand and the figure that came; what held; the take-outs with
their panic lines; the probes (a) to (g) one by one; the runs (exit,
passed, failed, ignored, seconds); the windows started and that each ended
with `quit`; **every probe you did not run**; `git status --short`
(empty). Times from `date`.
