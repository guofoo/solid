# `chamferfit1`, stage 1: where an exact Chamfer that nearly consumes its face loses the sliver, and what repairs it. The brief (a Codex engineer, sandbox on), 2026-12-22 (decision N-674 c)

You are an engineer on Solid, a CAD application in Rust (`AGENTS.md`, `docs/ARCHITECTURE.md`). This stage is a measurement and a proposal: you find the line, measure three candidate repairs as trial commits, and say which one. Nothing of this stage merges.

## The fault

A Chamfer whose Size is a hair short of the width of the face it runs onto is built exact, with a doubt of 4e-10 mm³, and its volume is wrong by up to 0.04 mm³. It is `main`'s fault and the chamfer branch's alike.

Review DD found it and then probed it (`notes/review-dd-chamfersize1-third-probe-report.md`, part A; its rows are `notes/review-dd-chamfersize1-third-probe-A.tsv`, its programs in `notes/read3/`):

- The stock: the outline (0,0), (20,0), (20,w), (16,10), (0,10), extruded 200. The Chamfer is on the upright edge at (20,0). Where the cut fits it removes 100 × Size² mm³.
- With w = 1.5: Size 1.49995 is right (36375.01499975; the body has 8 faces, 18 edges, 12 vertices). Size 1.49999 writes 36374.99899999 ± 4e-10 for 36375.00299999 by hand. The body has 7 faces, 15 edges and 10 vertices, as at Size = w: the rail at (20, 1.49999) joins straight to (16,10) and the corner (20,1.5) is gone, so the next face has moved and ½ × 4 × 0.00001 × 200 = 0.004 mm³ is lost.
- The same at other angles and beside a curved neighbour. On `main`, whose cut is set back by its own law, three of four near fits at 120° and 150° miss; on the chamfer branch, which cuts at Size, the misses run from 60° to 170°.
- On the other side, Size 1.50001 on w = 1.5 writes 36375.001751 ± 0.000751, exact: a doubt that holds the figure at the width.
- The facade's measure does not see it. `measure_chamfer_rails` (`vendor/csg_brep_model/src/tess.rs`), pass 3: a face that is consumed has no rail, and `evaluate_chamfer_rail_stats` (`vendor/csg_brep_model/src/ops.rs`) counts it as unmeasured and lets the cut stand. That was ruled (N-511, law C (d3)): a refusal needs a measured rail off Size.

The second read's wider table is `notes/dd2/width3.tsv` with its program `notes/dd2/width3.rs` (38 rows miss by my count; the reviewer names 35 of 109).

## What is asked

1. **The band.** Through the engine's door (`MeshEngine::build_within`, 120 s of CPU), the reviewer's stock at 90°, 120° and 150° and beside the curved neighbour: Size from 1e-3 under the width to 1e-3 over it, by decades and then bisected, so that each end of the band is known to two digits. Per row: the route, the volume, the doubt, the hand figure, the kernel body's faces, edges and vertices, and the measure's unmeasured count. Say what the band is a multiple of: millimetres, the edge's length, the body's size.
2. **The line.** Which function, in `vendor/csg_brep` or in the facade, makes the rail's end and the corner one vertex or drops the short edge; its tolerance and what that is relative to. Shown, not argued: a trial commit that changes the tolerance and moves the band.
3. **The doubt.** Where the exact Chamfer's doubt is made and why what the weld moves is not in it; and which code gives the doubt of 0.000751 on the other side, and what it measures.
4. **Three candidates**, each a trial commit of its own on this branch, each measured on the rows of item 1, on the rows of `width3.tsv` and on the corpus below:
   - **K, in the kernel:** the sliver is kept. The rail's end is the corner only where it is the corner to rounding. Then what is built in the band: an exact body with the sliver, a failed check of its triangles and the chain's cut at Size ("about"), or something else.
   - **F, in the facade's measure:** a consumed face is measured. Its width beside the edge before the blend (the facade measures it: `query::face_width_beside`, N-117) against Size; where they differ by more than the body's doubt covers, the measure refuses with the rail's sentence and the chain builds the Chamfer "about".
   - **D, in the doubt:** the body stands and its doubt is charged with the most the weld can have moved.
   For each: of the rows, how many written figures hold the hand figure within their doubt; which rows change route and what a person reads there (the figure, "about" and which sentence); and the corpus: the kernel's tests (`cargo test --release --offline --manifest-path vendor/csg_brep/Cargo.toml`), the facade's (`-p makepad-csg-brep-model`), the engine's whole crate, the model's `chamfer_runs` and `chamferend`, `tools/gate/volumes.sh`, and the 235 tracked parts that hold a Chamfer: how many change route or figure, each named.
5. **Which one.** The owner prefers a kernel fault repaired in the kernel to a way round it (N-109). Say whether K is that repair or whether the weld is right for the kernel and the fault is the facade's or the doubt's, and what each costs a person: an exact figure lost to "about", or a doubt that grows.

Not asked: the flaring ends beside a Hole (`chamferflare1`), the chain's links, the picture far from the origin (`farpicture1`).

## Where you work

- Your worktree is the folder you start in, on the branch `chamferfit1`, cut from `92cf6f4c`: `main` with three branches that are on the way in (the chamfer branch's round 9 among them: its facade change is what `main` will hold). Commit on this branch only. Trial commits say "trial" in their subject.
- The notes are in the `notes/` folder beside your prompt: the decisions as they stand (`DECISIONS.md`), the common rules, the two reports of review DD and its tables and programs.

## How

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in the environment of every cargo command, one cargo command at a time, in the foreground. A program of yours keeps to four threads. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A test takes its folder from `TempPlace`. No app and no window: the `solid` binary has no `--help`, and started with it, alone or with any flag it does not know it opens a window on the owner's screen; do not start it. `patch` is an alias that fetches from the network in this shell: use `git apply`. The app's tests are not yours to run.

## The report

`report.md` in the folder beside your prompt, and your last message the same text. First, in a paragraph: the line, the band, and which candidate. Then items 1 to 5 with their tables (the tables as `.tsv` files beside the report), every run with its start from `date`, exit, counts and seconds, what you did not run and why, `git log --oneline 92cf6f4c..HEAD`, `git status --short`, and that nothing of yours is still running.
