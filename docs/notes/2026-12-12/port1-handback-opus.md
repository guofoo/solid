# `port1`, the tree on the updated platform (Opus 5.5), hand-back of 2026-12-12: builds and passes on makepad `57c69fb07`; three failures open in compare mode

The engineer's final message, word for word, read at 10:53. Head `7c75e5f8`. Its table
of every difference as it ended, with where each row stands and the hand-back's detail,
is `port1-differences-final.md` beside this file; its draft of the changelog's piece is
`port1-changelog-piece.md`. The review is review AQ's (Codex):
`review-aq-port1-prompt.txt`; decision N-224.

---

port1 hand-back. Head 7c75e5f8; makepad is still 57c69fb07.

**Does it build and pass on 57c69fb07?** It builds. After the repair, solid-engine and solid-model pass. With SOLID_SKETCH_COMPARE=1, model has three failures. They are already there at 078821b9, so the row-12 repair did not cause them.

**Final run (078821b9, four threads):**
- Suite 2527 passed / 1 failed / 8 ignored, in 4 h 46 min. v0.34.2 was 2500/0/8; 2528fb2a (six jobs) was 2487/13/8.
- The one failure was the dimensions cell you named.
- Volumes: 39 bodies, all as recorded (6 min). Demos: 34/34 (29 min).

**Row 12, repaired again (7c75e5f8):**
- ec3795e3 turned the cell. With the holders taken out it passes and fixed_places fails; on 2528fb2a it passed.
- My narrow runs missed it because they never ran model's `dimensions` crate. That broke the "whole test crate" rule.
- My first draft, a re-solve for each fixed thing, failed settle_cost: the channel's refused Horizontal went from 7 calls / 125 iterations to 11 / 520.
- The engine now names a held Fix only if it is in a Conflicting or GeometricallyImpossible group of `Report.conflicts`. This adds no solve. The old platform has no such field.
- The dimensions cell is unchanged and passes; fixed_places passes.
- New pair: both ends of Line 1 fixed names both Fixes; one end fixed with Line 1 dimensioned 60 names only the two lengths. v0.34.2 gives the same two sentences.
- Rule-out: with the repair out, the cell and the pair fail; with no holder named, the pair and fixed_places fail.

**Runs after the repair (four threads):**
- Engine 453/0 (7 min); model 832/0/4 (57 min); app refusal tests 305/0 (2 min).
- I chose the app tests by name: `dimensions::`, `sketch_tools::`, `sketch_trim::`, `sketch_copies::`, `fields::`.
- Model with compare: 829/3/4 (66 min).

**Open: the three compare failures.**
- `fully_fixed_edits` (radius 1.5e-9 from the reference) has failed in compare mode since 2528fb2a.
- worker_snapshots' `dimension_worker` and sketch_more's `pattern_direction::five_ring` pass with d863e521 (row 11) taken out.

**Records commit and merge:** 5282a742, records only. Every changed line, grouped by ruling, is in its message (`git show 5282a742`). Main is merged at 078821b9.

**Rows 8/9:**
- The two cones are kept faults. They are held by their step and by still breaking the coarseness rule, so both tests fail on the old mesh.
- The window writes "about 900"/"about 900" and "about 1500"/"about 1000" (old/new) until the exact body arrives, then 861.017 and 1446.274 on both.
- The frames show the exact body, so the slivers do not show.
- An STL taken before the exact body carries 862.18/864.77 and 1450.17/1464.11. The exact body's STL is refused on both platforms.

Not rerun after the repair: the app's whole crate, demos, volumes.

Everything else asked for is in `/private/tmp/claude-501/s/283008210176/scratchpad/port1/differences.md`. That includes the commit list and the lock-message correction (makepad-hal, not makepad-platform), the exact_report search, my wrong word on the guard, the earlier runs' times, row 14, the old-platform check of each repair, and `solver-with-a.diff`. The frames are under `/private/tmp/claude-501/s/283008210176/scratchpad/port1/frames/`, the changelog draft is `/private/tmp/claude-501/s/283008210176/scratchpad/port1/changelog-piece.md`.
