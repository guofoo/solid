# Review AG, sixth read: `refgone2` at `07120081` (N-180)

Reviewer AG, read-only, in .worktrees/audit detached at 07120081. Started 14:49. Private copy
r6/src = `git archive 07120081` with my probes appended to refgone.rs (my round-5 probes
renamed ag6_, plus ag6_more). Logs, scripts, parts and pictures are in
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/r6 ("r6/" below). Every
figure comes from a command's own output. Every run longer than a minute was a stoppable
background task. The changelog commit (667f4067) and the merge of main (4aff3031) came at about 15:08. My worktree was moved to 4aff3031 (`git status --short` empty). "Stand still" came at 15:09; I stopped my own rule-out run (a stoppable task, no app). Everything not finished is listed as cut short.

## Verdict: Clean on everything I ran, but not finished

I found no false sentence, no wrong number and no lost work. Three things were cut short by
the stand-still or never run, and are to be made after "go on":
- The rule-outs (item 6).
- The head runs of the app's tests, refgone, delete_table and opens_as_main.
- Every window check on the merged build.

## Findings

None that is false or wrong. Two notes:
- **N1 (merge, untested).** `row_notice` (combine.rs:216) now classes an unheld notice as
  `short` through `counted()`, so status1's health line names "Fillet 1: <words>". No test in
  4aff3031 holds that: grep of app/src/refresh and health.rs for "elsewhere" or "end face gone"
  finds nothing. A row with both a count and an end would read "<count>, <kind>" with both
  sentences (patterns.rs `counted`). No row kind has both today: counts are Holes and
  patterns, unheld notices are Fillet, Chamfer and Sketch. The window check is not run
  (stand still).
- **N2.** In the first-kind sentence the length has no "now" ("it is rounded from end to end,
  100 mm"); in the second kind it has ("65 mm now"). That is as ruled. Noted, not a
  finding.

## Items

1. **F1, F2, F3 of round 5.**
   - **F1:** a copy of r5/parts/tc1-left-left-circle-deleted.solid, on the window, reads
     "Fillet 1 (end face gone)". The Edges count reads "1 edge, 1 whose end face is gone",
     and the status reads "Fillet 1: Extrude 1 edge (Line 1 / end) ended at the side of
     Extrude 2 along a curve no longer in its sketch where it was picked, and that face is
     gone; it is rounded from end to end, 65 mm now; Return keeps it as it is now. ...".
     Volume 79200.65; my hand figure was 79200.65. The probe gives the same words and
     79200.651.
   - The mirror (the right piece, circle B deleted) and the middle piece (still refused,
     "has changed its ends", 79214.602) are held by the engineer's ag5_two_circles_one_deleted,
     which passes in my run2. My own probe repeats the middle piece.
   - **F2** (r6/kept2.py on a copy of s1-h0): Radius 30 gives "Fillet 1 (failed)". Edges now
     reads "... no longer ends at the side of Extrude 2 along Circle 1 where it was picked; the
     edge is 44 mm now; Return keeps it as it is now ...". Return gives "Fillet 1 now has 1
     edge, and it failed: ...", saved with no ends; Undo brings the ends back. True.
   - **F3:** the w1 panel now reads "Selected Fillet 1. Edge at Extrude 1 end / ...".
2. **The second kind, tried for truth** (r6/run2-probes.log, parts in r6/parts):
   - **H1:** on the window, the link reads "Sketch 4 (end face gone)". Its panel reads "Edge
     at Extrude 1 top / Extrude 3 Circle 1 ended at the side of Extrude 1 along a curve no
     longer in its sketch where it was picked, and that face is gone; the edge is 39.931 mm
     now. Edit Sketch, click its line, press Replace Reference and click the same edge to
     keep it as it is now". Volume 58163. Every clause is true: curve 5 was deleted, and its
     face is no longer made by that name.
   - **The hole deleted (h4):** "ended at Extrude 2 (removed) where it was picked, and that
     face is gone; it is rounded from end to end, 100 mm now", 79414.159. Probe B2: "ended at
     Cylinder 1 (removed) and Cylinder 2 (removed) where it was picked, and those faces are
     gone; ... 100 mm now".
   - **Suppressed** (Cut 1 suppressed): "ended at the side of Extrude 2 along Circle 1 where
     it was picked, and that face is gone; it is rounded from end to end, 100 mm now",
     79978.540 (= 80000 - 100 x 0.2146). Brought back: silent, 79204.943. True both ways.
   - **A curve deleted:**
     - Longer: F1, 65 mm.
     - Shorter: an r7 circle drawn at circle A's centre, "23 mm now", 77670.284 (SH1).
     - The same: the same circle drawn again, "25 mm now", 78423.837 (SM1); two arcs for the
       circle, "45 mm now" (LD5).
     - Each sentence claims only that the face is gone and gives the length now, which is
       true.
   - **A line at a piece's end drawn again** (LD1, LD3; LD2 with the circle): Fillet 1 fails
     "has changed its ends" (N-151, unchanged). Every line drawn again (LD4), or the rectangle
     drawn again (RR1): "is gone". That is the known problem, `redraw1`.
   - Not made: an end with two faces, one still made. I found no way to build one; read only
     in the code: it is said as "ends elsewhere" with both faces named.
3. **The doors:**
   - The second kind on tc1, Fillet: Edges, then Return gives "Fillet 1 now has 1 edge",
     rows [], 79200.65. Saved as it is now: ends [Extrude 1 side 4], [Extrude 2 side,
     curve 2], i.e. circle B, since it is still a piece. Undo brings back curve 1 and the
     caption.
   - The second kind through the sketch (H1, r6/replink.py with AG_X=890 AG_Y=464): click the
     arc ("Selected construction curve"), press Replace Reference, then click the same
     point: "Reference updated to edge at Extrude 1 top / Extrude 3 Circle 1". Rows [],
     58163, and the saved end goes from curve 5 to curve 7. Undo brings the caption back and
     Redo clears it.
   - The first kind (the bracket, round 5's replace.py) and the Fillet's door: as before.
   - The count, in its three forms: "1 edge, 1 ending elsewhere" (s1), "1 edge, 1 whose end
     face is gone" (tc1), and "2 edges, 1 ending elsewhere, 1 whose end face is gone"
     (r6/parts/k1-both-kinds.solid). The last row's caption is "ends elsewhere" with each
     edge's own sentence. Return clears both at 77608.39 (my hand figure: 80000 - 785.40 -
     1570.80 - 65 x 0.2146 - 100 x 0.2146 = 77608.39). Undo brings both back.
4. **True cases** (window and probes):
   - G1: 44 mm, 34662.23.
   - The bracket at 60: both rows, 100 mm, 105951.531.
   - The Chamfer: 44 mm, 35178.
   - The web: 94.248 mm, 47089.11.
   - The hole deleted: second kind.
   - Both ends, D1: second kind. T1, shorter: first kind. Rim C1: 62.832 mm.
   - The notch cells are said again: cells.txt reads "... ended at the side of Extrude 1
     along a curve no longer in its sketch ... the edge is 39.242 mm".
   - Corpus: "851 listed, 851 built, 6 with a notice, 0 do not open". These are the same six:
     h4-hole-deleted is the second kind; o-bracket, o-bracket-60-gone, b1-bracket-circle-60,
     p1-1 and s1-h0 are the first. All six are parts somebody edited.
5. **One step to the side:**
   - `unheld` (edge_match.rs:270-283) has no clause left but "a face at an end". The only
     `end_faces` use left is N-158's own_whole in find, which is untouched.
   - No recipe: `gone` needs `cx.makers`, so such a body is the first kind, by reading. Not
     built (no import made).
   - F3 of round 4 (copies): the engineer's ag4 test is unchanged and passes in the head run.
   - delete_plan.rs reads nothing of unheld, renamed or end_faces (grep).
   - The caption is built in one place (patterns.rs:750). The Edges count has its own words
     (edge_edit.rs).
6. **Put back or taken out:** cut short. A (N-176's clause put back) was compiling or running
   refgone when "stand still" came at 15:09: no result. B (second kind's words out) and C
   (F2's words out) were not started. The sources are restored (cmp). The changelog's
   rule-out sentences are therefore not checked by me.
7. **The changelog** (667f4067), against my runs: true as far as I ran.
   - F1's words and 79200.651, by hand 80000 - 785.398 - 65 x 0.2146: matches.
   - The two kinds; "a row with ends of both kinds reads 'ends elsewhere'" (k1-both-kinds on the
     window): matches.
   - The failed Fillet: "the edge is 44 mm now" (kept2): matches.
   - Edges' three forms: match.
   - The cells: four "says", the notch cells 39.242 and 39.931: match.
   - The corpus: 6 of 851, the same six; five elsewhere, h4 gone: matches.
   - H1 and the known problem ("Sketch 4 (end face gone)", 39.931, cleared by Replace Reference
     or Return): matches.
   - "The same end under another name" is gone from the section (grep: 0).
   - Unchecked: the rule-out sentences (item 6).
8. **Hazards:**
   - Rewritten: `unheld_end_words` grew a `built` flag. The row notice passes `true` always
     (patterns.rs). A failed row shows its failure, not the notice (the kept2 panel), so
     there is no false sentence there.
   - One unit expectation changed its input: `own_only` now uses makers `two` instead of
     `made`. Under N-180 the result is the same split (top still made, side 6 not made). The
     change was not needed but is harmless.
   - The find (N-151, N-158) is not touched in the diff.
   - The engineer's `two_circles` repeats my probe's helper, not any helper in the tree.
   - Tests lost by name against 6a63bd06: none. Added: ag5_two_circles_one_deleted,
     h1_the_sketchs_door_keeps_the_rim_as_it_is_now, and three edge_edit tests.
   - Expectations changed, each required by N-180:
     - h4/the hole deleted goes to the second kind's words (N-180 2).
     - The H1 cell goes from [] to the second kind (N-180 1-2).
     - "edge at" becomes "Edge at" (rule 4).
     - The two notch cells are said (N-180 1).
     - patterns' captions now include "end face gone" (N-180 2).

## Runs

- run1: the app at 07120081 built in the worktree, used for every window check here.
- run2 (r6/src + my probes): 12/0. Corpus 851/851, 6 with a notice, 0 do not open.
- Window (hidden, private folders, every app stopped by `quit`, status 0, none left by pgrep):
  - look3 on 8 parts and k1-both-kinds;
  - two.py doors on tc1 and k1-both-kinds;
  - kept2.py, failpanel.py;
  - sk4link.py, replink.py (twice; the first at a point on the centreline, refused as
    "several part references").
- Cut short by the stand-still: run3 (rule-outs A, B, C, then the head app's edge_edit and
  patterns tests, engine edge_match, refgone, opens_as_main, delete_table).
- Not run on 4aff3031 at all: the build and the window (status1's health with the notice;
  Undo, Save and reopen; behind a sketch and Delete's question).
- **Merge, by reading.** 4aff3031 = 667f4067 + c896948f. `git diff c896948f 4aff3031 --stat`
  gives 28 files under app/ and crates/, all refgone's. Tests by name: 6749 on c896948f,
  6791 on the merge. The only name gone is
  the_end_faces_of_a_named_edge_count_and_a_face_pieces_borders_do_not, renamed on refgone's
  side to neither_the_end_faces_of_a_named_edge_nor_a_face_pieces_borders_hold_a_row
  (N-142 (3)). Against 07120081 the only name gone is
  an_edits_diagnostic_leaves_the_workers_new_repair_and_surviving_body_in_the_status, deleted
  on main by status1 (ab040083), not by the merge. No line of app/src/patterns/tests.rs is
  removed against c896948f. (`main` has since moved to f11e609e with close1; that diff is
  close1's, not a loss.)
- Relied on: the engineer's whole runs, the volumes and the demos.

## Not run

- Cut short by the stand-still at 15:09, to be made after "go on":
  - The rule-outs A, B and C.
  - The head runs of the app's edge_edit and patterns tests, refgone, delete_table,
    opens_as_main and edge_match.
  - sketch_file_roundtrip in the worktree.
  - The merged build and its window checks (item 8).
- An end with two faces of which one is still made: I could not build one.
- A body with no recipe: no import made.
- The sketch closed and opened between redraws.
- The whole app crate; the whole model and engine crates: the engineer's whole runs, the
  volumes and the demos are relied on.
