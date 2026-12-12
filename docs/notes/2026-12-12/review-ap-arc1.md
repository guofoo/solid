# Review AP of `arc1` (Opus 5.5), 2026-12-12: not clean on one finding (a joint loses the Tangent v0.34.2 inferred there)

The reviewer's final message, word for word, read at 08:54. It read and ran the trial
merge `66cfbde3` (`main` and `arc1` at `ee60bcdf`) in `.worktrees/v019`. It could not
write its `report.md` (the tool refuses report files to a subagent), so this message is
the report; its probes are `review_ap_tests.rs` and the logs under `runs/` in the
reviewer's folder. Its brief is `review-ap-arc1-brief.md`. The rulings are decision
N-216; the follow-up to the engineer is `arc1-codex-followup-1.txt`.

---

**not clean.** No number is wrong, but a joint loses the Tangent that v0.34.2 inferred there, and the changelog doesn't say so. Head `66cfbde3`, worktree left clean at that head, nothing of mine left running. report.md could not be written because the Write tool refuses report files for subagents, so this message is the report. The probe source is at /private/tmp/claude-501/s/283008210176/scratchpad/reviewAP/review_ap_tests.rs and the logs are in /private/tmp/claude-501/s/283008210176/scratchpad/reviewAP/runs/.

**Findings, worst first**
1. **The joint at the arc's far end gets no Tangent.** In relations.rs a tangent arc sets `free = true` at both ends, and `tangent_to` then skips both joints.
   - Clicked link, (0,0) (60,0) Arc (60,30) (0,30) Arc (0,0): saves 2 Tangents (Line 1–Arc 1, Line 2–Arc 2), 3 degrees of freedom (window and harness agree).
   - The same link on the frozen v0.34.2 window, with three-point arcs through (75,15) and (-15,15): 4 Tangents, 2 degrees of freedom.
   - Line, Arc, then a line drawn exactly along the arc's end: no Tangent on arc1. The three-point arc fixture gives Tangent(Arc 1, Line 2).
   - Typed link plus R15 added by hand, then Length 1 set to 70: the turn at Arc 1→Line 2 is −34.633° and at the closing corner 6.177°. Radius then 12: −28.811° and 21.217°. The outline stays tangent only at the two joints the gesture made.
   - So the designer still adds Tangents by hand. To my knowledge SolidWorks infers the Tangent for a line that leaves an arc along its tangent. The changelog piece leaves this out.
2. **A hair off the line:** an end 1e-4 mm off makes an arc of radius 2000000 mm, as the receipt says, but Line 1's Horizontal is silently dropped. At 1e-3 mm it is kept. At 1e-6 and 1e-9 mm the cue and the click both refuse.
3. **Merge with `close2` conflicts** in `relations.rs`, the arc arm of the relation plan (close2 removes `runs.push`). With `points1` (`ab2a9d43`), `sketch_ui.rs` conflicts in the `Effect::Preview` arm: arc1's arc receipt meets points1's `join_words`, so the merge must pick which receipt shows.
4. `relations.rs` has 16 hunks, not 13. One is inside `brings_only_its_direction`, which `add_only_what_holds` calls: a side next to a tangent arc now has its direction checked by a trial.

**Confirmed**
- **Designer's steps (window):** cue "Arc tangent to Line 1: click its end", receipt "Arc radius 10 mm, joined and tangent to Line 1". Saved: centre (30,10), r 10, counter-clockwise, Tangent(1,2). v0.34.2 window: "Arc: click the end", no Tangent.
- **Rule-outs:** Arc back to three points fails 5 tangent tests, the 160-cell table among them (1 saved curve, 2 expected). Tangent left out fails 4, plus the path test. My own: a plain Tangent between two arcs fails the repeat test and leaves a redundancy, so the TangentAt choice is right.
- **The 160 cells:** 10 directions × 8 ends × click or snap. They check the saved centre against the closed-form centre to 1e-7. My ten cells, worked by hand (17°, 123°, 200°, 291°, 333.3°, long arcs and a clockwise one), all agree to 1e-9.
- **Ruling 4:** ahead, behind, own end and a corner already in the chain are refused with the cue first, and the chain is kept.
- **Arc after arc:** left, right and three in a row; TangentAt holds after radius 10→14.
- **Planes:** Top and Right agree on frames and in the saved files.
- **Saving:** Undo/Redo work; reopen equals memory; format version 26 unchanged. Undo leaves `next_ids` advanced, as on main.
- **Ruling 3:** r 10.833, unchanged.
- **Diff:** close_tests changes only fixtures, no expectation moved. The changelog adds lines and deletes none. The engine is untouched. Pre-existing: pressing another tool mid-chain drops the chain.

**Runs (head 66cfbde3)**
- app crate: 1109 passed, 4 ignored; real 8834.02 s, user 36015.13 s, sys 5687.53 s
- model crate: 829 passed, 4 ignored, both plain and with `SOLID_SKETCH_COMPARE=1`
- demos: 34 passed, 0 did not
- volumes: 39 bodies, all as recorded

**Not run:** a sketch on a part face with mirrored or turned axes; v0.34.1; a frame of the arc after arc on the window; ruling 4 on the window.
