# The Mac mini's whole run of the batch of three `ready22f` (`f2009a8f`): green, 2026-12-22

Figures from a node (the Mac mini), not from this machine. Written by the architect on
2026-12-22 at 16:16 from the lease's kept files (`run.log`, `status`). One run on the box,
nothing beside it (decision N-659).

| Batch | Tree | Lease | Queued | `status` | Engine | Model | App's stage | Volumes | Demos |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `ready22f` | `f2009a8f` | L2143 | 13:54 | `exit=0 seconds=8201` | 553 passed (57 result lines, 756 s) | 1016 passed, 4 ignored (112 result lines, 3325 s) | 1716 passed, 5 ignored (the app's own binary 1709 passed, 3 ignored, 3225 s) | 39 as recorded | 34 passed, 0 did not |

`whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0`. All 173 result lines are `ok`;
no test failed. Six stages: the batch changes nothing under `vendor/`.

The batch is today's `main` with `focusheld1` round 3 (`980d2d29`), `exactdoubt1` stage 4
with `centretiny1` (`13e18960`) and `ribdraft1` (`c981bf7a`). It was merged on this run
(decision N-697): the merged tree differs from the tree run in `CHANGELOG.md` alone, which
git joined from the two sides.
