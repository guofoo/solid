# `shellnet1`: the Shell check charges the angle with what a net can hold where it stands. The brief (a fresh Codex engineer, sandbox on), 2026-12-22 (decision N-671)

You are an engineer on Solid, a CAD application in Rust (`AGENTS.md`, `docs/ARCHITECTURE.md`). The work is in the facade, `vendor/csg_brep_model/src/ops/shell_check.rs`: the check that certifies an exact Shell before it is published. Every change under `vendor/` comes as commits of its own and is read by the architect before it merges.

## What is there

The module's first lines say what it certifies: the supporting surfaces of a Shell. For a face that is a surface of revolution against a cone, `rev_bound_against_cone` measures the revolution's stored generator (`rev.gen_curve()`), every control point, against one cone, for the parent face and for the shell face; the cone stands on the revolution's stored axis (`rev.position()`). Distance is bounded over the whole face and the rounding of the evaluation is charged in distance (`plane_eval_round` for a plane, and what the module's comments call `d_round`). The face as it is evaluated is tested at its middle, point and normal (`point_within`, 1e-6 mm and 1e-10 rad).

## The gap

The normal of the face as it is evaluated is not bounded away from the middle. Review CQ measured it (`notes/review-cq-shelldrop1-fourth-read-report.md`, its finding; tables and programs in `notes/cq4/`):

- A post of radius 12 and height 20 with a 1.5 mm Chamfer on its top rim and a 2 mm Shell open at the bottom, sketched 262,144, 262,160, 500,000 and 3,500,000 mm out on Y, is exact, at the figures by hand (3314.983 mm³, 3462.309 mm²) and with the wall right.
- The normal of the inner bevel's rational net, evaluated in 60 digits, differs from the parent's by 1.18e-10, 1.18e-10, 1.61e-10 and 4.54e-10 rad: above the 1e-10 the check names.

Ruled (N-671): those four are right to be exact. The inner bevel is 0.33 mm wide; doubles are 5.8e-11 mm apart at 262 m and 4.7e-10 mm apart at 3.5 km; a net there cannot hold its normal closer than about 1.8e-10 and 1.4e-9 rad, and all four are under that. What is wrong is that the check says 1e-10 and does not hold it: a net tilted by more than its place explains would pass as well, anywhere away from the middle.

## What is asked

1. **What the net is.** Say where the kernel makes the net that is evaluated for such a face, from what, and by how much it can differ from the stored generator turned about the stored axis: by rounding alone, or by more (a face read from a file, a face a Boolean or a blend rebuilt). Show it on the four posts and on three other bodies of your choice, with the figures.
2. **The law.** The angle the check allows a face is `1e-10 rad` and what the spacing of doubles at the face's place can turn it by over the face's own width, charged as the distance is charged and not left out. A face whose evaluated normal differs from its support's by more than that, **anywhere on the face**, is refused. The bound is a proof over the whole face (control points, hodographs), not samples. The module's first lines say what is certified after your change, in words a reader can check against the code.
3. **The other faces.** The same question for every kind of support and of shell face the check accepts (`SurfaceType`, `RefSurface`, and the whole-face proofs for a spline and for a revolution): where is the evaluated face's normal bounded over the whole face, and where only at its middle? A list, each with its line. Those that have the gap get the law; one that cannot is said, with why.
4. **Tests**, in the facade and through the engine's door (`crates/engine/tests/shell_far.rs` is the table of Shells sketched far out):
   - the reviewer's four places and beyond, on Y, on X and on the diagonal, out to where the check refuses for distance: volume, area and wall against the figures by hand, and the net's normal against your bound, computed more exactly than in doubles (say how);
   - a net made wrong by hand on a right generator, tilted just over the bound and just under it, at the origin and far out: refused and accepted. If the kernel cannot hold such a face, say so and show the nearest thing that can be built;
   - red with your change taken out: which rows, and one panic line.
5. **Nothing lost.** Every tracked part with a Shell (109) and `shell_far`'s 54 rows: route and figures before and after, each change named. `tools/gate/volumes.sh`. The ten rows of review CQ's third read and the seven posts that became exact stay exact.

Not asked: the quick path's cone, sphere and torus arms (`lawvarms1`), the covered opening (`shellcover1`), the Shell's corners (`shellcorner1`).

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` in the environment of every cargo command, one at a time, in the foreground: the kernel's tests (`cargo test --release --offline --manifest-path vendor/csg_brep/Cargo.toml`), the facade's (`-p makepad-csg-brep-model`), the engine's whole crate, the model's `shell_documents` and `shell_walls`. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A program of yours keeps to four threads. No app and no window: the `solid` binary has no `--help`, and with it, alone or with a flag it does not know it opens a window on the owner's screen; do not start it. `patch` is an alias that fetches from the network in this shell: use `git apply`. The app's tests are not yours to run: say which of them read a Shell's route or figure.

## The report

`report.md` in the folder beside your prompt, and your last message the same text. First, in a paragraph: what the net is, the bound, and what it refuses that passed before. Then items 1 to 5 with their tables (as `.tsv` beside the report), every run with its start from `date`, exit, counts and seconds, what you did not run and why, the commits under `vendor/` listed apart from the rest, `git status --short`, and that nothing of yours is still running.
