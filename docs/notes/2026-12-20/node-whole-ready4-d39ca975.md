# The node's whole run of `ready4` (d39ca975): green, and it decides the merge of chamferabout1, 2026-12-20

Lease L2118, lane `offload-a`, pinned to the Mac mini, sent at 08:43 and
granted at once (the queue was empty) for `ready4` (`d39ca975`: the `main`
of 08:42, `e4d67eeb`, with `chamferabout1`, `b0753126`, and my wording of
its changelog entry). No stage for the kernel's crates: the batch changes
nothing under `vendor/`. It ended at 10:41, `exit=0 seconds=7029`. The
figures are the node's (Apple M4, rustc 1.100.1, eight jobs and eight test
threads); the counts are mine from its `run.log`.

- test result lines: 164; 3,120 passed, 0 failed, 8 ignored; no line
  `... FAILED`
- volumes: 39 bodies compared, 0 not compared, all as recorded
- demos: 34 passed, 0 did not
- the run's own line:
  `whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0`

**What it decides.** `chamferabout1` was read clean (N-617) and waited for
a whole run of the merged tree. This is that run (N-626: while the Mac
mini's queue is short a batch's whole run is made there). The merge is a
merge commit of `main` with `d39ca975`, gated: `docs/` and `AGENTS.md` are
`main`'s, everything else is the tree that ran, file for file; `main` had
moved from `e4d67eeb` by notes and decisions alone.

The log is kept under the session's scratchpad
(`offload/whole-main-ready4-d39ca97521-1220-084318/keep/run.log`) and is
not copied here.
