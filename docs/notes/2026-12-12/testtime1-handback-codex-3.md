# `testtime1`, stage 2 continued: the engineer's third hand-back (Codex), 2026-12-12, head `c2ba64c4`

Its final message, its report and its third table, as they reached the architect at 22:40. The message it answers: `testtime1-codex-followup-2.txt`. What followed: decision N-260, review AU (Opus, fresh).

---

Merged `a8d0d7cd` at `f9051983`. All 1,154 prior names remain, plus 20 sketch tests. **1,174 total.** Changelog unchanged from main.

**None systematic in either direction.** Across five runs each way of D, E and F, 32 states appeared only with polling and 108 only with notices. The named twelve-waiting-rows case belongs to E in the original traces. Both variants appeared with both methods in three additional runs each way.

[State comparison](</private/tmp/claude-501/s/283008210176/scratchpad/codex/testtime1/states3.md>) · [All one-sided pairs](</private/tmp/claude-501/s/283008210176/scratchpad/codex/testtime1/one-sided3.md>)

### Whole status modules

Both runs passed 70 tests. All 6,968 settled observations matched byte for byte.

| Method | CPU seconds | Real seconds |
|---|---:|---:|
| Polling | 32,986.81 | 6,519.08 |
| Notices | 13,200.24 | 5,129.17 |

**CPU fell 59.98%.** Both settled SHA-256 digests are `8d8986d91b28f9667e80cf54da5f430beaa4ca8d8f9182b9f9d50ff748ab5d40`.

### [Table 3](</private/tmp/claude-501/s/283008210176/scratchpad/codex/testtime1/table3.md>)

| Module | Repeat OK | CPU s | Path real s | Held | Open | Unmatched |
|---|---:|---:|---:|---:|---:|---:|
| health_table | 279,576 | 9,315.67 | 13,018.02 | 71,232 | 206,437 | 1,907 |
| orders | 44,334 | 1,691.77 | 1,841.45 | 14,370 | 28,373 | 1,591 |
| meanings | 22,674 | 184.31 | 134.88 | 533 | 22,076 | 65 |

Path estimates overlap across tests. Unmatched calls lacked a corresponding publication. A held gate can still choose among available answers.

No cache built. No whole app suite, demos, volumes or fault switches this continuation. Fourteen default checks and the release build passed.

Head `c2ba64c49a939786f880b43122de92cf2f48049e`. Clean tree, nothing running.
---

# Stage 2 after v0.34.3

Merged `a8d0d7cd` into `testtime1` at `f9051983`. All 1,154 prior names remain, with 20 new sketch tests for 1,174. The changelog is identical to that main revision.

**None systematic in either direction.** Across five runs each way of D, E and F, 32 interval-specific pairs appeared only with polling and 108 only with notices. The named twelve-waiting-rows case belongs to E in the original traces. Both variants appeared on both sides in the extra three E runs each way. See [repetitions](states3.md) and [one-sided pairs](one-sided3.md).

Both whole-module runs passed 70 tests. All 6,968 settled records matched byte for byte. Both SHA-256 values are `8d8986d91b28f9667e80cf54da5f430beaa4ca8d8f9182b9f9d50ff748ab5d40`. Polling used 32,986.81 CPU and 6,519.08 real seconds. Notices used 13,200.24 CPU and 5,129.17 real seconds.

[Table 3](table3.md) measures 346,584 repeated successful exact calls. Of 11,191.75 repeated CPU seconds, 9,876.56 had open delivery. Arrival order can still matter under a gate that chooses among available answers. Estimated path seconds follow the observed worker dependencies per test. They overlap across tests.

No cache, copied fixtures, whole app suite, demos, volumes or fault switches in this continuation. The default release build passed with the existing row_notes warning. Fourteen default checks passed.

Head `c2ba64c49a939786f880b43122de92cf2f48049e`.
