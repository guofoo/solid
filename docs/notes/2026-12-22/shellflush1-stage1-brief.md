# `shellflush1`, stage 1: a measurement. An exact Shell of a boss that stands flush with a sloping wall is written with a volume that is not the body's. The brief (a fresh Codex engineer, sandbox on), 2026-12-22 (decisions N-706, N-109, N-085, N-543)

You are an engineer on Solid, a CAD application in Rust (`AGENTS.md`, `docs/ARCHITECTURE.md`). This stage measures; nothing merges from it, and there is no stop on what it finds.

## What was found

Another engineer, measuring something else, met it (`notes/mitrefall1-stage1-report-codex.md`, section 6, "Separate exact fault"; its tables `notes/mitrefall1-stage1-evidence/m-exact.tsv` and `m-flush.tsv`, its probe `m-flush.rs`, the documents' recipe in `m-test.rs`).

- **The part.** A stock 160 × 140 mm at the base and 40 mm high whose four sides lean inward (a Loft to 144 × 126, slopes 0.2 and 0.175; or a wedge, slope 0.25 on one pair of sides). On its top a boss 8 mm wide and 12 mm high whose outer wall is vertical and starts on the top edge of a sloping side: flush with it. A Shell, opened as the recipe in `m-test.rs` opens it (its layout `flush`).
- **What is written.** The exact kernel builds it and its checks pass. Properties writes the volume at a step of 0.001 mm³ with a doubt of 6e-9:

| Stock | Wall | By planes, mm³ | Written, mm³ | Over, mm³ |
| --- | ---: | ---: | ---: | ---: |
| Loft | 0.05 | 2098.792753 | 2099.787283 | 0.994 |
| Loft | 3.95 | 155037.823876 | 155037.950532 | 0.127 |
| Wedge | 0.05 | 2188.966988 | 2190.176864 | 1.210 |
| Wedge | 3.95 | 161651.174190 | 161651.174190 | 0 |

- **What is seen on the body.** The part is symmetric across y = 0. The inner seam where the boss's moved wall meets the moved slope is not: on the Loft at 0.05 it ends at (71.950000, −3.95, 39.995049) on one side and at (71.959010, 3.95, 39.950000) on the other. The stock without the Shell agrees with the planes to the last digit. Even where the figures agree (the wedge at 3.95) the display's triangles are asymmetric.
- **Not known:** whether the fault is in the offset's construction, in how the moved faces are trimmed against each other, in the volume's integration over a face that is trimmed wrong, or in the tessellation alone; and why the Shell's own checks (`shell_wrong`, `shell_check::verify`, `crossed`) pass it.

The path: `crates/engine/src/exact.rs` (around lines 380 to 397 and 753) takes the worker's volume and face areas; the facade is `vendor/csg_brep_model/src/ops.rs`, `shell` and `shell_brep_simple`, with `ops/shell_check.rs`; the offset is the kernel's, `vendor/csg_brep/src/offset/`.

## Measure

1. **The smallest part that shows it.** Start from the documents above and take away: the Loft for a single sloping face on a box; the boss for a step; the flush edge moved 0.001, 0.01, 0.1 and 1 mm in and out; the slope from 0.01 to 1; the wall from 0.01 mm to near closing; the boss's width and height; the opening on another face, and none. For each: exact or not, the written volume and area, the figure by planes, the seam's ends on both sides. Say which ingredient is needed: the flush edge, the slope, a corner where four faces meet.
2. **The class around it.** The same corner made other ways: a Rib that ends flush with a sloping wall, a pocket whose wall is flush with a sloping wall from inside, a Draft on one face of a stepped block, two sloping faces of different slope meeting a vertical one, a Chamfer in place of the slope, a cylinder's boss flush with a slope. And the mirrored part, to see whether the wrong side follows the geometry or the order of the faces. Count: exact and right, exact and wrong (by how many steps), not exact.
3. **Where it goes wrong.** On the smallest part, compare the body built with the body by hand, face by face: each inner face's surface, its outline's vertices against the intersections of the three moved planes that meet there, its area against the hand area. Is each vertex where three moved planes meet? If one is not: which step put it there (the offset of the faces, the extension, the trim, the merge), with the function and the line. Then the same body's volume by three ways: the kernel's integrator, the sum over its own tessellation, the hand figure. Which two agree?
4. **Why the checks pass it.** What `shell_check::verify`, `shell_wrong` and `crossed` measure on this body and why none refuses it. What is the smallest check that would: every inner vertex lies on the moved surfaces of the faces that met at its parent, to the tolerance the others use?
5. **Trials,** each a commit of its own named as a trial, each measured on the rows of items 1 and 2 and on the tracked parts:
   - **K, in the kernel:** the smallest change that builds the seam right. What it costs elsewhere: the kernel's tests, the facade's crate, `tools/gate/volumes.sh`.
   - **F, in the facade's check:** the check of item 4, so that such a body is refused as exact and the engine falls back as it does for any refused Shell. What is then written for these rows (the triangles' body and its figure against the planes), and which Shells of the 109 tracked ones and of the facade's tests it refuses that are right.
   - **D, in the doubt:** only if the displacement can be bounded from the build: say whether it can.
6. **What moves.** Under each trial: the 109 tracked Shells (`notes/mitrefall1-stage1-evidence/m-shells.tsv` lists them), the 39 bodies of `tools/gate/volumes.txt`, every test that pins a figure that changes. List them; change none outside your trial commits.
7. **What you recommend,** and what stays open.

## Where and how

- Your worktree is on a new branch, `shellflush1`, cut from `main`. Probes are tests under the facade's or the model's `tests/`, or programs in your folder. A trial change under `vendor/` is a commit of its own. Nothing else in product code changes.
- Each cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. A program you write keeps to four threads; every loop has a bound and a probe has a CPU limit. A run of more than a minute says in the report how long it took.
- An exact build is asked with `MeshEngine::build_within` and 120 s of CPU.
- The facade's tests: `cargo test --release --offline -p makepad-csg-brep-model`. One of its tests waits out a deadline by design and looks idle for fifteen minutes.
- The kernel's own tests are run in a copy of `vendor/csg_brep` in your folder with the workspace's local dependency paths restored (the engineer before you did it so; say how you did).
- The app is not built, started or tested in this stage. `patch` is an alias that fetches from the network in this shell: use `git apply`.

## The report

`report.md` in your folder, and the same text as your last message. First the answer in a paragraph: what is wrong, where, and which trial you would build. Then items 1 to 7 with their tables beside the report, every run with its start from `date`, exit, counts and seconds, what you did not run, `git log --oneline main..HEAD`, `git status --short`, and that nothing of yours is still running.
