# `shellcorner1`, stage 1: a measurement. The brief, 2026-12-22

A Shell's cavity is sharp at an inside corner when every face of the part is flat, and rounded there as soon as the part has one curved face anywhere. Measure what it takes to make it one rule. Nothing merges from this stage.

## The seam, on `main`

- `needs_planar_mitres` (`vendor/csg_brep_model/src/ops.rs:631`) decides it for the whole body. `ops::shell` asks the kernel's offset to meet the offset planes at a re-entrant edge (`extend_convex_edges: true`) only when every face of the stock is planar and one edge is re-entrant. With any curved face it takes the rolling offset, and the cavity's corner along that edge is a cylinder with the wall as its radius.
- What a person sees (`CHANGELOG.md`, "Still open", `shellcorner1`; decision N-660): two chambers of 20 × 20 mm joined by a neck of 10 × 2 mm, extruded 10 mm, a Shell of 2 mm open at the top. All flat, the cavity stops square at the neck: 4104 mm³ by hand, and built from triangles, since the exact kernel "could not offset the shell walls inward by 2 mm". With a 2 mm Hole through one chamber it is exact and rounded at the neck's mouths: 4296.002 mm³, where square corners would give 4298.779.
- How it was found: `notes/review-cq-shelldrop1-report4.md`. Kernel commit `ad86991e` (`vendor/csg_brep/src/offset/offset_executive/p2.rs`) is what lets the rolling route drop a region the walls close.

## The law proposed

The wall of a Shell is the part's faces moved inward, and an inside corner is where two moved faces meet: sharp, whatever other faces the part has. That is what SolidWorks builds. The owner has been told and may rule otherwise; the measurement does not wait for it and has no stop on what it finds.

## Measure

1. **The map today.** A table of real stocks under the code as it is.
   - Stocks: an L, a U, a T, a stepped block, a cross, the two chambers with their neck. Each all flat, and each with one curved face: a Hole far from the corner, a Hole within one wall and within two walls of it, a Fillet on an outer edge, a round boss, a rounded end.
   - Re-entrant edges that are not between two planes: where a round boss meets a plate (a plane and a cylinder), and where two cylinders meet.
   - Walls of 0.5, 1 and 2 mm and one near the limit; no face open, one, two.
   - For each row: the route taken; exact, or refused and with which words; the volume against two hand figures, the sharp law's and the rolled law's; what stands along the corner in the body built (a sharp edge, or a cylinder of the wall's radius); CPU seconds. Say how each hand figure is got.
2. **The same rows with mitres asked whatever the faces.** Force `extend_convex_edges: true`, by a switch that only a test can set or by a trial commit of its own. For each row: exact or refused, and where in the kernel; right or wrong against the sharp figure; what `shell_check` says of it; CPU seconds. Above all the row a person meets: a flat inside corner with a Hole somewhere else.
3. **Per edge or per body.** Read what the flag does in the offset (`vendor/csg_brep/src/offset/offset_executive/p1.rs`, around lines 1297, 1335, 1854 and 2480). Can one edge be mitred and another rolled in one offset? If not, what would it take, and is it a facade change or a kernel one?
4. **The neck.** The all-flat two chambers are refused by the mitred route and fall to triangles. Why, at which step, and what is the smallest change that lets the mitred route drop the closed region as `ad86991e` lets the rolling route do it? Does the forced mitre build the drilled neck, and to which figure?
5. **What would move.** Under the law proposed:
   - of the tracked parts that hold a Shell and of the 39 bodies of `tools/gate/volumes.txt`, those with a curved face and a re-entrant edge: list them, with the volume before and after wherever the forced mitre builds them;
   - every test that pins a rolled figure or the rolled route, found by search through `vendor/`, `crates/`, `app/`, `demos/` and `tools/` (4296.002 is one: `export::step::step_writes_the_drilled_neck_shell_exact`). List them; change none.
6. **What you recommend.** How stage 2 would be built: which function decides, the rule per kind of edge (two planes; a plane and a curved face; two curved faces; a smooth edge), what it costs, what is at risk, what stays open. If the measurement says the rolled corner must stay for some kind of edge, say which and why.

## Where and how

- Your worktree is on a new branch, `shellcorner1`, cut from `main`. Probes are tests under the facade's `tests/` or programs in your folder. A trial change under `vendor/` is a commit of its own, named as a trial. Nothing else in product code changes.
- Each cargo command with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, in the foreground. A program you write keeps to four threads. A run of more than a minute says in the report how long it took.
- The facade's tests: `cargo test --release --offline -p makepad-csg-brep-model`. One of its tests waits out a deadline by design and looks idle for a while.
- With a trial change in: `tools/gate/volumes.sh`, to see which of the 39 move.
- The app is not built, started or tested in this stage.

## The report

`report.md` in your folder, and the same text as your last message. First the answer in a paragraph: can the law be built, where, and at what cost. Then the two tables, items 3 to 6, every run with its start from `date`, exit, counts and seconds, what you did not run, `git log --oneline main..HEAD`, `git status --short`, and that nothing of yours is still running.
