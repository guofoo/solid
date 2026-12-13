# `testtime1`, stage 2 (Codex, `gpt-6.3-astra`), 2026-12-12: the harness waits for the workers' notices; CPU halves, the takes are not the same takes

The engineer's final message, word for word, as its run ended at 15:19, and below it its
`report2.md`. Its table is `testtime1-stage2-table.md` beside this note. Resumed at 13:32
on `testtime1-codex-followup-1.txt`. Head `b3bed562`. What followed: decision N-244.

---

**Hold for the architect. CPU fell 53.02%, but equivalence failed.**

[Report](</private/tmp/claude-501/s/283008210176/scratchpad/codex/testtime1/report2.md>) · [Measurements and digests](</private/tmp/claude-501/s/283008210176/scratchpad/codex/testtime1/table2.md>)

**Design**

- Each test thread owns a notification mailbox.
- Workers notify after replies, including individual failed histories.
- The harness polls immediately, drains changes, then waits when unchanged.
- Test callbacks retain the UI signal. Production keeps its original callback. Only default-off instrumentation extends the engine.

**Checks**

1. All 1,132 original names remain. The merge added 22. Both lists match at 1,154. All four passes exercised 232 cells or orders. Assertions and oracle code are unchanged.
2. Waits use the remaining 900-second gate deadline. No sleeps.
3. Release build passed. No harness symbols found.
4. Eight loops changed — ordinary round, three ordered waits, two health waits, failed history and file completion. No fixed idle count was an oracle.
5. Removing the display notification privately produced the named timeout at 900.26 seconds.
6. All 24 executions passed. **Eleven of twelve indexed digest comparisons differed.** Only long-build chamfer matched once. All six polling baselines also varied between repetitions. All 1,214 settled observations matched, but 27 transient combinations appeared in both polling runs and neither notice run.

**Two passes combined**

| Measure | Before | After |
|---|---:|---:|
| User CPU s | 10,103.75 | 5,029.42 |
| System CPU s | 687.00 | 39.86 |
| Real s | 2,329.93 | 2,286.11 |
| Yields | 1,627,041,659 | 0 |
| Unchanged | 1,508,617,557 | 27,339 |

Whole-module and crate runs await the release check. No demos, volume checks, status fault switches, caching or copied fixtures.

Head `b3bed562370a9fe09c9caaff42a9a1d85efafb62`. Worktree clean. Nothing running.

---

# Stage 2 hand-back

**Hold for review.** The six tests passed twice each way. Indexed status and tree traces differed in 11 of 12 comparisons. Only long-build chamfer matched once. All six polling baselines also differed on repetition. All 1,214 settled observations matched each run.

In the waiting-rows test, both polling runs saw 12 waiting features with “Sketch 5” unmarked before settlement 60. Neither notice run saw that combination there. Across the six, 27 status/tree pairs in corresponding intervals appeared in both polling runs and neither notice run. The reverse count was 34. The wait's causal contribution remains unresolved.

The test harness receives per-thread notices after worker replies, including individual histories. Eight loops retain their condition checks and use the remaining gate deadline. No fixed idle count was an oracle. The application keeps its UI callback. The release build passed with the existing unused `row_notes` warning. With the display notice path removed in a private archive, the bracket probe failed at 900.26 s naming the awaited answer.

The merge preserved 1,132 names and added 22. All 1,154 match before and after. Each pass exercised 232 cells or orders. No oracle, assertion or build path changed.

Totals for two passes fell from 10,790.75 to 5,069.28 CPU seconds, down 53.02%. Measured yields fell from 1,627,041,659 to zero, unchanged rounds from 1,508,617,557 to 27,339. Real time fell 1.88%.

The [table](table2.md) includes per-test figures, hashes, the wait audit and omissions. Whole runs await the release check. No cache or copied fixtures. Head `b3bed562370a9fe09c9caaff42a9a1d85efafb62`.
