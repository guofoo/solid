# The node's whole run of loftmatch1 stage 2 merged with main, trial `48382945`: a baseline

Lease L2082 on the Mac mini, read on 2026-12-19 at 02:57. The node's figures. The branch is at round 3 since (N-492) and `main` has moved, so this run merges nothing: it is what round 3's run is compared with.

```
exit=1 seconds=6822
test result: FAILED. 6 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.51s
volumes: 39 bodies compared, 0 not compared, all as recorded
volumes: needed more than the first 5 s of CPU (this run):
volumes: 79.1 s of CPU (user and system, the whole test process)
demos: 34 passed, 0 did not
whole: engine=0 model=101 app=0 build=0 volumes=0 demos=0
thread 'every_tracked_part_round_trips' (14162888) panicked at crates/model/tests/sketch_file_roundtrip.rs:176:5:
no tracked Solid documents found
```

Totals: 151 result lines, 2,852 passed, 1 failed, 8 ignored (the engine's, the model's and the app's whole crates; the app's 1,458 passed). The one failure is `every_tracked_part_round_trips`, "no tracked Solid documents found": the node's, not the branch's (the snapshot had no git index; the job script was repaired after this run was queued, decision N-484). 39 volumes as recorded; 34 demos.
