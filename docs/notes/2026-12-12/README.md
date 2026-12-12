# Notes of 2026-12-12

The state before midnight is in `docs/notes/2026-12-11/README.md` (its last entries: `smalls1`
merged, N-193; the port's rows ruled, N-194). The cut of v0.34.3 is today at 16:00 (N-193).

## State at 00:06 by the clock: each worker's share of the machine is four threads (N-195)

- **Measured at 00:05:** load 73 to 79 on 18 cores (6 performance, 12 efficiency). Three
  whole runs of the app's test crate, one per worker, used 1,484% of a core between them:
  a test binary starts 18 test threads.
- **N-195:** `CARGO_BUILD_JOBS=4` and `RUST_TEST_THREADS=4` on every cargo command of a
  worker that shares the machine; a release check, alone, sets neither. In `AGENTS.md`
  and in the briefs' rules block (`codex/common-rules.md` in the scratchpad). The owner
  asked how such a limit is given; the numbers are mine and theirs to change.
- **Told by a message at 00:06:** `refgone2`'s engineer, `port1`'s engineer, reviewer AM (from
  their next run; nothing running is stopped). `points1` and `arc1` (Codex) get it at
  their next round.
- **Owed:** the wall and CPU time of the next whole run of the app's crate under the
  limit, against 10,339 s (review AL, 2026-12-11).
- **At work, five:** `refgone2`'s engineer (Opus), `port1` (Opus), review AM's second read
  of `close2` (Opus), `points1` (Codex), `arc1` (Codex).
