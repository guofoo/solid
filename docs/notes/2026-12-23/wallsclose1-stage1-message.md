# `wallsclose1`, stage 1: a Shell from triangles whose walls fit is refused with "The shell walls do not close". The cause measured, the class counted, the repairs tried. The message to the Codex engineer of `shellcover1`, 2026-12-23 (decisions N-701, N-709, N-714, N-724, N-101, N-543)

Your `shellcover1` is on `main` since 00:06 today (decision N-724; the batch ran green on the node in eight stages). This is the round that was queued behind it: the Shells your stage 4 left refused in `main`'s words. It is a measurement with trials. Nothing of it merges before I have ruled, except the test of item 4.

## What is known

Two families, each refused on the triangle route with "The shell walls do not close. Change the thickness or choose another opening.", each the same before and after `shellcover1`, each open by hand:

1. **The three-section Loft** of your stage 4 (26 triangles of stock). Your table there: at scale 1 with walls of 1.1 and 1.6 mm, and at scale 2 with 2.2 and 3.2, the difference returns 40, 38, 40 and 38 triangles that do not close, with the whole picked cap still there (450 of 450 mm², 1800 of 1800) and a widest gap of 0; at scale 1 a wall of 1.2 gives 822 closed triangles. The body by hand at scale 1 and 1.1 mm is 2952.234127 mm³ (your figure and mine: the stock 10906.666667 less a cavity of 7954.432540). The mouths are 27.766567 × 12.791594 mm and 26.751370 × 11.787773 mm by your figures: wide open.
2. **Two cylinders far out on a diagonal** (review DQ's second read, `cyl_diagPPP_1e6` and `cyl_diagNPN_1e6`: radius 14, height 24, a 2 mm chamfer on the top edge, a 2 mm wall, the bottom open, 1,000,000 mm out on two diagonals). The reviewer's figure by hand is 4683.212 mm³; I have not computed it.

## Asked

1. **The cause, measured.** For each family: what the mesh difference is given and what it returns. Is the result the stock and the cutter side by side, an intersection missed, a seam left open, or something the engine does to the result afterwards? If a plane of the cutter lies on a plane of the stock, or a vertex on an edge, say which and at which walls. Then where it happens:
   - the Loft: walls from 0.5 to 3 mm in steps of 0.05, at scales 0.5, 1 and 2, at the origin and 1 km and 100 km out: which walls fail, and what the failing ones have in common;
   - the cylinders: 1 m, 10 m, 100 m, 1 km and 10 km out, along the three axes and the eight diagonals, walls of 1, 2 and 3 mm.
   Every row: the route, the sentence, the count of triangles in and out, closed or not, the widest gap, and the figure by hand (computed in your probe).
2. **The class, as a table from lists.** "Refused though the walls fit": a Shell on the triangle route that is refused, or built "about" with a doubt that is not needed, where the body by hand exists and the picked face opens into it. Count it over your `shellcover1` corpora and over stocks beyond them (Lofts of two and three sections with other sections, a Sweep, a Revolve, a part with a Fillet, a part with a Draft), by family. Your stage 4 counted, of the 253 rows your corpora had as covered, two with a mouth open by hand (the two cylinders above, whose meshes came back unclosed with 45166 and 52265 triangles): say which of the others are refused rightly, so that the table has three columns that add up: right, refused rightly, refused though the walls fit. A wrong figure on the way is reported at once in your report, whatever its family.
3. **Trials.** Each a commit of its own on the branch, each tried alone. Whatever the cause suggests; the ones I can see from here:
   - **R**: where the difference's result does not close, the Shell is built by the direct route, where that route applies.
   - **C**: if a plane of the cutter lies on the picked face, the cutter passes through that face by a margin instead of ending on it.
   - **A**: if the gaps are real and small, what the engine's own closing of its triangles allows.
   Not a trial: a change to the platform (it is read-only; if the fault is the platform's mesh difference, the smallest input that shows it is written down for the owner, as triangles), and a retry with the wall or the place nudged (the body would not be the one asked for).
   For each trial, against `main`: the table of item 2; on every row that now builds, the hand figures for volume, area and centre inside what is written; law 2 not weakened (your 251 covered rows are still refused as covered, none built); the 55 distinct tracked parts with a Shell the same in route, raw and written volume, doubt and sentence; `tools/gate/volumes.sh`; the cost in CPU time on the rows that take the new path. A trial that builds a row wrong is reported as that, with the row.
4. **A test that merges whatever is ruled** (N-714 b, N-029), as a commit of its own before the trials: review DQ's stopped-build probe (`r2_item7_stopped_covered_shell` in `notes-walls/review-dq-shellcover1-second-read-evidence/r2_probe.rs`) as a test in `crates/model/tests/shell_documents/`, red with the `stop()` check of `crates/engine/src/shell/direct/mod.rs` taken out and green with it back: show both. And say whether any stock of item 1 gives the third place of your stage 4 repair (the exact route's closure check) a test: an exact Shell whose triangles do not close.
5. **What you recommend**, and what it costs.

## Where you work

Your worktree, on a new branch `wallsclose1` at today's `main`. Commit on it. No merge of anything else into it.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A probe is bounded: every loop has a bound and every probe a CPU limit (N-688 e). On the head you hand back and under each trial: the engine's whole crate (it holds `shell_far` and `shell_flat`); the model's `shell_documents`, `shell_walls`, `chamfer_runs` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`. The guards for the files you touch under `crates/engine/tests` and `crates/model/tests` (N-551): name them in the hand-back with the list of files you changed. The app, a window and the demos are not yours to run; the review runs the app's modules first (N-701 c).

Three hours. What the time does not reach is listed as not run.

## The report

In your folder, and your last message the same text. First the cause in three sentences. Then items 1 to 5 in order with their tables (the tables as files beside the report, named in it), each trial with its commit, every run with its start from `date`, exit, counts and seconds, what you did not run and why, `git log --oneline` of the branch over `main`, `git status --short`, and that nothing of yours is still running.
