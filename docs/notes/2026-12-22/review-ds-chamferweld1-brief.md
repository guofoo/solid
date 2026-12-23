# Review DS: `chamferweld1` (`c607aee4`) on today's `main`: a Chamfer that welds a corner charges its figures with what the weld moved. The brief (agy), 2026-12-22 (decisions N-694, N-705, N-101, N-701)

You review code you did not write. You change no product code and commit nothing: you write probes, tables and a report. Your first line is the verdict, "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. A fault that `main` has too, the same, is listed apart and is not a finding against this branch.

Two hours. Do the items in their order; what the time does not reach is listed at the end as not run.

## What it is

A Chamfer whose Size is within 0.00005 mm of the width of the face beside its edge, on either side, is built by the exact kernel with a corner of the stock moved: the kernel's blend takes two edges that close for one edge. On `main` the figures written from that body do not say so. The example: a Chamfer of Size 1.50001 on a face 1.5 mm wide of a 200 mm upright reads 36375.001750703 ± 0.000751223 mm³ where the body by hand is 36375: outside its own doubt.

The law the branch is held to (W, decision N-694):

- Where a Chamfer's blend moves a corner of its stock, the exact body stands, and every figure written from it (volume, area, centre of mass, mass) carries what the move can have changed.
- The displacement is measured on the build. No weld, no charge: a Chamfer outside the band writes what `main` writes, to the last digit.
- The charge follows the body through every later feature: a Mirror that keeps the original has two welds, a Pattern of six has six, a Boolean of two welded bodies has both.
- No route changes: what `main` builds exact is exact, what it refuses is refused, in the same words.

The price is known and ruled: a figure in the band is written at a coarser step (36375 where it was 36374.999). That is not a finding. A figure written coarser outside the band is.

The engineer's report is `notes/chamferweld1-report-codex.md` with its tables in `notes/chamferweld1-evidence/`; what it was asked is `notes/chamferweld1-brief.md`. Three commits: one in the facade (`vendor/csg_brep_model/src`: the new `ops/weld.rs`, and `engine.rs`, `ops.rs`, `query.rs`, `tess.rs`), one in `crates/engine/src/exact.rs`, one of tests (`crates/model/tests/chamfer_weld`). The engineer could not run the app's tests.

The architect has read the facade's commit (N-705): it measures and keeps a number, and builds or changes no body. One thing in it is yours to probe (item 4): the measurement's own failure is returned as the Chamfer's failure.

## Two trees

Your worktree is the trial, `f23184f6`: today's `main` with the branch (nine files over `main`). The second worktree is `main`, `1a12bf52`.

## Asked, in this order

1. **The app's modules, first.** On the trial: `mass_properties::` and `export::`, then the 25 filters of `notes/app-source-guards.txt`. A red test is reported in your report file at once, with its panic line, before you go on. (The architect's pre-check ran `mass_properties::` and the guards on this trial; its result is in the header above this brief.)
2. **The figures hold, on stocks of your own.** Not the engineer's eight. Other angles between the faces (60°, 90°, 120°, 150°), a curved neighbour, a face that ends in a point, parts of 2 mm and of 2,000 mm, a part 1 km and 100 km from the origin; the Size at the width less and plus 0.00001, 0.00003, 0.00005 and 0.0001, and at the width. For each, on both trees: the route, the raw volume, the written volume with its doubt, the same for area and centre, and the figure by hand for the body as drawn (say how you get it). On the trial every hand figure lies within what is written. A row where it does not is a finding. Count on `main` how many do not.
3. **It follows the body.** Each welded stock of item 2 at one Size in the band, then one later feature: a Fillet, a Hole, a Shell, a Cut that removes the welded corner, a Mirror with the original kept and one without, a Linear and a Circular Pattern, a Pattern of a Mirror, a Union with a second welded body, a Place with a scale of 2 and of 0.5, a second Chamfer on another edge. The figure by hand within what is written, after each, after a save and reopen, and after Undo and Redo of the Chamfer's Size from outside the band to inside it and back.
4. **Nothing is lost.** On both trees, with `MeshEngine::build_within` and 120 s of CPU:
   - a corpus of your own of ordinary Chamfers far from the band (40 or more: boxes, steps, cylinders' rims, Loft faces, after a Shell, after a Pattern): route, raw volume, written volume, doubt and sentence the same, to the last digit;
   - **the measurement's own failure.** The weld is measured with the width of the face beside the edge, the stock's area and its edges' lengths, and an error from any of them is now the Chamfer's error. Look for a stock where one of them fails: a neighbour face with a spline edge (a Loft's side), a face with a single closed edge, a face with no other edge beside the picked one, a Chamfer over the width on such a face. A Chamfer that `main` builds exact and the trial does not, or refuses in other words, is a finding.
   - the tracked parts with a Chamfer (the engineer's `parts2.tsv` lists them): a sample of 30 on both trees, the same.
5. **A weld the measurement does not see.** The measurement looks for a corner that moved by no more than four of the edge's tolerances and the vertex's. Find where the kernel moves a corner by more, or moves something that is no corner: a rail welded along its length with both ends fixed; a Chamfer of two edges that meet, each near its width; sizes and places where the tolerance grows. Wherever the raw volume differs from the hand figure by more than what is written, it is a finding, with the figures.
6. **The take-outs** of the report's section 3, each alone: red, the panic line, restored, green.
7. **The price.** For Sizes outside the band, the written step is `main`'s. Inside it: the coarsest step you meet, on which part, and whether the charge is far above what moved (the report says the largest fitting step was 100 mm³: find such a row and say what moved and what was charged). Not a finding; I write the changelog's sentence from it.
8. **Runs and windows.** On the trial: the engine's whole crate; the model's `chamfer_weld`, `chamfer_runs`, `chamferend`, `shell_documents` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`. In hidden windows on both trees: the engineer's example (the 200 mm upright with a 1.5 mm face, a Chamfer of 1.49999 and of 1.50001 made by clicking and typing the Size): what Properties shows for volume, area, centre and mass on each tree, and the same after a Mirror.

## Runs

The rules of `notes/common-rules.md` hold. Each cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. A program you write keeps to four threads and every loop in it has a bound. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU.

The count before any run of the app's tests, read in a call of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

Start one only on a count of 0 or 1; otherwise wait and count again, in the foreground, and go on with the items that need no such run meanwhile.

The app is started only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own. It is stopped with the remote client's `quit`, never with a signal: no `kill` and no `pkill` in any form. `solid --help`, `solid` alone and any unknown flag open a window on the owner's screen: never run them. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document without a path. `patch` is an alias that fetches from the network in this shell: use `git apply`. A test takes its folder from `TempPlace`. A saved document is named `.solid.unchecked`.

Not owed: the kernel's and the facade's crates, the model's whole crate and the demos. They run on another machine.

## The report

`report.md` in your folder, written as you go, and your last message the same text. The verdict first. Then each finding with the recipe that shows it, what both trees show and the figure by hand. Then items 1 to 8 in order, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, every window with how it was ended, every probe you did not run and why, `git status --short` of both worktrees, and that nothing of yours is still running.
