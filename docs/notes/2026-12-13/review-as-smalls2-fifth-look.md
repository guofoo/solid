# Review AS's fifth look at `smalls2` (`cd84fccb`, Codex), 2026-12-13, 20:40: clean by N-101

The reviewer's report-5.md, word for word. Its prompt:
`review-as-smalls2-fifth-look-prompt.txt`. What followed: decision N-312 (the merge,
`56117cd4`).

---

Clean by N-101

**Edges finding closed.** Intersect Box 1 with Cylinder 1 displaced 1000 mm, select the waiting Fillet 1 and press Edges. At 640, 900 and 2400 the empty view’s refusal matches the corrected test and changelog, ending “Escape keeps Fillet 1 as it was. 1 feature waits for Intersect 1” once. After the display worker’s round, the test explicitly checks Fillet membership in `failures` and `waiting_for == Some(intersect_id)`. Restoring only round 4’s `says_failure` privately failed 1/1 on the missing waiting count (273s).

**Hand-back discrepancy.** At 640×700 press Sketch on Face with nothing selected. The hint already ends at “Wheel:…” in both captures, including the engineer’s sof-640.png. This is permitted. At 900 it fits.

**Merge verified.** Both changelog pieces survive in order. Tagged entries match main bytewise. commands.rs retains main’s picker condition and `status_text()`. Outside docs the trial merge differs only by the Edges correction.

At both widths F and Front retained the cue. A miss requested a flat face. Clicking Box 1’s front started “Line: click the corners. Return closes the outline”. With two failing parts, receipts stayed whole before notices, even when “There is more” appeared. Maximum three lines.

Build 6s. Window runs 16s and 4s. 39/39 passed (100s), including 27 picking (four face_first), 11 bar_fit and one Edges. Demos v0.11 and v0.12 passed (50s). No requested skips. Whole crate, status modules and other demos excluded.

Detached cd84fccb clean. All 13 hidden windows quit, pgrep verified. Nothing running.
