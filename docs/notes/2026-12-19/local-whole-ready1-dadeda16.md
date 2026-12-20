# The whole run of ready1's trial (dadeda16) on this machine at four threads: green, 2026-12-19

Run by the architect in a worktree of its own (`.worktrees/new/runR1`, detached at
`dadeda16`), `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, beside the
workers (N-573 b). Start 18:26:49, end 23:17. The counts are mine from its log.

| Step | Ended | Exit |
| --- | --- | --- |
| `cargo test -p solid-engine --no-fail-fast` | 18:37:19 | 0 |
| `cargo test -p solid-model --no-fail-fast` | 20:26:46 | 0 |
| `cargo test -p solid --no-fail-fast` | 22:58:59 | 0 |
| `cargo build -p solid -p solid-remote-client` | | 0 |
| `tools/gate/volumes.sh` | 23:01:05 | 0 |
| `tools/gate/demos.sh` | 23:17 | 0 |

- test result lines: 158; **3,064 passed, 0 failed, 8 ignored**; none not ok. The
  eight ignored are the measuring tests that are always ignored.
- volumes: 39 bodies compared, 0 not compared, all as recorded
- demos: 34 passed, 0 did not
- the run's own line: `whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0`

The five-minute load was between 10 and 33 during the run; no test was red at any
load. The same trial is still queued on a node (L2115), not cancelled (N-573).
