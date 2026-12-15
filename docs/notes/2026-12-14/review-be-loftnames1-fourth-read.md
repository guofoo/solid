# Review BE, fourth read of loftnames1: the last message (Codex, gpt-6.3-astra, high effort; 21:15 to 22:42 on 2026-12-14)

Session `01a274d3-9797-7e41-a15e-d34b17b8bb48`. The trial read: `trial/loftnames1-port` `7cae589f` in `.worktrees/new/trialA` (main `ff2246d0` after the port with `loftnames1` `7937a914`). The report is `review-be-loftnames1-fourth-read-report.md`; the regression, the outputs and two parts are in `review-be-evidence/fourth/`.

Not clean — the same wrong-number fault as N-349 survives when a grid loses its second direction.

**Finding.** On a 2 × 2 grid, Chamfer 1 correctly names the edge at (35,24,20) by row 2, column 2. Turn off **Second direction** and the failure notice and Properties call it “copy 202”. Undo restores the correct words and 7995 mm³. Redo and reopen restore the wrong number. Both removed second-row positions fail my regression. Three nested grids reproduce it.

The saved description remains correct. The formatter uses the pattern’s current kind to interpret the retained slot. No work lost, wrong edge taken or platform regression found.

**What held**

- All 555 grid cells passed against independently constructed expectations. Restoring the ordinal failed **285/555**, 95 per reading, and six of twelve descriptions in my earlier regression.
- All six finish replays matched the old platform byte for byte. Fillet centre Y 9.980, Chamfer 9.988.
- All 315 names, 88 reference cells and 480 additional names held.
- The v0.34.4 Hole stayed at (30,24,20), volume 7607.301 mm³, through the spacing edit and reopen. Its old saved words remain as documented.

| Run | Passed | Seconds |
|---|---:|---:|
| Release build | Success | 159 |
| Source guards | 34 | 105 |
| Requested model tests | 53 | 539 |
| Engine | 464 | 356 |
| Facade | 46 | 2170 |
| Volumes | 39 | 140 |
| Demos | 34 | 1196 |

Zero failures in the requested runs. Ten facade tests ignored. No whole app, model or workspace run, previous-platform rebuild or unrelated earlier put-backs. No requested probe skipped.

[Full report and evidence](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/review-loftnames1/report4.md)

All 68 directly driven windows quit remotely and were confirmed gone. Git status empty at `7cae589f`. Nothing of mine running. No changes or commits.