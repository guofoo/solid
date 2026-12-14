# `savehand1`, stage 2: the engineer's hand-back (Codex), 2026-12-13, 18:44

Saved by the architect from the engineer's last message (`report2.md` in its session folder is the
same text). The stage's message is `savehand1-stage2-message.txt` (decision N-297). Head
`1cd889f2`.

---

**savehand1 · 1cd889f2 · N-297**

**All seven rules built. One demo remains red.** v0.33 assumes Save closed Hole. Escape now says “Hole tool closed. Click a part or sketch to select it.” A second Escape clears selection. That sequence passed through Mirror in a separate in-memory replay. The app-only scope leaves the tracked demo unchanged.

**The 265 cells and what failed with each rule removed**

1. Built. Save preserves tools, picks, forms, panels, visits, selection and sketches. Without it, Sketch on Face lost its picker.
2. Built. 59 field receipts precede Saved, including seven resets naming the retained value. Sketch Row lost “Count 5”.
3. Built. Both routes agree on bytes, hands and words throughout. Focused Line size lost the Cmd-S write.
4. Built. 262 writes and three held drags. Move lost “Release the handle to save”.
5. Built. 14 pending warnings, 11 successful arrivals marked changed and saved again. Held closes and Finish Edges retain order. Sketch 3 lost its warning.
6. Built. 125 named omissions, plus 24 existing drawing warnings. Convert lost its sentence.
7. Built. Line stays open. Six Paths report first. Without the fix, Saved preceded “Path added”. Saving sides mid-chain still awaits the port.

**187 changed** across Form 51, Visit 47, Pick 39, Field 21, Panel 11, Submitted 6, Draw 5, Toolbar 4 and Drag 3. Three Face cells added. No class missed.

**Hidden windows** confirmed Linear Pattern kept spacing 65 and Edges kept Fillet 1’s replacement lit. Both warned, wrote unchanged bytes, then saved the change after Return. Focused Cmd-S saved radius 25 with “Radius 25 mm” first. Immediate Hole warned, saved only Box, then marked changed and saved Hole 1.

**Other expectations** changed in `held_exit_tests` to strip the Saved suffix and put the vertical Path first. `chain_exit_tests` lists the new writer. `face_first` checks plain Saved and unchanged bytes for the empty picker. The sole merge conflict in cancel.rs kept facefirst1’s label in the shared naming method.

**Runs in real/user/sys seconds**

- App 1,291 passed, 0 failed, 4 ignored, 8096.15/21125.40/602.94. All 91 status tests passed unchanged.
- Demos 33/34, 2056.34/681.05/123.27. Earlier 30/34, 4627.28/728.18/261.04, before restoring the bar baseline. Replay 16.16/11.51/1.61.
- Narrow checks 125 passes including repeats, 514.99/803.36/46.43. Seven intentional failures 107.87/98.14/11.24.

Model, engine and volumes skipped. Tree clean. Nothing of mine running.