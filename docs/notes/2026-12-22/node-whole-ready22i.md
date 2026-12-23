# The Mac mini's whole run of the Shell-net batch `ready22i` (`d15961ed`): green in eight stages, 2026-12-22

Figures from a node (the Mac mini), not from this machine. Written by the architect on
2026-12-22 at 19:02 from the lease's kept files (`run.log`, `status`). One run on the box,
nothing beside it (decision N-659).

| Batch | Tree | Lease | Queued | `status` | Engine | Model | App's stage | Volumes | Demos | Kernel | Facade |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `ready22i` | `d15961ed` | L2144, then job J21 | 16:13 | `exit=0 seconds=9860` | 554 passed (57 result lines, 769 s) | 1016 passed, 4 ignored (112 result lines, 3332 s) | 1716 passed, 5 ignored (the app's own binary 1709 passed, 3 ignored, 3231 s) | 39 as recorded | 34 passed, 0 did not | 2590 passed (2 result lines, 5 s) | 94 passed, 10 ignored (15 result lines, 1470 s) |

`whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0 kernel=0 facade=0`. All 190 result
lines are `ok`; no test failed. Eight stages: the batch changes three files of the facade
(`vendor/csg_brep_model/src/ops/bernstein.rs`, `cone_net.rs`, `shell_check.rs`).

At 18:44 the node called the run idle and the driver on this machine ended with status 5.
The run was in its last stage, in the facade's
`engine::deadline_tests::a_worker_that_never_replies_times_out_and_receives_no_more_jobs`,
which waits out a deadline by design (decisions N-384, N-658). Nothing was cancelled and
nothing was sent again: the lease went on as job J21, which ended `ok exit=0` after 9,916 s
at 18:59, and the kept files came back then.

The batch is `main` with `shellnet1` (`02d16f37`: the Shell check's proof of a stored
net's distance and direction over the whole face) on the batch of four before it. It was
merged on this run (decision N-708, `main` = `a6afd0d5`): the merged tree differs from the
tree run in `CHANGELOG.md` alone, which is `main`'s.
