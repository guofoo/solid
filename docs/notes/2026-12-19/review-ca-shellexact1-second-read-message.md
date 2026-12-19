# Review CA of shellexact1, second read after round 2 (`6d65471f`): the message, 2026-12-19 (decision N-483)

Your first read is in `report.md` in your folder; the architect's ruling
on it is decision N-471 (`docs/DECISIONS.md` in the shared checkout
`/Users/edwardtan/git/solid-new/`). The engineer's round 2 is on the
branch: four commits on `7f9ee8b8`, head `6d65471f`. Its report:
`/Users/edwardtan/git/solid-new/docs/notes/2026-12-19/shellexact1-round2-report-agy.md`,
tables in `shellexact1-round2-evidence/` beside it. Same worktree for the
read (`/Users/edwardtan/git/solid-new/.worktrees/new/agyD`; change no
source there, commit nothing, `git status --short` empty at the end),
same folder, same rules as in your brief.

## What was ruled on your four findings

- **Finding 4 (the branch's own)** was repaired on the branch, in
  `vendor/csg_brep_model/src/query.rs::trim_gap` alone (`7230daf1`): when
  the nearest sample of the edge's curve is its first or its last, both
  ends are searched, and the distances to the two end points are taken
  in. The engineer measured 440 pairs of an edge and a face on 20 bodies
  before and after: two pairs were over (both closed rims of a Hole),
  none after; the Hole body writes `main`'s digits again (87190.501 and
  13498.878).
- **Findings 1 and 2 are `main`'s** and are queued as pieces of their own
  (a tilt between section planes dropped by the exact Loft; a figure of
  a rectangle turned by 0.00001 degree). **Finding 3** is another
  branch's. They are known: do not count them against this branch; say
  only if this branch makes one of them worse.

## The question of this read, put exactly

Does the branch at `6d65471f` lose work, or write a wrong part or number
that `main` does not? And is finding 4 closed?

## What to do

1. **Replay finding 4** on the head: your imported body with flat spline
   faces and a Hole, on `main` and on the head; the two figures by hand
   and as written.
2. **Put the repair back out** (`7230daf1` reversed in a private copy):
   the engineer's two tests fail on content.
3. **One step to the side.**
   - (a) A Hole whose rim's seam lies elsewhere: turn the Hole about its
     axis, put it on another face, cut it obliquely (an ellipse), make the
     rim two half circles. The gap reported against a dense distance of
     your own.
   - (b) An edge that is nearly closed (its ends 1e-9, 1e-6 and 1e-3 mm
     apart) and one that comes back near itself in the middle (the
     nearest sample is on the wrong branch): is the reported gap ever
     **below** the true distance (a gap hidden: a wrong exact figure), or
     only above it (a figure written "about" that could be exact)?
   - (c) A trim on a surface that is periodic in u or v, crossing the
     surface's own seam.
   - (d) What the two extra searches cost: evaluations of the curve
     counted on the heaviest recorded body before and after (counts or
     CPU, not the clock).
   - (e) The four stage 2 tables and the 39 recorded volumes are as they
     were.
4. **Runs** (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; offline;
   release): `cargo test --release --offline -p makepad-csg-brep-model --lib query::`;
   `cargo test --release --offline -p makepad-csg-brep-model --test kernel_seam_trims --test face_width`;
   `cargo test --release --offline -p solid-engine --no-fail-fast`;
   `cargo test --release --offline -p solid-model -- every_tracked_part_round_trips every_part_builds_to_the_recorded_table_of_volumes`;
   `tools/gate/volumes.sh`. The facade's whole crate (it holds a test
   that waits idle for 900 s by design), the kernel's tests, the app's
   crate and the demos on the merged tree are the architect's.

## Hand back

`report2.md` in your folder and your last message the same text. The
first line: "Clean" or "Not clean" and why, in one sentence, on the
question above. Then the findings (each with its document, steps, the
figure by hand and the figure that came, and whether `main` has it); what
held; the take-out's panic lines; probes (a) to (e) one by one; the runs
(exit, passed, failed, ignored, seconds); windows started and each ended
with `quit`; every probe you did not run; `git status --short` (empty).
Times from `date`.
