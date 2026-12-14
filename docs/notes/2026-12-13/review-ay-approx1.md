# Review AY: `approx1` at `fb9e4389` (Codex), 2026-12-13, 20:20 to 20:49: clean by N-101

The reviewer's report.md, word for word. Its prompt: `review-ay-approx1-prompt.txt`. What
followed: decision N-313 and `approx1-closing-round-message.md`.

---

Clean by N-101

**AY · fb9e4389** — No lost work, incorrect geometry, wrong numbers or red tests.

Both builds opened the copied link at 4 with 19598.262 mm³. For R=5.5 and 6, v0.34.4 showed “Radius R mm”, “about 93.989 x 10 x 24 mm, about 19000 mm3” (approximate), no failure. Save preserved R. Reopening failed the fillet.

Head typing and both builds’ Open showed “Fillet 1 (failed)” and “94 x 10 x 24 mm, volume 20318.584 mm3”. Head bar read “Radius R mm. Fillet 1 failed. The face of Extrude 1 is 5 mm wide beside this edge. A R mm fillet needs R mm. Showing Mirror 1”. Save/Open substituted “Saved [path].”/“Opened [file].” Selecting gave “Selected Fillet 1.” then both width sentences and “Type a smaller radius”. Head typing and early selection during tag Open briefly showed words without dimensions.

Reverting replies.rs:378 privately broke both reproductions and ten cells. TypedNear, UndoBack, Redo, HeldFar and HeldRepair at both radii showed about 19000 without failure.

**Findings**
1. approx1.rs:173 compares every result including Open against recorded Open. I independently matched all 92 live cells to live Open. table.rs:301 measures roots, missing nested panel differences.
2. 16 routes, 15 documents, handwritten lists. New commands can escape. Omissions include New, Recent, STEP import, Duplicate, Delete Part, Remove Feature, Edges, re-picks, drags, sketch and hole edits.
3. Changelog excludes failures without widths, yet cells 69–72 include Shell. Tagged text and expectations unchanged. Working-files helpers only. Seam intact, vendor untouched.
4. `git diff --check` flags trailing spaces in cells.txt:73–76.

**Hidden windows**
- 4.5 and 3 cleared failure at exact 19409.976 and 19910.692, matching tag. 5.5 failed again, 4 recovered.
- Rapid 5→5.5→6→5.5→4 and Open agreed at 19598.262.
- Five Undo/Redo cycles, rollback/forward, suppress/restore and three Ctrl+B rebuilds agreed.
- Edges add/remove/Finish preserved failure. Neither outer chain nor four rims accepted 5.5. Last rim built at 3.
- Both builds showed bracket chamfer at 2 approximate then exact 98504, fillet at 2 checking then exact. No delay observed.
- Shaft spacing 5 retained “about 28300 mm3” and “approximate: the exact kernel could not verify this shape” through Redo, rebuild, Save and Open.
- Link Chamfer 5.5 failed identically at 20318.584.
- Flange Fillet 8 over 7.5 failed identically at 103623.549.
- Union omitted failed Fillet both ways, 44318.584 disjoint, 39656.637 overlapping. Nested preview preceded refusal only, absent on Open.

**Runs** (counts/seconds, date)
Build 37s, test compilation 42s. Passed approx1 30/256, replacement 7/0, edge_edit 50/160, visit 23/522, finish 103/13, volumes 39/75, demos v0.4/v0.21/v0.11 (Sketch Fillet) 3/69. Private build 211s, rule-out 22 passed and 8 failed/188s, trace 1/24, restored 8/39.

Skipped only excluded suites and remaining demos. Worktree clean, no commits. All 33 windows gone, nothing running.
