# `smalls2`, round 3: the engineer's hand-back (Opus), 2026-12-13, head `d2ea8d1b`

Its message, word for word, as it reached the architect at 03:58. The message it answers:
`smalls2-round3-message.md` (decision N-272). What followed: decision N-277, the merge of
`main` (`smalls2-merge-main-message.md`), review AS's second read. Its frame of a
three-line status is kept beside this file as `smalls2-frame-three-lines.png`.

---

smalls2 round 3 is done at head `d2ea8d1b`. All 34 demos pass on it, v0.20 and v0.24 included.

**1. The cause is the view's height.** Window 1320 x 820:
- On `005e67e9` the view is 838x658 under a status of one line, 838x641 under two and 838x622 under three. The three-line figure was measured with `005e67e9`'s layout.rs on the rule-out copy.
- v0.20's step: the pointer moves to (650,350) and the Circular Pattern tip takes two lines. The view loses 17 points and the click takes "the side of Revolve 1".
- On `main` the view stays 838x658 and the same click takes the rim edge. With the repair it stays 838x658 and takes the rim edge too.

**2. How the lines are painted.** A new app widget, `StatusGround` (app/src/status_ground.rs), draws the status on the platform's own overlay list under popups (`begin_overlay_under`). It is raised by the height of the extra lines and handles no pointer event. The platform is not edited.

**Your call, one point.** The text reads top to bottom, so its last line sits on the bar's one line, beside the hint. Lines 1 and 2 go over the view. The one-line status is still at 11,789 914x20.

**3. Cells.** They are a new step in v0.34's demo, demos/lib/v034-status-over-view.py, so the demo count stays 34.
- (a) One, two and three lines give the same view and the same two picks: the front face in the middle, and an edge 8 points above the view's bottom.
- (b) Moving under a three-line tip names the edge twice. Moving beside it names the face. Moving back names the edge again.
- (c) A click under the tip gives "Picked: … edge (bottom / front)".

**Rule-out, with `005e67e9`'s bar layout:**
- (a) fails on the view: 838x721 against 838x738.
- (b) fails because the edge's tip stays when the pointer moves to the face.
- (c) fails: no "Picked".
- A variant of (a) without the view checks failed on a tree row it could not find, not on the strip click.

**4. Frame:** /private/tmp/claude-501/s/283008210176/scratchpad/smalls2/frame-three-lines.png

**5–6. Runs** (real/user/sys seconds):

| Run | Result | real/user/sys |
|---|---|---|
| App crate, three status modules skipped | 1094 passed | 1448/6687/320 |
| bar_fit, rename_exits, field_numbers | 8 passed | 416/894/26 |
| Notices | 5 passed | 29/78/9 |
| Demos | "demos: 34 passed, 0 did not" | 931/639/72 |

Round 2 did not change the v0.20 or v0.24 scripts.

**Not run:** engine and model (not touched), the status tables, and the volumes.
