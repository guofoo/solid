# `smalls2`, round 4: the hand-back (Opus), 2026-12-13

The engineer's report, word for word, as it reached the architect at 13:43 (the round was
sent at 09:40; head `b976d2ff` on `smalls2`). The message it answers:
`smalls2-round4-message.md` (decision N-283). What followed: review AS's third read
(`review-as-smalls2-third-read-prompt.txt`).

---

smalls2 round 4 (N-283) is done. Head is b976d2ff, the tree is clean and none of my apps or runs are still going. The merge 708b6bff (heldcue1, refgone2) came first: refgone passed 32 there (382/528/1 s real/user/sys).

1. Main brought no other test that checks a panel's words exactly: promises.rs and health_table only test that the text contains them. refgone's volumes are the same to the digit before and after my four cells: the four lines differ only in words, 0 in numbers.
2. **Hint.** The status gets the whole line its text needs. The hint gets what is left of the bar's line (one line, cut with "…"), or nothing if under 48 pt is left (`fit_hint`/`hint_room`). The demo step checks the status lies inside the window, and adds a step (d).
   - Rule out: `hint_room` gives the hint its full width; the 3-width hint cell fails. With the whole rule out, the demo step fails at (a): the 3-line rename gets cut.
3. **Three lines at most.** `cap_status` runs after the fit. The selected row's notice is now a row's piece, not part of the receipt (`receipt_row`/`split_row`). New table of 6 kinds × 640/900/1320, plus real-path cells for Sketch 4 and Count 9.
   - Cap out: 3 of 18 fail (long prompt, long receipt, table).
   - Notice folded back: 2 of 18 fail (both real-path cells).
   - Pieces ignored by the fit, this round's version of round 2's change: 11 of 18 fail (6 bar_fit, 5 notices).
4. **Ink.** The label sits 1.5 lower in its ground and the ground 1.5 lower: ink rows are 795–804 at 1320 (tag 795–804) and 675–684 at 900 (tag 675–684). Without the move: 792–801.
   - The demo's 2/3-line receipts got longer and its strip moved to 4 pt above the view's bottom, because a second line now starts 6 pt above it.
5. Changelog: written to the bar as it is now; the 137-pt example is gone; the two known items are listed.
6. (b) The second failure came from `finish_modifier`: it did not mark the failure as already said in the receipt. Fixed with `says_failure`. A new cell checks the whole bar.
   - With it out, the cell fails: the failure appears 2 times, not 1.
   - With it in, "Showing Mirror 1" also no longer appears.

Frames, in /private/tmp/claude-501/s/283008210176/scratchpad/smalls2/r4/frames/:
- long-name-900.png
- sketch4-900.png
- one-line-1320.png (compare with the reviewer's s3-rect-return-tag-1320.png)
- one-line-1320-without-the-move.png
- count9-900.png

Runs on b976d2ff (real/user/sys s):
- named set (seed_off, bar_fit, rename_exits, field_numbers, notices, Edges cell): 54 passed (726/2247/122)
- app whole crate: 1300 passed, 0 failed, 4 ignored (already #[ignore]) (5319/18093/436)
- demos: 34 passed, 0 did not (851/606/80)
- model+engine: 1334 passed, 0 failed, 4 ignored (4342/6029/62)

Not run:
- refgone on its own at the final head (it ran inside the model's crate)
- the rule-outs for the ink, which were checked by frame only
- the demo with the cap rule out
- volumes.sh
- frames at 640

Commits: 37b2bb4b, 9c1c84e2, b976d2ff.
