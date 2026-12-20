# The node's whole run of timeoutmask1's trial (`d948b046`), with the kernel's tests: red on one test of the branch's own, 2026-12-19

Lease L2099, the Mac mini (pinned: a facade change), lane offload-a.
Queued 08:18, granted about 13:11, ended 15:02. The node's figures.

- Kept status: `exit=1 seconds=6550`.
- `whole: engine=101 model=0 app=0 build=0 volumes=0 demos=0 kernel=0`.
- 157 result lines: 5,493 passed, 1 failed, 8 ignored. Volumes: 39
  bodies, all as recorded. Demos: 34 passed, 0 did not. The kernel's
  crate: 2,589 passed.
- The one failure, in the engine's crate:

      test fresh_torus_returning_late_keeps_exact_body_and_single_pass_cpu ... FAILED
      panicked at crates/engine/tests/timeoutmask.rs:96:5:
      expected fresh torus to keep its exact body when finishing past its allowance
      (exact_base=43.37ms, base=ExactCost { booleans: 0, volume_integrals: 0, faces_integrated: 0, cpu: 64.213ms })

  The other three tests of that file passed.
- On this machine the same test passed 250 times under load (review
  CF, first read, section 4) and in the engineer's and both reads'
  runs.

Kept: `run.log`, `status` under the session's
`offload/whole-main-timeoutmask1-d948b04679-1219-081835/keep/`.
The facade's crate on the same trial was green (L2098,
`node-facade-timeoutmask1-d948b046.md`).
