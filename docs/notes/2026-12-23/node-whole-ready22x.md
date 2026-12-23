# The Mac mini's whole run of the batch `ready22x` (`45128299`): green in six stages, 2026-12-23

Figures from a node (the Mac mini), not from this machine. Written by the architect on
2026-12-23 at 05:31 from the lease's kept files (`run.log`, `status`). One run on the box,
nothing beside it (decision N-659).

| Batch | Tree | Lease | Granted | `status` | Engine | Model | App's stage | Volumes | Demos |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `ready22x` | `45128299` | L2154 | 2026-12-23, about 02:52 (9,213 s before its end at 05:26) | `exit=0 seconds=9213` | 558 passed (57 result lines) | 1034 passed, 4 ignored (115 result lines) | 1719 passed, 5 ignored (the app's own binary 1712 passed, 3 ignored) | 39 as recorded | 34 passed, 0 did not |

`whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0`. All 176 result lines are `ok`; no
test failed (3,311 passed, 9 ignored), and no line of the log has `panicked` or `FAILED`.
Six stages: the batch changes nothing under `vendor/` over the tree of the run before it
(`ready22s`, eight stages, `node-whole-ready22s.md`).

The batch is `ready22s` (on `main` since decision N-733) with `rebuildsay1` (`20f88467`:
Properties offers Rebuild beside the reason when the exact worker could not start or
stopped, and the button's width is taken from the button). Its review, DX, was clean
(decision N-731). It was merged on this run on 2026-12-23 (decision N-742): the merged tree
differs from the tree run in `CHANGELOG.md` alone, which is `main`'s.

The run took 2 h 34 min against a measured 2 h 17 min for this kind of run.
