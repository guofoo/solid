# Review AO of `points1` (Opus 5.5), 2026-12-12: not clean on two findings

The reviewer's final message, word for word, read at 06:50. It read and ran the trial
merge `ab2a9d43` (`main` at `db134a42` and `points1` at `41c66f46`) in
`.worktrees/tester`. Its working notes, with every step and figure, are
`review-ao-points1-working-notes.md` beside this file; its brief is
`review-ao-points1-brief.md`. The rulings are decision N-211; the follow-up to the
engineer is `points1-codex-followup-1.txt`.

---

**Not clean.** No work is lost and no part or number is wrong: the designer's triangle extrudes to 3000 mm³, matching the hand figure. Two findings make it not clean. The report is /private/tmp/claude-501/s/283008210176/scratchpad/reviewAO/report.md.

**Findings, worst first**
1. **A typed join that closes an outline with typed legs over-defines it without a word, and the legs can no longer be edited.**
   - Steps, on the hidden window: Sketch Front, Line, click (-60,-40), `30 0` Return, `20 90` Return, Escape. Then Line, click (-60,-40), `36.0555 33.69` Return.
   - The window says "Joined at (-30, -20). Segment 36.056 mm at 33.69 degrees. Closed outline" and "Under-constrained: 2 degrees of freedom".
   - The saved file keeps Length 30, Length 20 and Angle 213.69006752597977. The joined side's length (constraint id 5) was dropped, and the receipt does not say so.
   - Changing Length 1 to 35 is refused: "Refused: the constraints cannot all hold. Conflicts with … Angle 1 = 213.69°". Length 2 → 25 and the angle +5 are refused the same way. The solver lists nothing as redundant.
   - With the same diagonal placed with Alt (not joined), all four edits are accepted. `main`'s own typed close of this triangle adds no length or angle for the closing side.
2. **The changelog's rule says more than the build does.** It says "When the gap rounds to zero in millimetres, Return or a click joins the typed end as a click there would." That is false for the chain's own first corner.
   - Steps: Line, click (-60,-40), `30 0`, `20 90`, `36.0555 213.69` Return, Escape.
   - Point 4 is saved at (-60.000012958482515, -39.99995756847702), 0.0000443 mm from the start. The sketch is "open at 2 points" with 0 closed outlines, and neither the cue nor the receipt says anything.
   - A click there closes the outline. It is the same when the start is an existing point of another line, which is ruling 2's case to the letter.
   - The code skips chain corners on purpose (`is_corner` in `prepare_typed_join`). v0.34.2 behaves the same.
3. **Small, in the record.**
   - "Rounds to zero in millimetres" reads as under 0.5 mm; the limit is 0.0005 mm.
   - The panel shows the side typed at 33.69 as "Angle 1 = 213.69°". The cause is old: `main` shows a typed -60 as 300°.

**Confirmed**
- **v0.34.2 fault** reproduced: "No outline selected" on the second click.
- **Ruling 1:** the second click takes the nearest point not yet picked within 3 px, the origin included. Taken out alone it fails 12 of the 40 cells plus two tests; the whole commit out fails 28 of 40.
- **Ruling 2:**
  - Join limit: a gap of 0.0005 mm joins, 0.0005001 does not.
  - Which point: the nearer of two is joined, as a click would.
  - Receipt: length and angle match the saved coordinates.
  - Alt: places the end free, by Return and by click.
  - Undo/Redo: one Undo removes the side whole. The file then differs from before only in the id counters, as for any Undo. Redo restores it byte for byte.
  - Rule-out: 24 of 40 fail without it.
- **Draft kept on Coincident:** 28 of 40 fail without it.
- **41c66f46:** with it out, one test (two cells) fails; the engineer's second failing test was not found in the two modules run.
- **The 40 cells:** Line only, by construction (the table's filter is the repair's own test). 4 targets × 5 gaps × Return and click, all asserted on the saved, reopened file.
- **Ruling 3:** no merge of points was built. The changelog's "Still open" paragraph is true to the letter.
- **close2:** `git merge-tree` lists no conflicted file, and this branch's lines are outside `close_square` and `add_only_what_holds`.

**Runs on ab2a9d43**
- **App crate:** 1107 passed, 0 failed, 4 ignored. **real 8801.51 s, user 35976.61 s, sys 5639.41 s**, with load 40–56 on 18 cores.
- **Model file tests:** `opens_as_main` 3 and `sketch_file_roundtrip` 7 passed.
- **Demos:** 34 passed.
- **Volumes:** 39 compared, all as recorded.
- **State at the end:** the worktree is clean at HEAD ab2a9d43, and nothing of mine is running.

**Not run**
- close2's own `close_tests` on the combined tree.
- The whole crate with 41c66f46 taken out.
- The engineer's runs at 2402487e.
- The engine and model whole suites.
- A frame on the real GPU.
- Slot width or arcs typed onto a point.
- A sketch on a rotated face.
