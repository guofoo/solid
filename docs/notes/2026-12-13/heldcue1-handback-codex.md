# `heldcue1`: the hand-back (Codex, a fresh engineer), 2026-12-13

The engineer's final message, word for word, as it reached the architect at 07:42 (the work ran from 06:47; head `74adcff5` on the branch `heldcue1`, cut from `main` at `02539e3f`). The brief it answers: `heldcue1-brief.txt` (decision N-284). What followed: review AV's read of it (`review-av-heldcue1-message.md`). Its folder is `scratchpad/codex/heldcue1/` in the session folder (cleared by a reboot).

---

**heldcue1 · 74adcff5**

**Cause**  
`finish_file` collected “Saved” before F replayed, then `collect_answer` wrote the complete receipt ending in “Fit to view”. On redraw, `sketch_hover_at` called `show_on_curve`, whose fresh status replaced every answer.

**Repair**  
Replay records the camera answer’s position and the unsnapped point under the still pointer. A matching hover updates only that answer once, preserving later answers too, while a pointer move publishes normally.

**Table**  
Seven acts left an editor open on the fixture — Save, Escape, Coincident, Sweep, Apply Sweep, Rib and Edit Row (Sketch 2). Each ran against Fit, Front, Back, Top, Bottom, Right, Left, Iso, F and Shift-F. Perspective affects only the model camera. All 70 matched sequential answers and saved bytes. Reversing `90b9bbbc` lost receipts in 30 cells and failed Save–F–W on text.

**Hidden windows**  
F alone after Save settled on the Path cue for Point 179 at (248, 114). Save–F on arcs63 and comp32, plus Save–Fit on arcs63, showed Path added, Saved, then that cue. Moving replaced the line. The long path clipped the cue’s tail at 1320 px. v0.34.3 showed Saved then Path added. All three files matched byte for byte.

**Real/user/sys seconds**

| Run | Result | Seconds |
|---|---|---|
| F alone | 1 passed | 2.24/0.58/0.27 |
| Trace with build | Reproduced | 9.80/0.69/0.36 |
| Repair removed | 2 failed | 39.64/86.98/4.45 |
| Release build | Passed | 1.29/0.05/0.17 |
| Windows | 6 passed | 12.04/4.69/2.08 |
| Narrow | 29 passed | 216.18/308.63/20.12 |
| Requested modules | 319 passed | 223.71/770.26/54.86 |
| App | 1,186 passed | 2085.92/7839.16/714.74 |
| v0.34, v0.33 | Both passed | 195.76/138.54/10.68 |

Skipped 72 status tests, four ignored tests, other demos, volumes and separate workspace suites. Local commits only. Tree clean. Nothing of mine running.
