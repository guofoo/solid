# The node's whole run of mirrorframe1's round 3 trial (603e71c7): green, a baseline, 2026-12-20

Lease L2108, lane `offload-b`, queued on the 19th at 14:15 for
`trial/mirrorframe1-main2` (`603e71c7`: the `main` of that hour, `ced83b46`,
with `mirrorframe1` round 3, `c585d5d5`). It waited behind the Mac mini's
other leases, ran there and ended at about 02:03 on the 20th,
`exit=0 seconds=6403`. The figures are the node's; the counts are mine from
its `run.log`.

- test result lines: 155; 2,909 passed, 0 failed, 8 ignored
- volumes: 39 bodies compared, 0 not compared, all as recorded
- demos: 34 passed, 0 did not
- the run's own line: `whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0`

**What it is.** A baseline (N-562 f): `mirrorframe1` was read clean on this
trial and went into the second batch, `ready2` (`fe5a3058`, which holds
`c585d5d5`), whose trial `81d5f1b3` is in my whole run on this machine now;
that run, on the `main` of today, decides the merge (N-573, N-599), not this
one. It says the branch by itself was green on yesterday's `main`, app crate
and demos included.

Not cancelled (N-573). The log is kept under the session's scratchpad
(`offload/whole-main-mirrorframe1-r3-603e71c7d3-1219-141502/keep/run.log`,
334 KB) and is not copied here.
