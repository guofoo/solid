# Review CQ: shallowarc1 on its trial with today's main (brief for a fresh reviewer of another kind than its engineer), 2026-12-19 (decision N-567)

You wrote none of this code and start without its author's context.
Read the common rules (`.worktrees/keep/common-rules.md`), rows N-523,
N-511, N-493, N-538, N-551, N-522 and N-567 of `docs/DECISIONS.md`,
the engineer's two reports (`docs/notes/2026-12-19/shallowarc1-stage1-report-agy.md`,
`shallowarc1-stage2-report-agy.md`) and their evidence folders.

## What is read

`trial/shallowarc1-main` = `4e4d8471` (parents: `main` `3965e2f1` and
the branch `shallowarc1` `40348f97`). Against that `main` it changes
three files: `vendor/csg_brep_model/src/ops/shell_check.rs` (commit
`5264d3bd`), `crates/engine/tests/shallow_arc_shell.rs` (`0d048d2e`),
`CHANGELOG.md` (`40348f97`, and my resolution of its one conflict).

**The fault.** An outline 40 × 20 with one edge bowed out by 0.001 mm,
extruded 10 and shelled 2: the exact kernel built the Shell right and
its own check refused it, because the check refits each face's
carrier and compares centres and radii, and on a radius of 200,000 mm
the refit drifts or fails; the person got the triangle route's body,
flattened (3392.000 for 3392.056427). **The repair (law V of N-523):**
the comparison of carriers may accept a face and never refuses one;
where it does not accept, points sampled on the Shell's face are
measured against the parent's surface along the normal, to the same
`DIST` (1e-6 mm) and `ANGLE` (1e-10 rad), and that decides.

**My own read (N-085; yours is independent of it).** The structure
holds to the law. What I could not settle by reading is below, and is
what I most want measured.

## What to do

1. **Replay.** The three cells of N-523 and the engineer's 60, by
   hand figures you compute yourself. Then take the repair out
   (`shell_check.rs` as on `main`) and see both engine tests and both
   unit tests of the facade fail; put it back.
2. **Can a wrong offset pass between the samples?** The measure takes
   a 5 × 5 grid over the face's parameter box (only points on the
   trimmed face), one interior point and five stations an edge, and
   needs five. One step to the side of the engineer's own wrong
   offsets (wall off, tilted, right at the ends and wrong in the
   middle, wrong cylinders and cones): a face whose trim is a thin
   diagonal strip or has a hole, so that few grid points lie on it; a
   cavity face that is right along all its edges and at its interior
   point and bulges between; a bowed edge that is a spline, not an
   arc; a parent the carrier can read with a Shell face it cannot.
   Each built as a synthetic cavity (the unit test shows how) and
   handed to `verify`: every wrong one must be refused. One that
   passes is the finding.
3. **A parent whose carrier cannot be read** used to refuse the whole
   Shell at once and now goes on. Find stocks where that happens
   (the six outer faces at a chord of 40 and a bow of 1e-5 are the
   engineer's) and look for one where the Shell is now accepted and
   wrong: volume and inner wall against hand.
4. **How near the tolerance.** The report's table of the 66 accepted
   faces and the file beside it (`stage2_accepted_faces.tsv`) disagree
   in 51 distances and 48 angles; the report's largest angle is
   9.975e-11 rad against a tolerance of 1e-10, the file's 3.757e-11.
   Print the maxima from the committed functions themselves (a private
   copy with a print) for the 66 faces and say which is true, and how
   many faces lie above half the tolerance. Then: does a face the
   check accepts at one chord tolerance or one thread count fall on
   the other side at another? A test that passes by a hair is a
   finding for the record even if it is green.
5. **What it costs.** CPU seconds (user and system of the process, no
   clock) of the exact Shell before and after on the tracked parts
   that have one (the engineer lists 109), and on one Shell that is
   refused and has many faces, where every face now goes through the
   samples against every parent.
6. **What it must not change.** Every Shell among the tracked parts:
   route, volume, area and shown text the same on `main` and on the
   trial (the engineer's two tables are byte for byte the same: make
   your own for at least thirty of them and the one that is from
   triangles).
7. **The changelog's entry** against the build: its figures, and
   whether a person who does not know the code can read it.
8. **Runs,** one at a time, release, offline, four threads: the
   facade's whole crate, the engine's whole crate, the model's whole
   crate (N-522), the seven guards (N-551), `tools/gate/volumes.sh`.

## Rules

The repository and `.worktrees/` are read-only except your own
worktree; private copies go under your folder. No window is needed
for this read; if you run with the sandbox on, the demos and anything
with a window are listed as not run (a node runs every demo on this
trial). `git apply` or `/usr/bin/patch`, never the bare `patch`.
Nothing is committed, pushed or published.

## Hand back

Your report as `report.md` in your folder and as your last message:
start and end from `date`; **clean or not clean first** (clean: no
loss of work, no wrong part or number); each finding with the recipe,
the built figure and the hand figure; the take-outs; the table of
runs with exit, passed, failed, ignored; every probe you did not run.
