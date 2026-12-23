# The Mac mini's whole run of the batch `ready22k` (`c32e1147`): green in six stages, 2026-12-22

Figures from a node (the Mac mini), not from this machine. Written by the architect on
2026-12-22 at 21:26 from the lease's kept files (`run.log`, `status`). One run on the box,
nothing beside it (decision N-659).

| Batch | Tree | Lease | Granted | `status` | Engine | Model | App's stage | Volumes | Demos |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `ready22k` | `c32e1147` | L2145 | 18:59 | `exit=0 seconds=8254` | 554 passed (57 result lines, 779 s) | 1016 passed, 4 ignored (112 result lines, 3342 s) | 1717 passed, 5 ignored (the app's own binary 1710 passed, 3239 s) | 39 as recorded | 34 passed, 0 did not |

`whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0`. All 173 result lines are `ok`;
no test failed (3,287 passed, 9 ignored). Six stages: the batch changes nothing under
`vendor/` against the batch before it, whose eight stages ran on the same box
(`node-whole-ready22i.md`).

The batch is the Shell-net batch (`ready22i`, on `main` since decision N-708) with
`propsrows1` (`f94407c4`: the settle table of the Properties panel, four files of the
app). It was merged on this run at 21:19 (decision N-717, `main` = `8931f031`): the
merged tree differs from the tree run in `CHANGELOG.md` alone, which is `main`'s.
