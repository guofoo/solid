# Review DO: `shellnet1` (`02d16f37`) on today's `main`: the Shell check bounds the net the kernel stores. The brief (agy), 2026-12-22 (decisions N-587, N-671, N-085, N-101, N-635, N-693)

You review code you did not write. You change no product code and commit nothing: you write probes, tables and a report. Your first line is the verdict, "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. A fault that `main` has too, the same, is listed apart and is not a finding against this branch.

Two hours. Do the items in their order; what the time does not reach is listed at the end as not run.

## What it is

A Shell hollows a body. Before an exact Shell is published, a check in the facade (`vendor/csg_brep_model/src/ops/shell_check.rs`) certifies each face of the result against the face it was offset from: within 1e-6 mm and 1e-10 rad, over the whole face and not at sample points (law V, decision N-587).

For a face that is a surface of revolution standing on a cone (the bevel a Chamfer leaves on a round post), the check measured the revolution's generator curve. The kernel also stores a net for that face, a rational spline surface, and it is the net that is differentiated. The net's normal was tested at the middle of the face only. An earlier review measured four posts sketched 262 m to 3.5 km out whose inner bevel's net stands 1.2e-10 to 4.5e-10 rad off: right bodies, over the figure the check names, and passed.

Ruled (N-671): those four are right to be exact, because doubles that far out cannot hold a 0.33 mm wide face closer. The law is: a face is allowed `1e-10 rad` and what the spacing of doubles at its place can turn it by over its own width; a face whose net differs by more, anywhere on it, is refused.

The branch is two commits on `main`'s code:

- `0d08f735`, under `vendor/` alone: a new file `ops/cone_net.rs` (a proof in interval arithmetic that the stored net lies within a distance and an angle of a cone, over every knot span clipped to the face's box), `ops/bernstein.rs` made generic so the proof can run on intervals, and three calls in `ops/shell_check.rs`: the new proof for the shell face (`rev_bound_against_cone`) and for a parent face that is a cone primitive (`build_parent_ref`), and the proof the file already had for a spline against a cylinder, now asked of a parent that is a cylinder primitive. Both kinds of parent were taken as exact before.
- `02d16f37`: one test added to `crates/engine/tests/shell_far.rs`, 22 posts far out with the route each takes, its wall and its figures by hand.

The engineer's report is `notes/shellnet1-report-codex.md`, with its tables in `notes/shellnet1-evidence/`.

The architect has read the `vendor/` commit line by line and found it sound as mathematics: the interval type rounds outwards and poisons on anything not finite; the spans are cut by blossoming; the normal is `W³ (H/W)_u × (H/W)_v` in homogeneous coordinates; it is compared with a polynomial that is within `|s| (ρ − L)²` of the cone's scaled normal; positive coefficients carry the bound over the patch. Every call adds a refusal or a charge, so nothing is exact on the branch that `main` refuses. That reading is not yours to repeat. Yours is to break it with bodies and nets.

## Two trees

Your worktree is the trial, `463fbd0c`: today's `main` with the branch. The second worktree is `main`, `a825dcd5`. They differ in the four files above.

## Asked, in this order

1. **A wrong net must fail.** In facade tests of your own (the file's test module shows how: `bevel_at`, `face_nurb`, `get_or_create_gw_nurb`, `cpt_mut`, `verify`), on a right generator, change the stored net and ask `verify`. Each of these just over the limit and just under it, at the origin and 262,160 mm out on Y:
   - a tilt along the meridian at a control row that is not the seam (the engineer moved the seam rows only);
   - a twist about the axis (a control row turned by a small angle);
   - one weight changed;
   - one inner control point pushed off the cone, so that the distance and not the angle is over;
   - the net's orientation reversed (its normal pointing into the material);
   - a coordinate that is not a number, and a weight that is zero or negative.
   A wrong net that passes is a finding. Say for each what refused it.
2. **The take-outs.** Each of the three calls out alone: the engineer's tests red (which, one panic line each), restored, green.
3. **Nothing exact is lost that should be exact.** The check is stricter now for every Shell with a cone or a cylinder in it. On both trees, documents of your own through `MeshEngine::build_within` with 120 s of CPU, not the engineer's 109 and 54: posts, cones (several slopes, a nearly flat one, a nearly straight one), a countersunk Hole, a Chamfer and a Fillet on a round rim, a Revolve with a slanted line; Shell walls from 0.05 to 5 mm; at the origin, 1 m, 1 km and 100 km out on each axis and on the diagonal; turned by 30° and by 37.3° about X. At least 150 rows. For each: exact or not on each tree, and the figures. A row exact on `main` and not on the trial is listed with its reason; say whether the body `main` wrote was right (against the figure by hand or a build in triangles within its doubt).
4. **A narrow face far out.** The allowance is one spacing over the face's width, so a very narrow face far away is allowed a large angle. Build Shells whose bevel is 0.01, 0.001 and 0.0001 mm wide, 10 km and 1,000 km out, with walls of 2 and 20 mm: is every figure the trial writes within its written step of the figure by hand?
5. **The engine's new test.** Its figures by hand again (3314.982918 mm³ and 3462.309258 mm² for the post of radius 12, height 20, Chamfer 1.5, wall 2, open at the bottom). Is each of the 22 routes what the law gives, or what the output was? Two of them explained from the code.
6. **The cost.** CPU time (not the clock) of ten Shell builds on both trees, with the largest ratio.
7. **Runs and windows.** On the trial: the facade's whole crate (`cargo test --release --offline -p makepad-csg-brep-model`, about forty minutes: start it early and do not run anything beside it), the engine's whole crate, the model's `shell_documents`, `shell_walls` and `chamfer_runs`, `tools/gate/volumes.sh`, the app's `mass_properties::` and `export::` and the 25 filters of `notes/app-source-guards.txt` (the engineer could not run the app's tests). In hidden windows on both trees: the post sketched 262,160 mm and 3,500,000 mm out on Y, with the Chamfer and the Shell: what Properties shows on each tree.

## Runs

The rules of `notes/common-rules.md` hold. Each cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. A program you write keeps to four threads and every loop in it has a bound; a probe row that takes more than a few minutes of CPU is cut and said.

The count before any run of the app's tests, read in a call of its own:

```sh
ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'
```

Start one only on a count of 0 or 1; otherwise wait and count again.

The app is started only hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a file path, and `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` of your own. It is stopped with the remote client's `quit`, never with a signal: no `kill` and no `pkill` in any form. `solid --help`, `solid` alone and any unknown flag open a window on the owner's screen: never run them. Never press Open, Import STEP, Save As, Export STL or Export STEP, and never Save a document without a path. `patch` is an alias that fetches from the network in this shell: use `git apply`. A test takes its folder from `TempPlace`.

Not owed: the kernel's own crate, the model's whole crate and the demos. They run on another machine.

## The report

`report.md` in your folder, written as you go, and your last message the same text. The verdict first. Then each finding with the recipe that shows it, what both trees show and the figure by hand. Then items 1 to 7 in order, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, every window with how it was ended, every probe you did not run and why, `git status --short` of both worktrees, and that nothing of yours is still running.
