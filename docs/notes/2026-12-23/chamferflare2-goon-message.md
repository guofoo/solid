# `chamferflare2`, a go-on: the branch joined with today's `main`, and the app's two tests that held the old edge. The message to the same Codex engineer, 2026-12-23 (decisions N-630, N-717, N-724, N-725, N-101, N-595, N-701)

Your report is read (`report2.md`; saved as `chamferflare2-report-codex.md`). T with its check and the narrow E are what was ruled, and the table is what was asked: on the 522 rows, 274 exact for 255, one triangle volume outside its doubt for 157, no skin outside for 128, nothing right lost, 329 roots the same. The branch is not reviewed yet, for two reasons that are yours to settle first.

## 1. The app's two tests

You found them and left them, as you were told to leave the app. Ruled (decision N-725): the tests move, in this branch.

What they hold. `app/src/mass_properties/about.rs`, `interpolated_lofts_and_exact_twins` and `review_bq_saved_files`: on a stock the kernel does not build (the Loft of three sections), the triangle route cut the picked side edge's bevel alone and left the Fillet's arc and the bottom +X edge sharp, and the tests assert that edge (`assert_triangle_route_leaves_bottom_plus_x_edge`) and compare with the figure for the picked edge alone (`flat_pair_trio_picked_edge_only_hand`). Where the kernel builds the stock, the whole tangent run is cut, and the same tests hold that with `assert_run_cut` and `flat_pair_trio_whole_run_hand` (N-630).

What is ruled. One part, one truth: a Chamfer on that run is the whole run cut at Size along each face, on either route. Your branch makes the triangle route cut the run (`373bd471`), which is law R's first sentence and N-630's rule together. So:

- **The figure by hand for the triangle route's flat Pair and Trio is the whole run's** (`flat_pair_trio_whole_run_hand`), and the triangle figure holds it within the doubt it is written with, the doubt not widened for it (law R, 4). You intersect the run's bevel planes at Size where the kernel carries the bevel round the arc: say how far the two bodies are apart at k = 1 and k = 2, in mm³ and mm², and whether the written doubt covers it on all six cases. If it does not, that is reported as it is, with the figures, and not covered by a new hand figure.
- **The assertion of the surviving edge is replaced** by one that is true of the body now built and false of the old one (the bottom +X edge cut at Size; `assert_run_cut` if it is true of the triangle body, else one of its own), and the comment above it is made true.
- **`review_bq_saved_files`** likewise. And for the changelog: what a person sees who opens such a saved part, the volume before and after, for each case.
- **First in the model.** The same parts in a test of your `chamfer_flare/`, against the whole run's figure: run it. The app's test is then a copy of something you have seen pass.
- **Compile the app's tests and do not run them:** `cargo test --release --offline -p solid --no-run`. The review runs them first (N-701 c); you cannot count the runs of the app's tests on this machine, so you do not start one.
- **The raw figures that moved, searched in the whole repository** (N-595): the picked-edge-only figures of those cases, the 24 torus removals, the entries of `chamferend/cells.txt`. `git grep` each in `app/`, `demos/`, `crates/` and `tools/`; list every hit and what you did with it.

## 2. The join with `main`

`main` has taken `chamferweld1` and `shellcover1` since you started (decision N-724). Six files are changed on both sides: `crates/engine/src/exact.rs`, `exact/recipe.rs`, `mesh_engine.rs`, `shell.rs`, `shell/direct/convex.rs` and `shell/direct/mod.rs`. Git merges them without a conflict, which says nothing about whether they work together:

- you reuse the convex Shell construction for the mitred run, and `shellcover1` changed that construction (a picked face that would stay covered is refused; closure is asked before the aperture);
- `chamferweld1` charges a Chamfer's figures with what a weld moved (law W, in `exact.rs` and the facade), where your envelope and your end check stand.

Merge `main` as it stands when you start into the branch (`git merge main`; say which commit it was; `docs/` is `main`'s). Then, on the merged head:

- your 630 rows again: the same counts as in your report, or every row that moved, listed with why;
- the tracked roots against `main` as it now is (a new baseline on the merged `main`, since two branches have gone in);
- the engine's whole crate; the model's `chamfer_flare`, `chamfer_runs`, `chamferend`, `chamfer_weld`, `shell_documents` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`;
- the three take-outs of your section 7 once more on the merged head.

A row that welds (a Size within 0.00005 mm of a face's width) now carries law W's charge as well as yours: say whether any of your rows is in that band and what it writes.

## 3. Noted, not asked

- The 59 triangle volumes outside their doubt, all Fillets on a cylinder cut flat, are `main`'s and stay queued (a curved section).
- The exact guard's envelope (80 allowed where 37⅓ is removed, so a wrong removal between 32 and 80 would pass) goes to the review as its own item.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A probe is bounded: every loop has a bound and every probe a CPU limit (N-688 e). No run of the app's tests, no window, no demo.

Ninety minutes. What the time does not reach is listed as not run.

## The report

`report3.md` in your folder, and your last message the same text. First: are the two app tests moved and compiled, and does the merged head hold your table. Then sections 1 and 2 in order with their tables as files beside the report, every run with its start from `date`, exit, counts and seconds, what you did not run and why, `git log --oneline` of the branch over the `main` you merged, the list of files you changed with the guards that cover them (N-551), `git status --short`, and that nothing of yours is still running.
