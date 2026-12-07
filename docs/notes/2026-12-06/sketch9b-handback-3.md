# `sketch9b`: hand-back of round 3 (in hand by 16:28; head `d491db9b`)

From the engineer of `sketch9b` (worktree `.worktrees/tester`, branch `sketch9`), round 3
under decision N-148 (`sketch9b-round3.md`).

**Can this be merged: Yes.** D1 is repaired, D3 and D2 are built as N-148 asks, and the
whole crate, the 25 demos and the two model tests pass.

**Commits:** `9acfa2c2` (round 3), `61704579` (pointer stays at a typed click), `d491db9b`
(changelog).

**How a double click is known:** by the event's own count: a second press within 0.5 s
and 5 px of the first (Makepad's tap count). So two slow clicks are two clicks, and so is
a quick pair 5 px apart. Its second click makes nothing and ends the chain
(`double_click_line()`).

**Tables (fails with the change out):**
- Line: 1104 cells (click, double click, Return). With the second click treated as a
  click, 336 fail.
- Shapes: 224 cells. A double click there is two clicks: the shape, then the next one
  begun, as on main.
- D2 status: 12 cells.
- D1 cell: fails with bcbab7e7's reach rule.
- D3 cells: 2 fail with Escape out. The refusal's words out: 3 fail.
- Pointer: 1 fails.

**What else measures from the last corner or the pointer:**
- A click on the last corner with a size typed makes the typed segment at 0°.
- After an arc, the arc's click reads no size; the next line measures from the arc's end.
- The double click's reach rule is removed. The close-by-click reach gets the D2
  sentence.
- After a typed click, the cue measured to the new corner. The pointer now stays where it
  was clicked.
- Backspace takes off a typed segment in one step. The text does not come back, and I
  think it should not.
- Undo during a chain undoes the last document edit, as on main.

**Window:** D1 makes (0,0)-(20,0) and (20,0)-(20,50), Vertical with length 50; the chain
ends ("Kept as an open path") and the field is empty. D3 says "...such as 20 45. Escape
empties the Size field"; Escape keeps the chain, and the next click makes (30,2). D2 says
"Segment 50 mm at 9.728 degrees, 1 corner. The typed size is used; empty the Size field
to place the point on Line 1, at (35, 6)".

**Changed expectations:**
- F1 and the rectangle's tie gain the D2 sentence.
- "abc" gains "Escape empties…".
- Three-corner refusal: "Choose another endpoint or press Escape to keep the path." became
  "Choose another length or angle".
- A double click 40 mm from the last corner is no longer a click.
- No demo changes.

**Runs:** app 985 passed, 0 failed; demos 25/25; model 3/3 and 6/6.

**Left:** a double click whose first click closes an outline begins a chain (as on main).

## The architect's reading (16:28)

- N-148 built whole; the double click is known by the event's own count and the reach
  rule that failed is gone. One more thing found by the engineer on the way (the cue
  measured to the new corner after a typed click) and repaired in a commit of its own.
- To reviewer AF for the delta (`bcbab7e7..d491db9b`): D1, D3 and D2's sentence on the window;
  the double click in every state (a size typed, none, unreadable; on the first corner;
  two slow clicks; in the shape tools); the changed refusal's words; the trial merge
  with `main` is clean.
