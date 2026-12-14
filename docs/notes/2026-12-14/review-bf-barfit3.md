# Review BF, second read: `barfit3` (Opus 5.5), 2026-12-14, asked at 06:54 and saved at 07:10 by the clock, at `ae789ae5`

Saved by the architect from the reviewer's hand-back message, unchanged. The reviewer could
not write a report file, so the message is the report. Its evidence is in the session
folder `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBF/second/`.

---

**Clean by N-101.** Second read of `barfit3` at `ae789ae5`: no number is cut inside its no-break group, nothing was lost, and nothing moved outside a sketch. Evidence is in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBF/second/`.

1. **The cut.** I swept widths 640→300 in 2-point steps, down and up, on hidden windows.
   - Names: "Load 1 400 N and 2 500 N" (U+00A0 and U+202F), "…1 400 N and 3 600 N" (U+2007), and "Load 1 400 N" (U+00A0).
   - Each group shows whole ("1 400…") or not at all ("Load…"). 342 rows each, 0 bad, up equals down.
   - A status over three lines with 45 grouped numbers, at widths 1400→300 in 4-point steps: capped at widths 300–928, 3 lines, always cut at a real break, 552 rows, 0 bad.
   - Fallback, from reading the code: a first token that holds a no-break space and does not fit now gives "…" alone. Before, it showed its first letters. Nothing else of the fallback changed, since the letter search is the same.
2. **The literals.** Three fresh windows gave exactly the hand-typed strings: "Load…" at 390, "extruded.…" for "22.5" at 354, "Bracket…" at 396.
3. **Put-backs.**
   - The old whitespace rule fails the 3 grouped first-draw cells on content ("Load 1…"), plus the status test ("Load 1…").
   - The refit at Finish taken out fails all 9 first-draw cells: the readout is not shown.
   - It is so: the branch took out only `status_fitted = None`.
4. **Nothing else moved.** The 21 states outside a sketch differ from `fa8f2ccb` by 0 pixels in the whole frame. The three "14" documents at 640, 900 and 1320 and back read the same as in my first read.
5. **Runs** (four threads): the six filters, 147 passed, 0 failed, 1 ignored, 107 s. Demos v0.21 and v0.34: 2 passed, 122 s.
6. **Changelog.** The no-break line is gone from "Still open", and nothing false is left.

**Incident:** I quit one of my own windows (pid 12037) while its sweep was still running. I reran that sweep cleanly; the figures above come from the rerun.

**Not run:**
- the app's whole crate, model, engine, volumes, other demos;
- U+2007 on its own in a capped status;
- the "…"-only fallback on a window.

`git status` is empty, the worktree I added is removed, and nothing of mine is running.
