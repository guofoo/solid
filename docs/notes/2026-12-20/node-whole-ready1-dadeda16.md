# The MacBook node's whole run of the first batch's trial (`trial/ready1-main`, `dadeda16`), L2115, 2026-12-20

A figure from a node (the MacBook, Apple M1 Pro, macOS 27.2.1, `rustc 1.102.0-nightly (2c3183f9c 2026-12-15)`,
eight jobs and eight test threads), not from this machine. Queued on 2026-12-19 at 17:50, granted on
2026-12-20 at 01:34, back at 04:01.

- `status`: `exit=0 seconds=8877`.
- My count of `run.log`: 158 result lines, all `ok`; 3,064 passed, 0 failed, 8 ignored; no `FAILED` line.
- `volumes: 39 bodies compared, 0 not compared, all as recorded`.
- `demos: 34 passed, 0 did not` (34 `PASS` lines, no `FAIL`).
- `whole: engine=0 model=0 app=0 build=0 volumes=0 demos=0`.

What it is for: nothing waits on it. The first batch went onto `main` on this machine's own whole run
(decision N-573: a green here decides the merge). This is the same tree, whole and green, under a newer
compiler on another machine: a baseline.

The log is kept in the session's folder (`offload/whole-main-ready1-dadeda1633-1219-175035/keep/run.log`),
not in the repository (350 KB).
