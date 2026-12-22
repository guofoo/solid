# `chamferweld1`: a Chamfer that welds a corner charges its figures with what the weld moved (stage 2 of `chamferfit1`). The message to the same engineer, 2026-12-22 (decisions N-109, N-511, N-674, N-694)

Stage 1 is read (`report.md`). It answers what was asked: the band is the kernel's (`edge_solutions`, 0.00005 mm either side of the width, four edge zones and the boundary's), it does not scale with the part, the loss does (half of 4 × shortfall × height at 90°), and the doubt does not see it: at 1.50001 the body reads 36375.001750703 ± 0.000751223, which excludes 36375. Three trials, each measured on the same rows. That was the work, and it was done well.

## Ruled: D, as a law. Not K.

You recommended K under N-109. I rule the other way and this is why.

- **The weld is the kernel's tolerance at work, not a fault in it.** Two edges that stand within the blend's own zone of each other are one edge to it. The body it returns is right to that tolerance, and it is the body a later feature can use: K's body carries a face 0.00001 mm wide.
- **What a person gets.** Your table: with K, 61 of the 143 fitting rows of the four stocks leave the exact route, and at 1.49999999 the figure reads "about 36000" for a body of 36375. A Size typed to equal a width, or computed to within a rounding of it, is the common way into the band. With D every one of those rows keeps its exact route and holds its figure; the cost is a coarser step.
- **Where the fault is.** A corner moved and nothing was charged for it. That is in the doubt, and D repairs it there. N-109 asks that a fault be repaired where it is.

K is not pursued. F is not pursued (it missed a weld at one end, and it turns exact figures into "about"). Your trial commits stay on `chamferfit1` as the record.

## The law (W)

**Where a Chamfer's blend moves a corner of its stock, the exact body stands and every figure written from it carries what the move can have changed.**

1. **Measured, not assumed.** The displacement is what the build shows: old corners against the final vertices, a rail that is missing, one end or both. No weld, no charge: a Chamfer outside the band writes what it writes on `main`, to the last digit.
2. **Every figure.** Your trial charged the volume. Properties writes volume, area and the centre of mass from an exact body, and mass with a density. List where each one's doubt is computed and give each the weld's term, with the bound it rests on (for the volume, a surface that moves by `d` sweeps at most its area times `d`; say what you take for the area and for the centre and why it is an upper bound).
3. **It follows the body.** Your trial carries one number through the cache and adds it once for each input. A Mirror that keeps the original makes two welds, a Pattern of six makes six, a Boolean of two welded bodies has both. The charge after any later feature is at least what the welds in the body it built can have moved. Say how it is carried, and show it on the table below.
4. **Over the width.** Your tables have four oversize rows that build inside the band. Say what they are and what they write. A Chamfer wider than its face outside the band is refused on `main` and stays refused.

No route changes. If one does, it is listed with why.

## Asked

1. **The repair, by the law**, on a new branch (below). The trial's name `chamfer_trial`, the `FIT_TRACE` lines and anything else that was there to measure do not come along.
2. **The table**, generated from lists, asserting on what was built against figures by hand:
   - your eight stocks (the four and the four scale controls) at every Size of your band grid on the fitting side, equality and the oversize rows: volume, area and centre within what is written, on the body as built and after a save and reopen;
   - each of those at one Size inside the band, followed by each later feature in turn: a Fillet on another edge, a Hole, a Shell, a Mirror with the original kept, a Linear Pattern of three, a Circular Pattern of six, a Place 1 km out, a second Chamfer that welds too. The figure by hand for each, within what is written;
   - outside the band on both sides: the figures of `main`, bit for bit.
3. **Take-outs.** Without the charge: how many rows are red, one panic line. Without the carrying (item 3 of the law): which rows.
4. **Nothing else moves.** The 235 tracked files and 237 body roots as in your `parts.tsv`: route, raw and written volume, doubt, sentence, unchanged. `tools/gate/volumes.sh`. `shell_far`, `chamfer_runs`, `chamferend`.
5. **What it costs**, for the changelog, in one sentence a person can check: which Chamfers write a coarser figure and by how much, with one example in figures.

## Where you work

Your worktree is the same folder. It is on a new branch, `chamferweld1`, cut at `f2009a8f`: that is the next batch, in its whole run on another machine, and it becomes `main` when the run is green. It holds what your trials stood on and three branches more (a focus repair in the app, the exact volume's doubt far from the origin in `crates/engine/src/digits.rs` and `finish_spread.rs`, a Rib repair in the Shell's walls). `crates/engine/tests/shell_far.rs` is repaired there: the engine's whole crate is green on this tree, so a red test is yours.

The change under `vendor/` comes as commits of its own, apart from the engine's and the tests'. The architect reads it line by line before it goes anywhere.

## Runs

As before: release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground. The kernel's tests in the copy you made for them, the facade's whole crate, the engine's whole crate, the model's `chamfer_runs`, `chamferend`, `shell_documents` and `every_tracked_part_round_trips`, `tools/gate/volumes.sh`. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. Every loop in a probe has a bound. No app, no window, no demo.

## The report

`report2.md` in your folder, and your last message the same text. First, in a paragraph: the law as built, what it charges on your example at 1.49999 and at 1.50001, and what it costs. Then items 1 to 5 with their tables beside the report, every run with its start from `date`, exit, counts and seconds, what you did not run and why, the commits under `vendor/` listed apart from the rest, `git status --short`, and that nothing of yours is still running.
