# `close2`: the fresh engineer's hand-back on the cost of the check (Codex, `gpt-6.3-astra`), 2026-12-12, ended 07:43

Head `e6ac7fb8` on `close2` (parent `b7aad797`). Brief: `close2b-codex-prompt.txt` (decision N-209). Its final message first, then its report, both word for word.

---

**Merge after AM’s independent review.** The repair is committed locally as `e6ac7fb8` on `close2`, with a clean worktree.

The check moves all free points together in two deterministic poses. It costs **two extra solves, four maximum** with retries. The original step and acceptance tolerance remain unchanged.

Solves retained free motion. The grid needed no displaced solves. Six initial probes failed angular verification in four 0.01 mm cases. All six recovered at half-step with finer solver precision.

**Against `b7aad797`, every reviewer result matched.** 32,764 closes, 3,960 trades, zero false or unsaid moves. All 272 angle cells matched. All 540 side cases matched, with zero false or refused true trades. All 96 tiny-round cases matched. All twenty window saves were byte-identical.

Restoring the old loop failed both count tests, including 815 versus 45 calls on Arc 32. Always-true failed both contact tests. Removing retry or refinement failed the short-return test.

| Extra curves | Thread CPU |
|---|---:|
| 63 arcs | 0.315 s |
| 21 arcs | 0.016 s |
| 63 lines | 0.008 s |
| 100 lines | 0.018 s |

**Final head passed** — sketch tools 184/122 s, app 1,116/6,032 s (four ignored), model files 10/18 s, demos 34/734 s, engine 451/364 s.

No requested run skipped. Full model and volume gate unrun. Arc 32 still takes 0.784 s of UI CPU.

[Full report](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/close2b/report.md)
---

# close2 · v0.34.3 · N-209

Local commit `e6ac7fb82b40f9d8fea76c9d3b78a800ffdfec6b` on `close2`, parent `b7aad797`. No merge, push, changelog change, vendor change or existing expectation changed. The close's choices and words stay as in N-197. The independent read is still required by N-101.

## Cost and decision

`Chain::length_follows` retains the two early answers for zero freedoms and for an untied chain with only its translations. A radius alone cannot move the line. Otherwise it displaces every free point at once in a copy of the accepted trial with the same part holds. It indexes directions by the golden angle from the new end, so unrelated points added before the chain do not rotate the chain's steps. A second copy turns every direction a quarter turn. Both start from the trial, never from a previous answer. A change over 0.000001 mm declines the trade immediately. The initial step is unchanged at 16 × sqrt(2 L × 0.000001) mm. One retry per failed solve uses half that step and the engine's existing polish target. A second failure in a direction declines the trade. A normal probed trade costs two extra solves, at most four, independent of point count. Only the loop over two directions and the bounded retry can ask for a solve. No probe is stored.

The engine's inspection can keep the seed on verification or on the exact radii-only path. It can also do extra solves to report redundant relations. The new `SketchGeometry::probe_points` asks for positions only, uses the ordinary solve from the supplied geometry, skips those diagnostics, and uses the smaller internal stopping residual only on retry. The accepted length and angular tolerances are unchanged. The trial and normal editing paths are unchanged.

## Results from the private copy

The engine did retain free motion. In `measured-a_free_neighbour.txt` the 2 mm link's end started at (0, 42), was seeded at (−0.047191608, 42.043231379), and finished on the closing axis at (0, 42.043221515). The 8 mm side changed by 0.000467079 mm. In `measured-a_free_height.txt` the origin case moved the corner by 0.019882522 and 0.040215421 mm with length changes below 2e-13 mm. A projection can take a point closer to the old pose than to its seed. It does not simply restore the trial.

A failure can mean a displaced sketch has not converged closely enough to pass the final angle check. The first prototype using `solve_in_place(None)` with the ordinary target even on retry refused four true trades in AM's 540 cases. These are the 0.01 mm free-height return with two distant free lines, origin and free, Return and click. Shrinking the step alone, even through 1/1024 in an exploratory diagnostic sweep, did not recover all four. The engine checks Horizontal and Vertical both in mm and degrees. The new half-step retry with `polish_options` recovered every case. Logs are `first-ram3_side.txt`, `smaller.txt`, `precise.txt`, then `measured-*.txt` for the final algorithm. The exploratory sweep ran only in the private copy.

| AM probe | b7aad797 | e6ac7fb8 logic | Displaced solves on the repair |
|---|---|---|---|
| Grid | 32,764 closes, 3,960 trades, 0 false, 0 moved unsaid | Same, 32,764 identical cell lines | 0, every trade took a shortcut |
| Angles | 272/272, 1,360 rectangles of 1,912 after edit | Same | 0 |
| Side cases | 540, 0 false, 0 true refused | Same, 540 identical lines | 366 successes and 6 initial failures, all 6 retries succeeded |
| Tiny rounds | 96 cases, 72 true trades and 24 Alt controls | Same, all 96 verdicts identical | 168 successes, 0 failures |

The grid also kept 31,188 agreements, 1,576 differences said, and 1,016 cues followed by a refusal to square. The 96-case figure in the brief includes the 24 controls. AM's saved lines have 72 marked “follows (true)” and 24 “no typed length at stake”. `check.py` compares the grid and side outputs and strips the trailing receipt to match AM's recorded tiny-round format. See `check.txt`. These runs appended AM's two Rust sources to a private archive, instrumented the probe for the counts, and removed the instrumentation for CPU. Only test row order changed afterwards.

## Thread CPU in seconds

AM's `ram3_cost` and `ram3_cost_arcs` on the origin Return, serial, timing `Drawing::commit` as in AM's harness, including its test replay. First two columns from AM's third read. New figures in `cpu.txt`.

| Extra curves | dee04d8d | b7aad797 | Repair |
|---|---:|---:|---:|
| 63 arcs | 0.287 | 34.682 | 0.315 |
| 21 arcs | 0.014 | 0.577 | 0.016 |
| 63 lines | 0.008 | 0.432 | 0.008 |
| 100 lines | 0.020 | 1.628 | 0.018 |

## Counts and fault replays

The count tests use the engine's thread-local `solver_work::take().calls` around Return with the harness-only replay disabled. The 12 cells use 5, 21 and 63 free curves. At every size, the platform call totals on `dee04d8d`'s relations code and the repair were respectively 43 and 45 for arcs tied on the rim, 10 and 12 for untied arcs, 37 and 39 for lines tied on the segment, and 8 and 10 for untied lines. The earlier rule refused the tied cases. Those figures are cost baselines only. The 63-arc test separately checks the complete receipt and all seven relations on the reopened file, including PointOn at Arc 32, two horizontal, two vertical and only lengths 30 and 40.

All rule-outs ran in the private tree with its own target. Each failed on an assertion, exit 101.

- Restoring `b7aad797`'s loop gave 119 calls against 45 for five tied arcs and 815 against 45 for Arc 32 among 63 (`old-table.txt`, `old-loop.txt`). The first table order had stopped at eight against ten on untied lines, so the tied-arc case now runs first.
- Unconditional true failed both the free-neighbour and exact-contact tests (`always.txt`). The first edit produced 9.105573 mm in place of 8 and 30.265492 or 31.048349 mm in place of 30.
- Removing retry and retaining a retry without refinement each failed the new 0.01 mm test on “was not squared” (`no-retry.txt`, `no-refine.txt`).

## Final runs and hand-back

**Ready for AM's independent review. Merge after a clean read.** The worktree is clean on `e6ac7fb8`. No answer changed in the supplied probes or window comparisons. No sentence of the close's changelog piece needed editing.

All on that head, release, offline, four build jobs and four test threads, one run at a time. Times from `date` on 2026-12-12 PST. Each row has the command and times in the corresponding `.time` file, output in `.txt`. The full app run stayed in the foreground until it exited.

| Run | Start–end | Wall seconds | Result |
|---|---|---:|---|
| sketch-tools | 05:41:23–05:43:25 | 122 | 184 passed, including all 29 close tests and the 2,688 near-axis cells |
| app | 05:43:25–07:23:57 | 6,032 | 1,116 passed, 0 failed, 4 ignored across four binaries |
| model | 07:23:57–07:24:15 | 18 | opens_as_main 3 and sketch_file_roundtrip 7 passed |
| build | 07:24:15–07:24:15 | 0 to whole seconds | app and remote client built |
| demos | 07:24:15–07:36:29 | 734 | 34 passed by demo_verdict, 0 failed |
| window | 07:36:29–07:37:01 | 32 | 20 scripts and AM's Arc 32 case, 21 byte-identical saves against AM on b7aad797. The 20 also match AM's tagged files |
| engine | 07:37:01–07:43:05 | 364 | 451 passed, 0 failed or ignored |

The hidden release window on a copy of arcs63.solid selected construction Arc 32 at (238.121, 89.121). After `30 0`, `40 90`, `30 180` and Return it reported “Outline added: 2 horizontal, 2 vertical, 1 coincident, 2 length dimension. The length of Line 3, 30 mm, follows from the close and was not added”. The panel showed 316 degrees of freedom and the saved file contained all seven expected relations. UI thread CPU went from 0.137 to 0.921 s, a 0.784 s increment. The last frame was 1,511 ms old after Return, 660 ms before. This is still synchronous work below the worker threshold. Each solve still costs more as the sketch grows. See `windows/close-arcs63.txt` and `windows/close-arcs63/close.png`. The driver used private folders, the remote client's quit, and pgrep to confirm each exit. All 21 checks were clear, and no app from this worktree was running at the end.

No requested run was skipped. I did not run the full model or workspace suites, the volume gate, ignored timing and differential demo tests, the separate fixed70001 script missing its source document, or new face or Parallel/Equal shear probes. The finite samples cannot prove the answer for arbitrary mechanisms. The pre-existing cue limit remains. The architect's merge and release check follow review.
