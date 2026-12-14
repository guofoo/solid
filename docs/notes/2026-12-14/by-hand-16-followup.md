# By-hand session 16, the follow-up: which findings are the last tag's too (Opus 5.5, the same tester), 2026-12-14 13:26 to 13:31

Saved by the architect from the tester's hand-back message, unchanged. The question put
to it is in the architect's message of 13:26: five findings repeated on the build of
`v0.34.4` (`.worktrees/keep/main-bin-v0.34.4`) and on today's (`main-bin-97d76b93`).

---

Follow-up result: of the five findings, only the "There is more" sentence is new on today's build; the other four are the same on the tag. The follow-up ran from 13:26:32 to 13:31:21 by `date`. No app of mine is running (pgrep).

1. **Typed Width: the same on the tag.** On both builds, typing Width 60 on the 40 × 20 rectangle from the origin gives width 50 and centre 25. The bar says "Updated outline" on both. Saved files are `parts/tag/w.solid` and `parts/now/w-after-60.solid`. What else I tried on today's build:
   - (a) The rectangle from (10,10) to (50,30) takes Width 60 exactly: the centre stays at 30 and each side moves 10 (`parts/now/w-a.solid`).
   - (b) Picking the top line halves the same way (57.5, type 40, get 48.75).
   - (c) A Dimension set to 60 holds (area 1200). It ended up on the top line, not the bottom one (`parts/now/w-dim60.solid`).
   - (d) Typing 60 again and again gives 50, then 55, then 57.5; it never reaches 60.
   - (e) The window shows only the "On" mark at the corner, plus "Coincident: Point 1, Origin" in the relation list when nothing is picked. With the line picked, the panel says "Line 1, 50 mm". Nothing says the typed size was not reached.
   - So the field changes the width about the centre, and the corner tied to the origin then takes back half of the change.
2. **Readout missing: the same on the tag.** Without a row's notice on the bar, both builds show the readout. With a pattern's off-part notice on the bar, neither does (the bar uses one line, with lines free).
3. **"There is more…": new on today's build.** At 760 wide the tag shows "Count 6. Linear Pattern 1: 2 of 6 holes cut. Copy 3 lands off…" on one line, cut at the window edge, with no "There is more". "Copy N lands off the part…" once per copy is the same on both.
4. **Fillet too large on the first Return: the same on the tag.** Both say "The face of Extrude 2 is 5 mm wide beside this edge. A 5.5 mm fillet needs 5.5 mm.", make no row and end on "Nothing selected".
5. **Round face: the same on the tag.** With the Fillet's round face selected and Sketch on Face pressed, the tag says "To sketch on a face, pick a flat face of a part of its own". A selected hole wall gets the same sentence.
