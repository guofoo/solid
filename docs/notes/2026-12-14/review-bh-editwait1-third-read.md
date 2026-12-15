# Review BH, third read of editwait1: the last message (Codex, gpt-6.3-astra, high effort; 22:24 to 23:46 on 2026-12-14)

Session `01a27579-c1a7-7171-b1be-c3d90e80c963`. The trial read: `trial/editwait1-port` `7702fd1f` in `.worktrees/new/trialC` (main `3ef2c71c` after the port with `editwait1` `93df360b`). The report is `review-bh-editwait1-third-read-report.md`.

Not clean — N-348, a refused input changes something. Two findings of the same class. No platform-specific regression identified.

[Full report and evidence index](</private/tmp/claude-501/s/283008210176/scratchpad/codex/review-editwait1/report3.md>)

### Findings

**1. Close loses a typed value.** On the untouched trial, with 16 mm unsaved and 14 typed, Close during checking gives the refusal but opens its prompt. Cancel loses the 14 when the answer arrives. Repeating Close and Cancel after checking still saves 16 mm and builds 4800 mm³. The waiting control saves 14 mm and builds 4200 mm³.

A separate diagnostic build confirmed that a previously clean document authorizes closing without a prompt despite refusing the pending 14. Actual window destruction was suppressed.

**2. Two refused presses change the next double-click.** The viewport forgets the presses, but Makepad’s count still cycles through three. Two accepted clicks following two refusals count as two singles. The next click changes the geometry.

| History | Control | Two refusals |
|---|---:|---:|
| Undo | 3600 mm³ | 3675 mm³ |
| Redo | 4200 mm³ | 4275 mm³ |

The dimension label likewise opens one click late.

### Replays and removals

The original three findings pass their corrected controls, including all 19 field buttons. The seven earlier checks and rolled-back Saves pass.

| Mechanism removed | Named failures | Sweep failures |
|---|---:|---:|
| Picks | 4 + 11 | 13 |
| Fields | 22 | 25 |
| Taps | 4 | 1 |

All failed on content. The intact sweep passed 1,003 cells across 37 states. Its simulated inputs miss the repeated-tap wrap and actual focus transfer. The old `pick-aim.py` waiting runs are invalid controls.

### Trial runs

| Run | Passed | Seconds |
|---|---:|---:|
| Build | Success | 180 |
| Edit gate | 16 | 848 |
| Sketch tools | 277 | 178 |
| Savehand | 6 | 94 |
| Dimensions | 86 | 1 |
| Viewport | 140 | 6 |
| Source guards | 34 | 83 |
| Demos | 34 | 1119 |
| Volumes | 39 | 174 |
| Additional close tests | 2 | 2 |

Zero failures or ignored tests in these runs. The changelog overstates refusal guarantees.

The whole app and workspace were omitted under N-353. The report lists remaining exclusions, diagnostic limits and rerun attempts.

All 421 direct hidden windows quit successfully and were confirmed gone. Trial status empty. No repairs, commits or remaining processes.