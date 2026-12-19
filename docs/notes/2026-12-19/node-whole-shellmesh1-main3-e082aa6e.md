# The node's whole run of `trial/shellmesh1-main3` (`e082aa6e`): green

Lease L2089, lane offload-b, on the MacBook node (unpinned: the branch changes the
engine only, nothing under `vendor/`; N-490). Queued 2026-12-19 02:16, back 07:09.
The figures are the node's.

- The driver's status: `exit=0 seconds=8191`.
- The run's last line: `whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0`.
- 154 result lines: 2,896 passed, 0 failed, 8 ignored.
- `volumes: 39 bodies compared, 0 not compared, all as recorded`.
- `demos: 34 passed, 0 did not`.

The tree: `main` with `removealone1` and `shellexact1` (the trial of N-491,
`c3af94ff`, whose code is `main`'s since N-506) and `shellmesh1` at `c06b16f3`.
The kernel's own tests are not in this run: the branch has no kernel or facade
change, and the tree under it ran them on the Mac mini (L2088, N-506).

The merge made from it (`ce00f7dc`): built without a checkout from `main` and
`shellmesh1`; outside `docs/` and the changelog no file differs from the tree the
node ran; the changelog differs from the trial's by the five lines `main` had added
since (`trimgap1`), and from `main`'s by the branch's thirteen.

The log: `run.log` (334,832 bytes) in the session's offload folder; its tail:

```
PASS v0.6
PASS v0.7
PASS v0.8
PASS v0.9
demos: 34 passed, 0 did not
whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0
```
