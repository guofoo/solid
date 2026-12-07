# Review AG, fourth read: `refgone` at `7f81a2c0` (N-171)

Reviewer AG, read-only, in .worktrees/audit detached at 7f81a2c0 (code 635406aa, changelog
7f81a2c0). Started 10:16 (load about 113). Private copy: r4/src = `git archive 7f81a2c0`, own
target. Everything below is from a command's own output; logs, scripts, parts and pictures are in
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAG/r4 (here "r4/").

## Verdict: Not clean

One false sentence, proved on the window (F1). One edge of the rule a designer would call a
surprise, now silent (F2). No loss of work, no wrong volume found: every true case still says
it, the door works with Undo, Redo and Escape, and an empty session makes no edit.

## Findings, worst first

**F1. False sentence: "A sketch's notice has no door ... and no Replace Reference; the notice
stands for as long as the edge ends elsewhere"** (changelog, the 7f81a2c0 lines). N-171 (3)
asked the changelog to say how the notice is cleared "if Replace Reference does it on the
window". It does. Steps on a copy of review-ag-2-parts/b1-bracket-circle-60.solid
(r4/replace.py, saved file r4/w-replace/part.solid):
select "Sketch 4 (ends elsewhere)", Edit Sketch, click the green projected line at (560,592)
("Selected centreline"), press Replace Reference in the sketch toolbar ("Pick the replacement
support edge."), click the same edge at (560,592): "Reference updated to Extrude 1 edge
(Line 4 / Line 5)". Finish Sketch: rows `Hole 1 (4 of 4 cut)`, `Fillet 1 (ends elsewhere)`;
Sketch 4 plain; volume 105951.531 (unchanged); Sketch 1 Under-constrained stays at 1 degree of
freedom; the saved Sketch 4 pick is `{"description": "Extrude 1 edge (Line 4 / Line 5)"}` with
no ends. The edge still ends elsewhere (Fillet 1 still says so), so "stands for as long as the
edge ends elsewhere" is false. Release Reference also clears it (r4/release.py, release2.py:
Sketch 4 plain, volume 105951.531, but 5 degrees of freedom, up from 1). What is true: the
row's Properties panel has only Use Pick (buttons: Section, Shaded Edges, Shaded, Wireframe,
Use Pick), and Use Pick asks "Click the new flat face". The door is Edit Sketch, Replace
Reference, which the toolbar shows.

**F2. The rule's edge, (ii): a rim arc between a web and a boss becomes the whole rim, silent.**
Probe `ag4_rim_of_a_boss_on_a_web` (r4/src, refgone.rs tail; parts r4/parts/w0-web-20.solid,
w1-web-40.solid). A web 100 x 20 x 10 (Extrude 1) and a boss r15, 20 high (Extrude 2),
Union 1; Fillet 1 r1 on the left arc of the boss's rim on the web's top (picked at -15,0,10;
ends stored on Extrude 1's sides, curves 1 and 3). The web made 40 wide: the rim is the whole
circle, 94.248 mm; the Fillet rounds all of it (volume 28622.008 to 47089.110; the fillet's
share 4.683 mm3 on 21.892 mm before, 20.527 mm3 on 94.248 mm after, both 0.214 to 0.218 per
mm against (1 - pi/4) = 0.2146 by hand). At the head: says []. With the filter by feature
out (bd24d89e's rule): "Fillet 1: edge at Extrude 1 end / Extrude 2 Circle 1 no longer ends
at the side of Extrude 1 along Line 1 and the side of Extrude 1 along Line 3 where it was
picked; it is rounded from end to end, 94.248 mm". The table has the same case: the link's
"Sketch 1 | dimension 4 to 26" (the web's end made larger than its boss) said "Sketch 4: ...
no longer ends at the side of Extrude 1" at bd24d89e and says nothing now. The end here is
not "the next side of its profile" (the changelog's gloss): it is a side of the *other* face's
feature, which divided the boss's rim as a slot does in the rim cell C1 that still says it
(62.832 mm). By the letter of rule (1) (an item of either of the edge's two faces) it is
silent by design; by the changelog's gloss and N-171's reading ("the neighbouring side of its
profile ... is where the edge's face stops") it is the second kind. The coordinator's call;
the changelog does not name it.

**F3 (not N-171's, a limit of the name): a pattern copy of the edge's own boss leaves no end
at all.** Probe `ag4_rim_cut_by_a_pattern_copy_of_its_own_boss` (r4/parts/pc0-copy-8-apart,
pc1-copy-12-apart): plate 100 x 40 x 5, boss r5 15 high, Linear Pattern X 8 apart (the copy
cuts the rim), Union; Fillet r0.5 picked at (-25,0,5): the name has faces [Extrude 1 top,
Extrude 2 side curve 1] and ends []. Spacing 12: the rim is whole (31.416 mm, pieces before
24.981 / 12.490 / 12.490), says [] with the filter in and out. The copy's faces carry the
source's item (the bracket's "Extrude 2, copy 2 of Mirror 1" is stored as item 5 = Extrude 2
with parents [5 outline 2, 7 instance 1]), so a Mirror's or a pattern's copy of the edge's
own feature is never "another feature" for `unheld`.

**F4 (small; the brief counts it): Return's keeping taken out fails nothing.** In r4/src,
app/src/edge_edit.rs:387 `edit.kept()` made `edit.set()` (r4/run5-app-ruleouts.log, rule-out
B): the app's edge_edit and patterns tests 88 passed, 0 failed, the door test included. Why:
finish.rs `kept_names(&pending.names, picks)` takes the exact build's answer's name first and
the sent name only where the answer has none, so the names `kept()` sends are replaced by the
answer's (the edge as found now) whenever the build names it. What holds the door is the renew
clause in `unchanged()` (edge_edit.rs:57): taken out (rule-out C, r4/run6.log), the door test
fails at app/src/edge_edit/tests.rs:985, 87/1. The window shows the door working; the
changelog's "Return stores each such edge by its own name as it is now" is true of the
result, but `kept()` is not what does it in any path tried, and no test would see it go.

## Items

1. **H1 and the true cases.** Window, copy of r3/parts/link-curve5-redrawn.solid: rows [] (no
   suffix), volume 58163, Edges "4 edges", the rim edge 39.931 mm. Notch cells: "notch in line
   5" and "taken out" record nothing (cells.txt), as claimed. True cases (run2, r4/parts):
   G1 44 mm 34662.23 (window too); K1 Chamfer "bevelled from end to end, 44 mm" (window 35178);
   bracket at 60 100 mm 105951.531 (window, both rows), at 50 none; hole deleted "no longer ends
   at Extrude 2 (removed)" 100 mm 79414.159 (window, h4); B2 both ends "Cylinder 1 (removed) and
   Cylinder 2 (removed)" 100 mm; D1 the Cut deleted; T1 the shorter edge "the wall of Cylinder
   1" 100 mm; rim C1 62.832 mm; T0 two edges, none. Corpus (r4/corpus.txt): "CORPUS 851 listed,
   851 built, 6 with a notice, 0 do not open", the same six as round 3 (o-bracket,
   o-bracket-60-gone, h4-hole-deleted, b1-bracket-circle-60, p1-1-block-left-end-past-hole,
   s1-h0-left-line-dragged-to-6). Hole by edge distances and pattern on edge do not move.
2. **The rule's edge.** (i) Mirror/pattern copy: F3. A Fillet/Chamfer face at an end, then
   deleted (`ag4_end_on_a_fillet_face_then_the_fillet_deleted`, r4/parts/ff0-*, ff1-*): block
   100 x 40 x 20, Fillet 1 (or Chamfer 1) 5 on the left front vertical edge, Fillet 2 r1 on the
   top front edge picked on that body: its name is "Extrude 1 edge (Line 1 / end)" with ends []
   (the round face is not stored as an end), so with Fillet 1 deleted the edge runs 100 mm
   (FF1 79978.540 = 80000 - 100 x (1 - pi/4), by hand) and nothing is said; FF0 79863.191
   (fillet), 79729.565 (chamfer). Silent by "an edge picked whole says nothing"; not a finding.
   (ii) F2. A profile edited so the piece becomes
   the whole edge (the link's notch taken out, own profile): silent, by design and recorded.
   Not run: a second body's face, a Cut drawn in the same sketch as the edge's feature, a cap.
3. **The door** (r4/door.py on a copy of b0-bracket-circle-50, Length 1 50 to 60 in the window;
   r4/two.py; r4/noop.py):
   - Edges on "Fillet 1 (ends elsewhere)": count "1 edge, 1 ending elsewhere"; status "Fillet 1:
     Extrude 1 edge (Line 4 / Line 5) no longer ends at ... 100 mm; Return keeps it as it is now.
     Fillet 1: 1 edge. ...". Escape: "Fillet 1 kept its edges. Edges cancelled", rows and panel
     as before; the next Undo undid the Length edit (95889.726), Redo brought it back
     (105951.531): Escape left no step.
   - Return: "Fillet 1 now has 1 edge"; row plain, Sketch 4 still "(ends elsewhere)"; volume
     105951.531 (same); panel "Selected Fillet 1"; saved pick {"description": "Extrude 1 edge
     (Line 4 / Line 5)"} with no ends. Undo: "Undo edit to Fillet 1", row back to "(ends
     elsewhere)", saved name with both ends again; Redo: plain, no ends. Volume 105951.531
     throughout.
   - Two edges on G1 (other edge added at 781,600): "2 edges, 1 ending elsewhere"; Return
     "Fillet 1 now has 2 edges", rows [], 34628.661; both saved without ends; Undo: back to one
     edge with its ends, "(ends elsewhere)", 34662.23.
   - Chamfer K1: Return "Chamfer 1 now has 1 edge", rows [], 35178 (same), saved without ends;
     Undo brings the notice and the ends back.
   - Nothing to keep (b0, no notice): Edges, Return: "Fillet 1 keeps its 1 edge: nothing
     changed"; Undo "Nothing to undo"; Redo "Nothing to redo"; saved bytes identical (True).
   - Taken away and clicked again in one session (r4/readd.py, G1): add the other edge ("2
     edges, 1 ending elsewhere"), take the lit one away ("1 edge"), click it again ("2 edges, 1
     ending elsewhere": the re-added edge is still counted as ending elsewhere in the session),
     take the other away, Return: "Fillet 1 now has 1 edge", rows [], 34662.23, saved
     {"description": "Extrude 1 edge (Line 1 / end)"} with no ends.
   - **The divider back** after keeping (Length 1 60 to 50 after Return): "Fillet 1 (failed)",
     "Fillet 1: Extrude 1 edge (Line 4 / Line 5) has split. The saved pick needs a replacement.
     Press Use Pick, then click the new edges"; volume 95758.39 (the part without the Fillet;
     before keeping, the same step gave 95889.726 with the middle piece rounded). True: the
     whole edge is now three pieces and the Fillet says so and rounds nothing. Undo of the
     Length edit restores it. Not a finding; a cost of the door the changelog does not say.
4. **H3.** The name once in every status seen (after the edit, Edges, Undo). Sketch 4's panel
   on the bracket: "Extrude 1 edge (Line 4 / Line 5) no longer ends at ...; the edge is 100 mm
   now" and no Use Pick advice line (the standing "Press Use Pick, then click the new flat
   face" shows when there is no notice, as on b0). h4: "no longer ends at Extrude 2 (removed)".
   "now" appears only in the notices of rule-(1) ends and the door's "as it is now".
5. **The sketch's notice**: F1.
6. **The table.** crates/model/tests/refgone/cells.txt at 7f81a2c0 is blob 78acbc08, the same
   blob as 7092b947's: "as before N-162" exactly. Against bd24d89e (de24ccb9) four lines lose
   their "says:": link Sketch 1 "dimension 4 to 26" (the web's end made larger than its boss),
   Sketch 3 "dimension 2 to 22" (the boss made smaller), and the two notch cells. The first two
   are F2's case (the rim became whole), now silent; the notch cells are H1's. With the filter
   out, my table (r4/table-filter-out.txt) puts back exactly those four. Holding the notice:
   refgone's an_edge_found_past_where_it_was_picked_says_so_on_its_row (ten cells, among them
   H1's saying none) and an_edge_picked_again_says_nothing; engine
   an_end_no_longer_at_the_edge_found_is_named_and_only_it; the app's door test
   one_edges_session_keeps_an_edge_that_ends_elsewhere_as_it_is_now and patterns' row test.
7. **Rule-outs** (r4/src): filter by feature out: refgone 18/2 (the H1 cell
   an_edge_found_past_where_it_was_picked_says_so_on_its_row at refgone.rs:1120, and the table
   at :426), engine edge_match 6/1 (an_end_no_longer_at_the_edge_found_is_named_and_only_it).
   The name said twice put back (finish_edges.rs `"{}: {} no longer ends ..."` with
   item.name): app edge_edit + patterns 86/2 (the door test at edge_edit/tests.rs:966 and
   patterns' a_row_whose_edge_ends_elsewhere_says_so_on_its_row_and_in_its_notice at
   patterns/tests.rs:1954, left "Fillet 1: Extrude 1 edge ..." against right "Extrude 1 edge
   ..."). Return's keeping out: 88/0, F4. The renew clause of unchanged() out: 87/1.
8. **The changelog** at the head, every sentence of the N-162/N-171 item: true but F1's three
   sentences; "A piece still between the ends it was picked at ... say nothing" true (B0, T0);
   the door as built (it does not say the divider brought back fails the Fillet).

## Runs (logs in r4/, each with its commit and times)

- run1: app built in the worktree at 7f81a2c0 (the window's binary).
- run2 (r4/src + AG probes): ag3_/ag4_ probes and an_edge_picked_again_says_nothing 7/0;
  corpus 851/851, 6 with a notice, 0 do not open.
- run3 (filter by feature out): refgone 18/2, engine edge_match 6/1.
- run4: ag4_ probes with the filter out and in (F2, F3).
- run5 (app, by name `edge_edit patterns`): name twice put back 86/2; keeping out 88/0;
  head 88/0.
- run6: unchanged()'s renew out 87/1; head: refgone 21/0 (AG probes skipped but
  ag4_end_*), ag4_end_* 1/0, delete_table 1/0 (635.72 s), opens_as_main 3/0, engine
  edge_match 7/0.
- run7 (worktree at 7f81a2c0): sketch_file_roundtrip 7/0 (every_tracked_part_round_trips ok); `git status --short` empty after.
- Window, hidden, private folders, each app ended by `quit` with status 0, none left
  (pgrep): door.py, look3.py on four parts, noop.py, sk4.py, release.py, replace.py,
  release2.py, sk4b0.py, two.py (two parts), readd.py.
- Relied on, not run by me: the engineer's whole crates, the volumes and the 34 demos; the
  app's whole crate (not run, by the brief).

## Not run

- A second body's face at an end; a Cut drawn in the same sketch as the edge's feature; a
  cap (item 2).
- Removal of kept() on the window (only through the app's tests).
- The cost figures (no change to the matcher's work besides the filter).
- Save and reopen after the door (the file read back is the saved JSON only).
