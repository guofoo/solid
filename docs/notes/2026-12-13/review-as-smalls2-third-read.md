# Review AS, third read: `smalls2` at `b976d2ff` (Codex), 2026-12-13: clean by N-101

The reviewer's report, word for word, as it reached the architect at 14:21 (the read ran
from 13:45). Its prompt: `review-as-smalls2-third-read-prompt.txt`. Its evidence (frames,
scripts, the windows' logs; 5 GB with its private copies) is in the session folder
`scratchpad/codex/review-smalls2/read3/` and is not copied here. What followed: decision
N-301 and a fifth, small round (`smalls2-round5-message.md`).

---

Clean by N-101

**Code findings**

- **Bar fit.** At 640×700 save read3/parts/control.solid. “Saved…” sits beside a full hint. After widening to 900 and back the path fits two lines. At 900, s4-twofail, Linear Pattern Count 7, Plane 1, reselect pattern. “There is more” becomes all three missed copies after 1320 and back. `refit_status` uses width left by the previous hint. `fit_hint` then measures the shortened text, perpetuating the cut.
- **Edges.** In s9-lostplus4, Fillet 1, Edges, remove the lit 4 mm piece, Return, add it back, Return. Each failure appears once. Both lose “Showing Mirror 1” even at 2400. That identifies the displayed 16497.787 mm³ body. `says_failure` suppresses the sole cause’s entire `part_sentence`, including waiting counts. Selecting the failure already does this. Unchanged Return and Fit retain attribution.
- **Bar fit.** Before Return at 640, hover (305,397), leave to (120,156). “There is more: select a marked row…” becomes “Fillet 1: Extrude 1…” mid-notice. `part_hover` restores plain text without notice boundaries. 900 restores correctly.
- **Bar coverage.** At 640 rename Box 1 to 300 Mountings plus END. Full-width paint covers Roll Back and part of Y. Clicking (512,636) focuses Y through text.
- Reopen near.solid and immediately select failed Fillet 1. The bar keeps “beside an edge” after the panel names Line 2. Reselecting fixes it.

**Lines at 640/900/1320**

- Ten-word front 2/1/1, Fillet “Picked” 3/2/2, whole before shortened or absent hints.
- Long rename 3/3/3 ends “…”. Name field retains everything.
- Circular prompt 3/2/2 whole. Fillet tip 3/3/2 loses “behind it” at 640 with “…”. Widen to recover.
- Sketch 4 1/3/3, Count 9 initially 1/1/1. Closing words direct readers to complete panel notices.
- Tag ink matches 795–804 and 675–684. Test baseline against a reference label. Compare frames for ink.
- Rectangle, camera and 18 picks unchanged through paint. 640 required extra zoom after two misses.

- 700/1000 resizing kept three lines maximum.
- 200 Ws at 1320 give “Renamed to…” until widening and returning.
- Exactly three lines hide the hint.
- Suppressed seed’s Mirror panel shows seven complete lines at 640.
- Undo during “Solving sketch” followed closure once.

Private rule-outs failed on content. `hint_room` 1/1 at 640, cap 3/18, folded notice 2/18, ignored pieces 11/18, `says_failure` 1/1.

96 refgone volumes match main including four rewordings. Remove, add and split replacement receipts agree. Six volumes and file bytes match v0.34.4. Changelog also overstates rename visibility. Clicking Sketch 1 commits but shows “Selected Sketch 1”. Hidden marks and absent minimum listed.

App 104/104 (662s), refgone 32/32 (445s), demos 13/13 (296s), volumes 39/39 (143s). Skipped only ink mutation and unrequested suites. Detached b976d2ff clean. All 73 windows quit, pgrep verified. Nothing running.
