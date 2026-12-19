# shellexact1, round 2 after review CA: the message to its agy engineer, 2026-12-18 (decision N-471)

Your stage 2 (`7f9ee8b8`) was read by a reviewer of another kind (review
CA). Its report is in your report folder:
`/private/tmp/claude-501/s/283008210176/scratchpad/agy/shellexact1/review-ca/report.md`,
with the files it names beside it (`bare-taper.step`, `bare-straight.step`,
`hole.solid`, `bare.solid`, `importhole.rs`, `stepcheck.rs`, `rawbare.rs`,
`hand.py`, `basehole.log`, `branchhole.log`). Read the report whole first.
**Read nothing outside your worktree and your report folder with your file
tool: such a read is refused and ends your run.**

What it found for you: the seven Shells and the Cut agree with its own
arithmetic; plane promotion lost no work and wrote no wrong number; the
Fillet on a Loft's corner, which `main` wrote as 87185.785, is 87185.772 by
hand and on your branch. Its findings 1 and 2 are `main`'s Loft and are
not yours: they go to the Loft's engineer. Finding 3 is the Chamfer
branch's. **Finding 4 is yours, and it is this round.**

## Finding 4

An imported body whose flat faces are spline surfaces (the reviewer's
`bare-taper.step` and `bare-straight.step`), with a Hole drilled into its
+X side (at (23, 40, 0), diameter 4, depth 5): by hand 87190.501480 mm3
(87253.333333 less 20 pi) and 13498.878183 mm2. `main` writes 87190.501 and
13498.878. Your branch writes **87190** and **13500**: true, and five
digits coarser than `main`. The cause the reviewer gives: at the Hole's
closed rim `query::trim_gap` reports a gap of 0.089183 mm where the dense
distance is at most 4.53e-10 mm. In `dist_to_c3` the nearest of the 65
samples of a closed curve can be sample 0 or sample 64, which are the same
point, and the search then looks on one side only
(`best_i.saturating_sub(1)` .. `(best_i + 1).min(N)`), so a point just
before the end is measured against the start's side.

That is the safe side, and it is still a figure `main` wrote whole that
this branch no longer does. It is repaired here.

## What to do, in this order

1. **Measure first** (a table, `round2_gaps.tsv`, in your report folder,
   before any source changes). For every edge and face pair that
   `trim_gap` is asked about on: the two STEP bodies bare and with the
   Hole; the same with a Fillet of one long edge (arcs on a flat spline
   face) and with a Cut across a wall; your seven Shells with promotion
   off; a closed edge that is not a circle (an ellipse or a spline rim: a
   Hole drilled at a slant, or a Cut with a rounded outline). Columns: the
   body, the edge, the face, whether the edge is closed, `trim_gap` today,
   a dense figure of your own (at least 1,025 points in each span of the
   trim, each against the true nearest point of the edge's curve, both
   ends of a closed curve searched), the volume and the area the window
   writes on your branch, and the hand figures.
   Say also, from the table, whether the trim is rightly sampled over its
   natural interval or over the interval the edge uses of it (if an edge
   uses part of a longer trim curve, samples beyond the edge's ends would
   be measured against a clamped end): I have not measured that, so it is
   a question, not a finding.
2. **Go on only if** the table shows the reviewer's cause and nothing
   else: every pair whose `trim_gap` is more than 1e-9 mm above its dense
   figure is a closed edge (or, if you find the interval is wrong, an edge
   that uses part of its trim). If something else is over, **stop with the
   table**: the choice is the architect's.
3. **The repair, in `vendor/csg_brep_model/src/query.rs::trim_gap` alone.**
   Nothing under `vendor/csg_brep` changes; nothing in the engine's
   `digits.rs` changes (another branch is changing it). After it, on every
   row of the table: `trim_gap` is not below the dense figure by more than
   1e-12 mm and not above it by more than 1e-9 mm; the body with the Hole
   writes 87190.501 and 13498.878; the four tables of
   `crates/engine/tests/shellexact1.rs` pass unchanged. If any of the
   three does not hold, stop with the table.
4. **Tests that fail with the repair out** (shown by a run): the STEP body
   with the Hole, as a Part 21 text inside the test, asserting the two
   written figures against the hand figures; and a facade test of
   `trim_gap` on a closed rim against the dense figure.
5. **Runs** (`export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release,
   offline, one heavy run at a time): the facade's tests you touched, by
   package and by file (`-p makepad-csg-brep-model --test <file>`, and
   `--lib <name>`; the crate's whole run holds a 900 s idle test and is not
   asked again); `cargo test --release --offline -p solid-engine --no-fail-fast`;
   `tools/gate/volumes.sh`; and, because a file under
   `crates/engine/tests` changes, the app's guards
   `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`.
   The app's whole crate, the kernel's tests and the demos on the merged
   tree are the architect's, on another machine: do not run them.
6. **The changelog**: one sentence in your entry if the entry says
   anything this round makes untrue; otherwise leave it.

Not asked: the switch per engine instead of per process (noted for later);
anything about findings 1, 2 and 3.

## As before

Keep `progress.md` and the tables in your report folder; commit as you go
on `shellexact1`; write nowhere else outside the worktree; do not end a
turn while a command of yours runs. The app's binary has no `--help`: a
bare `solid`, `solid --help` or an unknown flag opens a real window on the
owner's screen; hidden private windows only, each ended with the remote
client's `quit`. Never a bare `patch`; never `kill` or `pkill`.

## Hand back

`report3.md` in your report folder and your last message the same text:
the table before and after; the cause as you found it; the commits; the
take-out with its panic lines; the runs (exit, passed, failed, ignored,
seconds); what you did not run; `git status --short` (empty). Times from
`date`.
