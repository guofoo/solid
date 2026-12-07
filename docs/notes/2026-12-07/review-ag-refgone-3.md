# Review AG, third read of `refgone` at bd24d89e (N-162)

Reviewer AG (Claude, Opus 5.5), 2026-12-07, from 08:52. Read-only.

- **Worktree.** `.worktrees/audit` is detached at bd24d89e, and the app was built there (08:53).
- **Private copy.** `git archive bd24d89e` at `/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/r3/src`, with my probes appended to its `refgone.rs` as `ag3_*`. `git archive 7092b947` is at `.../r3/base`.
- **Logs.** All logs, parts and pictures are in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/r3/`.
- **Window runs.** Each app was started hidden with `--remote` on a copy, with its own data and lock folders, and ended with `quit` ("app N gone status 0").
- **Two runs hung on a script fault of mine.** The status script pressed "Sketch 4" where the row was "Sketch 4 (ends elsewhere)". I quit that app with `solid-remote 64093 quit`, stopped my own Python driver, and ran the script again after fixing it.

## Verdict: Not clean

## Findings, worst first

### H1. "Ends elsewhere" is said of an edge that ends where it always did (a false sentence on a part as drawn)

- **Steps** (`ag3_more`, `ag3_link_notch_out_length`). Open `by-hand-10/parts/link.solid`. In Sketch 1, delete curve 5 and draw it again on its own ends with its relations, using refgone's own `Edit::Redraw(5)`, the designer's "line deleted and drawn again".
- **The part is unchanged.**
  - Every row builds, and the volume is 58163.491289848585, the same as as saved.
  - The rim edge that Sketch 4 holds ("edge at Extrude 1 top / Extrude 3 Circle 1") is 39.931 mm in every body of the history, before and after.
- **Yet Sketch 4's row says** "Sketch 4: edge at Extrude 1 top / Extrude 3 Circle 1 no longer ends at the side of Extrude 1 along a curve no longer in its sketch where it was picked; the edge is 39.931 mm now".
- **Its row reads "Sketch 4 (ends elsewhere)".** This is from the engine's notice, which the app reads for the row suffix. I did not open this file on the window.
- **Why the sentence is false.** The edge still ends at that line. Only the line's name changed, and "the edge is 39.931 mm now" implies a change that did not happen.
- **It cannot be cleared.** The notice stays for as long as the file stands, and a sketch has no "pick again" except Replace Reference, which I did not run.
- **The table records the same thing as expected.** Its "notch in line 5, taken out" cell, a same-shape edit by the test's own flag (58163.4913), now says the same words.
  - The changelog explains that cell ("that line is a new curve") but still says "A piece still between the ends it was picked at ... say nothing".
- **Not seen in the corpus.** No tracked part is in this state, so the count over the corpus (H4) does not catch it.
- **Saved file:** `r3/parts/link-curve5-redrawn.solid`.

### H2. Picking the edge again in one Edges session does not take the notice away

- **Steps on the window.** Open a copy of `review-ag-2-parts/s1-h0-left-line-dragged-to-6.solid`, select "Fillet 1 (ends elsewhere)" and press Edges.
- **The edge cannot be taken out directly.** Clicking the lit edge says "A Fillet needs an edge, so Fillet 1 keeps this one". To re-pick it at all, I did the following:
  1. Added another edge ("2 edges, 1 ending elsewhere").
  2. Took the lit edge away ("Took away Extrude 1 edge (Line 1 / end)", "1 edge").
  3. Clicked it again. This says "Added to Fillet 1. Fillet 1: ... no longer ends at the side of Extrude 2 along Circle 1 ...", "2 edges, 1 ending elsewhere".
  4. Took the other edge away and pressed Return.
- **Result.** The row still reads "Fillet 1 (ends elsewhere)" at 34662.23. The saved file still holds the old piece's name, with ends `[[Extrude 1 side 4], [item 4 side 1]]`: the hole's wall.
- **The route that does clear it takes two sessions.** Take the edge out and Return (the fillet now on the other edge), then in a new Edges session add it back, take the other away and Return. After that the row is plain, the volume is still 34662.23, and the file holds the whole edge's name with no ends.
- **Why it matters.** The changelog and N-162 say the notice stands "until the edge is picked again". A designer who picks it again in the panel gets the same notice back, and the file keeps the stale name.
- **Logs:** `r3/w-repick-s1-h0-left-line-dragged-to-6/` and `r3/w-repick2/`.

### H3. Smaller faults in the words

- **The status bar doubles the row's name** right after the edit and after the next edit: "Fillet 1: Fillet 1: Extrude 1 edge (Line 4 / Line 5) no longer ends ..." (`r3/status.log`).
- **Sketch 4's panel on the bracket adds help for another case:** "Press Use Pick, then click the new flat face". It is not failed, and its edge is the issue, not its face.
- **The hole deleted (h4)** says "the side of Extrude 2 (removed) along a curve no longer in its sketch". The whole sketch is deleted, not just a curve of it.
EOF
date
H1 seen on the window too:

- The as-saved copy of `link.solid` opens with no notice (rows [], 58163).
- `r3/parts/link-curve5-redrawn.solid` opens with "Sketch 4 (ends elsewhere)", 58163, and the words above.
- In the same file, Fillet 1 holds the same rim edge ("Edge between Extrude 1 and Extrude 3, 39.931 mm") and says nothing. So of two rows holding one edge, one says "ends elsewhere" and the other does not.

## Items of the brief

### 1. G1, G2, the bracket and the hole deleted on the window

- **G1** (`s1-h0-left-line-dragged-to-6.solid`, copy):
  - row "Fillet 1 (ends elsewhere)";
  - panel and status on selection: "Fillet 1: Extrude 1 edge (Line 1 / end) no longer ends at the side of Extrude 2 along Circle 1 where it was picked; it is rounded from end to end, 44 mm";
  - Edges panel: the same, "Edge of Extrude 1, 44 mm", "Picked: 1 edge, 44 mm in all", "1 edge, 1 ending elsewhere";
  - volume 34662.23 = 34700 - (4 - π)·44. True.
- **G1, Box form:** the same, "the wall of Cylinder 1", 44 mm, 35162.23. True.
- **The bracket** (G2 part, by the window's own Length 1 edit 50 → 60 on `b0-bracket-circle-50.solid`):
  - rows "Sketch 4 (ends elsewhere)" and "Fillet 1 (ends elsewhere)";
  - "... no longer ends at the end of Extrude 2 and the end of Extrude 2, copy 2 of Mirror 1 where it was picked; it is rounded from end to end, 100 mm" and "Sketch 4: ... the edge is 100 mm now". 100 mm is right (the corner is 100 long).
  - Volume 105951.531.
  - Undo: "rows []", 95889.726, the notice gone. Redo: back, 105951.531.
  - Save, quit and reopen (`r3/parts/bracket-60-saved-window.solid`): the same rows and words.
- **The hole deleted** (h4, built in the corpus loop): "Fillet 1: Extrude 1 edge (Line 1 / end) no longer ends at the side of Extrude 2 (removed) along a curve no longer in its sketch where it was picked; it is rounded from end to end, 100 mm". The length is true; the words are H3's.
- **Picked again:** see H2.

### 2. Is every sentence true of its case?

Built in tests (`ag3_*`, `r3/run2-probes.log`, `r3/run3-more-corpus.log`):

- **An end face made again under another name (the line redrawn):** H1, false. In my own block (a whole edge, its left line redrawn, then both lines), nothing was said: R1 and R3, 79914.159.
- **Shorter:** G1's edge is shorter than the piece picked (45 → 44 mm). The words give 44 mm. True.
- **Both ends gone** (middle piece between two holes, both Cuts deleted "only"):
  - "Fillet 1: Box 1 edge (front / top) no longer ends at the wall of Cylinder 1 (removed) and the wall of Cylinder 2 (removed) where it was picked; it is rounded from end to end, 100 mm";
  - 79914.159 = 80000 - (4 - π)·100. True.
  - With one Cut deleted it is refused, "has changed its ends".
- **A rim that became whole** (a boss r10 split by a slot, Fillet r1 on the left arc, slot moved off):
  - "Fillet 1: Cylinder 1 edge (top / wall) no longer ends at the left of Box 2 where it was picked; it is rounded from end to end, 62.832 mm";
  - 2π·10 = 62.832, volume 83128.410. True.
- **A Chamfer** (G1's edit): "it is bevelled from end to end, 44 mm". True ("bevelled", not "chamfered").
- **Two edges, one unheld** (the front piece and the whole back edge, the hole moved inside):
  - only the front edge is named, 100 mm;
  - 78257.522 = 80000 - 1570.796 - 2·(4 - π)·100. True.
- **A deleted feature's face:** "(removed)" is added to the name, "the wall of Cylinder 1 (removed)". True. With a profile curve's whole sketch deleted it says "a curve no longer in its sketch" (H3).

### 3. Cases that must say nothing

- A piece still between two cuts that both stay (B0): nothing.
- An edge picked whole (R0): nothing.
- A healthy Fillet after an edit elsewhere (the bracket at 50, the link as saved): nothing.
- **The corpus** (`ag3_corpus_false_alarms`, every `git ls-files` `.solid` under `docs/notes/` and `demos/`): "CORPUS 851 listed, 851 built, 6 with a notice, 0 do not open". All six are edited parts that truly end elsewhere:
  - `by-hand-12/parts/o-bracket.solid` and `o-bracket-60-gone.solid`, both at Length 1 = 60;
  - `review-ag-parts/h4-hole-deleted.solid`;
  - the three G parts.
- No part nobody edited says it. H1 is a false alarm the corpus does not contain.

### 4. The sketch

- **G2's Sketch 4:** row "(ends elsewhere)", "the edge is 100 mm now". Nothing says the point or the hole moved 16 mm; the changelog lists this.
- **Its panel** adds "Press Use Pick, then click the new flat face" (H3).
- **With nothing built on it** (link curve 5 redrawn, then Cut 1 and Extrude 4 deleted "only"): nothing is said. That matches the listing, "A sketch that no feature uses says nothing".
- **A sketch read by two features:** not built.

### 5. What is listed as not said

- **A Hole placed by two edge distances** (8 and 12 from the front piece and the left edge), with the splitting hole moved inside so that the front piece is the whole edge:
  - the hole's rim stays at (-40, 20, 12);
  - `hole_edge_distances` stays [8, 12];
  - no word. Harmless: it is measured from the line.
- **A Linear Pattern on that edge** (3 copies, spacing 10):
  - the copies stay at x -42, -32 and -22, with no flip of direction or change of count;
  - no word. Harmless in this case.
- **Not tried:** the pattern with the block's left end moved past the hole (G1's edit), where the whole edge is a different piece and might run the other way.
- **Saved files:** `r3/parts/hole-0.solid`, `hole-1.solid`, `pattern-0.solid` and `pattern-1.solid`.

### 6. The status

- **After the edit** (Length 1 50 → 60, Finish): "Fillet 1: Fillet 1: Extrude 1 edge ..." (the name doubled, H3). It gives Fillet 1's notice, not Sketch 4's.
- **After the next edit** (Sketch 4 Diameter 9 → 8): the same line again.
- **Selecting Chamfer 1:** "Selected Chamfer 1". Selecting Fillet 1: its words.
- **After Undo:** "Undo Change Diameter. Selected Part 1. Hole 1: 4 of 4 holes cut", with no notice although the rows still say it.
- **After reopen:** "Opened part.solid" only, with the rows suffixed.
- No notice went to the wrong row.

### 7. A row with both a count and this notice

- Not built. By the code (`row_notes`), the words come only for a Fillet, a Chamfer or a sketch, and a count only for a Hole or pattern row. I found no row that can carry both.

### 8. The table and the rule out

- **The eight changed lines of `cells.txt`** are four cells, each old and new. In each, only " | says: ..." is added; the rows and volumes are unchanged.
  - Sketch 1 dimension 4 to 26: "Sketch 4: ... the side of Extrude 1 along Line 2 and ... Line 3 ...; the edge is 75.398 mm now". True: the rim became whole, 2π·12.
  - Notch in line 5: "... along a curve no longer in its sketch ...; the edge is 39.242 mm now". The line was split, and the rim's end moved with the notch.
  - Notch in line 5, taken out: the same words, 39.931 mm. **This is H1**: a same-shape cell, at 58163.4913.
  - Sketch 3 dimension 2 to 22: "... Line 2 and Line 3 ...; 69.115 mm". True: 2π·11.
- **The notice put out by me** (`unheld` returns nothing; `r3/run7-notice-out.log`):
  - refgone: 3 failed, 17 passed: `an_edge_picked_again_says_nothing`, `an_edge_found_past_where_it_was_picked_says_so_on_its_row`, and the table (4 cells differ, the four above).
  - engine: `an_end_no_longer_at_the_edge_found_is_named_and_only_it` failed (6 passed).
  - Counts unchanged, 804 / 6 / 21 / 76. This matches the engineer's account, except the app's test, which I did not run.
- **Test names.** None lost by name against c551a069:
  - refgone: 18 → 20.
  - silent_ends: 4 → 4.
  - edge_match: 6 → 7.
  - app patterns tests: 56 → 57.
- **The engineer's re-pick test sets the name through the model** (`set_pick_names` with a fresh `edge_name`), not through the Edges panel's click, so it does not reach H2.

### 9. The cost

- **Method.** enc.solid (`by-hand-11/parts`, 25 rows, the largest tracked part), dimension 7 of Sketch 1, 140 ↔ 142. Four whole-history builds per process, timed by `/usr/bin/time -p`, three processes each.
- **Head bd24d89e:** user 38.59 / 38.75 / 38.87 s.
- **7092b947:** user 38.51 / 37.86 / 38.07 s.
- **Result.** The mean is +0.6 s over 4 builds (about +1.5%, ~0.15 s per edit), within the spread on a shared machine. Volumes are identical (78241.3574 / 77379.3574).
- **Not timed.** The app's own second lookup (`unheld_end` asks the rule again for each finishing edge of each body the window holds).

### 10. The changelog section on the head

- **"The words name the end that is not there and the length now":** true for every case of item 2 except H1, where the end is there.
- **"A piece still between the ends it was picked at, and an edge picked whole, say nothing":** true of the cases built (B0, R0), false for H1.
- **"until the edge is picked again":** true only by the two-Return route (H2).
- **The listing** (a sketch no feature uses says nothing; a Hole by two edge distances and a pattern's edge say nothing): confirmed. In the cases built, neither moved.
- **The four table cells:** as listed. The "taken out" cell is H1, explained as "that line is a new curve".
- **G3 of my last read:** "Not on a piece that was not picked" is out, and G1 is described with its figure. The known list now says that a hole drawn from the end moves with it.

## Runs

- **Private copy at head, unmodified engine** (`r3/run4-head-tests.log`):
  - refgone 20 passed / 0 failed (500.85 s), the counts 804 / 6 / 21 / 76;
  - delete_table 1/0 (766.63 s);
  - opens_as_main 3/0;
  - engine edge_match unit tests 7/0.
- **Worktree** (`r3/run8-worktree-file.log`): sketch_file_roundtrip 7/0 and opens_as_main 3/0. `git status --short` is empty.
- **The notice out:** above.
- **Probes:**
  - `ag3_*`: 4 passed in `run2`, and 2 in `run3`, the corpus included.
  - Window runs: `look-g.log`, `status.log`, the `w-repick*` folders, and the link copies.
- **Relied on, not run by me:** the engineer's whole model crate (849), the engine, the app, the volumes and the 34 demos. I made no whole run of the app's crate.

## Not run

- **The app's test** with the notice out (it needs the app's test build).
- **Replace Reference** on a sketch whose line ends elsewhere: how a sketch is "picked again".
- **A sketch read by two features.**
- **A row with both a count and the notice** (not reachable by the code, item 7).
- **The pattern along an edge with G1's edit** (the block's end moved past the hole).
- **H1 by the window's own Delete and Line tools:** it was made by refgone's `Edit::Redraw(5)` and opened on the window.
- **The cost of the app's second lookup** per finishing edge.
- **The volumes script and the demos.**
