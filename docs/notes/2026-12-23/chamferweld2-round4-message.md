# `chamferweld2` after review DW: the charge is taken on the body that is written. The message to the branch's Codex engineer, 2026-12-23 (decisions N-694, N-713, N-715, N-723, N-733, N-101, N-103, N-595)

chamferweld2: review DW says "Not clean", and I have read it. It confirms your charge on every body that stands where it was cut: of its own 119 builds inside the conditions none misses, where the batch misses 62. What it found is one thing in three places: a charge measured at the Chamfer is carried through a turn, a mirror and separated copies, and the figure written after them is not the figure the charge was measured on. This message gives the ruling and what is asked.

It is 2026-12-23. The review is `notes-round4/review-dw-chamferweld2-report.md` in your folder, its probes and tables beside it in `notes-round4/review-dw-chamferweld2-evidence/` (the same files are on `main` under `docs/notes/2026-12-23/`). Your worktree is as you left it: branch `chamferweld2`, head `4e9ff9d7`, clean. `main` (`3518be38` when this was written) holds the batch with law M and the sharp Shell corner since 02:52 today, and your first round since 00:06 today. The trial the review ran (`1291f2e3`) was that batch with your four commits, merged by git with no conflict.

## What the review found

1. **A turn, where `main` is right and the branch is wrong** (its row `F1_whole_side_RotateXz90_Union`, probe `probes/dw_regressions_vs_base.rs`). Your own upright of round 1, sketched on `Plane::Xz` and extruded 200 mm, Chamfer of 1.49999 on the 1.5 mm side; two of them, each with `set_rotation([90, 0, 0])`, the second moved 50 mm, joined with a Union. The trial writes 72749.998 mm³ with a doubt of 1.4e-8 for a body of 72750.006 by hand: eight written steps off. `main` writes the same raw figure to the nearest 1 with a doubt of 0.235 and holds it. The centre misses its doubt 13,000 times over. A person makes this document with the app's commands (the Rotate fields).
2. **The same on a V-notch** (`RotateXz90_Union_vnotch`): 4679.992 written to a thousandth for 4680.005. `main` writes the same, not seeing the notch's weld.
3. **Copies apart along Z**: a V-notch plate on `Plane::Xy`, Chamfer of 1.999955, two copies 200 mm apart by Linear Pattern or Union: the centre's Z misses by 1.457e-3 mm for a doubt of 1.281e-3; 2,000 mm apart by 0.144 mm for a doubt of 0.0117. The miss grows a hundredfold for ten times the distance; your centre's doubt (`2·dv·diag/V`) grows tenfold.
4. **A Mirror** (trapezoid notch, Chamfer of 1.99997): dropped original, kept original clear of the plane, and a Pattern of that: the volume misses by 1.07 to 1.13 times its doubt.
5. **`crates/engine/src/exact.rs:531-532`** joins your local charge to the stock's fitted-trim doubt with `.max()`; `main` adds. On a stock with crossing cylinders far outside the cut, five of six welded rows miss by a hair (6.8360e-4 for a doubt of 6.8352e-4).
6. **Two box tests that no test holds**: with the box test of `Mirror { keep: true }` out, and with `separated_union`'s out, the facade's 44 tests and both `chamfer_weld` tests pass.

One row it does not speak of: `F1_whole_side_RotateXz90_single` (one turned body, in `tables/trial-regressions.tsv` and `tables/base-regressions.tsv`) reads the volume right and a centre 104.8 mm from the probe's hand figure, on both trees. Say which is wrong, the probe's hand centre or the engine. If it is the engine it is `main`'s and I queue it apart.

## Ruled (decision N-733)

**Law W stands, and the local charge is taken where the figure is written.** Your local charge is the distance between the cut by planes and the kernel's integral of the body as it stands at the Chamfer. That integral is not the same in every frame for a welded body: by the review's figures the difference appears when the body is turned and when copies stand far apart, as it would if each open strip leaked in proportion to its distance from the frame's origin planes. I do not rule on that mechanism; you measure it. What I rule is the law that does not depend on it:

1. **A charge is the distance between the planes' figures and the integral that is written, on the body that is written.** The Chamfer keeps, beside `local`, the planes' own figures of the cut body: volume, area and first moment. They are carried exactly through what keeps them exact, and only through that: a rigid Place, a Mirror, a scale that is the same on three axes, the sum over copies that stand apart. Where the engine writes the figures, the charge on the volume, on the area and on the centre is each one's distance from the carried figure. The centre's charge is its own distance; it is not derived from the volume's.
2. **Where the planes' figures cannot be carried** (a later cut, copies that touch or overlap, a scale that differs by axis, as today), the whole-skin charge stands.
3. **The whole-skin charge and its centre are measured against the same motions.** If a row fails, the bound gets the term it lacks, derived from what you measured in item 1 below, and not fitted to the rows.
4. **Doubts from independent sources add.** The stock's fitted-trim doubt and the weld's charge are added, as on `main`.
5. **No threshold is moved to make a row hold**, and no route is changed: a Chamfer that builds exact today builds exact.

If carrying the figures turns out to be the wrong construction (say the kernel's integral can be asked in the stock's frame and moved, which would make the written figure itself independent of the frame), say so before you build it, in the first lines of your report, with the measurement: the law is points 1 to 5, the construction is yours.

## Asked, in this order

1. **The mechanism, measured first** (half an hour): the upright and the V-notch plate, each on the three sketch planes, turned by 0°, 90° and 37° about each axis, and moved 0, 200, 2,000 and 20,000 mm along each axis; one body, and two copies by Linear Pattern and by Union. For each: the kernel's volume, area and centre, the planes' figures, the difference. Two charge kinds: a stock your local charge takes and one that falls to the whole skin. One table; say in three sentences what the kernel's error follows.
2. **The merge of `main`**, as the merge commit.
3. **The repair**, as ruled, in commits of its own; a change under `vendor/csg_brep_model` as commits of its own, since I read those myself.
4. **The review's rows, on your head**: its 100 rows of item 4, its 11 regression rows and its 97 of item 3, by its own probes (they are in the evidence; copy what you need into your tests). The bar: **no row right on `main` and wrong on your head, and no written figure outside its doubt.**
5. **A table that holds the class** (N-103): generated from the lists, not from the cases above: stocks (your contact families) by motions (the turns and moves of item 1, a Mirror dropped and kept on each plane, clear and touching, Linear and Circular Patterns apart and overlapping, a Union apart and touching, a scale of 2 and of 2 by 1 by 1) by charge kind, built and reopened, each written figure against the planes' figure moved by hand.
6. **Take-outs**, each alone, one panic line each, restored, green: your five of round 3; the carried figures taken out (the old `local` carried as it was); the sum in `exact.rs` put back to `.max()`; the review's two box tests (its `probes/takeout6_mirror.diff` and `takeout7_union.diff`).
7. **Nothing else moves**: the 237 tracked roots against `main`, to the field; your 285 Chamfers near a width and the 1,942 rows of `along_the_rail`; the price in digits against your last round, the rows that became coarser listed.
8. **Runs on the head**: the engine's whole crate; the model's `chamfer_weld`, `chamfer_runs`, `chamferend`, `shell_documents` and `every_tracked_part_round_trips`; the facade's unit tests without the deadline test; `tools/gate/volumes.sh`. A search of the repository, app and demos included, for every raw figure your change moves (N-595).
9. **For the changelog**: two sentences with one figure a person can check, and what stays open.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. Every probe has a bound on every loop and a CPU limit; a probe you write keeps to four threads. You run no test of the app and open no window: the reviewer does. The platform's source is read-only: read what you need, change nothing there. In this shell `patch` fetches from the network: use `git apply`.

Four hours. What the time does not reach is listed as not run. This is the third round on the weld's charge (your first, review DS; your second, review DW); the read after it is review DW's reviewer again, and a fault of this class found then goes to a fresh engineer (N-103).

## The report

`report4.md` in your folder, and your last message the same text. First three sentences: what the kernel's error follows, the construction you built, and whether any row is outside its doubt, with the counts. Then items 1 to 9 in order, each table as a file under `r4/` in your folder and named, every run with its start from `date`, exit, counts and seconds, what you did not run and why, `git log --oneline 4e9ff9d7..HEAD`, `git status --short`, and that nothing of yours is still running.
