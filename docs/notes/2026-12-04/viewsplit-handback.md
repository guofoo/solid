# viewsplit: the hand-back

By a Codex engineer (`gpt-6.2-sol`, high; session `01a2450e-e68d-7f52-90e5-b1a5c6b0886d`), 23:15 on 2026-12-04 to 00:20 on 2026-12-05. The brief is `viewsplit-brief.md`. The branch `viewsplit` stands at `0d2f4f91` (the split is `33002b85`).

**Can this be merged: Yes**. Split commit `33002b85`, latest `main` merge `0d2f4f91`. The diff is confined to `crates/viewport`.

New `.rs` files by line count are camera 194, drag 548, draw 212, events 216, reference 175, scene 118, script 42, selection 136, shaders 206, and state 58.

`view.rs` is 289 lines. The widget and shader structs stay for Makepad derives. The app’s path-specific guard keeps `draw_scene` and `semantics` there. The shader include preserves its registration scope.

The token comparison matched all 55 original items and 85 methods exactly once. Zero bodies were unmatched. [Proof script](/private/tmp/claude-501/s/283008210176/scratchpad/viewsplit/prove-moves.py) · [Line-by-line wiring and visibility changes](/private/tmp/claude-501/s/283008210176/scratchpad/viewsplit/move-proof.txt)

On `ec58a883`, the release build, 136 viewport tests, 880 app tests (4 ignored), and **34 of 34 demos** passed. After the latest merge, all targets built and the source guard passed.

Bracket, flange, and knob each differed by zero pixels. [Frame comparison](/private/tmp/claude-501/s/283008210176/scratchpad/viewsplit/merged-frame-comparison.log)

All 442 engine tests passed. The supplemental model run remained active at hand-back after one pillow-block timeout. Isolated retries passed on both baseline and branch. [Model log](/private/tmp/claude-501/s/283008210176/scratchpad/viewsplit/model-engine-tests.log)
