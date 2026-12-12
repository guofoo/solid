# Review AO, third read of `points1` (trial merge 75d73f7c = main 9a1367ed + points1 49ecc15d)

Started 09:44:40 PST 2026-12-12 (date). Worktree clean at 75d73f7c. Build `-p solid -p solid-remote-client` exit 0 (09:44:48, 8.44 s: already built).
New since the second read: 4afae7ab (receipts, A), 625cbdac (trials, B), 49ecc15d (changelog), 20af2d9f (merge of main).

## Working notes

### 1. Findings A and B replayed on the hidden window (scripts/p5_ab.py, 09:57:42 to 09:57:56; logs/p5-*.out)
Driver note: two remote clicks at one spot within the double-click time read as a double click (v0.34.2 does the same: "Kept as an open path" after the cue "A click here closes the outline"); the scripts space such clicks by 1.5 s (scripts/p6_close.py shows both).
- A, by Return and by click (identical): Line click (-30,-20), `36.0555 33.69` -> "Joined at (0, 0). Segment 36.056 mm at 33.69 degrees"; `30 180` Return; click (-30,-20) -> "Outline added: 1 horizontal, 1 vertical, 2 length dimension, 1 coincident with the origin. The angle follows from the join and was not added", area 300. Saved: H, V, Fix (origin datum), Coincident, Length 30, Length 36.05551275463989; no angle, no guide. Length 1 = 35: "Sketch 1 is fully constrained", area 151.554; points (-35,-8.660254), (0,0), (-35,0). Extrude exact 1515.544 mm3 = hand 35 x sqrt(1300-35^2) / 2 x 10 = 1515.544.
  v0.34.2 on the same keys (p6 old): "Outline added: 1 horizontal, 1 vertical, 1 length dimension, 1 angle dimension. The length of Line 2, 30 mm, follows from the close and was not added".
- B, by Return and by click (identical): legs `30 0`, `20 90`, Escape; Line (-60,-40) `18.027756377319946 33.69006752597977` Return; `18.02775 33.69`: cue "Segment 18.028 mm at 33.69 degrees, 2 corners. The typed end joins Point 3, at (-30, -20) and ends the line"; act -> "Joined at (-30, -20). Segment 18.028 mm at 33.69 degrees. Closed outline. The length and angle could not be held with the join and were not added", area 300. Saved: H, V, Length 30, Length 20, Length 18.027756 (the first half, stored rounded), guide Fix x2, Angle 213.690068 (first half); rows "Length 1 = 30 mm", "Length 2 = 20 mm", "Length 3 = 18.028 mm", "Angle 1 = 213.69°". Length 1 = 35 then Length 2 = 25 accepted; points (-62.5,-40), (-27.5,-40), (-27.5,-15), middle (-47.5,-30) held by the first half's sizes, so the outline is a quadrilateral: shoelace by hand 425 mm2, window "area 425 mm2", Extrude exact 4250.0 mm3 = 425 x 10. (My script's own figure 4375 assumed a triangle; wrong figure of mine, not of the build.)

### 2. Repairs taken out
- A (4afae7ab without its tests, `git apply -R`, 09:58:24 to 09:59:09, then rerun full): "124 receipt cells, 40 failed"; all 40 at join_tests.rs:119 (`receipt.contains(words)`), on content, e.g. "Outline added: 1 horizontal, 1 vertical, 2 length dimension, 1 coincident with the origin". Failing acts: ClickClose 4+5, ReturnClose, Coincident, Hole, Rib, Sweep 3 each at each target. Restored by `git checkout -- app/`.
- B (625cbdac without its tests, 09:59:42 to 10:00:14): all six fail on content: split_return/split_click "Refused: the constraints cannot all hold. ... Length 3 = 18.028 mm, Length 4 = 18.028 mm."; refused_join_return/click cue "The typed end joins Point 3 ..." (a promise); worker_join no "Will try to join"; join_limit "0.0005 Kept as an open path" (no join). Restored.

### 3. The table of exits, and the acts it leaves out (probe_ao4_tests.rs `ao8_other_exits`, logs/probes8.log)
The engineer's list was checked by `joined_receipts_by_exit` passing (124 cells) and its rule-out. For the acts it leaves out, I tested the case it hardest to get right: an origin join with S fixed (a note owed), chain still in work, then:
- Chain kept in work, not committed, nothing owed: Undo (undid the earlier edit, "Undo edit to Sketch 1"), Extrude, Revolve, Loft ("Sketch 1 has an unfinished outline. Close it before making the feature."), Save ("Choose where to save the document"; test document has no path), a part Pattern and Finish Fillet ("Finish the sketch first"), Arc (the chain goes on as an arc).
- Chain discarded, not committed, nothing said: Dimension tool, Dimension command, Horizontal, Fix, Pick tool, Point tool, sketch Fillet, Copy Mirror, Copy Row. This is the same as main for any chain in work (first read: other relation tools discard the chain as before the branch). It is a loss of what was drawn, but it is not a step back and not this branch's.
- Not tested: New or Open (blocked in a sketch by `blocks_in_sketch`), Exit Sketch by a tree click.

### 4. The pending note (logs/probes8.log, probes9.log; window: logs/p7-Rib.out, p7-Hole.out, p7u-Rib.out)
- FINDING C: a note is said again, late, on a refusal about another chain, including after the chain was undone. Window, hidden: Sketch Front, Line, click (-60,-40), `30 0`, `20 90`, Escape, Line, click (-60,-40), `36.0555 33.69` Return -> "... Closed outline. The length and angle follow from the join and were not added". Then, with Line still on, click (20,20) (one corner) and press Rib -> "Dropped the line because it had no complete segment. The length and angle follow from the join and were not added"; the line is still in work (in_progress true, hover shows "1 corner"). Hole does the same after a Point is placed. Sweep does the same (unit). With Undo between the join and the click, the undone chain's note is said ("Undo edit to Sketch 1" then Rib -> the same words).
  Cause: `Drawing::join_note` is set at a commit and not cleared when it is said (relations.rs:1058/1085). `finish_sketch_for_hole` and `prepare_feature_sketch` (sketch_inputs.rs:18, 51) take it whether or not `finish_chain` committed anything. A one-corner Line is dropped without a commit (path.rs: "Dropped the line ...", main's words). The note is cleared only by `Drawing::choose` (choosing Line again resets the drawing), which is why my first variant with Line chosen again said nothing.
  "Dropped the line because it had no complete segment" while the line stays in work is main's own false sentence (path.rs:46 on main as here); not this branch's.
- Coincident after an origin join: "Click a point or a curve for the Coincident relation. The length and angle follow from the join and were not added" (the chain is committed by that act: true). With Line still on after a committed join and a new chain of 2 corners, Coincident commits the new chain and says nothing old (the commit overwrites the note).
- Another sketch or document: the Drawing is made new by `enter_editor` (features.rs:222), and `State::join_note` is taken by the next `App::status`. All three takers are followed by a status in the same command. By reading, I found no path that carries a note to another sketch or document. Worker answers: the receipt carries the drawing's note itself (large-sketch rows below), not `State::join_note`.

### 5. B, one step to the side (probe_ao5_tests.rs, logs/probes10.log, probes10b.log)
S fixed; first half `18.027756377319946 33.69006752597977` free; second half `18.02775 33.69` onto the target (Return and click alike):
- target a free point on a fixed vertical line: Length 2 kept, "The angle could not be held with the join and was not added", freedom 0. A refused size with the other kept: said.
- on a fixed horizontal line: Length 2 kept, "The angle follows from the join and was not added".
- origin: at the join "Joined at (0, 0). Segment 18.028 mm at 33.69 degrees", at Escape "... The length and angle could not be held with the join and were not added". Part corner: the same, plus "Snapped to the part". A fixed sketch point: said at once.
- A join refused by itself (next_outline_id at the top, the engineer's way): cue "Segment 36.056 mm at 33.69 degrees, 1 corner" (no promise), Return leaves the chain in work, click too. The end is saved at (-29.99998704151749, -20.000042431522974), which is where typed (the same digits as the first read's unjoined end). Nothing is said of the refused join on a small sketch; the ruling asks only that the cue not promise it.
- Large sketch (64-segment path added), Return:
  - Cue "Will try to join Point 3, at (-30, -20)". Input is held ("Solving sketch"), and the revision does not change while held.
  - A click made during the hold is replayed after the answer.
  - When the join holds: "Joined at (-30, -20). ... Closed outline. The length and angle follow from the join and were not added", outline 1.
  - When it does not hold: "The end could not join and was placed where typed", chain in work. Escape gives "Kept as an open path"; the saved end is (-29.99998704151749, -20.000042431522974), typed Length 36.056 and Angle stored.
  - Origin with S fixed: "Joined at (0, 0) ...", then at Escape "... The length and angle follow from the join and were not added".

### 6. The order (close's automatic directions first)
Said in each case I ran: window A (Return and click) "The angle follows from the join and was not added"; unit AO6 rows (origin and part, S free and fixed): "The angle follows ..." and "The closing side is already held, and was given no direction. The length and angle follow ..." (logs/probes11.log). The engineer's two square cells pass.

### 7. Earlier reads' records (logs/probes11.log, 22 passed, compared line by line with the second read's probes3-7)
Every line equal except A's and B's rows (and the two edit lines B's stored first half adds): the four click-close receipts now carry the note; the collinear chain joins, closes and says "could not be held"; Escape no longer repeats a refusal. The 40 cells pass in the narrow run. The round-2 table of holds: equal.

### 8. The changelog piece, sentence by sentence
1. "... when the gap is at most 0.0005 mm and the sketch accepts the join." True (join_limit; ao_threshold unchanged: 0.0005 joins, 0.0005001 does not).
2. "If the join itself cannot hold, the end stays where typed." True (small and large rows above).
3. "Hold Alt to place it freely." True (ao_chain_and_alt unchanged).
4. "The receipt gives the joined side's length and angle." True.
5. "With the join made, Line tries length first, then direction. It keeps a size only if it can hold and removes a freedom." True in every row run.
6. "The receipt that ends the chain says which sizes were left out, including any the sketch could not hold with the join." True of every act that ends a chain that I ran. The sentence does not say the note is never said again, so Finding C does not make it false; C is a false statement in the window, not in the changelog.
7. Clicked example, 3000 mm3: true (window replay byte-identical to the first read's file).
8. Typed legs, "the joined side follows both leg lengths", 40.311 mm: true (window: 40.311289; Length 2 = 25 gives 43.011626; Extrude 4375 = hand).
9. "For a larger gap the end stays where typed. Choosing Coincident keeps the line, ...": true (unchanged probes).
10. Still open: Coincident `36.0655` (not re-run; code untouched); self-close (ao2_self_close unchanged; ao7 click closes); "Angle 1 = 213.69°" (shown again in B's rows for the first half). True.

### 9. The status tables
The coordinator's reading is right, and for a wider reason. `State::join_note` is set only by the three takers: Hole, or a feature with a Line in work, or Coincident after a Line of 2 or more corners. It holds text only after a typed join committed in that sketch visit. health_table, notices, orders, meanings and meanings/controls never draw a Line, type a Line size or press Hole/Rib/Sweep/Coincident from an editor (grep). Meanings chooses the Dimension tool in an editor, which takes nothing. So `App::status` sees an empty note there and passes the text unchanged (`if note.is_empty() { text }`). I did not run the tables.

### Runs on 75d73f7c (CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4)
- `cargo test --release --offline -p solid -- sketch_tools:: sketch_ui:: tests::seam`: 199 passed, 0 failed (10:04:28 to 10:06:43; 2:14.64 total). This includes the 40 cells, joined_receipts_by_exit, split_*, refused_join_*, worker_join, join_limit and four tests::seam tests.
- Model file tests: 3 + 7 passed (10:06:43 to 10:07:02).
- Probes: probe_ao/ao2/ao3 22 passed; probe_ao4 3 + 1; probe_ao5 3 (+1 rerun). All were copied in and removed after.
- Rule-outs: A, 40 of 124 failed; B, 6 of 6 failed. Each ran on its own; the tree was restored by `git checkout -- app/`.
- Window: p5 (A and B, by Return and by click), p6 (click close, new and v0.34.2), p7/p7u (C), p1 (designer), p4 (legs). All hidden with private folders, each app quit through the remote ("app exit 0").

### Not run
The app's whole crate and the three status-table modules; the model's and engine's whole suites; demos; the volume gate; Coincident `36.0655`; close2/arc1 resolutions; New/Open/tree-click exits. B's large-sketch rows were run at unit level only, not on the window.

## Verdict: Not clean
No loss of work, no wrong part or number, and no step back from main in what I ran. Finding C is a false statement in the window (a note said again, about a chain the act did not commit, including one undone), which N-219 named as the fault to find.
