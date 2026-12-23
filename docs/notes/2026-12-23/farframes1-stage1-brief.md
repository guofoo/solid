# `farframes1`, stage 1: every feature made far from the origin and read at home, on both routes, from the code's own lists. A measurement that leaves its table as a test. The brief (Codex, fresh), 2026-12-23 (decisions N-650, N-676, N-681, N-701, N-103, N-543)

You are a fresh engineer on a class of fault that has had five rounds, the last three with one engineer. Each round repaired the steps on a list made by hand, and each review found steps the list did not have. You are asked to make the list from the code, measure every row of it, and leave it as a test that does not compile when the code gains a step. You are not asked to repair in this stage.

## The class

A part's figures (volume, area, centre) must not depend on where the part stands. Far from the origin the doubles are coarse: at 1,000 km a coordinate is good to about 1e-7 mm, and every step that moves, cuts or joins there loses digits. Two laws are on `main`:

- **The count** (`shellwalls1`, N-650): figures are counted where the body stands, by whatever put it there. Each step that moves or works on a body far off adds a term to the doubt the figure is written with (`crates/engine/src/finish_spread.rs`: `rounding`, `standing`, `FinishSpread`; on the exact route `moved_through` in `crates/engine/src/exact.rs`; on triangles `count_moves` in `crates/engine/src/mesh_engine.rs`). A figure written to a step it does not hold is the fault.
- **Law 1** (`shellcover1`, N-676 d): a Boolean on triangles is made where the stock is, not where the part is (`boolean_in_stock_frame` in `mesh_engine.rs`), and the move there and back is counted.

## What is known to be wrong on `main`

Review DJ (`notes/review-dj-shellwalls1-r5-report.md`, its probes in `notes/review-dj-shellwalls1-r5-evidence/`) built four with app commands (N-681 a):

1. The kernel's exact Boolean moves both operands to the middle of their common box and back (`vendor/csg_brep/src/boolean/merge/p1.rs`), which `moved_through` does not count: a 0.05 mm Shell joined to a cube 2,000 to 2,500 km away and cut free again reads 7677.595 for 7677.6.
2. A Sweep whose path stands far from its profile is counted on neither route: three steps off from 1,000 km on triangles, and a straight Sweep 45,800 km out is written with a negative volume.
3. A Loft whose first section stands far off: four steps off at 335 km, 67 at 10,000 km.
4. A Rib on triangles joins without the stock's frame and without the check: 10,000 km out the whole Rib is dropped with no word, where the exact body is right.

And one more, noted by review DQ (N-701 e; `notes/review-dq-shellcover1-report.md`, its lines on Position): a sketch coordinate is refused beyond 1e8 mm, but the Position fields take any finite number, so a person can put a body beyond 2.25e9 mm, where the flat Shell's fallback has a limit.

## Asked

1. **The list, from the code.** Every variant of `Solid` (`crates/engine/src/lib.rs`) and every variant of the exact route's `BrepOp` (the platform's `makepad_csg_graph`, as `crates/engine/src/exact.rs` uses it) has a row, written as a `match` with no wildcard arm, so that a new variant does not compile until it has a row (as `chamfersize1`'s test of ends is made, N-680). A variant that cannot stand far off (it carries no place of its own) has its row say so and why. Which variants a person reaches with which app command is a column.
2. **Each row measured**: the feature on a small part at home, with a figure by hand (plane integrals or closed forms computed in the test, never a number copied from a run); then the same part with that feature made far off and read at home: at 1 km, 100 km, 10,000 km, at the sketch limit of 1e8 mm, and through the Position fields at 1e9 and 3e9 mm. On both routes, the exact one and the one from triangles. Three ways of being far, where the feature has them: the whole part far; the feature far from its stock (a tool, a path, a second section); a part moved far and back.
3. **The verdict of each cell**: within the step or doubt it is written with; outside it (by how many steps); refused, in which words; a wrong part (a feature dropped, a body sealed, a negative volume), which is told apart from a wrong figure. Review DJ's four and DQ's note are rows of the table and must come out as the reviews found them; if one does not, say why.
4. **The cause of each cell outside**: which step works in absolute coordinates or moves the body without a term in the doubt, by file and function, and which of the two laws it breaks. Where the step is the platform's or the kernel's (neither is changed in this class), say what the engine would have to do around it: make the step where the stock is, or count it.
5. **The table as a test**, in commits of its own, generated from the lists of item 1: every cell asserts its verdict, and the cells that are wrong today are held as wrong by name and by a count, so that a repair turns the test red until the name is taken off the list. Bounded: the whole table inside ten minutes of CPU, the cells that cost more named and left to an ignored test.
6. **What you would repair first and how**, in one page: the rows grouped by cause, the smallest change for each group, what it would cost in digits near the origin (the price `shellwalls1` paid was one digit on 17 of 410 rows), and what cannot be repaired without the platform or the kernel.
7. **Nothing else moves**: you change no source outside tests in this stage. `tools/gate/volumes.sh` as recorded.

## Where you work

Your worktree is named in the header above this brief: a new branch `farframes1` at today's `main`, clean. Commit on it. Your folder is named there too; `notes/` in it holds the decisions, the common rules (read them first), and the reports and probes named above, with `shellwalls1`'s round 5 report and its go-on on the counts (what was pinned and what was not, N-681 d).

## Runs

Release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. A probe is bounded: every loop has a bound and every probe a CPU limit (N-688 e). The app, a window and the demos are not yours to run. On the head you hand back: the engine's whole crate; your table; the model's `every_tracked_part_round_trips`. The guards for the files you touch under `crates/engine/tests` and `crates/model/tests` (N-551): name them in the hand-back with the list of files you changed.

Four hours. What the time does not reach is listed as not run.

## The report

`report.md` in your folder, and your last message the same text. First: how many rows and cells, and how many cells are within, outside, refused and wrong parts, on each route, in three sentences. Then items 1 to 7 in order, the tables as files beside the report and named in it, every run with its start from `date`, exit, counts and seconds, what you did not run and why, `git log --oneline` of the branch over `main`, `git status --short`, and that nothing of yours is still running.
