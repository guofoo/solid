# Review AP, second read of `arc1` (Opus 5.5), 2026-12-12: clean in what it ran; one finding open (arcs refused that the build would keep)

The reviewer's hand-back, word for word, as it reached the architect at about 11:25. Read
on the branch's head `07a9bbcb` (not a trial merge: `main` conflicts with the branch in
`relations.rs` since `close2` merged), 11:09 to 11:24. Its figures:
`review-ap-arc1-second-read-figures.txt`; its probes and the test-only switch it used to
turn the formula off: `review-ap-arc1-second-read-probes.rs.txt`,
`review-ap-arc1-second-read-probe-edits.diff.txt` (copies also under
`.worktrees/keep/reviewAP-r2/`). What followed: decision N-228.

---

**Clean** in what I ran, at `07a9bbcb`: no loss of work, no wrong part or number, no false sentence. Nothing I found is a loss of work, a wrong number or a step back from v0.34.2. One finding is open: some arcs are refused that the build would keep. My figures are in /private/tmp/claude-501/s/283008210176/scratchpad/reviewAP/r2/figures.txt, with the logs in reviewAP/runs/r2-*.log. Worktree clean at 07a9bbcb, nothing of mine running.

**Finding 1 (repaired)**
- **Clicked link on the hidden window:** 4 Tangents and 2 freedoms, as on v0.34.2.
  - I added Length and Radius, set them to 70 and 12, saved and reopened. Every turn is ≤3.6e-15°.
  - Volumes match my hand figures: 25368.583 (my clicks gave 61 mm sides), 28068.583 at L70 R15, 21323.893 at L70 R12.
- **Line, Arc, Line:** the joint at the arc's far end matches the three-point arc's at ±3, ±4.9, ±5.1 and ±7°.
- **Typed link:** frozen v0.34.2 with three-point arcs gives 0 Tangents and 4 freedoms; arc1 gives 2 and 2. Not a step back. After Length 1 = 70 it still kinks by 34.6°, so its designer adds Tangents at Arc 1→Line 2 and at the close.
- **Consecutive arcs:** the arc-to-arc TangentAt is right (ruling 2) and the changelog says it.

**Finding 2**
- (a) Nothing at the click checks with the solver; only the formula decides. With the formula switched off, a 0.3 mm typed side and an end 0.012 mm off lose the Horizontal in silence. The receipt says only "Arc radius 16666.673 mm, joined and tangent to Line 1".
- (b) Swept 12 steps a decade from 0.1 to 1e-7 mm off, each side, with the formula on and off:
  - **Dropped inside what the formula allows: none,** in all 23 cases.
  - **Agrees with the build:** H clicked 30 (2.1091e-4), typed 30 (2.5163e-4), typed 0.3 (0.02516), 3000 mm (5.15e-6).
  - **Masked:** free, corner and fixed starts, an end on a circle, three sides, two sides back, and arc after arc. The build's own precision check refuses first, with the same words.
  - **Refused though the build keeps everything:** a typed angle of 37° on Front, Top or Right. The formula refuses below 5.45e-3; the build keeps down to about 5e-4 (×5–11). For a 0.3 mm side at 37° it is at least ×80. `direction_limit_scales_with_side` asserts one of these refusals.

**Rule-outs**
- Joint repair out: clicked_link, consecutive_arcs and departure_angle fail.
- Only the guard out: 5 tests fail on a doubled Tangent.
- Limit out: near_line and direction_limit_scales_with_side fail.

**Runs:** sketch_tools::, sketch_ui:: and tests::seam 197 passed; the two model file tests 3 + 7 passed. My first-read probes all hold.

**Changelog:** every sentence holds. "Set Length 1 … Radius 1" leaves out that a clicked link must have them added first.

**Not run:** an end placed with Alt near an existing line; a part face; the app's whole crate; the demos.
