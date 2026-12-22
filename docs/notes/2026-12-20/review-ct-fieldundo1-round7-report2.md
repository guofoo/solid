# Review CT of fieldundo1 round 7, the go-on: the seven changelog sentences not checked in the read, in hidden windows on the trial `2427ee47`: the reviewer's report (Opus, 11:31:19 to 11:38:00), 2026-12-20

(Saved whole by the architect from the reviewer's hand-back, which is its only copy. The
message it answers is `review-ct-fieldundo1-round7-goon-message.md`.)

Review CT: the seven unchecked changelog sentences of fieldundo1 round 7, checked in hidden windows on the trial. All seven are true.

Trial: trialC at 2427ee47. Main (trialB, 1f4791e6) was used only to compare the issue in "Met on the way" and the Path control. Started 11:31:19 PST and ended 11:38:00 PST.

**Met on the way (on main too, not caused by this branch): keys go to the document after "Save Under Another Name".**
- Steps: open cd2-box. Click the tree row Box 1, set Width to 70 and press Return. Another program then replaces part.solid on disk. Press Cmd+S: the bar says "part.solid changed on disk since this document was opened or saved". Press "Save Under Another Name".
- The bar then says "Enter a new filename or a full path" and the New filename field appears. But the key focus is none, not in the field, on both builds.
- Typed text "abc" goes nowhere.
- Backspace deletes the selected body: the bar says "Deleted Part 1 (Box 1)".
- Toolbar Undo brings it back: "Undo deletion of Box 1. Selected Box 1".
- A person who types a name and corrects a typo loses the selected body until they Undo. `close_save_choices` / `handle_save_choices` in `app/src/disk/recovery.rs` calls `set_key_focus` on the field, but the focus does not stay there. I saw this through the remote client's click; I have not checked it with a real mouse.

**The seven sentences**

| # | Sentence as the entry has it | Keys and clicks (trial) | What the window showed | Verdict |
|---|---|---|---|---|
| 1 | "a Circular Pattern's Angle of 359.9999996 showed as 360. After you changed it to 11 and came back, Cmd+Z and Return could save 360, taking the part from 48000 to 72000 mm³." | fixtures/angle.solid (angle 359.9999996, count 3, Box 60×10×40, density 1). Tree row Circular Pattern 1; Angle (param4) Cmd+A 11 Return; click Angle; Cmd+Z; Return; Cmd+S. Control: Cmd+A 360 Return. | The Angle shows 360 and the panel reads "Mass 48 g" (48000 mm³). After 11 and Return: "Angle 11 degrees", "Mass about 36 g". Back in the field, Cmd+Z leaves 11. Return keeps 11 and the mass stays about 36 g. The file holds angle 11.0. Typing 360 gives "Angle 360 degrees (full circle)" and "Mass about 72 g", which matches the example's 72000. | True. The past fault is described rightly and is gone. |
| 2 | "Apply counts even when it says 'The sketch pattern already has these settings'." | New document, Sketch Front, Circle diameter 4, Escape. Select the circle, Sketch Row, Count 4, Apply Row (3 copies made), Escape twice. Click circle 1 (the row's fields show Count 4, Spacing 10). Count Cmd+A 5, Cmd+A 4, Apply Row. Click Spacing, then Count, Cmd+Z, Apply Row, Cmd+S. | The first Apply says "The sketch pattern already has these settings." Cmd+Z back in Count leaves 4, not 5. The second Apply gives the same message. The file holds 4 circles at x = 15, 25, 35, 45. | True |
| 3 | Leaving by "select a row in the tree": "you still see your entry when you come back, but Cmd+Z won't bring back the previous one." | cd2-AtOnce, Sketch 1, Edit Sketch, Line, click at the origin. Size Cmd+A 7, Cmd+A 9. Click the tree row Sketch 1, click Size, Cmd+Z, Return, Escape twice, Cmd+S. | After the row click the focus is on the Sketch 1 row and Size shows 9. Back in Size, Cmd+Z leaves 9. Return writes a 9 mm line from (0, 0) to (9, 0) with a length dimension of 9. | True |
| 4 | "A drawing click that leaves Size unused, like placing a free corner of a Path, keeps that entry's history too." | cd2-AtOnce, Sketch 1, Edit Sketch, Path, click at (10, −20). Size Cmd+A 7, Cmd+A 0. Click at (40, −30). Size, Cmd+Z. Escape (empties Size), Return, Cmd+S. | The click places a corner while Size reads 0; the bar says "Segment 0 mm, 2 corners". Cmd+Z gives 7. Return gives "Path added". The file holds line 5 from (10, −20) to (40, −30), 31.623 mm, at the click and not from Size. | True. Note: a second Escape instead of Return says "Path cancelled" and saves nothing. Both builds do this, with or without Size, so it is how Path already works. |
| 5 | "Selecting a line with Select or making the first pick for Dimension leaves Size behind." | cd2-AtOnce, Sketch 1, Edit Sketch (Pick). Size Cmd+A 7, Cmd+A 9. Click Line 2 at (30, 40). Size, Cmd+Z. Same again after pressing Dimension. | Select: "Selected Line 2. Press Delete to remove it". Size still shows 9 and Cmd+Z leaves 9. Dimension: "Dimension: click another line, a point, a support edge or empty space for length." Size 9, Cmd+Z leaves 9. Neither click used Size, and the saved sketch is unchanged. | True, read as "the click neither takes Size nor keeps its Undo". The words could also be read as "Size is kept"; something like "leaves Size as it is, and its Undo ends" would be plainer. |
| 6 | "This works for … the name for a copy when a file has changed on disk." | The route in "Met on the way", up to the copy bar. Then click the name field, type abc, Cmd+A, Backspace, Return. Click the field, Cmd+Z. Cmd+A, type nodir/x, Return. Click the field, Cmd+Z. Cmd+A, type copy1, Return. Only the in-window Save Copy route was used, never Save As; no system dialog opened, and the copy went into my own folder. | An empty name is refused with "Enter a new filename or a full path"; Cmd+Z then gives abc. nodir/x is refused by the disk: "Could not save "x.solid". No such file or directory (os error 2)". Cmd+Z then gives abc, the text before nodir/x. copy1 gives "Saved …/copy1.solid", which holds Box width 70. part.solid keeps the other program's contents. | True. The field must be clicked first; see "Met on the way". |
| 7 | "Before the first such save the fallback is the value the form opened with." | cd2-box, Fillet (Radius opens at 2), Radius Cmd+A −1, Cmd+S, then Cmd+Z in the field. Also Linear Pattern (Count opens at 3), Count Cmd+A 1, Cmd+S. | "Entry not applied. Kept 2 mm. Saved …", and the field shows 2. The file holds the Box only, no Fillet. For Linear Pattern: "Entry not applied. Kept 3. Saved …", the field shows 3, and the file holds the Box only. | True |

**Windows.** I opened 20 hidden windows: 17 on the trial and 3 on main (g4b-path-B, g4c-path-blank-B, g6f-focus-B). Each was ended by the remote client's quit and confirmed gone; none is still running. No kill was used.
- No Open, Import STEP, Save As or Export was pressed, and no pathless document was saved.
- The new documents in sentences 2 and 4 were never saved by Cmd+S.

**Runs.** No cargo command and no run of the app's test binary.

**Files.** My only edit is to my own driver (drv.py): I added steps that change the part on disk and list or dump a file. Logs and cases are in /private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ct/ (g1-* to g7-*, g3.txt, g4.txt, g4b.txt, g5a.txt, g5b.txt, g6f.txt, g7.txt, g7b.txt).

**`git status --short`.** trialC at 2427ee47: empty. trialB at 1f4791e6: empty.
