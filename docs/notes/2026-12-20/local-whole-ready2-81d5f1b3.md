# The architect's whole run of the second batch's trial, on this machine

`trial/ready2-main` at `81d5f1b3` (main with `mirrorframe1`, `entryomit1` and `chamfersize1`), in
`.worktrees/new/runR1`, release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Started
2026-12-20 00:48:09, ended 05:47:16 (times from `date`, printed by the run). Log:
`local-whole-ready2-evidence/run.log.gz`.

| Stage | Exit | Ended | What it showed |
| --- | --- | --- | --- |
| Engine's crate | 0 | 00:54:55 | green |
| Model's crate | 0 | 02:34:14 | green |
| App's crate | 101 | 05:27:21 | 1,628 passed, 2 failed, 2 ignored in 10,311.68 s |
| Build | 0 | 05:27:22 | |
| `tools/gate/volumes.sh` | 0 | 05:31:03 | 39 bodies compared, 0 not compared, all as recorded |
| `tools/gate/demos.sh` | 0 | 05:47:16 | 34 passed, 0 did not |

Last line: `whole: engine=0 model=0 app=101 build=0 volumes=0 demos=0`.

My count over the whole log: 161 result lines, 3,099 passed, 2 failed, 8 ignored, one result line
not `ok`.

The two failed tests, and no other:

- `mass_properties::about::interpolated_lofts_and_exact_twins`
- `mass_properties::about::review_bq_saved_files`

Both hold the old exact Chamfer's figures and are `chamfersize1`'s to move (decision N-609, the
round 5 message in `chamfersize1-round5-message.md`, the rerun in
`local-whole-ready2-evidence/two-red-rerun1.log`). No demo is red with `chamfersize1` in, so no
separate message about a demo is owed to its engineer.

This batch does not merge (N-609). `mirrorframe1` and `entryomit1` went on into the batch of five
(`ready3`); `chamfersize1` waits for its round 5.

Not run here: the kernel's and the facade's own tests (no change under `vendor/` in this batch).
