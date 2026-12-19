# The node's whole run of `trial/chamfersize1-main` (`276e3a7d`): green

Written at 22:15 on 2026-12-18. The trial merge is `chamfersize1` at `e890483b` (round 1's
head, before review BY's finding F1 was repaired) with `main` at `d6f2eb05`'s code.
Run on the devhub node `macmini-m416-0315`, lane `offload-b`, 8 cores, lease L2077; a figure
from the node is the node's (its rustc is 1.100.1, 1.100.0 here).

- `whole: facade=0 engine=0 app=0 build=0 volumes=0 demos=0`; `exit=0 seconds=4985`.
- 65 result lines, in all 1,988 passed, 0 failed, 14 ignored.
- The facade's crate (`makepad-csg-brep-model`): green; its own tests 9 passed in 900 s (the
  test that waits idle by design), `chamfer_size` among its test files.
- The engine's crate: green.
- The app's crate: 1,458 passed, 0 failed, 2 ignored, 2,459 s; the guards are in it.
- `volumes: 39 bodies compared, 0 not compared, all as recorded`.
- `demos: 34 passed, 0 did not`.

How it ran: the facade's crate was first in the job, against my own note. devhub's idle
watchdog saw every process idle during the 900 s test, my driver ended with status 5 at
21:03, and the lease went on as job J11 ("L2077's client handed its run over at the idle
verdict"). Not cancelled, not sent again: `job wait J11`, then `job result J11`
(`J11 ok exit=0 5041s`). Next time the facade's tests are a job of their own, last.

What it stands for: the baseline of round 1. Round 2 (N-465) changes the facade again and
gets a whole run of its own before any merge.
