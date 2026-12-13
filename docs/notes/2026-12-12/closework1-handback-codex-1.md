# `closework1`, stage 1 (the measurement): the engineer's hand-back (Codex, fresh), 2026-12-12, head `bd2fb791`

Its final message, then its whole report, as they reached the architect at 23:00. The prompt: `closework1-codex-prompt.txt`. The grid: `closework1-grid.csv` beside this file. What followed: decision N-262 (the measure accepted; stage 2).

---

**Stage 1 complete.** Head `bd2fb791`. Instrumentation only, behind the disabled-by-default `closework` feature.

The grid covers 432 combinations and 627 measurements including controls and boundary repeats. Worst cells, in window-thread CPU seconds, all at 63 curves and 24 constraints:

| Family | Free | Own calls | Check calls | Own CPU | Check CPU | Total |
|---|---:|---:|---:|---:|---:|---:|
| Beside arcs | 31 | 10 | 62 | .334 | 4.258 | 4.592 |
| Outline | 16 | 10 | 32 | .156 | 1.043 | 1.199 |
| Equal arcs | 31 | 43 | 62 | 1.035 | 3.022 | 4.057 |
| Middle arc | 7 | 43 | 14 | 1.053 | .648 | 1.701 |

**Proposed measure**

`W = (10 + 34T + 2F) × (D³ + 16F³)`

- `D = max(points + S, curves + S, constraints + 2S)`
- `S` counts new sides, `T` attachments, `F` new sides plus connected old points, capped at 32.

At 4 ns/unit the worst underestimate was 1.585×. At 7 ns/unit none was underestimated.

**Proposed worker cutoff above 14 million units.** Worst retained commit was 66.5 ms. Twenty existing commit calls across six tests cross it, including two actual UI closes and two join trials. All 94 targeted tests passed. Status tables have zero drawing commits by inspection.

The hidden window showed “Solving sketch”. Circle and row presses waited. The row then selected Sketch 2 without showing the chain receipt. Saved sketches matched.

Unmeasured were failed trades, part-supported and multiple-tie cases, join-preview CPU and frozen binaries. Full suites and demos were skipped.

[Report]( /private/tmp/claude-501/s/283008210176/scratchpad/codex/closework1/report.md) · [Grid](/private/tmp/claude-501/s/283008210176/scratchpad/codex/closework1/grid.csv)

Stopped for the ruling.
---

# closework1 stage 1

Base bc51d3f5 on closework1. Read AM's fourth read and retained its arcs63, arcs63eq8 and comp32u inputs as controls. Use the existing thread-local solver_work counter (platform solves including diagnostics) and Makepad's thread CPU clock. Time the entire commit receipt, with the length_follows interval split out. Count current test invocations separately from actual UI dispatches.
Sat Dec 12 22:48:02 PST 2026

## Instrument and protocol

Only --features closework, off by default. window.py starts the release binary with a copy of a named part under MAKEPAD_HIDE_WINDOWS, separate data and locks, remote on. The first drawing commit in the grid run is a closing Return. From apply_drawing_effect it replays the manifest on that window thread. Each row opens a fresh real document and places the first corner with the specified tie, types the sides and closes by Return. Only d.commit is timed, including the edit and receipt. Loading, entering the sides, drawing frames, remoting, file I/O and setup are outside it. cpu() is CLOCK_THREAD_CPUTIME_ID. In app.txt, CW records stem, initial curves, constraints, points, arcs, new sides, tie count, actual connected free points, other calls, check calls, other ns, check ns and receipt. Calls are solver_work platform calls, not trial counts. The check includes constructing its component, all its probes and any early return. Inputs are read before solving. Raw file generation and window driver are here in generate.py and window.py.

Study the current tests with the feature on and routing unchanged. The status suites have no drawing dispatch or typed join. Source inventory in status-sites.txt. Their sketch commands open a sketch, choose Dimension or call document methods directly. They do not draw a chain. No long status runs for that zero.

## Cases

The core grid has 6 curve counts × 6 constraint counts × 4 free counts × 3 families. Each size axis independently takes 8, 16, 24, 32, 48 and 63. The same cases are also run with minimal constraints. At each size a fourth family supplies AM's 7-free-point middle-arc tie. Three exact controls use AM's original files and his start positions. The starting counts are before the new drawing. Extra constraints are true radius dimensions on independent arcs (one per Equal family), length dimensions on links and then Fix on extra isolated points if constraints outnumber curves. That last group also increases the point count. Every input is under the current worker cut on both axes. The grid is not a population sample.

* Beside. Disjoint construction arcs and a separate typed chain. Additional corners split the vertical run into typed vertical segments.
* Outline. AM's construction polyline from a tied corner, displacing unrelated arcs. At least one arc stays to exercise the general solver. If the polyline cannot fit, the remaining points come from typed subdivisions as above.
* Equal. Start on the central arc, link enough more by Equal to give 16 or 31 free points. The 8-arc, 31-point case has 7 new corners because 9 arcs do not fit.
* Zero is a start tied to a fixed isolated point. Four is a free rectangle. At those two levels no free polyline or Equal arc can be attached to an otherwise free four-point rectangle. The Equal background retains an Equal pair. The zero and four levels intentionally share some controls.

Files named family-N-F-D have D=0 for minimal constraints, 1 for N constraints, otherwise the constraint count. "measure" holds the diagonal and minimal rows, AM and middle controls. "cross" holds the other curve/constraint pairs. Pilot was a smoke check of AM and the 8-curve corner. First instrument printed six sizes before the observed free count. Added an independent pre-solve walk afterwards, recorded separately via SOLID_CLOSE_INPUTS_ONLY. New CW records also print the old point count reached after the tie count. Counts for the measure are never taken from the solved free list.

## Proposed measure for the architect

Use the same pre-solve calculation on the drawing that will be committed (the retained draft if completed), including the prospective segment and tie for the join preview. Retain the existing large-sketch floor. No change to dimension edits.

* P, C, K are old points, curves and constraints. S counts new sides including the closing side. Count four for a non-path shape in this estimate. T counts attachments to the old sketch, including placed points, contacts and part snaps. For an unplaced typed join, add one side and one attachment.
* R counts distinct old points reached via the attachments, using trade_component with the existing holds, without invoking the solver. For the instrument the walk starts at curve IDs and at point IDs represented by single-vertex seeds in a copied graph. At a pending join or for part snaps charge all old points. Empty attachment set gives R=0. F=min(32,S+R). No discount above the budget or when the solver might determine a point. For all 575 inputs, checking the separate walk against the result, S+R was the observed free count or four for zero. For implementation, count conservatively for extra arc centres or an open chain. The grid quantifies closed straight chains only.
* D=max(P+S,C+S,K+2S). W=(10+34T+2F) × (D³+16F³). Use saturating arithmetic. Trial weight 10 from the unconnected rectangle, 44 for one tie rounded up from the 43 on an arc. One-tie point cases can have only 10 calls. These weights price the trials, not exact upper bounds on calls. There are even 61 calls outside the check with a subdivided arc-tied chain. The drags cost more on a large connected assembly even at fixed total size. Without the second cube the 8-arc 31-point Equal case has 97.63 ns per work unit and would stay on the UI thread at 308 ms. The extra cube with a power-of-two coefficient prices that case too. The ratio of worst to median ns per unit over powers 2, 2.5, 3 and 3.5 was 4.55, 2.61, 1.71 and 4.01 respectively. This is an empirical estimate on this machine, not a time guarantee.
* At 4 ns per unit (median 3.72) the largest actual/predicted ratio is 1.585, 42.15 ms on Equal with 8 curves, 3 constraints and 16 free. Largest absolute miss 1.388 s on the 4.592 s case. The worst observed rate was 6.339 ns/unit. With 7 ns/unit no observation was underestimated. Propose worker above 14,000,000 units, giving 98 ms at that rate. The core retained 83 of 432, worst 59.19 ms. Across 627 observations including the checks around the boundary, 160 retained, worst 66.51 ms. W is deliberately conservative. A 20M allowance kept 222, worst 84.50 ms, but would lack the margin at the worst measured rate. See grid.csv and results.txt. All 627 produced the trade and the expected number of free points. The 26 nearby inputs were each run three times. The other 549 use one run each, the pilot excluded.

| Worst in family | C | K | Free | Own calls | Check calls | Other CPU s | Check CPU s | Total s |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Beside |63|24|31|10|62|0.334|4.258|4.592|
| Outline |63|24|16|10|32|0.156|1.043|1.199|
| Equal |63|24|31|43|62|1.035|3.022|4.057|
| Middle |63|24|7|43|14|1.053|0.648|1.701|

AM controls in the same order as the brief, other plus check in ms. Arc 32, 720.36 + 445.18. Polyline of 32 connected points, 49.95 + 637.34. Equal to eight more, 756.87 + 2447.97. W is 417283610, 352975104 and 812565578 respectively. All three would leave the UI thread.

## Real hidden window

The feature's SOLID_CLOSE_SIMULATE switch forces only the existing sketch worker branch. There is no implementation of the proposed cutoff. Inputs and verdicts were paired by hand. The first centre clicks in near-* missed the arc and made an untied chain. Replayed at (656,444) after looking at the saved remote frame. In tied-here the 19-arc tie (13,483,202) answered directly. In tied-plain the 20-arc tie (15,522,656) said “Solving sketch”, then “Outline added” and that the third length followed from the close. UI CPU across Return including remote sampling was 61.11 ms and 6.33 ms respectively. In tied-input and tied-row the next status was Circle or the selection. The close finished too quickly to establish the queue from those samples alone.

In slow-plain, slow-input and slow-row (AM's 63 arcs, eight Equal, below both 64 cutoffs), the orange three sides stayed on screen with “Solving sketch”. Pressing Circle still showed that status, then activated Circle after the answer. Pressing Sketch 2 still showed “Solving sketch” and Sketch 1 selected, then “Sketch 1: 1 closed outline and 63 paths. Extrude makes a body from it. Selected Sketch 2”. No chain receipt visible then. Without input the receipt included the omitted length. On each set of three runs the saved Sketch 1 JSON was identical including dimensions and sole outline. See window-results.txt, per-run .txt and during/after PNGs. Each window quit remotely and pgrep found none remaining.

For a direct observation of queued input at the cutoff, repeated the two 20-arc presses without a remote frame wait between Return and the next command (CW_NEXT, next-input and next-row). Both still showed “Solving sketch” after the press. Then Circle said “click the centre” or Sketch 2 was selected and the omitted length was absent from the bar. Both saved the same Sketch 1 as tied-plain. No timeout, cancellation or sleep used as a probe.

## Existing cases

The instrument ran on the original routes, with --release --offline -p solid --bin solid --features closework and the close_tests, square_tests and stay_tests subtrees, --show-output. All 94 passed. Raw routes.txt, per-event test-counts.csv, counts.txt. Grouped by the containing libtest, including worker calls. Existing large cases are excluded from changes.

| Suite | Calls to commit_receipt | Already large | Would cross | Test functions affected |
|---|---:|---:|---:|---:|
| close_tests except trade_tests |3283|0|6|2|
| trade_tests |54|0|10|3|
| square_tests |2244|0|0|0|
| stay_tests itself |324|0|0|0|
| stay_tests typed_ends descendants |1151|377|4|1|
| Three status suites by inspection |0|0|0|0|
| Total |7056|377|20|6|

Of the 20 crossing calls, 16 are direct unit-test calls (they bypass UI routing), two are actual UI closes, two are open-path trials on copies for the earlier typed joins. So 18 close cases in total plus two join trials. The actual UI count is two newly asynchronous closes out of 2,388 drawing dispatches (207 already large), and the two earlier typed joins in the same two cases will also need worker answers. The four eligible preview checks of 999 are two per join, with reuse, not four commits. All these UI changes are in joined_budget in joined_close_tests.rs. It expects an immediate receipt after the join and reads PROBES on the calling thread. Any later test adjustment must preserve its observations. The unit-test-only changes are in the two arc cost tests and three trade budget or staircase tests listed in counts.txt.

## Scope and reproduction

No repair, production route, dimension edit, solver, file format or budget change. No rule-out applies. No timings for other commands, failed trades, part-supported or multi-tie cases, the typed join preview itself, frozen binaries, other machines or platform revisions. No full suite, demos, volumes, or status-table execution. Build warning for existing unused row_notes. One terminal preview of read.py was truncated by head (broken pipe), full regeneration by summary.py verified.

Run generate.py with R set to this directory and A to the reviewAM scratch folder. Build solid and solid-remote-client in release with solid/closework. Use window.py with fresh run names and arguments “grid am-arc grid”, “grid am-arc cross”, “grid am-arc edge”, “grid am-arc inputs” (last with SOLID_CLOSE_INPUTS_ONLY=1), then point summary.py at the run names. All cargo invocations used CARGO_BUILD_JOBS=4 and RUST_TEST_THREADS=4. The tags and shared checkout were untouched. No open process from these runs.
bd2fb7912b5d01532ef8916b0246976c4a74db43
Sat Dec 12 23:00:22 PST 2026
