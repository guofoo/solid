# rectsize1, the test before the merge: the hand-back (Codex, gpt-6.3-astra, high effort; 00:36 to 00:53 on 2026-12-15)

Session `01a2776f-ecd1-7bd2-be10-5ab149b9b5f3`, working in `.worktrees/new/reviewP` on `trial/rectsize1-port`, head `b4f9f20c` (one commit above the trial `3953a760`: tests and the changelog only). The last message, as received.

**Committed `b4f9f20c` on `trial/rectsize1-port`**, one commit above `3953a760`. No production changes.

### Grid

Added 32 cells covering all four corners of Point 1 × Width, Height, Centre U and Centre V × free and fixed. Each checks saved coordinates by identity, preserved relations and dimensions, the receipt, repeated typing and Undo. I included a perpendicular Length to exercise dimension preservation.

| Result | New cells | Full grid |
|---|---:|---:|
| Ordinary reaches | 16 | 119 |
| Reaches with a sentence | 8 | 24 |
| Unchanged refusals | 8 | 73 |
| **Total** | **32** | **216** |

All three intact runs agreed on every typing.

### Cut

Removing only the ordered rectangle block produced **18 content failures**. At bottom right, top left and top right, all four free fields failed, as did fixed Width and Height.

For example, free Width 60 moved top-right Point 1 from (50, 30) to (0, 10), instead of (60, 30). Four fixed sizes refused and two grew in the wrong direction.

The block was restored before the remaining runs.

### Verification

All runs were release, offline, four threads.

| Run | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| Grid 1 | 7 | 0 | 0 | 192 |
| Cut alone | 6 | 1 | 0 | 16 |
| Grid 2 restored | 7 | 0 | 0 | 20 |
| Grid 3 | 7 | 0 | 0 | 10 |
| App modules | 467 | 0 | 0 | 240 |
| Model sketch integration | 95 | 0 | 0 | 208 |
| Model sketch units | 4 | 0 | 0 | 9 |
| Source guards | 34 | 0 | 0 | 86 |

The changelog lists all three outstanding findings under v0.34.6.

```text
 CHANGELOG.md                           | 15 ++++--
 app/src/fields/tests/size.rs           | 88 ++++++++++++++++++++++++++++++----
 app/src/fields/tests/size/documents.rs | 20 ++++++++
 3 files changed, 111 insertions(+), 12 deletions(-)
```

Whole crates were skipped as requested. The trial tree is clean and nothing of mine remains running.

[Report and cut evidence](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/rectsize1/report.md)