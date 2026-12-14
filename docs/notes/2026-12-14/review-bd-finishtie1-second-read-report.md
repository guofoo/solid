# Review BD, second read of `finishtie1` (Codex, gpt-6.3-astra, session 01a274c9), 2026-12-14 07:00 to 08:31, at `aed920e3`

Saved by the architect from the reviewer's last message and its report file, unchanged. The reviewer's tests named in it are kept in `review-bd-evidence/second/`.

## Last message

Clean by N-101 — `aed920e3` fixes the wrong edge name across the notch. No wrong part, number or lost work found.

[Second-read report and evidence](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/review-finishtie1/second/report.md)

**Regression.** The original saved document names Line 7 for picks 5, 7, 1. Lines 5 and 1 alone name the first pick in either order. All 18 table cells and the annulus’s wall/wall/face expectations are correct. The changelog matches.

**Put-back.** Restoring round 1 failed 5/18 and the two-pick case. Main’s selector failed 9/18, the two-pick case, both wall cases and both negative engine nudges.

**Coverage gap.** Removing only clause (a) leaves the three checked-in tests green. My [interleaved-chain test](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/review-finishtie1/second/bd_chain.rs) fails without it and passes on head.

**Side probes.** Both split pieces inherited the pick’s rank. The narrower piece beat a later tied pick. A through cut exercised clause (b), and a direct Boolean-body test exercised (c). Earlier width, run-order, walk, Chamfer and every-edge probes passed.

| Release run | Passed | Seconds |
|---|---:|---:|
| Model | 882 | 4,534 |
| Engine | 460 | 340 |
| `edge_edit` | 53 | 206 |
| Volumes | 39 | 145 |
| Both demos | 2 | 121 |

All 32 `refgone` tests passed within the model run. Its 96 rows matched byte-for-byte.

All requested probes ran. Skipped four ignored measurements, the full app suite, other demos and manual UI.

Empty git status. No commits. Nothing of mine running.

## Report

## Review BD, second read — 2026-12-14, `aed920e3`

Clean by N-101 — the wrong name across the notch is fixed. No wrong part, number or lost work found.

[Original regression](regression.log) reopened identical JSON. Lines 5, 7, 1 named Line 7. Picking 5 and 1 alone named the first either way. The corrected changelog matches.

**Table.** The hole positions and 4 mm radii confirm the hand-specified ties. The test derives the expected name from pick order. All 18 orders, both two-pick cases and wall/wall/face passed. [Round 1 restored](round1.log) failed 5/18 and [5,1]. [Main’s selector](main-model.log) failed 9/18, [5,1], both wall cases and [both negative nudges](main-engine.log).

**Coverage gap.** Removing [only (a)](without-a.diff) leaves [all three tests green](no-a.log). Each isolated pick belongs to its own run. My [interleaved test](bd_chain.rs) [fails without (a)](no-a-chain.log) and passes on head. Picks one and three share a run. With gaps 6, 5, 5 mm, pick two wins. Without (a), three borrows one’s rank.

**Split.** [Through cut](trace.log) gave (0,0) and (0,8) via (b). The second piece beat (1,0). I tested [(c) directly](split.rs) on a Boolean-cut body with one supplied piece outside the run. Both inherited the pick’s rank.

[Earlier probes](cases.log) confirmed 5 beats 5.01 mm, narrower wins at 2e-9, first at 5e-10, shorter runs win, [walks terminate](probes.log), Chamfer and every-edge controls match.

[Release passes](times.txt) in seconds — model 882/4534 including refgone 32 ([96 rows byte-identical](cells.txt)), engine 460/340, edge_edit 53/206, volumes 39/145, demos v0.12 and v0.34 2/121.

All requested probes ran. Skipped [four ignored measurements](ignored.txt), full app suite, other demos and manual UI. Empty git status, no commits or review processes left.
