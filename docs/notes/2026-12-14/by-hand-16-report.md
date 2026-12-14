# By-hand session 16 (Opus 5.5 as the designer), 2026-12-14 12:47 to 13:25, on the frozen build of `main` at `97d76b93` before the tag `v0.34.5`

Saved by the architect from the tester's hand-back message, unchanged. Its notes are
`by-hand-16-notes.md`, its parts `by-hand-16-parts/` (named `.solid.unchecked`). A
follow-up on whether five of the findings are the last tag's too is `by-hand-16-followup.md`.

---

Yes, a SolidWorks user can build a part on this build without a guide. The first thing that trips them is the Dimension tool: it places the current value with no Modify box, and a number typed straight after it is refused with "Click the first point before entering a size".

**Times (from `date`):** started 12:47:07 and ended 13:25:31 on 2026-12-14. I did steps 1 to 11; the gaps are listed under "Not done".

**Should anything stop the tag? No, with one caveat.** No work was lost, nothing crashed or hung, and about 40 volumes each equalled my hand figure to every digit shown. Nothing the fifteenth visit found to hold has gone back. The caveat is finding 1 below. I did not check whether v0.34.4 does the same; if this build introduced it, it is a wrong part given silently.

**Step 1**
- **A, plate (`parts/a-done.solid`): finished.** Hand and shown agree: 120000, 108000, 114000, 112429.204, 109287.611, 109180.310. Sketch on Face took one press then a click. The converted edge carries "100 mm (reference)". A Save with the Fillet open and with a typed Depth and Spacing behaved as the entry says. Every row-making status was said once and whole.
- **B, disc (`parts/b-done.solid`): finished.** 75398.224, 74644.241, 70874.330 (Circular Pattern of 6) and 70380.053 (Chamfer 2) all equal hand.

**Steps 2 to 9**
- 2 Release Reference: **holds** on `marked` (stays 100 mm, 3600 mm³, area 3072) and on my plate (115 mm, 126280.310). Replace Reference holds too, and so do Undo, Redo, Save and reopen. I could not release early enough to see the 45 mm / 1620 mm³ line of "Still open".
- 3 Status bar: **holds** for a long path at all three widths, long renames, and Edges with the pointer off the part. Findings 2 and 3 below.
- 4 Save with a tool in hand: **holds** for the Fillet (new and Edges), Linear Pattern ("Count must be a whole number… Kept 3"), Hole, Line chain and Path, each checked with `cmp`.
- 5 Sketch on Face: **holds** for a flat face, a plane, Escape and a face picked first. Fillet r4 then 5.5 failed with the same words and 109180.31 when typed and when reopened.
- 6 Which edge a failure names: **holds** for Fillet and Chamfer in both pick orders, through Undo/Redo, reopen and Rebuild.
- 7 Chamfer at a curved wall: **holds.** Block 100×20×40 cut by a loft from Ø16 to Ø30: 64570 shown, 64570.433 by integration. The chamfer body is exact ("64400", no "about") and the bevel follows the wall in `pics/l7.png`.
- 8 Changed edge: **holds** on `driven-0`: 11700 → 18000 with the entry's words, and the door works. On my own part, a hole moved onto the edge gave "edge split… 30.417 mm now" and 1368.784 = 45×(35−√21). Properties said "updating..." then the area.
- 9 Small sentences: **holds** (rename receipt by Return and Tab, "2 copies"/"5 copies", typed circle receipt).

**Findings (b) and (c), worst first**
1. **(c) A typed rectangle size is halved, and nothing says so. Possibly a wrong part given silently.** Sketch Top, Rectangle from the origin to (40,20), Edit Sketch, Pick the bottom line, type Width 60, Return. The bar says "Updated outline", but the width is 50 and the centre 25. Height 40 gives 30. It happened three times. Files: `parts/w.solid`, `parts/a2-width115.solid`.
2. **(c) The constraint readout is missing on some Finish Sketch.** It happened twice: the first Finish of a new sketch that has closed outlines plus an open path, ended by Escape on the part. Sketch 3 (24 DOF) at 760 and Sketch 6 (7 DOF) at 1320 got no readout, though there was room. The same sketch shows it when finished again.
3. **(b, says something false)** At 760, the bar reads "Count 6. There is more: select a marked row in the tree to read it" while that pattern row is already selected. "Copy N lands off the part… check the pattern's spacing" is repeated once per copy.
4. **(b)** A loft between the same two circles is only approximate ("the exact loft needs aligned sections with one outline") when the second plane is made from the back face. It is exact from Front at offset −40, and nothing explains why.
5. **(b)** A Fillet typed too large on its first Return creates no row, closes the tool and drops the pick.
6. **(b, says something false)** Clicking a round face, or a face while the part is still being rebuilt, gives "To sketch on a face, pick a flat face of a part of its own". The "part of its own" part is not the reason.
7. **(b, low confidence)** A click soon after a tool press or view change is sometimes ignored without a word; doing it again works.
8. **(b)** At 760 wide, the view buttons, Union, Cut, Intersect and Plane are off the window, with no overflow.

**The fifteenth visit's findings**
1. Partly repaired: the panel now says "runs on… 7 edges in all", but only after the Fillet is made (listed as next version's).
2. "Changed its ends" for a piece: not repaired, and the entry's stage-3 listing is true. Its failure said twice: repaired.
3. Sketch on Face needing two presses: repaired.
4. Not retested (my typed chain went wrong).
5. Pieces with the same names: listed and still true. The Mirror wording: not retested.

**Reached for and did not find:** a Modify box on Dimension; a way to type a rectangle's width so that it holds; a toolbar overflow; a pick kept after a refused Fillet.

**Marks**
- **It does what it says: 23/25.** Every piece held except the readout.
- **It tells the truth: 21/25.** Every volume was right, but the halved width, "There is more" and "of a part of its own" are wrong or misleading.
- **A SolidWorks user without a guide: 16/20.** Dimension entry, typed sizes and loft orientation each cost me steps.

**Not done:**
- The early-release lines of Edit Sketch (I could not get inside the check window).
- Save while dragging, and work still being made at Save (builds were too fast to see).
- Save As and the first Save of a new document (forbidden).
- A full-circle revolve.
- The narrow-window drag line of "Still open".
- Visit finding 4.

My mistake: I named a helper `cc`, which is this shell's alias for `cargo clean`. It ran once with bad arguments and was refused ("unrecognized subcommand"), so nothing was cleaned. No app of mine is running (pgrep). Notes are in `/private/tmp/claude-501/s/283008210176/scratchpad/tester16/notes.md`.
