# Review AM of `close2` at `89f453d0` (Claude, Opus 5.5; the other kind than its writer)

2026-12-11, about 17:11 to 19:25. Worktree `.worktrees/reviewA`; logs and probes in the
scratchpad's `reviewAM/` (`act/`, `logs/`, `parts/`, `probe/`, `tools/`, a build of
`e2c44c40` in `bin-e2c4/`). The reviewer could not write a report file; this is its
hand-back, word for word.

**Not clean.** `close2` (`89f453d0`) does the job N-182 asks: in everything I ran, no corner
moves without being said. But on AK-3's own chains it now saves a false sentence and a part
that changes shape at the first edit.

**Findings**

1. **AK-3's chains, run with the reviewer's `alever30-ret`, `alever30-click` and
   `alever-ret`.** The swing lands where the circle of the Alt length just touches the
   closing axis, and the close then drops a length. Receipt: "The length of Line 4, 30 mm,
   follows from the close". That is false: the panel shows "Under-constrained: 3 degrees of
   freedom" (2 on `e2c44c40` and on old `main`). Setting Length 2 to 50 saves (110, 16.0675)
   and (80, 12.135): Line 4 becomes 30.257 mm and leans 7.5 degrees. On `e2c44c40` it stays
   30 and vertical. The 2 mm script loses its typed 8 the same way. `e2c44c40` already does
   this when the Alt pointer is 1 to 4 pixels off the row (rows 406 and 409, same file). The
   branch now also does it at AK-3's own row, and its cell `n182_the_cue_moves…` (Swing
   rows) expects the trade without checking the freedom.
2. **Changelog's "Known limit" is too narrow.** It names only a corner tied to a nearly
   vertical line. On the window, an earlier Alt side followed by a typed 5
   (`act/earlier-*.act`, no tie) gives the cue "vertical" and the receipt "…not squared".
3. **Untested pieces (minor).** Removing the click receipt's new `{note}` fails no cell.
   Removing the old-points check fails only the unit test.

**AK-3 itself.** Cue, receipt and file agree to the digit: last corners drawn at
(80, 12.138196) and (109.000001, 12.001454) are saved at (80, 12.135) and (109, 12), said as
0.003 and 0.001 mm. The other corners are exact. Undo/Redo takes one step each way, and a
reopen-and-resave is byte-identical.

**Rule-outs**
- Check out: 26 cells fail (12 old-cue, 8 earlier-Alt, 4 origin ties, 2 trade), as the
  engineer reported.
- Old cue order: the 12 swing cells fail.
- Traded length not restored: the trade test fails.

**Grid:** 32,764 closes; 32,524 cue and commit agree; 240 disagree and say so; 0 moved
unsaid.

**Runs on `89f453d0`:** app crate 1083 passed, 0 failed, 4 ignored; model file tests 3 and
7 passed; close tables 77 passed. Twenty window scripts (19 meaningful) give byte-identical
files to `e2c44c40`, shaft 65282.295.

**Not run:** the 34 demos, the volume gate, a part's own corner, the changelog example on
the window.
