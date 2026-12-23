# `loftmatch1`, round 8: the join with the batch that carries the Shell's law 1 and law M, then the far rows and the owed runs. The message to the branch's Opus engineer, 2026-12-23 (decisions N-688, N-676, N-706, N-724, N-722, N-728, N-679, N-101)

loftmatch1: what held your branch is repaired on `main`. The join is yours, and it meets a second law that came in while you waited. This message describes that other side and gives the ruling for where the two meet.

It is 2026-12-23. Your hand-back of 2026-12-22 11:02 is saved as `docs/notes/2026-12-22/loftmatch1-merge-round4-report-opus.md` on `main`; decision N-688 is my reading of it. Your worktree is as you left it: `/Users/edwardtan/git/solid-new/.worktrees/new/agyB`, branch `loftmatch1`, head `892efd70`, clean. Your folder is as before.

## Where things stand

- **Law 1 is on `main`** since 00:06 today (the batch `ready22p`, decision N-724; `shellcover1`, N-676 d): a Boolean on triangles is made where the stock is, not where the part is. The Shell from triangles is built in the stock's frame and moved back, so the sampled route no longer sees the absolute coordinates. That is the repair N-688 (b) named for your fourteen rows 1e8 mm out.
- **On top of it, the batch `ready22s` (`28e2667e`)** is on the node now and merges on its whole run (N-722). It adds `mitrefall2`, which is **law M** (N-706 b), and `shellcorner2`. Its code over `main`'s is `shell.rs`, `shell/mitres.rs`, three lines of `mesh_engine.rs`, the facade's `ops.rs` and tests.
- **You join `28e2667e`**, not `main`, so that the join is made once (N-679: the one handed back second merges the other). If the node's run of that batch is not green, I tell you what moved.

## What meets, by `git merge-tree`

Two files, five hunks. Everything else merges by itself.

**`crates/engine/src/mesh_engine.rs`, one hunk**, in the finish on an edge: the batch returns early through `chamfer_chain` for a Chamfer whose body has exact stock (`engine.exact_stock(body, stop)?`), and your side carries a Loft's saved picks on the triangle route (`carried_picks`, N-482). Both stand, the early return first.

**`crates/engine/src/shell.rs`, four hunks**, all in `exact_shell`:

1. *The entry.* The batch has `if supported { if let Some(mut body) = direct::build(mesh, t, open, stop)? {`, and you have `flat_loft` with `direct::resolved(mesh, t)` before `direct::build`. On the batch `direct::build` returns `Result<Option<TriMesh>, BuildError>`: a builder that found air and proved it unreachable refuses ("A picked face is still covered. Try a thinner wall or choose another opening.") and no longer falls to the erosion. `direct::resolved` now takes the stock's rounding and the wall (`resolved(rounding, t)`), and the far refusal you extended to a flat Loft stands apart, in `check_resolution(solid, mesh, t)`, for `known_planar(solid)` alone; `exact_shell` is handed `stock_rounding`. After a decline by the direct builders the batch refuses a stock whose rounding is over `direct::PLANE_TOLERANCE` (`verify::failure()`), before any fallback.
2. *`let mut difference = Construction::Difference …` against your `let mut measured = false;`*, and
3. *the cavity of a flat body.* The batch no longer erodes first. It asks `mitres::cutter(mesh, t, &opened, stop)`: `Offset::Cavity` is the cavity by the face planes moved in, each corner verified, and it is the Shell. On a decline the erosion (`wall_layers`) is built only so that the placement and closure checks can speak, and the build is then refused as `Construction::Unverified`: "The shell's inner corners could not be verified. Try a thinner wall or change the shape near the corners." (`mesh_engine.rs`, after `check_volume`). Why it refuses: of 475 eroded bodies that the cutter declined, 444 missed their hand figure (N-706 b). Your side has, in the same place, the erosion with `measured` for a Loft joined anew.
4. *The return.* The batch maps the node through `difference`; yours evaluates and asks `walls_hold`, and hands a Loft whose walls do not hold to the sampled route.

After every construction but the direct one the batch runs `verify::fallback`, `closed` ("The shell walls do not close…"), `aperture::check` and `check_volume`.

## Ruled (decision N-728)

1. **Law M stands for every flat body, a Loft among them: an erosion is never published as the planes' offset.** The line of yours that kept the erosion with the planar claim for whatever is not `measured` goes with the batch's side. A Loft built as before (law J g) is a flat body of the batch: the cutter, or the refusal.
2. **A flat-faced Loft joined anew** is asked in this order: your direct route, your stack, then the cutter. A cavity from the cutter is the Shell, by planes.
3. **Where the cutter declines on a Loft joined anew**, your arm stands: the erosion measured (`walls_hold`, the wall's tag, the doubt), and the sampled route where the walls do not hold. **On one condition, which you measure:** on every row where that arm writes a figure, the figure holds the row's hand figure within the doubt it is written with. The rows are your sweep's and the Lofts of law M's matrix (`crates/model/tests/shell_mitres`, whose hand figures are plane integrals that read no triangle). If one row does not hold, `walls_hold` is not a verification in law M's sense, and the head has **arrangement S**: a decline goes straight to the sampled route, for every such row. You say which arrangement the head has and the count that decided it. No threshold is moved to make a row hold.
4. **The far refusal** for a flat Loft: kept, where the batch keeps its own (`check_resolution`) or in `exact_shell` from `stock_rounding`, as reads better. It still refuses no document a person can make (N-688 a).

## Asked

1. **The merge**, with the conflicts resolved as ruled, as the merge commit; anything more as commits of its own.
2. **The far rows** (N-688 b): the fourteen rows 1e8 mm out first, with the L lofted to an equal L of N-688 (c), then your 1,807 far Shells as far as an hour of CPU reaches, the rest named as not measured (N-688 e). The bar: none out of step.
3. **The condition of ruling 3**, as a table: every row where the arm is taken, hand figure, written figure, doubt, holds or not; the arrangement the head has.
4. **Law M's matrix on your head:** `shell_mitres` as on the batch, to the row. A row that moves is listed with why. Are the matrix's Lofts joined anew by your `joined_anew`, or built as before? Say which, since it decides whether ruling 3 touches them.
5. **Your sweep's 4,224 rows on the merged head**, against the table of your last round: none out of step, every row that moved listed (a cavity now by the cutter where it was measured is the expected move: the figure against the hand one). Bounded as in item 2.
6. **The owed runs** (N-688 a), on the head you hand back: the engine's whole crate; the model's `loft_shells`, `shell_mitres`, `shell_corners`, `shell_documents`, `shell_walls` and `every_tracked_part_round_trips`; `tools/gate/volumes.sh`; the app's `mass_properties::` and the guards of `docs/notes/2026-12-20/app-source-guards.txt` for the files you touched.
7. **Take-outs**, each alone, one panic line each, restored, green: the repairs of your rounds as before, and the new joins: the cutter taken out of a Loft joined anew's order; `walls_hold` taken out of the arm (if arrangement S is not the head's).
8. **For the changelog**: what a person sees that changed since your last passage, in two sentences with one figure they can check, or that nothing did.

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. Every probe is bounded: a bound on every loop, and more than an hour of CPU is cut and the table handed back with the rows not measured named (N-688 e).

Before each whole-crate run and each run of the app's tests, read the machine, as your last report said three runs were started without: `uptime` (the five- and fifteen-minute averages both under 18) and `top -l 3 -n 0 -s 2` (a third or more of the CPU idle), and for the app's tests fewer than two such runs on the machine: `ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'`, read in a call of its own. If a reading forbids, read again two minutes later, and say in the report how long each run waited.

No window is needed. If you start the app at all: hidden (`MAKEPAD_HIDE_WINDOWS=1`), with `--remote`, a file path and private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, ended with the remote client's `quit`. The binary has no `--help`: `solid --help`, `solid` alone or an unknown flag opens a real window on the owner's screen.

Four hours. What the time does not reach is listed as not run. After your hand-back the branch is cut on the batch in front and read by a reviewer who wrote none of it (DF).

## The report

Your last message, whole, since it is the only copy. First: the arrangement the head has and whether a far row is out of step, in three sentences with the counts. Then items 1 to 8 in order, each table as a file in your folder and named, every run with its start from `date`, how long it waited, exit, counts and seconds, what you did not run and why, `git log --oneline 892efd70..HEAD`, `git status --short`, and that nothing of yours is still running.
