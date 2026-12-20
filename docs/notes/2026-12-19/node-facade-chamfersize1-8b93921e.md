# The node's run of the facade's crate on chamfersize1's trial (8b93921e): green

Job L2106, lane offload-a, pinned to the Mac mini node (`macmini-m416-0315`; the node's
figures). Queued 2026-12-19 12:47, granted about 20:09, back 20:36. `exit=0 seconds=1572`.

- Summary line: `facade: 0` (`cargo test --release --offline -p makepad-csg-brep-model --no-fail-fast`).
- My count of the log's `test result:` lines: 15 lines, 65 passed, 0 failed, 10 ignored.
  The branch's own `chamfer_size` target: 13 passed.
- One binary took 900.01 s: the facade's test of a worker that never replies waits the
  whole hang allowance by design. devhub's watchdog called the job idle after ten
  minutes and my driver ended with status 5; the lease went on as job J15, which I waited
  on (`job wait`, then `job result`). Nothing was cancelled or sent again.

The trial is `trial/chamfersize1-main3` = `8b93921e`. With this, `chamfersize1` waits only
for L2107, the whole run with the kernel's tests on the same box (N-574, N-575).
