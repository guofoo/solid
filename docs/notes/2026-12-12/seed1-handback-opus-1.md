# `seed1` (Opus 5.5), first hand-back, 2026-12-12: the five rulings built, narrow runs only

The engineer's hand-back, word for word, as it reached the architect at about 12:49. It
started at 12:20 on `seed1-brief.md`. Head `8e62f22c`, branch `seed1` in
`.worktrees/v016`. What followed: decision N-234 (three open points back to the same
engineer before its review).

---

**Can this be reviewed: yes.** All five rulings are done. The narrow runs listed below pass and every rule-out fails, but the whole crates, the demos and the volumes have not been run. Branch `seed1`, worktree /Users/edwardtan/git/solid-new/.worktrees/v016, head `8e62f22c`, tree clean, nothing of mine running.

**Commits:** `9cbc475b` model query, `d75f43f2` app with its tests, `eab47261` changelog, `8e62f22c` test tightened.

**Rulings** (cells in `app/src/refresh/tests/seed_off.rs` unless said otherwise):
1. **Row mark** `Mirror 1 (Cut 1 is suppressed)`, from `Mark::Idle` and `Document::repeats_nothing_for`. Cells: enclosure, plus a block with a Hole, Cut or Union seed, by Mirror and by Linear Pattern, seed or middle row off. The caption is checked at every take and is back when re-enabled; saved bytes match. The model's `seed_off` cells now also assert which row is named. Rule-outs: mark out, 5/5 fail (the oracle reports a missing notice). Mark and panel out together: caption asserts fail. Model naming the deepest off row instead of the nearest: 10/13 fail.
2. **Panel:** "The repeated feature, Cut 1, is suppressed: Mirror 1 makes nothing until Cut 1 is enabled". Taken out: 4/5 fail.
3. **Receipt:** "Cut 1 suppressed. Mirror 1 repeats nothing while it is". Cells: one, two, three, four counted ("4 rows"), none, and Undo/Redo, which name the row. Receipt addition out: 5/5 fail. Undo/Redo addition out: 1/5 fails.
4. **Not health:** with the row selected, or after an unrelated rename and its Undo, the bar says nothing of it. The oracle treats the mark as "(suppressed)". It also now counts any other mark on a count-less repeat as a notice; that wider reading may touch status-table cells not run today. Oracle line out: 5/5 fail with "expected Mirror 1: The repeated feature… once" (a missing notice).
5. **No volume change:** the three by-hand parts, through the panel's Suppressed box: link 20318.584/21323.893, shaft 28279.782/29374.939, flange 103329.314/113745.579 (hand figure).

**Runs on `8e62f22c`** (real/user/sys, s):
- model `seed_off` + `opens_as_main` + `sketch_file_roundtrip`: 23 passed; 229.56/518.75/11.47
- app `seed_off`, `patterns::`, `combine::`, `tests::seam`, `tests::sources`: 115 passed, 1 ignored (timing); 167.03/612.67/33.35
- `health_table::notices`: 5 passed; **56.21/131.03/9.67**
- three parts added under `crates/model/tests/seed_off/`; `every_tracked_part_round_trips` passed with them staged.

**Changelog:** `## v0.34.4` added above v0.34.3, with the correction to v0.34.2's sentence.

**Not run:** whole app and model crates, the other status-table modules whole, 34 demos, volumes, the hidden-window check on a release binary.

**Open:**
- No cell holds the `health.rs` line that keeps "Every other feature… is built" when a part has both a failed row and an idle one.
- Undo of a deletion that brings back an idle repeat also gets the addition.
