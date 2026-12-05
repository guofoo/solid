# measure: the hand-back (stages 0 and 1)

By a Claude engineer (Opus), 22:24 on 2026-12-04 to 00:58 on 2026-12-05. The brief is
`../2026-12-04/measure-brief.md`. The architect's record of the engineer's message.

**Can this be merged: Yes.** On every row of the stage-0 table (105 rows, all of the brief's), the measure's bound holds the closed form and the measure is within 0.0005 mm3. No face is unknown and nothing under `vendor/` changed. A reviewer of the other kind still has to read it.

**Rows that matter** (kernel / measure / closed form, mm3):
- Crossed bore R10/r2 along Z: 12316.306491 / .306202 / .306202. At 45 degrees and along X the measure is off by about 1e-11.
- Steinmetz: 666.666624 / .666667 / .666667.
- 0.5 hole through R1000: 314158872.662812 / .659901 / .659900.
- Mirrored boss, the body as seed: 34605.309649 on all three. A cut as seed: 16096.86 on all three.
- Scaled body: no route builds one.
- Clamp bore: 44575.222039 on all three.
- Slit-rim chamfer: 42349.601075 / .600922 / .600922. In clamp.solid: 51127.753896 / .748844 / .748844.
- Bracket: 96115.920555 / .920554 / .920554.
- Sheave second set screw: .874457 / .874247 against the hand figure .8742.

**Largest bound** on a body of known faces: 6.8e-6 (R1000).

**Faces it does not know:** none in the table.

**Kernel's measure put back:**
- 12 rows read fewer than three decimals: the crossed bores (bounds 1.3e-3 to 2.4e-2), Steinmetz, R1000 (0.2), both chamfers (1.7e-2), the second set screw, and the facets' table's ball r500 and crossed bores.
- The app's digits test and `facet_table` fail. `plane_frames` passes either way.

**`volumes.txt`:** 20 lines move. The largest moves are knob2 and knob-hole (+3.4e-4, crossed round faces), cap (+2.1e-4) and pillow (-3.5e-5); the rest are under 1e-5. Only one line has a hand figure: bracket-session8 goes from .920555 to .920554, which is the true value.

**CPU:** the volumes table took 379 s, against 183 s on main earlier. The measure's own counted share is 84.6 s; the machine was loaded.

**Demos:** 34 of 34 pass on the merged tree. Engine tests pass, and the app's 873 + 7 tests pass.

**Changed expectations:** the app tests now read `shown_volume` instead of `volume_error`. No text the window writes changed in any existing test. Two new digits rows: the drilled cylinder writes 12316.306 and the R1000 hole writes 314158872.66.

**What is left:**
- The measure's CPU cost on large parts.
- The checks that decide still use the kernel's measure, and none decided wrongly.

**Branch `measure`:** stands at 7ec093a2.

## The architect's reading (at 01:01)

- Nothing under `vendor/` changed, so this is not the kernel review of N-085; I read the
  moved lines of `tools/gate/volumes.txt` all the same. Twenty lines: knob2, knob-hole
  and cap move in the fourth decimal (bodies where a round face cuts a round face, the
  kernel's known fault of up to 2.9e-4), the pillow blocks in the fifth, the rest in the
  sixth; no area moves by more than its last digit. The moves have the size and the
  place of the fault the measure was written to get round.
- **The cost is not accepted yet**: 84.6 s of CPU on a table that took 183 s. Sent back
  to the engineer with two findings in the same code, as further commits on the same
  branch: N3's digit (a nearly coincident bore that raises the written volume: is the
  measure wrong, or the body?), the designer's "about 55000" for 54480.03, and the
  five dearest parts with what is cheap to take.
- The review of `7ec093a2` goes to a Codex reviewer when a place is free
  (`review-w-brief.md`).
