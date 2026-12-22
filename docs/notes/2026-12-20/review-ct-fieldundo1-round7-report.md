# Review CT of fieldundo1 round 7: the read in hidden windows on the trial `2427ee47` and `main` `1f4791e6`: the reviewer's report (Opus, 11:10:53 to 11:26:33), 2026-12-20

(Saved whole by the architect from the reviewer's hand-back, which is its only copy. The
message it answers is `review-ct-fieldundo1-round7-read-message.md`.)

Clean

Review CT, fieldundo1 round 7. Trial: trialC at 2427ee47. Main: trialB at 1f4791e6. Started 11:10:53 PST and ended 11:26:33 PST, times from `date`. I made my own F1 to F9 figures before reading the engineer's report.

**Findings, most serious first.** None of them loses work or writes a wrong part or number.

1. **Two fields edited in turn, the first one refused** (Row form). The steps: new document, Sketch Front, a Circle of diameter 4, then Escape. Select the circle, press Sketch Row, set Count 2→4→1, click Spacing, set it to 14, then press Apply Row.
   - Both builds refuse with "Enter counts that give between 2 and 200 instances".
   - Cmd+Z in Count: main gives 4. The trial leaves 1.
   - Cmd+Z in Spacing gives 10 on both builds, so the valid 14 is undone.
   - After typing 4 and pressing Apply Row, both files hold 4 circles at x = 15, 25, 35, 45.
   - This follows law U (a): only the last field edited keeps its visit. The changelog says so ("the field you were editing").
   - But the bar points at Count, and Count's Cmd+Z does nothing. The person has to retype, and nothing tells them why. It is a reading problem, not a wrong number.
2. **A refused press after the field was left** (Fit or Tab, then a Line click with 0 in Size). On cd2-AtOnce: Size 7→0, then Fit (or Tab), then a click.
   - Main: Cmd+Z gives 7, and the file holds a 7 mm line ending at (6.261, 3.130).
   - Trial: the 0 stays, Cmd+Z does nothing, the retry is refused again and the sketch is saved with no line.
   - This is the designed "a later press cannot claim an earlier departure", and the changelog describes it. Against main, the person loses the earlier entry from the field's Undo by design. Nothing wrong is written.
3. **The engineer's account of toolbar Undo then gated Line Return.** In the window the head keeps 9 on both routes. Main gives 7 on both.
   - Return saves a 9 mm line ending at (−51, −60).
   - Click saves a 9 mm line ending at (−52.512, −55.008).
   - So the figure the report gives for Return, (−52.512, −55.008), is the click's end in the window. Both are 9 mm. My first pass also saw the old trial save 9 at (−51, −60) by Return.
4. **Record.** The engineer's report links its evidence as `$D/cells.tsv`, `$D/red.tsv` and so on. The placeholder was never filled in, so the links lead nowhere.
5. **Where my own take-out is held.** It removes "a refusal keeps only the last edited field". `law_u_h_row` does not catch it. `unheld::exits::law_u_a_a_refusal_keeps_no_other_fields_history`, `law_u_h_support` and `a_later_press_cannot_refuse_an_earlier_departure` do. It is held, but partly outside the `law_u_h_` filter.

**F1 to F9.** Each is the figure in the saved file after Undo and a retry. "Undo" is the text after Cmd+Z.

| Case | Main (B) | Trial (C) | Hand |
|---|---|---|---|
| F1 Line click, 0 or abc (also Return) | Undo 7; 7 mm line ending at (6.261, 3.130) | the same | 7 mm, (6.261, 3.130) |
| F2 Sketch Fillet, no pick, Return, 9 or abc | Undo 7; arc r = 7 | the same | 7 |
| F2 Offset, no pick, Return, 9 or abc | Undo 7; circles r 4 and 11 | the same | 4 and 11 |
| F3 support check, Line click | Undo 7; 7 mm line ending at (−54.176, −56.117) | the same | 7, (−54.176, −56.117) |
| F3 Line Return | Undo 7; 7 mm line ending at (−53, −60) | the same | 7 |
| F3 Offset button or pick | Undo 7; r 11 | the same | 11 |
| F4 Circle click, 0 or abc | Undo 7; diameter 7 (r 3.5) | the same | 7 |
| F5 Rectangle (0 20) and Centre Rectangle (abc) | Undo "30 20"; 30 × 20 | the same | 30 × 20 |
| F6 Slot, 0 | Undo 7; width 7 (arcs r 3.5) | the same | 7 |
| F7 Sketch Fillet, wrong pick | Undo 7; r 7 | the same | 7 |
| F8 Sketch Fillet with a line selected | Undo 7; r 7 | the same | 7 |
| F9 Offset, point pick | Undo 7; r 4 and 11 | the same | 4 and 11 |

- The status line matched on both builds in every case. For example: "Enter a positive length…", "That pick does not fit this command…", "Checking support edges…".
- F3 was caught inside the check on the first attempt, 8 of 8.

**Side probes, both builds the same unless noted.**
- **First click with abc in Size.** Line, Circle, Rectangle, Centre Rectangle and Slot all give back 7 or "30 20" after Undo. The files hold 7 mm, diameter 7, 30 × 20, 30 × 20 with its diagonal of 36.056, and a slot of width 7.
  - In my first Slot try I did not give the third click; that was my error. Run properly, Slot saves width 7.
- **Save cases.** Each is a valid unapplied draft saved in a document that has a path.
  - Fillet Radius 3, by Save and by Cmd+S: the bar reads "Radius 3 mm. Saved … Fillet is still open and is not in the file." The file holds no Fillet. Undo gives 2. After picking an edge and Apply, the file holds a Fillet of radius 2.
  - Then −1 and Save again: the bar reads "Entry not applied. Kept 3 mm", the field shows 3, and the file still holds no Fillet.
  - Linear Pattern Count 4→5, by Cmd+S: Undo gives 4, and the applied file holds count 4.
  - Row Count 4→5, by Save: Undo gives 4, and the applied file holds 4 circles.
- **Row Count 1, Apply Row:** Undo gives 4. **Spacing "oops", Apply Row:** Undo gives 14, and the file holds circles at 15, 29, 43, 57.
- **Texts kept when they should be let go.** None found.
  - A refused Size of 0 does not come back after switching to Circle.
  - It does not come back in a new Top sketch after Finish.
  - After a refusal and then a taken 5, Cmd+Z brings nothing back, and the file holds a 5 mm line.

**Take-outs.** All were made in trialC, each alone, after reading 0 for the test-binary count and with nothing else running from trialC. `git status --short` was empty after each restore. Every take-out exited 101. Here `outcomes.rs` is `app/src/refresh/tests/field_numbers/intent/operations/visits/unheld/outcomes.rs`, and line 52:9 is where the table reports its broken cells.

| Taken out | Passed / failed / ignored | Seconds | Panic and first broken cell |
|---|---|---|---|
| The drawing click's Refused answer (actions.rs) | 13/2/0 | 27 | outcomes.rs:52:9; drawing 15 of 26 broken ("F1 Line click 0 … "0" want "7""), first_point 5 of 10 |
| The pick's Refused answer (picking.rs `pick_exit`) | 11/4/0 | 29 | outcomes.rs:612:9 "FilletPicked did not refuse"; 52:9 picks 4 of 38, other_pick_commands 11 of 13, forms 11 of 11 |
| The command's Refused answer (sketch_ui.rs `sketch_command`) | 13/2/0 | 28 | 52:9 picks ("F8 Fillet 9 … "9" want "7", arcs [9.000]") and forms ("FilletSelected Button abc") |
| The gate's answer for a click | 13/2/0 | 27 | 52:9 support 1 of 9 ("F3 Line click … "9" want "7""), input_kinds 9 of 29 |
| The gate's answer for a pick | 14/1/0 | 27 | 52:9 support ("F3 Offset pick … "9" want "7", [4, 13] want [4, 11]") |
| The gate's answer for a command | 13/2/0 | 28 | 52:9 support ("F3 Offset button"), input_kinds 5 of 29 ("gate Fillet") |
| My own: the `last == key` condition in `answer_fields` | 13/2/0 | 29 | outcomes.rs:647:5 "a second press resurrected the departed field", "7" want "9"; 52:9 support 4 of 9 |
| The same, on the exits filter | 1/1/0 | 6 | exits.rs:188:5 (PatternCount/PatternSpacing cells broken) |

**The changelog's sentences.**

True, confirmed in the window:
- A field's Cmd+Z undoes only this visit.
- A taken entry ends the history.
- Leaving by Tab, Fit or toolbar Undo keeps the entry shown but Cmd+Z does nothing.
- A waiting entry can be undone.
- Radius −1, Count 1 and Spacing "oops" can be undone.
- Undo works after a click that can't use a length, a command still needing a pick, and the support check.
- Save leaves an open form out of the file.
- "Radius 3 mm … still open".
- The second save with −1 shows "Entry not applied. Kept 3 mm" and puts 3 back.

True as written but easy to misread: "Go back to the field you were editing" means the last field edited, not the one the bar blames (finding 1).

Not checked in this round:
- The Circular Pattern 360 example.
- Apply counting when it says "already has these settings".
- Leaving by a tree row.
- A Path's free corner.
- Select and Dimension first picks.
- The name for a copy.
- "Before the first such save the fallback is the value the form opened with."

**Runs.** All release, offline, CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4, in the foreground, one at a time.

| Run | Exit | Passed / failed / ignored | Seconds | Count read |
|---|---|---|---|---|
| Build trialC (solid and the remote client) | 0 | – | 23 | – |
| Build trialB | 0 | – | 24 | – |
| trialC `unheld::outcomes:: law_u_h_` | 0 | 15/0/0 | 56 | 0 |
| The 8 take-out runs (table above) | 101 each | – | – | 0 each |
| trialC, the seven guards | 0 | 54/0/0 | 38 | 0 |
| trialC restored, `unheld::outcomes:: law_u_h_ unheld::exits::` | 0 | 17/0/0 | 23 | 0 |

**Windows.** I opened 88 hidden windows, 44 per build. Each was ended by remote quit and confirmed gone; none was left running, none was ended by `close`, and no `kill` was used.

**Probes not made.**
- 16 of the twenty Save cases. Not made: Pattern Spacing, Row Spacing, Direction, the second count and spacing, Fillet and Offset picked, and the remaining Save and Cmd+S pairs. I made Fillet by Save and by Cmd+S, Linear Pattern Count by Cmd+S and Row Count by Save.
- Feature Radius −1 by Return.
- Ring.
- Row Direction, which cannot be focused.
- The old build ac506024 was not rebuilt; the "old" figures come from my first pass.
- Take-outs not made: Save's refusal, the Took and Closed answers, the feature refusal, the gate's TypedSize and pattern answers, and the source guards.
- No whole crate was run, and nothing was run on the real GPU in a visible window.

**`git status --short`.** trialC at 2427ee47: empty. trialB at 1f4791e6: empty.

My working files and logs are in /private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ct/ (files starting `r7-`).
