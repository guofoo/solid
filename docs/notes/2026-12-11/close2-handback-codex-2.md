# `close2`, second round: the Codex engineer's hand-back (2026-12-11, 21:56)

Word for word (its `report2.md`). Head `b2b374a1`: merge of `main` `d38d96ef`, code and tests `6b9ad666`, changelog `b2b374a1`. Its table of replays is `close2-round2-replays.md` beside this file.

---

**Can this be merged?** Yes, pending AM’s rereview.

Clean `close2`. Merge `d38d96ef`, code/tests `6b9ad666`, changelog `b2b374a1`. Tagged text unchanged. Worktree Makepad `15cf31c3a`.

Five hidden replays per build show vertical cue move, receipt/freedoms and length after Length 2→50 (mm). “Trade” falsely said “follows”.

| Alt/row | Tagged e2c44c40 | Before 89f453d0 | Final b2b374a1 | Final saved tip |
|---|---|---|---|---|
|30/410 Return+click|0 kept/2 30|.003 trade/3 30.257|.003 unsquared/3 30|(80,12.138196)|
|2/410 Return|0 kept/2 8|.001 trade/3 9.106|.001 unsquared/3 8|(109.000001,12.001454)|
|30/406 Return|.172 trade/3 30.257|.172 trade/3 30.257|.172 unsquared/3 30|(80.000492,12.306757)|
|30/409 Return|.045 trade/3 30.257|.045 trade/3 30.257|.045 unsquared/3 30|(80.000034,12.180337)|

[All saved corners, cues, receipts and edits](/private/tmp/claude-501/s/283008210176/scratchpad/codex/close2/round2/replays.md). Final corners stayed put, starting (80,−30) (115,−30) (115,12.135) (110,12.135), or (109,−30) (119,−30) (119,12) (111,12) for Alt 2. The cue still predicts vertical where the angle stays free.

Only 12 Swing expectations changed. They expected movement, vertical and a traded 30. N-191(2–3) requires no movement, unsquared and 30 retained.

**Private rule-outs on `b2b374a1`**

Removing N-191 failed freedom and first edit in 12 Swing, five replays and two exact contacts. Removing the note failed empty-summary receipts. Skipping old points failed the unit and window click (40.007→40.000573). Removing the corner check failed 27 cells. Restoring the old cue order failed 15.

`6b9ad666` passed 30 focused tests. `b2b374a1` passed 1,087 app, 34 demos, 3 `opens_as_main` and 7 `sketch_file_roundtrip`. Four ignored tests, AM’s grid and the volume gate weren’t run.
