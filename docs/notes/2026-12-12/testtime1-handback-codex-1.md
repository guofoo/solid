# `testtime1`, stage 1 (Codex, `gpt-6.3-astra`), 2026-12-12: where the app's test crate spends its CPU

The engineer's final message, word for word, as its run ended at 13:31, and below it its
`report.md`. Its whole table is `testtime1-stage1-table.md` beside this note (241 kB).
Started at 09:48 on `testtime1-codex-prompt.txt`. Head `cae3aa1e` on `testtime1` (one
commit: counters behind a switch that is off by default). What followed: decision N-236
(stage 2 is the first candidate alone: the harness waits for the workers' notices).

---

Stage 1 complete. The full release run passed in **30,609.35 CPU seconds**, with 30,260.88 attributed to individual tests and their workers. All 1,132 main test names are unchanged.

The three status modules consumed **26,036.80 seconds (86.04%)** of attributed CPU. Four tests had overlapping exact requests. The shared CPU budget reported zero parked admissions across 94 snapshots. Polling competes with independent geometry workers for cores.

| Candidate | Potential CPU savings |
|---|---:|
| Wait for worker notifications | 12,351.67 s |
| Remember successful exact builds | 11,489.68 s |
| Reuse settled starting states | 10,198.00 s |

These estimates overlap. **I would tackle polling first**, preserving every answer, gate order and assertion. Remembered builds risk incorrect geometry or picks. Reused starting states risk leaking mutable state between cells.

The three costliest tests passed twice each with counters enabled and disabled. Aggregate instrumentation overhead was 3.94%, with substantial variation.

Of 408,730 exact requests, 360,765 matched earlier successful document builds. Another 17,661 lacked document context and were excluded from strict matches. Lock delays, unrestricted execution and a second whole run were not measured. No stage 2 changes were made.

[Full measurement table]( /private/tmp/claude-501/s/283008210176/scratchpad/codex/testtime1/table.md) · [Report]( /private/tmp/claude-501/s/283008210176/scratchpad/codex/testtime1/report.md)

Branch `testtime1` at `cae3aa1ee94e536c3c476abe860e5fd68c75fdf7`. Instrumentation is off by default. Worktree clean, nothing left running.

---

# Stage 1 measurement

The instrumented release run passed at `testtime1` head `cae3aa1ee94e536c3c476abe860e5fd68c75fdf7`. All 1,132 main test names matched. The main run passed 1,130 and ignored two, which passed separately.

The crate used **30,609.35 CPU seconds**. Test threads and descendants accounted for 30,260.88. The three status modules used 26,036.80 (86.04% of attributed CPU), including 11,975.81 in exact calls. The Makepad budget reported no parked admissions across 94 snapshots. Four tests had exact requests in flight together. Polling competes with independent workers for cores. Mutex delays remain unmeasured.

These opportunities overlap and are upper estimates before implementation costs.

1. **Wait for notifications first.** Unchanged rounds and status waits cost 12,351.67 seconds. Preserve every answer, gate order, final drain and timeout. Missing a wake could hang or hide a transient fault.
2. Remember exact answers in the harness. 360,765 repeated successful bodies cost 11,489.68 seconds. A missing key field risks wrong geometry or picks.
3. Copy settled starting states. Repeated health setup cost 10,198.00 seconds. Isolate undo, edits, selections, workers and queues. Preserve deliberate races.

The three dearest tests used 3.94% more CPU overall with counters across two paired passes, with wide variation. Of 408,730 exact calls, 17,661 lacked document context and were excluded from strict matches. The counter feature is off by default and uses an unstable macOS Rust spawn hook. No second whole run, unrestricted run, separate demos, volume gate, rule-outs or stage 2 work. See [the full table](table.md).
