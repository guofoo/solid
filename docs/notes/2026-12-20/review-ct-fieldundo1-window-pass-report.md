# Review CT of fieldundo1: the pass in hidden windows on the trial `50916eb1` and `main` `3b56fe51`: the reviewer's report (Opus, 07:17 to 07:41), 2026-12-20

Saved by the architect from the reviewer's hand-back message, whole and as written (the hand-back
is its only copy). Its table, transcripts and saved parts are in its session folder
(`opus/review-ct/`).

---

Not clean. In the windows all three of review CD's regressions show up on the trial and not on main, and there are seven more exits of the same kind: Circle, Rectangle, Centre Rectangle and Slot refused by their click; Sketch Fillet and Offset refused by a pick of the wrong kind; Sketch Fillet pressed with a line selected. In each, the trial loses the earlier entry and the retry saves the later number (9 for 7, 13 for 11), or saves nothing at all.

Review CT, pass in hidden windows. Trial is trialC at 50916eb1, main is trialB at 3b56fe51. I built both trees first, one after the other, with 4 jobs. Cargo found both up to date: "Finished" in 0.5 s, nothing recompiled. Everything I wrote is in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ct/`. The table is `ct-cells.tsv`. Each case has a transcript `<case>.txt` and folders `<case>-B` and `<case>-C`, holding the saved `part.solid`, the `app.log` and any pictures.

## Findings (each: main gives the entry back, the trial does not)

Every case below uses the same steps after the refusal: click Size, press Cmd+Z, retry, save, read the file. Throughout, the field shows the number that is then written. What is lost is the entry the person typed before. I found no number written that the window did not show.

**F1 (CD 1). Line refused by its click.**
- Steps: open `cd2-AtOnce.solid`, select Sketch 1, Edit Sketch, Line. Click the origin. In Size type 7, then Cmd+A and 0 (or abc). Click near (30,15).
- Both builds: the bar says "Enter a positive length, or a length and angle from the horizontal axis, such as 20 45. Escape empties the Size field", and the focus goes to the 3D view.
- After Cmd+Z in Size: main shows 7, the trial keeps 0 (or abc).
- Retry the click, Escape twice, Cmd+S: main saves a 7.0000 mm segment from (0,0) to (6.261,3.130). The trial saves no segment.
- With Return as the refusing exit, both builds give 7 back and save 7 mm. After Return nothing has the focus, on both.
- Transcripts: `r1-{B,C}-{0,abc}-{click,return}.txt`.

**F2 (CD 2). Sketch Fillet and Offset with no pick, refused by Return.**
- Sketch Fillet: new document, Sketch Front, Centre Rectangle at the origin, "100 70", Return, Escape. Press Sketch Fillet. Size 7, then 9, then Return.
  - Both builds repeat the prompt "Pick a corner to round it. Enter a Radius to change the size." The focus goes to the view.
  - After Cmd+Z: main 7, trial 9. After picking the top right corner and Cmd+S: main saves radius 7.0000, the trial 9.0000.
  - With abc instead of 9: main 7, the trial keeps abc and makes no arc ("Enter a positive fillet radius in Size").
- Offset: a circle of diameter 8 at (20,20), Offset, 7 then 9, Return, Cmd+Z, pick (24,20).
  - Main saves radii 4 and 11; the trial saves 4 and 13.
  - With abc: main 4 and 11; the trial saves only the radius 4 circle.
- There is no Apply button on these commands, only Cancel.
- Transcripts: `r2-*.txt`.

**F3 (CD 3). The support check.** The details are under step 1, item 3. Main saves 7 mm ending at (−54.176,−56.117) and radius 11. The trial saves 9 mm ending at (−52.512,−55.008) and radius 13.

New in this pass. Each was run once on each build, and all of them save the hand figure on main:

**F4. Circle refused by its click.**
- Steps: AtOnce, Edit Sketch, Circle, click (−40,10). Size 7, then 0 (or abc). Click (−30,10).
- Both builds: "Enter a positive circle diameter. Escape empties the Size field".
- After Cmd+Z: main 7, the trial keeps 0 (or abc). After the retry click: main saves a circle of diameter 7 (radius 3.5), the trial saves none.
- Return holds on both builds.
- Transcripts: `s2-circle-0-click.txt`, `s2-circle-abc-click.txt`, `s2-circle-0-return.txt`.

**F5. Rectangle and Centre Rectangle refused by their click.**
- Steps: first corner at (10,−10), or centre at (10,−20). Size "30 20", then "0 20" (or abc). Click (40,−30).
- Both builds: "Enter two positive rectangle sizes, such as 40 x 20".
- After Cmd+Z: main "30 20", the trial the bad text. Main saves 30 × 20, the trial nothing.
- Transcripts: `s2-rect-0-click.txt`, `s2-crect-abc-click.txt`.

**F6. Slot refused by its click.**
- Steps: Size 7, then 0, click.
- Both builds: "Enter a positive slot width".
- Main gives back 7 and saves a slot of width 7. The trial keeps 0 and saves nothing.
- Transcript: `s2-slot-0-click.txt`.

**F7. Sketch Fillet, pick of the wrong kind.**
- Steps: on the 100 × 70 rectangle press Sketch Fillet, Size 7 then 9, click the middle of the top line.
- Both builds: "That pick does not fit this command."
- After Cmd+Z: main 7, trial 9. After picking the corner: main saves radius 7, the trial 9.
- Transcript: `s2-sfillet-wrongpick.txt`.

**F8. Sketch Fillet pressed with a line selected.**
- Steps: select the top line, Size 7 then 9, press Sketch Fillet. The command opens and waits for a corner.
- After Cmd+Z: main 7, trial 9. Main saves radius 7, the trial 9.
- On Cmd+S, main's bar starts "Radius 7 mm. Saved…"; the trial's starts "Saved…" without naming the Radius.
- Transcript: `s2-sfillet-lineselected-button.txt`.

**F9. Offset, pick of the wrong kind.**
- Steps: Offset active, Size 7 then 9, click the circle's centre point.
- Both builds: "That pick does not fit this command."
- Main saves radii 4 and 11, the trial 4 and 13.
- Transcript: `s2-offset-pointpick.txt`.

## Step 1: the three regressions in the window

1. **Line.** A person meets it with these keys and clicks: Line, click, click Size, type, Cmd+A, type, click the drawing, click Size, Cmd+Z. The refused click puts the focus in the view on both builds. Figures as in F1.

2. **Sketch Fillet and Offset before the first pick.** A person meets it as in F2. Return leaves the focus in the view on both builds. Apply is not shown.

3. **Support check.**
   - From Open, the check ended before my first reading after Edit Sketch: the editor was already open with the gate open. I did not see "Checking support edges for Sketch 3. Esc cancels".
   - A check while the editor is open is reachable. Make any edit of the sketch alone (I drew a 10 mm segment), then press Cmd+Z with the view focused, or the toolbar Undo. Undo restarts the check. I measured it at 342, 344 and 227 ms (time from the Undo until "Checking support edges" was gone, by `ui wait`).
   - **Typed inside the check** (`r3b-*`): Cmd+Z in the view, then click Size, Cmd+A, 7, Cmd+A, 9, then the exit. This is caught on the first attempt in every mode on both builds. The bar says "Checking support edges: the sketch can be changed when they are checked".
     - Line click: main 7 mm to (−54.176,−56.117); trial 9 mm to (−52.512,−55.008).
     - Return: both 7.
     - Circle selected, Offset pressed during the check: main radius 11, trial 13. My first try of this mode picked the circle's centre point; that refusal was also caught, but neither build made an offset on the retry.
     - Offset active, circle pick during the check: main 11, trial 13.
     - A person cannot type that fast. All six inputs land within about 0.3 s after the Undo.
   - **The order a person can manage** (`r3-*`): type 7 then 9 first, press the toolbar Undo, click within 0.3 s. Caught on the first attempt in all four modes on both builds, and the trial saves 9 or 13 in all four. But the press on the toolbar Undo has already taken the focus out of Size. The trial also loses the entry in the Return mode there, where the gate's refusal of Return does keep it (the r3b Return case keeps 7). So on that path the loss comes from the toolbar click ending the visit, not from the gate. Finding 3 is real, but in a window it is only reached with the fast typing.

## Step 2: law U (h), other exits

Full table: `ct-cells.tsv`. In short:

- **Findings (main gives the entry back, the trial does not):** Line, Circle, Rectangle, Centre Rectangle and Slot refused by their click; Sketch Fillet and Offset refused by a missing pick, a wrong pick or the support check; Sketch Fillet pressed with a line selected.
- **Holds on both builds:**
  - The Fillet form on the box with no pick, by Return and by Apply: Cmd+Z gives 3, saves radius 3.
  - Extrude Cut with only the body picked, Apply ("select an unused sketch…"): Cmd+Z gives 12.
  - Linear Pattern with no pick, by Return and by Apply: gives 4, saves count 4.
  - Sketch Row with no pick, Apply Row ("Pick drawing curves…"): gives 4, saves 4 circles.
  - Offset pressed with a point selected ("Pick a chain"): gives 7, saves radius 11.
  - Sketch Fillet radius 80, "too large": gives 7, saves 7.
  - Return in every Size case: gives the entry back.
  - A wheel event after a refusal by Return: still gives 7.
- **Exits that did not use the text and said no refusal; the trial does not give back, main does.** I list these apart because under law U the visit ends here by design:
  - Arc's second click ignores Size.
  - Centreline's click places a line of 31.62 mm with abc in Size.
  - Path's click places a free corner with 0 in Size, where Line refuses that same click. That difference is main's.
  - Trim, Pick and the Dimension tool's first click with 9 standing. The ask later offers 9 on both.
  - Leaving Size holding a refused 0 by Tab (focus goes to Finish Sketch), by toolbar Fit, or by a click on the tree row.
- **Main's, both builds the same:** Escape empties Size and neither build gives anything back.
- **Disk refusal.** Width 61, then 62, Cmd+S into a read-only folder: "part.solid is read-only". The Save had already written 62 into the document: a toolbar Undo afterwards says "Undo edit to Box 1" and goes to 60. So the trial's empty Cmd+Z is law U working. Main's Cmd+Z puts 61 in the field and its next Save writes 61.
- **Not reached:**
  - A busy solve: in `cd2-Worker.solid` a click into Size during "Solving sketch" is itself refused: "Your click while the sketch was solving was not taken". I made one attempt.
  - A Properties field refused by the support check: the document Undo that starts the check also clears the selection. One attempt.
  - The rolled-back route: in `rollback-input.solid`, Edit Sketch on a rolled-back sketch is refused at entry ("Roll forward to change Sketch 3…"), so no editor opens.

## Step 3

**Rows and form exits**
- Sketch Row, refused by Apply Row (focus goes to the Apply Row button on both):
  - Spacing 14 then oops: Cmd+Z gives 14, saves a copy at (29,10).
  - Count 4 then 1: gives 4, saves 4 circles.
  - Count 4, then 1, then x: three Cmd+Z give 1, then 4, then 2, on both.
- Direction is a text field in the tree, but neither a click nor Tab from Spacing put the focus in it in my runs. My typed keys went elsewhere: one case undid the circle, another made a Sketch 2. Both builds behaved the same. So I did not establish a "Direction Q" cell.
- Box Fillet −1, Return ("Radius must be positive"), Cmd+Z: gives 2 on both, saves radius 2 once the build had finished. A Save made during "Building Fillet" writes no fillet on either build: "Fillet 1 was still being made and is not in the file". That is main's.
- `cd2-three`, unchanged Apply Row ("The sketch pattern already has these settings."), then Cmd+Z: main gives 4 back and saves four circles; the trial keeps 3 and saves three. This is the intended behaviour.

**The dimension's ask, the worker and queued keys**
- Standing Size 18, then Dimension on Line 1: the bar says "Length 1 = 10 mm. Size has “18”. Press Return to use it", and Value shows 18.
- Value 0 then Return: "Length 1 stays 10 mm…". Both fields show 0 and Value is visibly selected (picture `s3-ask-C/refused.png`). Cmd+Z there does nothing on either build. That is one of the N-616 cells, confirmed. Escape gives "kept at 10", saves 10.
- Size abc then Tab: focus stays in Size, which is visibly selected (`s3-ask-sizetab-C/refused.png`). Cmd+Z does nothing on either build.
- 12 typed and Cmd+Z sent at once after placing the label: Value 10 on both, with Size mirroring 10. With a refused 0 entered in Size before Dimension, it also came back 10 on both, not 0.
- A click at the end of 10 in Value, then 9, gives 109 on both. Typing 7 on the canvas with Line in hand moves the focus into Size with 7, on both.
- A held key cannot be made with the remote client: it injects one key-down and no repeats. Not made.

**Rounded values**
- Angle 360 changed to 11 by Return, refocus, Cmd+Z, Return: the trial saves 11, main 360.
- Box 1 X 2.123457 changed to 2.12345 by Tab: the trial saves 2.12345, main 2.123457.

**Close with edits outstanding**
- Width 62 typed and not committed, then the remote `close`: "Width 62 mm" is taken, the in-app prompt opens, I pressed Cancel ("Close cancelled"). After that Cmd+Z gives 61 on main and nothing on the trial (62 had been taken).
- Width −5 typed, then `close`: on both builds the window closed at once with no prompt and no word. The document had stayed unmodified at 60, so no valid work was lost. This is main's behaviour.

## Step 4: the changelog entry, sentence by sentence

- **"Cmd+Z … no longer brings back an older text that the next Return then wrote…"** True: Angle 11 is saved as 11.
- **"Cmd+Z and Cmd+Shift+Z … undo and redo what you typed there since you last came to it, as before"** True: 61/62, Cmd+Z gives 61, Cmd+Shift+Z gives 62, on both.
- **"once Return, Tab, a click elsewhere, Escape, Save or Cmd+S has taken the field's text … there is nothing left in it to undo"** Understated. The history also goes when you only leave the field and nothing takes the text: Tab, toolbar Fit or a tree click with a refused 0 in Size, and a Trim, Pick or Arc click that ignores Size. The words "has taken" are wrong there.
- **"The same holds in the fields outside the Properties panel…"** Holds for the feature forms and the Row fields I tried.
- **"A value the form refuses … stays in its field with the sentence that says why. Return lets the focus go, and a press on Apply or Apply Row takes it to the button, but the refused value is still the same visit: back in the field, Cmd+Z brings back the text before it."**
  - The focus clauses are true: after Return nothing has the focus; Apply and Apply Row hold it.
  - The Cmd+Z clause overstates. For the sketch bar's Size it fails when the refusal comes from a click (Line, Circle, Rectangle, Centre Rectangle, Slot), a missing pick, a wrong pick, Sketch Fillet pressed with a line selected, or the support check (F1 to F9). It holds only for Return and for the Properties-side forms.
  - "a row Direction of Q" could not be typed in my runs.
- **"An Apply that finds nothing to change … has taken the text like any other."** True (`cd2-three`).
- **"Save or Cmd+S with a form open gives the form back its last applied values and says “Entry not applied” (a Radius of −1 refused, then Cmd+S, shows 2 again)."**
  - The −1 example is true on both: "Entry not applied. Kept 2 mm", and the field shows 2.
  - But the general clause is false on both builds. A valid Radius 3 typed and never applied stays 3 after Cmd+S or the toolbar Save. The bar says "Radius 3 mm. Saved … Fillet is still open and is not in the file", and the file has no fillet.
  - A later −1 then Cmd+S gives "Entry not applied. Kept 3 mm": it restores the never-applied 3, not the last applied value. Trial run kept in `old/s4/`, main's in `s4-save.txt`.
- **"Still open" bullets.** The ask's refusal matches the window: 0 stays selected, Cmd+Z does nothing, Escape keeps 10.

## Windows and time

- I opened 162 hidden windows: 70 on main and 92 on the trial. The extra trial windows are my exploration and practice runs.
- 160 ended with `solid-remote quit`, and I watched each process go.
- The other two (`s3-close-5-B`, `s3-close-5-C`) ended because the app closed itself on the remote `close` with no prompt, as described under step 3.
- Afterwards `pgrep -lf 'release/solid --remote'` finds nothing. I used no kill and no screen tools, and pressed no Open, Save As, Import or Export.
- `git status --short` is empty in trialC and in trialB, and both are still at 50916eb1 and 3b56fe51. The shared checkout shows one untracked note, `loftmatch1-round6-report-opus.md`, which is not mine.
- Start 07:17:17 PST, end 07:41:00 PST, by `date`.
- Three of my driver runs went wrong because the box's body was still being built ("Waiting for the body of Box 1 before running the command"), so the form was not up when the field was clicked. I reran each with readings between the steps; the bad runs are kept under `old/`.

## Not made

- A held key through an answer: not possible with the remote client.
- A double-click on the same label twice quickly, then 12 (Worker).
- Rapid Size selection, 12, Tab.
- Accessibility Fit.
- The focus after a rejected Tab in the ask.
- Placing the label clear of the axes and checking the remaining-freedom words.
- Double-click to reopen, and Escape twice.
- Two parallel lines' 20 mm gap.
- A reference to a part edge in a new sketch on `cd2-box`.
- The label and bar rounding on `fixtures/length.solid` (19.987654322).
- Standing 18 taken by Return, Tab, click and Save.
- The ask's ten other ends: correct-and-Return, click, Close and Cancel, deselect, Fit then Delete, toolbar Undo, Finish and re-enter, a second ask on the circle.
- Starting with 0 and Return before Dimension, then a tool change, the second ask and the late worker answer.
- Erasing 17 before Escape.
- The rows: Cancel and reopen; a correction then Apply first; Spacing 14→10 with Direction Y→X; refusing on a second row of three (six circles); Save and Cmd+S on the Row form; command-first Row on the guide circle during the check.
- Hole Diameter, `fixtures/length.solid` Length and `fixtures/many.solid` Diameter (rounded values).
- The command-first rectangle "80 then Save" check (I ran 80 by pick only).
- Repeat attempts of each support-check timing beyond the first; every one was caught first time.
- The app's test binary and the demo scripts: not run, as the brief says.
