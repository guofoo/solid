# Review DQ: `shellcover1` (`2a7ca175`) on the batch it stands on: a Shell from triangles is built where its stock is, and a Shell whose picked face stays covered is refused. The brief (agy), 2026-12-22 (decisions N-676, N-101, N-635, N-696)

You review code you did not write. You change no product code and commit nothing: you write probes, tables and a report. Your first line is the verdict, "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. A fault that the base tree has too, the same, is listed apart and is not a finding against this branch.

Two hours. Do the items in their order; what the time does not reach is listed at the end as not run.

## What it is

A Shell hollows a body and opens it at the faces a person picked. Where the exact kernel cannot make it, the engine builds it from triangles. Two faults were measured there (stage 1) and two laws ruled (decision N-676, item d):

- **Law 1: a Boolean on triangles is made where the stock is, not where the part is.** Far from the origin the platform's mesh Boolean left the opening covered or refused. The Shell from triangles is now built in the stock's own frame and moved back, as Hole and Chamfer already were, and the move there and back is counted in the doubt (the written step of a figure can be coarser; a figure may never be outside its doubt).
- **Law 2: a Shell whose picked face does not open into the cavity is refused**, with "A picked face is still covered. Try a thinner wall or choose another opening.", and the body before the Shell stays. A sealed body where an opening was asked is a wrong part, whatever its figures. The evidence is an aperture of area above the rounding, joined to the cavity's air; a hole of the stock's, another island or another opening is not that evidence. A check by fixed rays was tried and refused 17 good Shells; it is not the check.

The branch has no change under `vendor/` or `app/`. Over the base it changes ten files of `crates/engine/src` (`exact.rs`, `exact/recipe.rs`, `feature_refusal.rs`, `lib.rs`, `mesh_engine.rs`, `shell.rs`, the new `shell/aperture.rs`, `shell/direct/cells.rs`, `convex.rs` and `mod.rs`) and six test files (`crates/engine/tests/shell_far.rs`, `shell_flat/places/exact_volume.rs`, `shell_flat/table.rs`; `crates/model/tests/shell_documents/cover.rs`, `main.rs`, `moves.rs`).

It came in two parts:

- **Stage 2** (to `2135230e`): the two laws. Report: `notes/shellcover1-stage2-report-codex.md`, tables in `notes/shellcover1-stage2-evidence/`. What was asked: `notes/shellcover1-stage2-message.md`.
- **The go-on** (to `2a7ca175`): the base batch merged in (`2a7eb2c3`: four files resolved by hand, `exact.rs`, `mesh_engine.rs`, `shell.rs`, `shell/direct/mod.rs`), then three commits in tests. The batch brought a law of its own (the exact volume's doubt gains `4ε × reach × area`; tiny centre coordinates are rounded to their doubt) and a rounding function the two sides had each written; one is kept (`finish_spread::rounding`). Report: `notes/shellcover1-stage3-report-codex.md`, tables in `notes/shellcover1-stage3-evidence/`. What was asked: `notes/shellcover1-stage2-goon-message.md`.

The engineer could not start the app, run its tests or open a window. Those are yours.

## Two trees

Your worktree is the branch's head, `2a7ca175`. The second worktree is the base, `f2009a8f`: today's `main` with a batch of three that is in its last run on another machine and merges when that is green. They differ in the sixteen files above.

## Asked, in this order

1. **Nothing that the base builds right is lost.** This comes first. The engineer's table has 141 refusals of 620 documents (126 covered picks, 15 "unsupported curved multi-opening"), and its paired runs name 12 newly refused rows in `shell_flat` and 12 in `shell_documents`. For the 15 unsupported and the 24 newly refused: what does the base do with each? A body the base built right (the picked face open, the volume within its step of a figure by hand) and the branch refuses is a finding. Then documents of your own, not the engineer's, through `MeshEngine::build_within` with 120 s of CPU on both trees, at least 120 rows: boxes, an L, a T, a stepped block, a plate with a boss, a post, a Loft, each with a Fillet or a Chamfer on some so that the route is from triangles; one, two and three picked faces; walls from 0.05 mm to just under half the thinnest part; at the origin and 1 m, 10 km and 10,000 km out. For each row on each tree: exact, from triangles or refused; the volume; whether every picked face is open (a ray or a section of your own through each opening, on the triangles the engine publishes).
2. **Law 2 from both sides.** For three stocks of your own, find the wall at which a picked face stops opening (a pocket whose floor the wall swallows, a lip thinner than the wall, a boss that covers the pick): just under it the Shell builds with the face open and its volume by hand; just over it the Shell is refused with the sentence and the body before it stays. A covered Shell that builds, or an open one refused, is a finding.
3. **Law 1 far out.** Twenty Shells of your own from triangles at 1e6, 1e7, 1e8 and −1e8 mm on each axis and on a diagonal: each figure within its written step of the figure by hand on the branch; what the base wrote beside it. Then the same body sent out and brought back by two Moves: within its step.
4. **The limit that moved.** The go-on's report says the planar fall-back now refuses where `4ε × (reach + diagonal)` is over 0.000002 mm, which is about 2.25e9 mm from the origin, where it was about 9e9 mm on one coordinate. Build a flat-faced Shell that takes the fall-back at 1e9, 3e9 and 8e9 mm on both trees. Is anything the base built right there now refused, and with what sentence? Say whether an app command reaches such a place (a typed sketch coordinate, a Move).
5. **The merge.** Read `git show 2a7eb2c3` for the four files: is each side whole (the batch's doubt term and centre rounding; the branch's stock frame, move counts and aperture check)? Name anything of either side that is gone.
6. **The tests that were changed to fit.** Two expectations moved in the go-on:
   - `shell_far.rs`: ten post rows went from plain triangles or a refusal to the Chamfer cut at its size on the exact stock (`AtSize`). Build two of them yourself: is the body right (3314.982918 mm³ and 3462.309258 mm² by hand for the post of radius 12, height 20, Chamfer 1.5, wall 2, open at the bottom), and is the reason shown the one the engine gives?
   - `shell_flat/places/exact_volume.rs`: the test's own calculation gained a term (the Shell's landing), and 54 expected steps became coarser. Is that term owed by law 1 (a move that is made is counted), or was the test loosened? Take three of the 54 rows: the figure by hand, the figure written, the step before and after.
   - The one readable volume that changed: the moved L, 8207857.04 to 8207857.0, against 8207857.044741 by hand. Check the hand figure.
7. **The take-outs.** Each alone: the stock frame out (the far rows red), the aperture check out (covered Shells built), the count of the move out (a row red). One panic line each, restored, green.
8. **Runs and windows.** On the branch: the engine's whole crate (about 25 minutes), the model's `shell_documents`, `shell_walls`, `chamfer_runs` and `every_tracked_part_round_trips`, `tools/gate/volumes.sh`, the app's `mass_properties::` and `export::` and the 25 filters of `notes/app-source-guards.txt`. In hidden windows on both trees: a box with a pocket, shelled by clicking with a wall that covers the pick (the branch: the sentence, the row's state, the volume Properties shows; the base: what it shows); and a Shell from triangles on a part sketched 1e7 mm out.

## Runs

The rules of `notes/common-rules.md` hold. Each cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. A program you write keeps to four threads and every loop in it has a bound; a probe row that takes more than a few minutes of CPU is cut and said.

The count before any run of the app's tests, read in a call of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

Start one only on a count of 0 or 1; otherwise wait and count again.

The app is started only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own. It is stopped with the remote client's `quit`, never with a signal: no `kill` and no `pkill` in any form. `solid --help`, `solid` alone and any unknown flag open a window on the owner's screen: never run them. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document without a path. `patch` is an alias that fetches from the network in this shell: use `git apply`. A test takes its folder from `TempPlace`. A saved document is named `.solid.unchecked`.

Not owed: the kernel's and the facade's crates, the model's whole crate and the demos. They run on another machine.

## The report

`report.md` in your folder, written as you go, and your last message the same text. The verdict first. Then each finding with the recipe that shows it, what both trees show and the figure by hand. Then items 1 to 8 in order, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, every window with how it was ended, every probe you did not run and why, `git status --short` of both worktrees, and that nothing of yours is still running.
