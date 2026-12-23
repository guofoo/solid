# Review DW, second read: `chamferweld2` after its round 4 (`6f50c75b`), on the batch `ready22z`. The message to review DW's reviewer (agy), 2026-12-23 (decisions N-694, N-733, N-744, N-101, N-103, N-701)

Your review of `chamferweld2` was read and ruled on (decision N-733): "Not clean", three findings, one thing in three places. The engineer has answered in a fourth round. This is the read of that answer, by you, because you know where it broke. You change no product code and commit nothing. Your first line is the verdict, "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. A fault that the base has too, the same, is listed apart and is not a finding against this branch.

Two and a half hours. Do the items in their order; what the time does not reach is listed at the end as not run.

## What was ruled, and what came back

**Ruled:** a charge is the distance between the cut's own figures by its planes and the integral that is written, on the body that is written. The Chamfer keeps the planes' volume, area and first moment; they are carried exactly through a rigid placement, a Mirror, a scale that is the same on three axes and the sum over copies that stand apart, and through nothing else; where the figures are written the volume, the area and the centre are each charged their own distance from the carried figure. Where the figures cannot be carried, the whole-skin charge stands. Doubts from independent sources add. No threshold is moved and no route changes.

**The engineer's answer** (`notes/chamferweld2-round4-report-codex.md`, its tables in `notes/chamferweld2-round4-evidence/` and whole in its folder under `r4/`), by its report:

- The mechanism: the kernel's integral of a welded body is taken about the midpoint of its box; an open strip adds a term that follows how the opening is turned, and a term in the first moment that grows with the square of the distance between separated shells. It gives a formula and three measured series.
- The repair, as ruled: the facade keeps the clipped stock's integral with its first moment, moves it with the body, sums it over separated shells and clear kept mirrors, and drops it on touching, overlap or a later cut. For a stock that falls to the whole skin it keeps the sweep and also compares with the kernel's own integral from before the motion. At a touching join it measures the contact again. In the engine the volume pays the final difference, the area the total difference and the sum of the faces' changes, the centre its own distance; the stock's fitted-trim doubt is added.
- Its counts: no reading outside its doubt in 3,888 rows of the mechanism table, 8,716 readings of 4,358 generated cases built and reopened, and 199 of your rows; your two box tests are held by tests now; 237 tracked roots the same to the field; ten rail cases lost one volume digit, 262 volume steps of the mechanism table are coarser and 152 finer.
- **It says your row of the single turned upright was the probe's**: a centre in the root's own frame compared with a target in the world's. With the root's world matrix applied the miss is 5e-15 mm.
- **It found a fault that both trees have:** a chamfered V-notch stock sketched on `Plane::Yz`, turned 37° about Z, and its copy 19,999 mm or more along X by a Linear Pattern or a Union: one copy is gone from the body (`r4/lost.tsv`, `r4/main-mesh.tsv`). It is queued apart, to another engineer.

**What I read myself in the facade's two commits** (`f586ab19`, `6a85f937`; they measure and carry numbers and build or change no body), for you to aim at:

- At a join the contact is measured on every edge end of the joined body, and **an end whose vertex stands further from its curve than the edge's tolerance plus the body's is skipped** (`separation` in `vendor/csg_brep_model/src/ops/weld.rs`, the branch for no bevel map). A weld at a join larger than that zone is not charged.
- For a stock on the whole-skin charge, the figure carried through a move is **the kernel's own integral from before the move**. It measures what the move adds; what the integral already lacked stays on the skin's bound.
- The sum over copies is taken when the shells' boxes, padded by the weld's distance, stand apart, and for a kept Mirror when the body's padded box is clear of the plane. Those two tests are the whole safety of the sum.
- An unequal scale drops the carried figure; an equal one, negative factors included, moves it.

## Where things are

The trial is the current directory, now detached at `82204271`: the batch `ready22z` (`125aaa39`: `main` with two branches that are reviewed and on the node's run) with the branch's head. They join without a conflict, and outside the changelog and the file of the workers' rules the trial changes exactly the branch's seventeen files. The second worktree, the base, is that batch. Both are named in the header above this message, with your folder and its `notes/`. Your first read's probes and tables are where you left them.

## Asked, in this order

1. **The app's modules on the trial, first** (the engineer works in a sandbox): `mass_properties::`, `export::`, and the filters of `notes/app-source-guards.txt`. A red test is written into your report file at once, with its panic line.
2. **Your findings again, by your own probes, unchanged**, on the trial and on the base: the eleven regression rows, the 100 rows of your item 4, the 97 of your item 3, the six crossing-cylinder rows of your finding 3. For each finding: gone, or the row with what both trees write and the figure by hand. **The bar: no row right on the base and wrong on the trial, and no written figure outside its doubt.**
3. **The single turned upright.** Is the engineer right that your probe compared two frames? Say what Properties writes for that body's centre in a hidden window, and the centre by hand in the world's frame.
4. **One step to the side of what it generated.** Its lists are in its report's section 5. Not in them, by my reading: a turn about two axes at once; a turn of 37° with a move along another axis; a Mirror with an offset from its plane; a Pattern of a Mirror and a Mirror of a Pattern; a Circular Pattern of three and of five copies, apart and meeting at the centre; a Union of a welded body with one that has no weld, apart and touching; copies 20 m, 200 m and 2 km apart along each axis (the centre's term is quadratic); the same body after Undo, Redo and reopened; a Chamfer or a Cut after the copies (the sum is dropped: the skin's charge, and is the figure inside it?). On a stock the local charge takes and on one that falls to the whole skin. Every written figure against the figure by hand.
5. **The join.** Two welded bodies made to touch so that a rail of one meets an arc of the other (the engineer's own case is in `r4/join.tsv`), at 1, 100 and 1,000 times the size, and with the touching faces a little apart and a little overlapped. How many edge ends does the join's measure skip on these, and what is the largest skipped distance? A figure outside its doubt is a finding.
6. **The copy that is lost.** The engineer's four documents on both trees: is the copy gone on the base too, the same? What does each tree write in Properties (the figure, its "about", its digits)? The base's fault is listed apart. A figure on the trial that a person would read as the whole part is said plainly.
7. **Take-outs**, each alone, restored after, one panic line each: your two box tests (the diffs are yours); the carried figure put back to the old local charge; the sum of doubts put back to the larger of the two; the join's measure taken out; the comparison with the final integral taken out for the centre alone. Say which no test catches.
8. **Nothing else moves, and the price.** Fifty ordinary Chamfers of your choosing and every tracked part with a Chamfer, on both trees: the same route and raw figures; every written figure that is coarser on the trial listed with both. Is any figure a person reads coarser by more than one digit?
9. **In the window.** Hidden windows of the trial and of the base: the two turned uprights joined (72750.006 mm³ by hand): the tree, the status bar and the Properties lines word for word on both.
10. **The code.** Read the engine's part (`crates/engine/src/exact.rs`, `digits.rs`, `mesh_engine.rs` as the branch changes them): is each of the three charges its own distance, is anything fitted to rows, is any threshold moved, any tracing left?

## Rules

As in your first read, word for word: every cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground; a probe keeps to four threads, every loop has a bound and every probe a CPU limit; an exact build is asked with `MeshEngine::build_within` and 120 s of CPU. Before any run of the app's tests, in a step of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

Start one only on a count of 0 or 1; otherwise go on with the items that need none and count again later. The app is started only hidden (`MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own) and ended with the remote client's `quit`, never with a signal: no `kill` and no `pkill` in any form, no window script under `timeout`. The program has no `--help`: started with it, with an unknown flag or with nothing, it opens a real window on the owner's screen. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document that has no path. Temporary folders from `TempPlace`. `patch` fetches from the network here: use `git apply`; `/usr/bin/grep`, `/bin/cp`, `/bin/rm`, `/bin/mv` and `/usr/bin/diff` by their full paths; no web request. Touch no process you did not start. A probe compiled inside a crate is an untracked file that you copy into your folder and remove at the end; a saved document in your folder is named `.solid.unchecked`. Leave both worktrees clean at their heads.

## The report

`report2.md` in your folder, written as you go, and your last message the same text. The verdict first. Then each finding with the smallest document that shows it, what both trees write and the figure by hand. Then the list apart. Then items 1 to 10 in order with their counts, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, every window with how it was ended, what you did not run and why, and that both worktrees are clean at their heads and nothing of yours is running.
