# `smalls2`, round 6 (N-306): the engineer's hand-back (Opus), 2026-12-13, 20:31

Saved by the architect from the engineer's message. The round's message is
`smalls2-round6-message.md`. Head `cd84fccb`. Its two frames at 640 wide are in
`smalls2-round6-frames/` (the hint there is cut at its end, "…right button: p…").

---

smalls2 round 6 (N-306) is done. Head is cd84fccb; the tree is clean and none of my apps or runs are still going.

**1. The Edges refusal now matches the window** (166dc684). After its hand-made "checking" step, the test now opens the same part fresh from its saved JSON and builds it the way the window does: the display worker plus `refresh::tests::round`. To reach that helper I changed `refresh.rs` to `pub(crate) mod tests`.
- My first tries did not get there: after a round on the old app, and after selecting the Fillet, the Fillet was still not in `failures` and the part had no history.
- Now the Fillet is in `failures`, with `waiting_for` = Intersect 1. The test expects the window's words in full: "Intersect 1 did not build, so Fillet 1 has no body to stand on and its edges cannot be changed until it does. Escape keeps Fillet 1 as it was. 1 feature waits for Intersect 1". The changelog sentence is corrected to match.
- Rule-out: with round 4's `says_failure` back, the cell fails 1/1 because the bar stops at "...as it was".

**2. Merge** (cd84fccb):
- `commands.rs`: main's widened condition, with my `self.status_text()` on the next line.
- CHANGELOG: copied from the trial merge 9f7e1826 (main's Sketch on Face piece first, under its heading line), plus my point-1 sentence. v0.34.4 and everything below it are byte for byte as main.
- `git diff 9f7e1826 HEAD -- . ':!docs'` shows only point 1: CHANGELOG (+6/−4), `edge_edit/tests.rs`, `refresh.rs` (1 line).

**`words()` in face_first.rs:** no cell reads a cut text, so I left the helper as it is. With no window the label's width is 0, and `bar_shows` returns the text whole when the width is ≤0.

**Window at 640×700**, frames in the session's scratch folder under `smalls2/r6/w640/`:
- After pressing Sketch on Face: "Click a flat face or a plane to start a sketch on it." (291 wide); the hint is whole (323 wide).
- After Front: "Front view. Click a flat face or a plane to start a sketch on it." (360 wide); the hint is cut to "…p…" (254 wide).

**Runs** (real/user/sys s):
- Narrow filters (`edge_edit::`, `health_table` including notices, `bar_fit`, `commands::picking::`, `finish::`, `visit::`, `inspect_view`): 269 passed, 0 failed (5339/12863/212).
- Demos: the 13 that read the status plus v0.21 and v0.32 (v0.12 is among the 13): 15 passed (277/200/35). My first try ran nothing because the demo list was passed as one word; that is fixed.

**Not run:** the app's whole crate, the model and engine crates, the volumes.
