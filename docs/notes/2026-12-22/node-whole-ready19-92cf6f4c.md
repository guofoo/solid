# The Mac mini's whole run of the batch `ready19` (`92cf6f4c`: `main` with `shelldrop1`, `propswrap1` and `chamfersize1` round 9): red, 2026-12-22

Figures from a node (the Mac mini), not from this machine. Written by the architect on
2026-12-22 at 09:00 from the lease's kept files (`run.log`, `status`). Lease L2138, eight stages,
granted 06:24; its driver left at 08:37 at the facade's deadline test ("hung?", by design) and
the lease went on as job J20, which ended at 08:51. Nothing was cancelled or resubmitted.

`status`: `exit=1 seconds=8783`.
`whole: engine=101 model=0 app=101 build=0 volumes=0 demos=0 kernel=0 facade=0`

| Stage | Result |
| --- | --- |
| Engine's crate | **did not compile** (its lib's tests): no test of the engine's ran |
| Model's crate | 999 passed, 0 failed, 4 ignored |
| App's crate | **1692 passed, 2 failed**, 5 ignored (the app's binary: 1685 passed, 2 failed, 3 ignored, 3188 s) |
| Build | 0 |
| Volumes | 39 bodies compared, all as recorded |
| Demos | 34 passed, 0 did not |
| Kernel's crate | 2590 passed, 0 failed |
| Facade's crate | 90 passed, 0 failed, 10 ignored (the lib's 37 in 900 s: the deadline test) |

## What was red

Each is where one side of the batch meets another change, and none was seen by an engineer
or a reviewer, because no one of them had the tree of all sides.

1. **The engine's lib tests do not compile** (`crates/engine/src/mesh_engine.rs:1597`, error
   E0004): `chamfersize1`'s test
   `every_end_of_a_chamfers_exact_attempt_is_taken_by_the_chain_or_kept_as_on_main` matches
   on every end of an exact attempt, by design without a wildcard ("a variant added without
   its row here does not compile"), and `main` gained two ends with `workerfinal1`
   (`Approximation::WorkerStart`, `Approximation::WorkerStopped`). With one target not
   compiling, cargo ran none of the engine's tests. The engineer of `shellwalls1` met the
   same thing in its merge and put both ends in the list (`70f82d45`).
2. **`mass_properties::settle::every_engine_approximation_reason_is_in_the_settle_table`**
   (`app/src/mass_properties/settle.rs:452`): "engine approximation reasons missing from
   SETTLE_OUTCOMES: Approximation::WorkerStart, Approximation::WorkerStopped". The guard is
   `propswrap1`'s and the two ends are `workerfinal1`'s, merged into `main` after
   `propswrap1`'s trial for its review was cut.
3. **`refresh::tests::approx1::table_shaft_pattern_at_5`**
   (`app/src/refresh/tests/approx1.rs:180`): four cells (Open, TypedNear, UndoBack, Redo)
   read "about 60 x 28 x 28 mm, about 28000 mm3 (approximate: The exact body was not taken
   (the exact kernel could not verify this shape), so the Chamfer is cut at its size in
   triangles on the exact body before it.)" where the record
   (`app/src/refresh/tests/approx1/cells.txt`) holds "(approximate: the exact kernel could
   not verify this shape)". The four agree with one another, which is that table's rule;
   the record holds `main`'s words for an end that `chamfersize1` round 9's chain now takes.

## What it decides

Nothing merges on this run. The kernel's and the facade's crates are green on this
`vendor/`, which is also `ready19m`'s and `ready20b`'s.
