# Review DW: `chamferweld2` (`4e9ff9d7`) on the batch `ready22s`: a weld anywhere along a Chamfer's rail is measured, and where the stock allows it the charge is the cut's own integral. The brief (agy), 2026-12-22 (decisions N-694, N-713, N-715, N-723, N-101, N-701)

You review code you did not write. You change no product code and commit nothing: you write probes, tables and a report. Your first line is the verdict, "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. A fault that the base has too, the same, is listed apart and is not a finding against this branch.

Two hours. Do the items in their order; what the time does not reach is listed at the end as not run.

## What it is

Law W (decision N-694): where a Chamfer's blend moves a corner of its stock, the exact body stands, and every figure written from it (volume, area, centre of mass, mass) carries what the move can have changed. No weld, no charge. No route changes.

The first round (`chamferweld1`, in the base) saw a weld at the end of a face. Review DS found 14 rows it did not see, each the same on `main`: the rail meets a notch or a cross-bore along its run while the face beside the edge survives, and a corner on a neighbour at 15° slides further than the filter allowed. A V-notch 2 mm from the edge and a Chamfer of 1.999955 wrote 2339.996 mm³ to a thousandth where the body by hand is 2400 − 15 × Size² = 2340.0027 (my arithmetic).

This round, four commits on `chamferweld1`:

1. **The measure** (the facade, `vendor/csg_brep_model/src/ops/weld.rs`, `separation`). On the built body, every edge that ends at a vertex of the new bevel's faces is asked where its curve ends, and the distance from that point to the vertex is the weld's distance. And a stock corner that lay at the Size from the edge and whose nearest new vertex is on the bevel is charged with its whole move, however far along an oblique neighbour.
2. **The charge** (`vendor/csg_brep_model/src/ops/weld/planar.rs`, `local`, new). Where the Chamfer is of one straight edge between two flat faces, and the stock lies wholly inside the wedge of those two faces and inside the edge's own span, and every flat face has one loop, and nothing curved reaches the cut, the facade integrates the cut by itself (the stock's faces clipped by the bevel's plane) and charges the difference between the stock less that cut and the body as built; for area, the faces' differences one by one; for the centre, a reserve. Over a whole side's width, by up to five of the stock's tolerances (the band of N-694, 0.00005 mm), the cut it compares with is the one at the width. In `crates/engine/src/exact.rs` that charge then **replaces** the whole-skin charge of round 1. It is kept while the body is only moved, mirrored, or united with copies that stand apart (`vendor/csg_brep_model/src/engine.rs`, `separated_union`); any other later feature drops it and the whole-skin charge is back.
3. **The from-triangles route** (`crates/engine/src/mesh_engine.rs`, `chamfer_chain`): a Chamfer "built as before" has its area charged with the difference between the Size and the rolling ball's setback, along both rails.
4. Tests: `crates/model/tests/chamfer_weld/` (`contact.rs`, `prisms.rs`, `routes.txt`).

The engineer's report is `notes/chamferweld2-report-codex.md` with its tables in `notes/chamferweld2-evidence/` (its two large tables are `grid3.tsv.gz` and `cost3.tsv.gz`); what it was asked is `notes/chamferweld2-message.md`; review DS is `notes/review-ds-chamferweld1-report.md`. By its account: 2,677 exact and 227 "about" builds all hold volume, area and centre, 364 refused, 1,598 reopens agree, 836 builds outside the band are the same to the bit, 237 roots of 235 tracked files unchanged. It could not run the app's tests, and nobody has run them on this tree.

The architect has read the facade's commit (decision N-723): it measures and keeps numbers, and builds or changes no body. Three things in it are yours to probe, and they are items 2, 3 and 4:

- The charge of point 2 is **tight by construction**: on the engineer's rows the smallest doubt is its miss times 1.000000004. So wherever the facade's own cut is not the body by hand, a wrong figure is written at full digits. Its conditions are the whole safety of it.
- It is kept through later features by tests of boxes (a Mirror's half clear of the plane, copies' shells clear of each other).
- The measure's own errors are still the Chamfer's errors (an edge or a vertex that cannot be read fails the Chamfer), and a curve end that cannot be evaluated is skipped without a word.

## The figure by hand

For a Size under a width, and at a notch at any Size, the body by hand is the stock less everything of it beyond the bevel's plane at the Size (N-715 c). For a Size over the width of a whole side, by up to 0.00005 mm, it is the cut at the width (N-694 a: the upright with a 1.5 mm face reads against 36375). Say how you get each figure; compute it in your probe and not from the engineer's tables.

## Two trees

Your worktree is the trial, `1291f2e3`: the batch `ready22s` with the branch (eleven code files over the batch; three of them merged by git, each checked to carry the branch's change alone). The second worktree is the base, the batch itself, `28e2667e`. The batch is cleared to merge and is not on `main` yet; it holds round 1.

## Asked, in this order

1. **The app's modules, first.** On the trial: `mass_properties::` and `export::`, then the filters of `notes/app-source-guards.txt`. A red test is written into your report file at once, with its panic line, before you go on.
2. **Inside the charge's conditions: the figures hold, on stocks of your own.** Not the engineer's lists (V notches from 30° to 150°, square notches, neighbours from 5° to 60°, arcs, bores and the rim, at quarter, middle and end). Yours: a trapezoid notch, two notches on one rail, a notch on each of the two side faces, a notch that reaches across the bevel into the other face, a step in the side face, a slanted end face, a section that is not convex, the angle between the two faces at 60°, 120° and 150°, parts of 2 mm and of 2,000 mm, a part 1 km and 100 km from the origin. The Size at the contact less and plus 0.00001, 0.00003, 0.00005 and 0.0001, and at it. For each, on both trees: the route, the raw volume, the written volume with its doubt and step, the same for area and centre, and the figure by hand. On the trial every hand figure lies within what is written. A row where it does not is a finding. Count on the base how many do not.
3. **At the edge of the conditions.** For each condition of point 2 above, a stock just inside it and one just outside: a part of the stock beyond the edge's end; a part outside the wedge (an L whose other arm the bevel's plane also crosses, a boss on a side face); a side face with a hole in it (two loops), near the rail and far from it; a curved face that reaches the cut and one that stays out of it; a Chamfer of two edges, and of a chain. Outside the conditions the whole-skin charge must be back and must hold. A stock where the charge is the tight one and the hand figure is outside it is a finding, and the most important kind this review can find.
4. **It follows the body.** Welded stocks of item 2 at one Size in the band, then one later feature each: a Mirror that keeps the original, with the half clear of the plane, touching it, and crossing it; a Mirror that does not keep it; a Linear Pattern whose copies stand apart, touch, and overlap; a Circular Pattern; a copy that stands inside the hollow of another; a Pattern of a Mirror; a Union with a second welded body apart and touching; a Place with a scale of 2; then, after each of those that keeps the tight charge, a Hole, a Cut that removes the welded place, a Fillet, a Shell and a second Chamfer. The figure by hand within what is written after each, after a save and reopen, and after Undo and Redo of the Chamfer's Size from outside the band to inside it and back.
5. **A weld the measure does not see.** The engineer says where it cannot prove detection: a contact that moves no stock corner, leaves no rail missing and no trim apart from its vertex. Look there and to the side: a contact on both rails at once; two edges chamfered together, each near a contact; a spline edge (a Loft's side) and an arc tangent to the rail from inside the face; a vertex of a pocket's floor at the rail; a contact exactly at the end of the picked edge; Sizes and places where the tolerance grows (far from the origin, a large part). Wherever the raw figure differs from the hand figure by more than what is written, it is a finding, with the figures, on both trees.
6. **Nothing is lost.** On both trees, with `MeshEngine::build_within` and 120 s of CPU: a corpus of your own of ordinary Chamfers far from any contact (40 or more: boxes, steps, cylinders' rims, Loft faces, after a Shell, after a Pattern, two edges, a chain): route, raw volume, written volume, doubt, step and sentence the same to the last digit, **and the same for the written area**. A Chamfer that the base builds exact and the trial does not, or refuses in other words, is a finding. The tracked parts with a Chamfer (the engineer's `parts3.tsv` lists them): all of them on both trees, volume, area and centre as written; the engineer compared volume, doubt and sentence, and point 3 above changes area.
7. **The from-triangles route.** Which of your Chamfers are "built as before", at which angles. On both trees their written area with its doubt against the hand figure: on the trial all hold; count on the base how many do not. The price: every such Chamfer whose area is now written coarser, in the band or not, with both readings (the engineer's row reads 4379.115 with a doubt of 267.244 for 4372.769 by hand, where the doubt was 0.000000244). That price is not a finding; I rule on it and write the changelog from your list.
8. **The take-outs** of the report's section 4, five, each alone: red, the panic line, restored, green. And two of your own: the box test of a Mirror that keeps the original taken out (the tight charge kept through every such Mirror), and the test of separated copies taken out (kept through every Union): say which test catches each, or that none does.
9. **The price and the cost.** For Sizes outside the band the written step is the base's. Inside it: the rows that are written finer than on the base and those written coarser, with the coarsest; the engineer's two sentences for the changelog against your own readings (the V-notch at 1.999955 "reads 2340.0 mm³"; the 2 m stock's step from 10,000 to 100 mm³). The cost in CPU time, never the clock, on five large parts of your own with a Chamfer: the engineer measured 1.36% on the Chamfer's step and 767 against 823 CPU seconds on whole rebuilds; say whether a build that the base finishes inside its allowance runs out on the trial.
10. **Runs and windows.** On the trial: the engine's whole crate; the model's `chamfer_weld`, `chamfer_runs`, `chamferend`, `shell_documents` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`. In hidden windows on both trees, made by clicking and typing: a plate with a V-notch 2 mm from an edge, a Chamfer of 1.999955 on that edge, then a Mirror that keeps the original: what Properties shows for volume, area, centre and mass on each tree; a save, a reopen, the same figures; Undo and Redo.

## Runs

The rules of `notes/common-rules.md` hold. Each cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. A program you write keeps to four threads, every loop in it has a bound and every probe a CPU limit. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU.

The count before any run of the app's tests, read in a call of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

Start one only on a count of 0 or 1; otherwise wait and count again, in the foreground, and go on with the items that need no such run meanwhile.

The app is started only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own. It is stopped with the remote client's `quit`, never with a signal: no `kill` and no `pkill` in any form. `solid --help`, `solid` alone and any unknown flag open a window on the owner's screen: never run them. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document without a path. `patch` is an alias that fetches from the network in this shell: use `git apply`. A test takes its folder from `TempPlace`. A saved document is named `.solid.unchecked`.

A probe you add inside a worktree is copied into your folder before you remove it: the probes are kept with the report. Both worktrees are left detached and clean, at the commits you found them on.

Not owed: the kernel's and the facade's crates, the model's whole crate and the demos. They run on another machine.

## The report

`report.md` in your folder, written as you go, and your last message the same text. The verdict first. Then each finding with the recipe that shows it, what both trees show and the figure by hand. Then items 1 to 10 in order, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, every window with how it was ended, every probe you did not run and why, `git status --short` of both worktrees, and that nothing of yours is still running.
