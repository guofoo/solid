# What the README's reader found: hand-back of branch `tourfix` (2026-12-03, about 01:13)

By a Claude engineer (Opus). This is the architect's record of the engineer's report, which
was delivered as a message. The brief is `../../2026-12-02/rulings/tourfix-brief.md`; the
reader's report is `../../2026-12-02/readme-tour-on-v0.33.md`.

**Can this be merged: Yes.** Head `3acea056`, with `main` (the seam and N-089) merged in.
On the release build every target built, tests included; all 33 demo scripts passed; the
whole suite passed; the table of volumes reads 38 bodies, all as recorded. Nothing under
`vendor/` changed. Merged by the architect without conflict.

1. **A Hole with features after it is repeated where it stands.** The cause:
   `State::can_repeat` (`app/src/patterns/attached.rs`) accepted only the part's last
   feature, or an extrusion or a rib drawn on the part, so a Hole fell through to "select a
   part of its own". A new `Document::repeats_in_place` also accepts any Hole and a repeat
   of one. Tests: `a_hole_with_a_fillet_after_it_…` (Linear, Circular and Mirror, with the
   volumes) and `a_repeat_of_a_hole_…` (a pattern of a pattern, and rolled back). Checked
   by unit tests only, not on the hidden window. The cylinder-rim pick that the seam's
   engineer noted was not met.
2. **"about".** The change of 2026-12-02 to how numbers are written did not drop it. A
   repeat inserted inside a part put its preview among the part's bodies (`patterns.rs`,
   since 2026-12-01): the mass and the area read that preview while the volume read the
   repeat's own exact build. All three now come from one body. A body of triangles gives
   its mass to whole mm3 and its centre to 0.1 mm.
3. **The status** answers the last action; notes about density stay in the panel. Ticking
   Separate body says what Extrude will do.
4. **The STEP round trip: cause not found.** 71563.183 could not be reproduced: the saved
   part reads 71563.157105 mm3 in the window, in the writer, read back, built again, and
   after an edit and its undo. A new test, `step_round.rs`, holds that.
5. **Each list's button is named for its field** ("Choose depth", "Choose end", ...).
6. **README:** Duplicate, Marks, Both sides, Separate body, Suppressed and Suppress, Remove
   Feature, Shaded Edges and New were added, each after it was seen to work. Select Other
   and Replace and Release Reference were not exercised and not added; the architect added
   one sentence for Select Other, which a reviewer and a tester had each used on the window
   (v0.30.6).

Demo script changed: `v0.33.sh` presses "Choose end", the button's new name.
