# The Mac mini's whole run of timeoutmask1's round 4 trial (`trial/timeoutmask1-main3`, `81b275e1`), with the kernel's tests and its own tests twenty times more: green, L2110, 2026-12-20

A figure from a node (the Mac mini, the box of L2114; eight jobs and eight test threads), not from
this machine. Written by the architect at 05:39 from the lease's kept files. Queued on 2026-12-19 at
15:53, held behind eight other runs, granted on 2026-12-20 at 03:43, back at 05:38. Nothing was
cancelled or resubmitted; the driver stayed alive past its twelve hours in the queue (N-608 corrected
N-607 on that).

- `status`: `exit=0 seconds=6896`.
- My count of `run.log`: 197 result lines, all `ok`; 5,890 passed, 0 failed, 8 ignored; no
  `FAILED` line.
- `volumes: 39 bodies compared, 0 not compared, all as recorded`.
- `demos: 34 passed, 0 did not` (34 `PASS` lines).
- `whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0 kernel=0 repeat20=0`.
- The twenty repeats of the branch's own tests (`mesh_engine::tests::` by its filter, 14 passed
  each time, and `--test timeoutmask`, 4 passed each time): twenty of twenty green.

What it is for. The tree is `main` at `194525a6` with the `aboutdigits1` trial and
`timeoutmask1` at `7be6a4fc` (round 4). Its `vendor/` is the tree
`4a764122991bc3010421f3da48ce7e9ad544f127`, which is `timeoutmask1`'s own and, since the batch
was recut (decision N-609), the tree the batch of five (`ready3`) must have, byte for byte (the
gate in its brief). So this is the kernel's run for that batch's vendored code on the box whose
compiler matches the developer's (N-490). The facade's whole crate on the same `vendor/` tree ran
green there as L2098 on 2026-12-19 (`node-facade-timeoutmask1-d948b046.md`: 48 passed, 10
ignored). Round 5 of the branch (`b4852701`) changed tests in the engine's crate only; they are
run on the batch.

The log is kept in the session's folder
(`offload/whole-main-timeoutmask1-r4-81b275e12a-1219-155333/keep/run.log`), not in the
repository (605 KB).
