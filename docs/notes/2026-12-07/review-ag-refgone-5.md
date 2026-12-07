# Review AG, fifth read: `refgone` at `6a63bd06` (N-176)

Reviewer AG, read-only, in .worktrees/audit detached at 6a63bd06. Started 12:00 (machine
quiet). Private copy r5/src = `git archive 6a63bd06` with my probes appended to refgone.rs.
Logs, scripts, parts and pictures are in
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/r5 ("r5/" below). Every figure
comes from a command's output. The merge of `main` (item 8) had not come when I finished, so
it is not read.

## Verdict: Not clean

## Findings, worst first

**F1. "The same end under another name" stays silent where the edge did change: a Fillet
grows from 25 to 65 mm without a word.** Probe `ag5_two_circles_one_deleted`, cell "left".
- The part: Sketch 1 is a 100 x 40 rectangle, Extrude 1 is 20 high. Sketch 2 has two r5
  circles on the front line at x -20 and x 20; Extrude 2 is 40 high; Cut 1 = Extrude 1 -
  Extrude 2.
- Fillet 1 r1 is on the left piece of the top front edge, from x -50 to -25 (25 mm). Its
  stored ends are [Extrude 1 side, curve 4] and [Extrude 2 side, curve 1 (circle A)].
- Delete circle A from Sketch 2. The piece now runs from -50 to 15, 65 mm, and the Fillet
  rounds all of it. The volume goes from 78423.837 to 79200.651. By hand: 80000 - 785.40 (one
  half-hole) - 65 x 0.2146 = 79200.65.
- What is said: nothing. The row is plain on the hidden window too (Edges: "Edge of Extrude
  1, 65 mm").
- Why: circle A's wall is no longer made, its feature (Extrude 2) stands, and circle B's wall
  (Extrude 2) stands at the edge's other end. That counts as "the same end under another
  name", though it is the other circle.
- Under bd24d89e's rule, or with the clause out (rule-out A), the stored end is not at the
  edge, so it would be said.
- Files: r5/parts/tc0-left.solid and r5/parts/tc1-left-left-circle-deleted.solid.
- The table has a smaller case of the same kind. The link's "notch in line 5" cell recorded
  at bd24d89e that the rim is "39.242 mm now"; 39.931 mm is the edge's length as picked, as
  in round 4's H1 part. The edge did change, and the cell is now silent.
- The middle piece in the same probe (both ends on circles) fails instead: "has changed its
  ends" (N-151), volume 79214.602. That is true.

**F2. A false sentence on the window: a failed Fillet's Edges status says "it is rounded
from end to end, 44 mm".** Steps (r5/kept.py, on a copy of review-ag-2-parts/s1-h0-left-line-
dragged-to-6.solid):
- Select Fillet 1 and set Radius to 30. The window says "Fillet 1 failed. The face of
  Extrude 1 is 20 mm wide ... A 30 mm fillet needs 30 mm".
- Press Edges. The status reads "Fillet 1: Extrude 1 edge (Line 1 / end) no longer ends at
  ...; it is rounded from end to end, 44 mm; Return keeps it as it is now ...". Nothing is
  rounded.
- After Return: "Fillet 1 now has 1 edge, and it failed: ...". The saved pick has no ends.
  Undo puts the ends back.
- The same words come from the row's notice wherever the build fails after the input is
  built. I saw it in Edges.

**F3 (wording, small).** Where the edge's description begins in lower case, the panel reads
"Selected Fillet 1. edge at Extrude 1 end / Extrude 2 Circle 1 no longer ends ..." (w1, the
web), with "edge" starting a sentence in lower case.

## Items

1. **F2 of round 4, H1 and the true cases.**
   - Window (hidden, copies), the web parts: w0 is plain, 28622.01, 21.892 mm. w1 reads
     "Fillet 1 (ends elsewhere)": "edge at Extrude 1 end / Extrude 2 Circle 1 no longer ends at
     the side of Extrude 1 along Line 1 and the side of Extrude 1 along Line 3 where it was
     picked; it is rounded from end to end, 94.248 mm. Open Edges and press Return to keep it
     as it is now", volume 47089.11.
   - H1 (r3/parts/link-curve5-redrawn.solid): rows [], 58163.
   - Still said, on the window: G1 (44 mm, 34662.23), the bracket at 60 (both rows, 100 mm,
     105951.531), h4 ("Extrude 2 (removed)", 100 mm, 79414.159) and the Chamfer K1 (44 mm,
     35178).
   - Still said, by probe: B2 both ends, D1, T1 the shorter edge (100 mm) and the rim C1
     (62.832 mm). L1 (the link redrawn) is silent.
   - Corpus: "851 listed, 851 built, 6 with a notice, 0 do not open". These are the same six
     as bd24d89e's (o-bracket, o-bracket-60-gone, h4-hole-deleted, b1-bracket-circle-60,
     p1-1-block-left-end-past-hole, s1-h0-left-line-dragged-to-6).
   - cells.txt at 6a63bd06 is blob bfe25d25 with two "says:" lines: the two rim cells, word
     for word as at bd24d89e. Against bd24d89e only the two notch lines differ (now silent).
     Against 7f81a2c0 only the two rim lines differ.
2. **The clause, both ways** (probes in r5/src refgone.rs tail; parts in r5/parts):
   - Silent where the edge changed: F1 (two circles, one deleted: 25 to 65 mm, silent), and
     the notch cell (39.931 to 39.242 mm, silent).
   - A rectangle deleted whole and drawn again, the same size, larger (140) or elsewhere
     (centre x 10): Fillet 1 fails, "Extrude 1 edge (Line 1 / end) is gone" (rr1-*.solid).
     That is a failure, not a silent growth.
   - Dragged instead (the left line to x -70, rd1-dragged.solid): no word, the piece 65 mm.
     The stored end's face is the same line, moved, so it is held.
   - Said or failed where nothing changed:
     - The left line drawn again, by delete (LD1) or by trim (LD3), with the circle as well
       (LD2): Fillet 1 fails "has changed its ends" (N-151's refusal, as on main), volume
       79214.602, part ld1-left-line.solid.
     - Every line drawn again (LD4): "is gone".
     - The circle drawn again as two arcs (LD5): silent and built (79204.943), correct.
     - So for a piece, drawing its end's line again never reaches the clause: N-151 refuses
       first. The clause acts only where find succeeds (H1's sketch rim). This is not new in
       N-176, but the changelog's "the link's line drawn again ... says nothing" holds only
       for that kind of edge.
   - Cut 1 suppressed (SU1): said, 100 mm, 79978.540 (= 80000 - 100 x 0.2146), true.
     (Extrude 2 cannot be suppressed: set_suppressed returned false.)
   - Not run: a corner replaced by two lines; an import with no recipe.
3. **An own-feature end still made and no longer at the edge** (w1, the web): said, true
   (94.248 mm, matching the hand figure in the engineer's test). Cleared in one session:
   Edges ("1 edge, 1 ending elsewhere"), Return gives "Fillet 1 now has 1 edge", rows [],
   47089.11, and the saved pick has no ends. Undo brings back the notice and the ends. Not
   noise: a 21.9 mm arc became a 94.2 mm rim.
   Not run: a profile edit moving a piece's end from one side to the next.
4. **The sketch's door** (r5/replace.py, release2.py on b1):
   - Before, the row says, word for word: "... the edge is 100 mm now. Edit Sketch, click its
     line, press Replace Reference and click the same edge to keep it as it is now".
   - On the steps: "Reference updated to Extrude 1 edge (Line 4 / Line 5)". After: Sketch 4
     plain, 105951.531, 1 degree of freedom, and the saved pick
     {"description": "Extrude 1 edge (Line 4 / Line 5)"} with no ends.
   - Release Reference: plain, 5 degrees of freedom (the changelog says "gains degrees of
     freedom": true).
   - The window calls the clicked line "centreline" ("Selected centreline"); the words say
     "its line", the changelog "the projected line".
   - The Fillet's door (w1 above; G1 under kept()): unchanged.
5. **kept()**: the new test sets G1's Fillet to 30 mm, then Edges and Return. On the window
   (r5/kept.py) the same path is reachable and works: "Fillet 1 now has 1 edge, and it
   failed: ...", the saved name has no ends, and Undo brings the ends back. Except for F2's
   status sentence, which is false there. With kept() out: see Runs.
6. **Rule-outs** (r5/src; r5/run3-ruleouts-model.log, r5/run4-app.log):
   - A, "another name" clause out: refgone 21/2 (H1's cell at refgone.rs:1120; the table at
     :426, whose diff, r5/table-A.txt, puts "says:" on the two notch cells) and engine 6/1
     (:413). As claimed.
   - B, the clause made "any face of the feature anywhere" (the condition that the face
     stands at an end dropped): refgone 27/0, ag4 tests included; engine 6/1 (:426, the
     "hole stands elsewhere" case). F2 does not come back silent under B: the web's side is
     still made, so the clause never applies to it. Only the engine's unit test holds B.
   - E, N-171's filter by feature put back: refgone 21/2 (ag4_rim_of_a_boss_on_a_web at
     :1200, and the table at :426). As the changelog says.
   - C, the sketch's door words out, and D, kept() out, built together: app edge_edit and
     patterns 87/2.
     - C: patterns' a_row_whose_edge_ends_elsewhere_says_so_on_its_row_and_in_its_notice
       fails (patterns/tests.rs:1954).
     - D: a_kept_edge_is_stored_as_it_is_now_when_the_fillet_cannot_be_built fails. It does
       not fail on its name assertion: it waits the whole gate time (run 900.32 s) and
       panics in `answered` (edge_edit/tests.rs:51, "waiting for the answer to Finish in
       Edges"). With kept() out, the Edges session never ends on that path. So the test
       holds kept(), but by a hang, and it says nothing of the stored name. The head is not
       affected (89/0).
7. **The changelog**, against what I ran:
   - The rule as N-176 states it: true as written. But "An end whose faces are no longer
     made, while another face of their feature stands at the edge, is the same end under
     another name and says nothing" covers F1 (the other circle's wall), where the end is
     not the same.
   - The sketch's door, Release Reference, the divider brought back ("has split", 95758.39,
     as in round 4) and F3 as a known limit: true as built.
   - "it does so too where the Fillet then cannot be built (the row fails for that reason,
     with the edge kept)": true on the window. But Edges says "it is rounded from end to
     end" there (F2).
   - Nothing is left of "an end on the edge's own feature says nothing" or of "no door"
     (grep of CHANGELOG.md at 6a63bd06: none).
8. **The merge of main**: not received while I worked. Not read.

## Runs (logs in r5/)

- run1: the app built in the worktree at 6a63bd06 (the window's binary).
- run2 (r5/src + AG probes): 10/0. Corpus 851/851, 6 with a notice, 0 do not open.
- run3, model rule-outs:
  - A: refgone 21/2, engine 6/1.
  - B: refgone 27/0, engine 6/1.
  - E: refgone 21/2.
- run4, app `edge_edit patterns` by name:
  - C+D: 87/2.
  - Head: 89/0.
  - Head: delete_table 1/0 (781.78 s), opens_as_main 3/0, engine edge_match 7/0.
- run5 (worktree at 6a63bd06): sketch_file_roundtrip 7/0. `git status --short` empty after.
- run6 (r5/src restored): refgone at the head without my probes: 23/0 (525.88 s).
- Window: hidden, private folders, each app stopped by `quit` (status 0); pgrep shows none
  left. Scripts: look3.py on nine parts, two.py (the w1 door), replace.py, release2.py,
  kept.py.
- Relied on, not run by me: the engineer's whole crates, the volumes and the 34 demos on the
  merged head. The app's whole crate was not run, as the brief says.

## Not run

- Item 8 (the merge of main): not received.
- Item 2: a profile corner replaced by two lines; a body with no recipe (an import).
- Item 3: an ordinary profile edit moving a piece's end to the next side (only the web).
- The sketch closed and opened between redraws (a window-only path; the model's edits are
  the same).
- kept() out on the window (only through the app's test, which hangs).
