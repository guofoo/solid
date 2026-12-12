# By-hand session 14 (Opus 5.5), 2026-12-12, on today's `main` before the tag (frozen build of `2f9648c6`): nothing should stop the tag; marks 23, 22, 15

The tester's hand-back, word for word, as it reached the architect at about 12:12. It ran
from 11:42:45 to 12:12:03 on `by-hand-14-brief.md`. Its notes as it went:
`by-hand-14-notes.md`; its 30 parts: `by-hand-14-parts/*.solid.unchecked`; its pictures:
`by-hand-14-pics/`. What followed: decision N-231.

---

Yes, a SolidWorks user can build a part on this build without a guide. The first thing that trips them: after typing every side of an outline, a click on the first corner does nothing unless the mouse is moved away and back first. The status bar says "move the pointer farther from the corner" while the open corner is 10 mm away. Return closes the outline. This is the known N-150 rule, but its words mislead.

**Times (from `date`):** started 11:42:45, ended 12:12:03, 2026-12-12. I did all seven steps.

**Is there anything that should stop the tag today? No.** No work was lost. No wrong part or number appeared silently: about 40 volumes, each equal to my hand figure to every digit shown. No crash and no hang. Nothing the thirteenth visit found to hold has gone back.

**Step 1**
- **Part D, trapezoid plate (`parts/d-plate.solid`): finished.** Its last side was typed `60.827625 9.462322` onto the corner at (60, 40), and the receipt said "Joined at (60, 40)…". Then a Hole, a Linear Pattern of 3, Fillet r3 and Chamfer 2. Hand figure 40684.640, shown 40684.64. Nothing stopped me.
- **Part E, inverted T (`parts/e-tee.solid`): finished.** Seven sides typed and closed by a click on the first corner. Then a concave Fillet, a Chamfer, and Sketch on Face with an Extrude Cut Through All. Hand figure 69265.443, shown 69265.443.
- Each command that makes a row said what it made, once.

**Step 2**
- **Bracket, Length 1 from 50 to 60: holds, and true.** Both rows now read "(ends elsewhere)" with "…the edge is 100 mm now / rounded from end to end, 100 mm". Nothing fails, and the picture matches. The volume, 106177.726, equals my hand figure (96115.921 + 10000 + 61.805).
- The Fillet's way back (Edges, Return) and the sketch's (Replace Reference) both work, with one Undo each. Re-opening and saving gives an identical file (`cmp`).
- **Own parts: holds.** Making the filleted edge longer (46665.319) or shorter (37096.232) gives the hand figure each time and says nothing. A cut that splits the edge makes the Fillet fail with "has split" (this is listed). Deleting that cut gives "(end face gone)" with the true words "34 mm now", at the hand figure.
- **Delete: holds.** The question named exactly the row that then failed (Chamfer 2 on the cut's rim) and named none that did not.

**Step 3: every case holds, corner by corner in the saved files.** That is the rectangle by Return and by click, the L (8160 after the edit), the stepped shaft and its first edit, a side a degree out, and the side a hair out (20.001). Piece 3's AK-3 example is true word for word, by click and by Return. A chain started on a corner of an existing outline moved no corner. I met no wait in ordinary use.

**Step 4: holds.** The example matches word for word: 3000 mm3, and the diagonal 40.311289. An end that misses the point stays where typed, Alt places it freely, and Still open lines 1, 2 and 3 are true as written. Line 4 was not tried.

**Step 5:** every sentence of piece 2 I tried is true. Not tried: "Corners use the length format".

**Findings of kinds (b) and (c), worst first**
1. **(b) Clicking one piece of a split edge rounds both pieces.**
   - Steps: on `parts/d-edit.solid`, roll back before Hole 1 and add a notch cut across the Fillet's edge, so the Fillet fails. Open Edges and click the lower piece.
   - What happened: the panel at once reads "2 edges, 29 mm in all", because the lost pick has turned into the upper piece. Take Away Lost changes nothing. Return gives "2 edges", 36105.889.
   - What should happen: only the lower piece is rounded (36132.843 for the part), unless the user adds the upper one.
   - The earlier sentence "stays as saved until Take Away Lost takes it out" stops being true. File: `parts/d-edit-twopieces.solid`.
2. **(b) A cut cannot go between a hole and its pattern.**
   - Steps: Roll Back on Linear Pattern 1, then Sketch on Face, then Extrude Cut.
   - What happened: it is refused with "Linear Pattern 1 repeats this feature. Insert before its seed…". Rolling back further does not help, because the sketch sits on Hole 1's body. The tree shows Sketch 2 at the top level. The fix was to delete the sketch and redo it, about 3 minutes. Picture: `pics/d8-refused.png`.
3. **(c) Misleading words in piece 3's second example.** "It now keeps its 30 mm" is true. But after Length 2 goes to 50, Line 4 still leans 7.4° and the start corner moves 3.9 mm. The sketch is under-defined, and the status bar says so. File: `parts/s3-ak-409.solid`.
4. **(b) A projected edge is called a centreline.** Clicking it says "Selected centreline. Press Delete to remove it".
5. **(b) Small.**
   - The status rounds the depth: it says "Depth 20 mm" for 19.9996, though the field shows it right.
   - A fully defined join says "The angle could not be held with the join".
   - A typed end that joins the origin does not end the line.

**The thirteenth visit's findings**
1. Not tried. The list says the arc is three-point; that is true.
2. Repaired for a typed end. Coincident now joins two points at one place but leaves the outline open, which Still open says truly.
3. Not tried. Listed, true.
4. Repaired.
5. Not repaired. The status bar and the panel still cut the notice; listed, true.
6. Not repaired: still "5 mm wide beside this edge". Listed, true.
7. Not repaired as far as tried: "repeated 2 times" beside a count of 3, and a circle's receipt without its diameter. Both listed.

**What I reached for and did not find**
1. A rollback insert between a hole and its pattern (SolidWorks allows it).
2. A click on the first corner closing a typed outline.
3. Replacing a lost edge by clicking one piece.

**Marks**
- **It does what it says: 23/25.** Every claim I tried held; the rollback refusal cost a rebuild.
- **It tells the truth: 22/25.** Every figure was right and the notices were true; the "stays as saved", piece 3 and "centreline" wording mislead.
- **A SolidWorks user without a guide: 15/20.** The dead click, the rollback limit and the edge pieces each needed a workaround.

**What I did not do:** the arc, crash recovery, exports, the (300, 406) variant, an angle typed as 91, Still open line 4, and Corners. No app of mine is running: pgrep found none at 12:12:03. Notes are in `/private/tmp/claude-501/s/283008210176/scratchpad/tester14/notes.md`.
