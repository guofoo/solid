# The Mac mini's whole run of the batch `ready22s` (`28e2667e`): green in eight stages, 2026-12-23

Figures from a node (the Mac mini), not from this machine. Written by the architect on
2026-12-23 at 02:58 from the lease's kept files (`run.log`, `status`). One run on the box,
nothing beside it (decision N-659).

| Batch | Tree | Lease | Granted | `status` | Engine | Model | App's stage | Volumes | Demos | Kernel | Facade |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `ready22s` | `28e2667e` | L2150, ended as job J23 | 2026-12-23, about 00:04 (9,931 s before its end at 02:49) | `exit=0 seconds=9931` | 557 passed (57 result lines) | 1034 passed, 4 ignored (115 result lines) | 1717 passed, 5 ignored (the app's own binary 1710 passed, 3 ignored) | 39 as recorded | 34 passed, 0 did not | 2590 passed (2 result lines) | 97 passed, 10 ignored (15 result lines) |

`whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0 kernel=0 facade=0`. All 193 result
lines are `ok`; no test failed (5,995 passed, 19 ignored), and no line of the log has
`panicked` or `FAILED`. Eight stages, since the batch changes the facade
(`vendor/csg_brep_model/src/ops.rs`: `shellcorner2`'s commit `338f1a44`, read by the
architect in decision N-716, with its tests in `b525d8ad`).

The driver left at the facade's stage with status 5 at 02:35, as it does on every
eight-stage run: the facade's deadline test idles for 900 s by design, devhub calls a box
with every process idle for ten minutes hung, and hands the lease on as a job (J23). Nothing
was cancelled or sent again; `devhub job wait J23` ended with `J23 ok exit=0 9988s` at
02:49:47.

The batch is `ready22p` (on `main` since decision N-724) with `mitrefall2` (`a54c2db2`:
law M, a flat body's Shell is built by its face planes with every corner verified, or
refused) and `shellcorner2` (`8985c1e0`: a Shell's inside corner between two flat faces is
sharp whatever other faces the part has). It was merged on this run at 02:52 on 2026-12-23
(decision N-733, `main` = `1a39d716`): the merged tree differs from the tree run in
`CHANGELOG.md` alone, which is `main`'s.
