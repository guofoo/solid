# Review AO of `points1b` (Opus 5.5), 2026-12-12: clean

The reviewer's hand-back, word for word, as it reached the architect at about 12:18. Read
on the trial merge `0d610095` of `main` (`04c31e3d`) and `points1b` (`ec5daf3d`), 11:52 to
12:18. What followed: decision N-232 (merged at `2b748dc1` for v0.34.3).

---

**Clean.** Review AO of points1b on 0d610095, 11:52 to 12:18. No loss of work, no wrong part or number, no false sentence, and each new test fails with its fault put back. Tree left clean at 0d610095; nothing of mine running.

**D, holds put back out:**
- Both out: both tangent tests fail.
- First out: `tangent_refuses_join` fails at line 104 because the join is wrongly committed ("Joined at (60, 26)…").
- Second out: `tangent_refuses_only_length` fails at line 124 on the missing sentence. My probe shows 4 mm stored and the arc end moved 0.000585, to (29.999415, 30.000000).
- 1527.056893: I reproduce it from the solved tangent corner (29.999586, 30.000127). The arc as drawn gives 1527.010783.

**Side-steps:** bumps 0.00005/0.0001/0.00015, both signs and 0.0002/0.0003, open and closed. Every join moves no point more than 0.000433; it declines at 0.00015 and above. Typing the angle off instead made the direction Vertical, not an Angle, so the angle never moved a corner.

**Item 3:** reproduced in tests. After a declined join, Escape infers Tangent and moves the arc end to (29.999345, 30.000165), up to 0.00135 at bump 0.0003. The receipt "Kept as an open path…" names no Tangent. The v0.34.2 sources give the same points, so the fault was always there; this branch did not add it.

**Hole:** its account matches my reading. Window, 64 circles: "Created Hole 1: at the point of sketch 1. The length and angle follow from the join and were not added", 168803.65 against 168803.650459. The new worker cells are really deferred (input held is asserted). Dropping the omissions of a replayed Hole fails 6 of 248.

**Changelog:** both sentences true; "Not yet checked" can go.

**Runs:** narrow 236 (sketch_tools 212); model file tests 3+7.

**Not run:** the app's whole crate, status tables, demos, volumes; item 3 on the window.

**Two process slips:**
- A rule-out run on the v0.34.2 sources rebuilt target/release/solid. My window runs from 12:00 to 12:13 used it and are discarded; I rebuilt and redid them.
- Stopping one driver ended its hidden app by signal, not by the remote's quit.
