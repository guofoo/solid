# The node's whole run of mirrorframe1's first trial (50dc3c9c, stage 2b's head fc9d8086): green; a baseline

Run L2101, lane offload-b, on the Mac mini (the node's figures). Queued 09:26 on
2026-12-19, back at about 16:55.

- `exit=0 seconds=6694`
- `whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0`
- My count over the log's `test result:` lines: 155 lines, 2,905 passed, 0 failed, 8
  ignored, none not ok.
- `volumes: 39 bodies compared, 0 not compared, all as recorded`
- `demos: 34 passed, 0 did not`

What it is worth: the trial is superseded. Review CI found the branch not clean (N-542),
round 3 followed, and the trial under review now is `603e71c7` (run L2108, not back).
This run says that stage 2b's head broke no test and no demo on this morning's `main`.
It decides no merge.
