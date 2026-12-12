# `seed1` (Opus 5.5), second hand-back, 2026-12-12: the four points A to D done; the oracle narrowed back to its ruling

The engineer's hand-back, word for word, as it reached the architect at about 13:36. It
was resumed at 12:51 with the four points of decision N-234. Head `4ca50850` (`47eac921`
code and tests, `4ca50850` changelog). Its review is review AR's (Codex), on a trial merge
of `main` and this head; decision N-237.

---

**seed1, the second round: A to D are done and every run below passed.** Head `4ca50850` (new commits `47eac921` code and tests, `4ca50850` changelog), tree clean, nothing of mine running.

**A.** Cell `a_failed_row_beside_an_idle_repeat_keeps_the_parts_sentence`, run two ways: failed + idle, and failed + idle + a suppressed Chamfer. The branch's bar says "Hole 1 suppressed. Mirror 1 repeats nothing while it is. Fillet 1 failed and is left out. Every other feature of Part 1 that is not suppressed is built". `main` says the same without the addition, by a probe run on `main`'s sources. It is `main`'s sentence kept. With `Idle` out of the match the bar ends at "...left out" and the cell fails.

**B.** Undo of the deletion says "Undo deletion of Mirror 2. Mirror 2 repeats nothing while Hole 2 is suppressed. Selected Mirror 2". Redo says "Redo deletion of Mirror 2. Nothing selected". Roll Forward and Whole body unticked now add the same words; each has a cell and a rule-out that fails.

**C.**
1. The widening was there only so the "mark out" rule-out would fail. It is narrowed: `panel_warning` is `main`'s text again, and the oracle now names any repeat that repeats nothing and has no mark. With the mark out, that assertion fires.
   - With only the oracle's new line out, nothing fails, because `main`'s oracle already expected no notice for such rows.
2. Each such row gets the same expectation as on `main`:
   - **Rows with a repeat notice** (bracket Mirror 1, "mirror on its seed"): panel words expected, as on `main`.
   - **Whole-body repeats:** no panel words without a count.
   - **The enclosure with Hole 1 off:** the only idle rows in the three modules.
3. Narrow runs, real/user/sys in seconds:

| Run | Result | Real / user / sys |
|---|---|---|
| notices | 5 passed | 36.56 / 103.52 / 8.67 |
| `finding_b_a_suppress…` | ok | 271.31 / 640.35 / 17.40 |
| `finding_c_a_selection…` | ok | 361.57 / 714.90 / 25.10 |
| `a_full_count…` | ok | 321.10 / 661.00 / 27.08 |
| `…long_build_is_pending_mirrors` | ok | 242.30 / 565.60 / 16.11 |
| meanings Mirror | ok | 16.90 / 26.72 / 1.01 |
| meanings Pattern | ok | 16.94 / 19.27 / 1.30 |

**D.** On the release build, all three parts:
- The bar, row and panel read as ruled, and the rename receipt carries no idle sentence.
- Volumes, on/off: link 20318.584 / 21323.893; shaft 28279.78 / 29374.939; flange 103623.549 / 114039.813, which is the Pattern row's own body (the root was not read).
- `cmp`: identical on all three.
- **Finding:** in the tree at its default width the row is cut off: "Mirror 1 (Cut 1 is suppres". Picture: /private/tmp/claude-501/s/283008210176/scratchpad/seed1/win/c-link-mark.png

**Runs:** model 23 passed (256.43 / 522.90 / 13.76); app list 118 passed, 1 ignored (184.18 / 686.87 / 39.93).

**Not run:** whole crates, the three table modules whole, demos, volumes.

**Open:** creating a repeat on a row that is off has not been checked.
