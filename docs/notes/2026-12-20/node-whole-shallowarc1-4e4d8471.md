# The Mac mini's whole run of the old shallow-arc trial (`trial/shallowarc1-main`, `4e4d8471`), L2114 / J16, 2026-12-20

A figure from a node (the Mac mini, Apple M4, macOS 26.6.2, `rustc 1.100.1 (20ddd0171 2026-11-25)`, eight
jobs and eight test threads), not from this machine. Queued on 2026-12-19 at 16:34, granted on 2026-12-20
at 02:04, back at 04:22.

- `status`: `exit=0 seconds=8247` (devhub: `J16 ok exit=0 8323s`).
- My count of `run.log`: 171 result lines, all `ok`; 5,569 passed, 0 failed, 18 ignored; no `FAILED` line.
- `volumes: 39 bodies compared, 0 not compared, all as recorded`.
- `demos: 34 passed, 0 did not` (34 `PASS` lines, no `FAIL`).
- `whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0 kernel=0 facade=0`.

How it came back: at 04:07 devhub's watchdog found every process of the job idle for ten minutes, called
it possibly hung, ended my driver with status 5 and let the job go on as J16. The idle stretch was the
facade's test that waits fifteen minutes by design (the same as J15 on 2026-12-19). I cancelled nothing and
resubmitted nothing; I waited on J16 and fetched its result.

What it is for: a baseline. The tree is `main` at `3965e2f1` with `shallowarc1` at `40348f97`, which no
longer merges by itself (decision N-587: it merges as `shelldrop1`, after law V, the reviewer's second read
and a run of a new trial). It shows the kernel's and the facade's crates and the whole suite green on the
Mac mini with the first shallow-arc check in.

The log is kept in the session's folder (`offload/whole-main-shallowarc1-4e4d847115-1219-163435/keep/run.log`),
not in the repository (565 KB).
