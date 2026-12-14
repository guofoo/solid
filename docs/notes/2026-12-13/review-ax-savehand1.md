# Review AX: `savehand1` at `1cd889f2` (Opus), 2026-12-13: clean by N-101, one regression to repair before the merge

The reviewer's report, word for word, as it reached the architect at 19:34 (the read ran from
18:46). Its brief: `review-ax-savehand1-brief.md`. What followed: decision N-307.

---

Clean by N-101. I found no lost work and no wrong part or number. The only red test is demos/v0.33.sh, which you have already ruled on. But finding 1 below puts back "Save says nothing" in a sketch, and I would fix it before the merge.

Review AX of `savehand1` at 1cd889f2, 18:46 to 19:34.

**Replays** (hidden windows, copies in my scratch folder):
- **Linear Pattern** form with Box 1 picked and spacing 65, Save: the form, the pick and the 65 stay. The bar says "Spacing 65. Saved <file>. Linear Pattern is still open and is not in the file." The file holds only Box 1. After Return and Save, the file holds the pattern: 72000 mm3, hand figure 72000.
- **Edges panel** on Fillet 1 with an edge added, Cmd-S: the panel and both edges stay. The bar says "...The edge changes to Fillet 1 are not in the file." The file is byte for byte the start file. After Finish and Save: 23940.678 mm3, hand figure 23940.678 (R2 on 40 and 30 mm edges, corner overlap 8(5/3−π/2)).
- **Radius 3 typed, caret still in the field**, Cmd-S and a mouse click on Save: both give "Radius 3 mm. Saved…", the files are equal by `cmp`, 23867.39 mm3 (hand figure 23867.389).
- **"-" typed**, both routes: "\"-\" is not a number. Kept 2. Saved…", the field shows 2 again, the file is the start file.
- **Hole click and Cmd-S in one instant** (input replay): "Saved…. Hole 2 was still being made and is not in the file. Created Hole 2…". The file holds Hole 1 only, the title gets "*", and a second Save holds Hole 2: 23214.602 mm3, which is right for two 5 mm through holes.
- **Body drag**: "Release the handle to save", nothing written.

**Rule-outs** (in my worktree, nothing running, restored; cells failing of 265):
1. Save block in commands.rs off: 190.
2. Field entry off: 59, plus `a_second_save…`.
3. Shortcut guard put back: 72, plus `routes_to_save`.
4. Drag check off: 3.
5. Pending name off: 14.
6. Omission sentence off: 125.
7. Path order swapped: 5.

Every rule's cells fail.

**law.rs**: rules 1, 2, 4 and 7 are checked from hands, bytes and words. Rules 5 and 6 are checked against per-case lists written by hand (`lands`, `omitted`). Receipt text is checked only by `cells.txt`. Hands after Save differ from before in 30 cells, and the law allows each class:
- 15 are work asked for before Save that lands after it (the hands at the press are checked against the hands before).
- 7 are invalid text put back.
- 6 are Paths ended.
- 2 are the delete and discard questions.

There is no cell for a document without a path.

**Side steps:**
- Save twice, then Escape: the file and the title are right.
- Undo after Save takes back only the typed radius, and Redo restores it.
- Crash after Save with a tool in hand: nothing is offered. With unsaved edits: exactly the document, nothing from the form.
- Held close plus Save: the file holds the path, and the bar is the same as on main.
- Sketch on Face stays in hand, but its cue does not come back.
- disk/recovery.rs: InHand is handled as an ordinary Save on disk (conflict check, publish, recovery record cleared). It skips `commit_reply_field` because Save has already entered the field without ending the visit.

**Findings:**
1. **Regression.** With a Line or Path chain in hand and the pointer over the view, Save writes the file but the bar never shows "Saved", "not saved" or "Path added". The drawing cue replaces it. Branch 7/7 trials, main 7/7 showed the receipt. Cause: the layout `write_bar(saved=true)` applies (refresh.rs:212). With it forced off (solid-exB), 5/5 trials show the receipt. To see it: Sketch Front, Line, two clicks, Cmd-S.
2. **No path.** In a document without a path, Save goes down the old route (the visit ends) before the file panel. Changelog rule 1 is unqualified. Read from code only.
3. **Bar layout.** refresh.rs and layout.rs already cut the bar to three lines, which is smalls2's work: they will conflict.
4. **v0.33.** After Save the bar is only "Saved" and the Hole button is not highlighted, so the first Escape surprises. "Click a part or sketch to select it" is wrong there, because Hole 1 stays selected. The second Escape is right.
5. **Minor words.** "Release the handle" is said when dragging a body. Form receipts have no unit ("Radius 3").
6. **Changelog lines 6 and 7** are false on the window because of finding 1. The rest are true.

**Moved expectations**: face_first (picker kept), held_exit (event first), chain_exit (new caller), cancel.rs (renamed, no change). Each is justified by the law. main.rs and actions.rs route a Save press past the inspector, questions and field blur.

**Seam and UI thread**: no kernel type in app; Save waits for nothing new.

**Runs:**
- savehand: 5 passed, 72.65 s.
- commands::, file_commands, fields, disk::, sketch_tools::: 404 passed.
- Demos: v0.1.1-checks, v0.1, v0.10, v0.11 and v0.12 pass. v0.33 fails as expected, waiting for "Nothing selected".

**Not run**: Save while "Waiting for the body of…" or "Solving sketch" on a window, a dimension's typed text in a sketch on a window, a no-path document (forbidden), bar length at 900 wide, the whole crate, the other demos.

The worktree is clean at 1cd889f2. My extra binaries (solid-main, solid-exA, solid-exB) are in its ignored target/release folder. Nothing of mine is running.
