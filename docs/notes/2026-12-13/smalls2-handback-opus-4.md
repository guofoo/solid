# `smalls2`, round 2: the engineer's hand-back (Opus), 2026-12-13, head `005e67e9`

Word for word, as it reached the architect at 02:32 (the round: 23:40 to 02:32). The
message it answers: `../2026-12-12/smalls2-round2-message.md` (decision N-261). What
followed: decision N-272 (the view does not move when a sentence arrives) and
`smalls2-round3-message.md`.

---

smalls2 round 2 (N-261) is at head `005e67e9`. Two demos still fail: v0.20 and v0.24. The cause is not repaired.

**Items 1–8.** Each cell fails with its repair taken out. All rule-outs ran in the private copy.
1. Bar pieces (`StatusPieces`, `fit_status`): five `bar_fit` cells, including the reviewer's 637 characters at 900 wide, "West wing" never cut inside its name, and a prompt or long receipt never cut. Pieces ignored: all five fail.
2. Floors under the panel note (42) and the status (28). The status starts at 11,789 again. Floors removed: the panel-sentence cell fails.
3. One `status_text` in `demos/lib/gate.sh` reads the label named `status`. The 12 scripts use it; the hint and sketch-note readers are by name too. Expected words updated in v0.1.1-checks, v0.3, v0.5 and v0.30.
4. `commands.rs` Return path now uses `field_own`. `rename_exits`: Hole, Linear and Circular Pattern by Return, Tab and a click away. Out: all 9 fail.
5. The clause is said only where a part that goes really depends on the other. Cells for no dependence, attachment and plane-on-face, plus s4-twofail and its twins. Out: 2 fail.
6. Every field sentence uses `field_number`. `field_numbers` covers 101 fields of 13 row kinds, taken from the panel's own field list. Out: the Box and Cylinder refusals fail ("it stays 40.012").
7. Tree cell checks the drawn ellipsis glyph; panel cell checks the `edges_said` label. Out: both fail.
8. Seam: `Mesh::finish_runs` carries `{owner, picked, edges}` from the exact recipe. Out: `fillet_runs_on` and the r4 panel cell fail.

**Demos** on `93dd286e`: "demos: 31 passed, 3 did not" (v0.20, v0.24, v0.30). v0.30 was a stale expectation; after the fix it passed on its own at `628c09b0`. v0.20 and v0.24 pass on `main` and on `2db64700`; they fail from `e9de24af`, where the bar first wraps. My reading, not shown: a status that wraps shrinks the canvas, so the scripted click lands on a moved view. The fix needs a ruling, for example the bar overlaying the canvas. Recorded in the changelog.

**9–13.** 9 listed in the changelog (needs two labels, not contained). 10 done, with a cell. 11 listed: the macOS backend offers no smallest size. 12 is a line: name and width come from the strip's own edge, so only the phrase "this edge" can differ. 13 done, with approx1 and both paths.

**Runs** (four threads; real/user/sys in seconds):
- engine: all passed, 144 in lib; 364/648/35
- model, three test files: 2+13+2 passed; 528/534/2
- app with the three skips: 1092 passed, 2 failed (stale three-decimal expectations); 1563/7483/370. Fixed; those two then passed.
- notices: 5 passed; 57/144/7
- volumes: 39 compared, all as recorded; 181/297/2
- demos: 3662/782/190

**Not run:** the app crate again on the final head, and the other 31 demos on the final head. The app code matches `93dd286e`; after it only tests, demos and changelog changed.
