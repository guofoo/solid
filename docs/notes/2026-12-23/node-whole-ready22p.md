# The Mac mini's whole run of the batch `ready22p` (`d11f1157`): green in eight stages, 2026-12-22 to 2026-12-23

Figures from a node (the Mac mini), not from this machine. Written by the architect on
2026-12-23 at 00:07 from the lease's kept files (`run.log`, `status`). One run on the box,
nothing beside it (decision N-659).

| Batch | Tree | Lease | Granted | `status` | Engine | Model | App's stage | Volumes | Demos | Kernel | Facade |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `ready22p` | `d11f1157` | L2149, ended as job J22 | 2026-12-22 21:18 | `exit=0 seconds=9862` | 556 passed (57 result lines) | 1022 passed, 4 ignored (113 result lines) | 1717 passed, 5 ignored (the app's own binary 1710 passed, 3 ignored) | 39 as recorded | 34 passed, 0 did not | 2590 passed (2 result lines) | 94 passed, 10 ignored (15 result lines) |

`whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0 kernel=0 facade=0`. All 191 result
lines are `ok`; no test failed (5,979 passed, 19 ignored), and no line of the log has
`panicked` or `FAILED`. Eight stages, since the batch changes the facade
(`vendor/csg_brep_model/src`, the one commit `77cccd31` of `chamferweld1`, read by the
architect in decision N-705).

The driver left at the facade's stage with status 5, as it does on every eight-stage run:
the facade's deadline test idles for 900 s by design, devhub calls a box with every process
idle for ten minutes hung, and hands the lease on as a job (J22). Nothing was cancelled or
sent again; `devhub job wait J22` ended with `J22 ok exit=0 9931s` at 00:03 on 2026-12-23.

The batch is `ready22k` (on `main` since decision N-717) with `chamferweld1`
(`c607aee4`: a Chamfer that welds a corner charges its figures, law W) and `shellcover1`
(`83a1d926`: a Shell whose picked face stays covered is refused, and a Shell from triangles
is built where its stock is). It was merged on this run at 00:06 on 2026-12-23 (decision
N-724, `main` = `7eafc7fc`): the merged tree differs from the tree run in `CHANGELOG.md`
alone, which is `main`'s.
