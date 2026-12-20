# The Mac mini's whole run of chamfersize1's trial (8b93921e), with the kernel's tests: green, 2026-12-19

Lease L2107, lane `offload-b`, pinned to the Mac mini (`macmini-m416-0315`,
the box whose compiler matches the developer's; N-490); queued 12:47,
`exit=0 seconds=6582`. The figures are the node's; the counts are mine from
its `run.log`.

- trial: `trial/chamfersize1-main3` = `8b93921e` (`main` with `chamfersize1`
  round 4, `4b718598`)
- test result lines: 157; **5,497 passed, 0 failed, 8 ignored**; none not ok.
  The kernel's own crate is one of them: 2,589 passed.
- volumes: 39 bodies compared, 0 not compared, all as recorded
- demos: 34 passed, 0 did not
- the run's own line: `whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0 kernel=0`

With L2106 (the facade's crate, 65 passed, 10 ignored,
`node-facade-chamfersize1-8b93921e.md`) the branch's two Mac mini runs are in.
By N-574 (e) it goes into the next batch on a new merge; these two runs stand
for the kernel and the facade as long as the batch's `vendor/` is this
trial's.
