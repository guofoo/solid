# `facefirst1`, follow-up 2: the hand-back (Codex), 2026-12-13

The engineer's report, word for word, as it reached the architect at 14:23 (sent 14:12;
head `35327038` on `facefirst1`). The message it answers:
`facefirst1-codex-followup-2.txt` (decision N-300). What followed: review AW checks the
two lines and the merge's resolution, then the architect merges.

---

Merged `main` at `4a023a00` into `facefirst1` in `ceab27e8`. I placed v0.34.5 above v0.34.4 and verified the tagged entry byte for byte, including the Sketch on Face finding. README retains main’s status line. Only tour step 2 differs.

“Click a flat face or a plane to start a sketch on it.” replaces the cue in `picking.rs`, `face_first.rs`’s `CUE`, and private probes `window.py`, `view-window.py` and `plate.py`. The refusal is unchanged. README, changelog, demos and status probe had no cue to replace.

The old cue failed `Flat then Take`. All 27 `commands::picking::` tests passed, including 855 table cells. All 13 demos passed. I skipped the whole crate as requested.

Local head `35327038`. Tree clean. Nothing of mine running.
