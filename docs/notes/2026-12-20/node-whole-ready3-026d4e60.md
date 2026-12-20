# The node's whole run of the batch of five's trial (026d4e60): green, and it decides the merge, 2026-12-20

Lease L2117, lane `offload-a`, pinned to the Mac mini because the batch
joins vendored code, queued at 05:45 for `trial/ready3-main` (`026d4e60`:
the `main` of that hour, `3ecbf6a0`, with `ready3`, `ace7dac5`:
`mirrorframe1`, `entryomit1`, `timeoutmask1`, `sweepdoubt1`, `freeread1`).
The driver ended at 08:21 with status 5 at the facade's test that idles by
design, as every run with the facade's whole crate does; the job went on as
J18 and ended at 08:35: `J18 ok exit=0 8752s`, the run's own
`exit=0 seconds=8652`. The figures are the node's (Apple M4, rustc 1.100.1,
eight jobs and eight test threads); the counts are mine from its `run.log`.

- test result lines: 179; 5,752 passed, 0 failed, 18 ignored; no line
  `... FAILED`
- volumes: 39 bodies compared, 0 not compared, all as recorded
- demos: 34 passed, 0 did not
- the run's own line:
  `whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0 kernel=0 facade=0`

**What it is.** The whole run of the merged tree, with the kernel's and the
facade's crates beside the three of the workspace, the build, the volumes
and every demo. N-614 queued it as a second witness to my run of the same
tree on this machine and said that run decides. This one came back first:
mine had the engine's and the model's crates green (05:56, 07:31) and was an
hour into the app's, 2,503 `ok` lines and none failed. The two machines have
the same compiler (N-490) and the tree is the same, so the node's green
decides the merge (N-626), and my run, which no decision waits for any more,
is ended to give its place to the workers that wait.

The tree that merges differs from the one that ran only under `docs/`:
`main` moved from `3ecbf6a0` by notes and decisions alone, and the merge is
gated on that.

Not cancelled, nothing resubmitted (N-573). The log is kept under the
session's scratchpad
(`offload/whole-main-ready3-026d4e6036-1220-054550/keep/run.log`, 582 KB)
and is not copied here.
