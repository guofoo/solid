# editwait1, round 2: the engineer's hand-back (Opus 5.5), 2026-12-14, head `1cad8f46`

Saved by the architect from the engineer's hand-back message, unchanged.

---

editwait1, round 2 (N-343). Branch `editwait1`, worktree /Users/edwardtan/git/solid-new/.worktrees/v016. All three findings are repaired and every run below passed. The engine was not asked for a rolled row.

**Commits:** cef44177 (the repairs and their cells), 99eb7557 and 3cf0fbb5 (test fixes), plus merges of `main`: 3ca0e15d and 1cad8f46. The second merge brought mainred1's two repairs. Final head: 1cad8f46.

**Rule 1, a refusal keeps the draft.**
- `sketch_key` now asks the gate (`Input::Key`, keys listed in `edit_gate::KEYS`) before the drawing gets the key.
- With a chain in hand, Escape, Return and the numpad's Enter are refused. Delete is always gated. Backspace and A are never refused.
- A refused key leaves the chain, the typed size, the picks and the tool as they were.

**Rule 2, a rolled-back sketch.**
- `support_unchecked` counts a sketch as closed when it is rolled back (in `rolled_rows`) and follows a part edge. It stays closed even if checked before the Roll Back, since the state cannot prove that answer is current.
- Its figures are masked.
- It says "Roll forward to change Sketch 3: its support edges are checked when it is built" when Edit Sketch opens and at each refused input.

**Rule 3:** a new row reaches `start_dimension_edit` on areawait1's large sketch, through `commit_fields`.

**The gate is now asked** at the eight doors from round 1, plus `sketch_key`.

**Tables:**
- Main table: 43 inputs × 6 states = 258 cells (new state: rolled back, never checked).
- Figures: 15 cells.
- Draft in hand: 28 cells. Line and Path drafts, before Undo and before Redo, by every input that can end, commit or drop the chain: the keys, the closing click, a typed size, Coincident. Each cell is checked twice: refused with the draft kept, then the same input after the check is compared with a control file and with hand figures (9 curves and 3675 or 4275 mm³ when closed, 8 curves when left open).

**Put-backs** (each alone, tree restored after each):

| Taken out | Cells failing | What they show | Head |
|---|---|---|---|
| Rule 1 | drafts 14/28 | draft emptied; 6 curves, 3600 for 3675, 4200 for 4275 | cef44177 |
| Rule 2 (the state) | table 41/258, figures 3/15 | wrote 5 mm, Ø20, a release; "(45)", "Point 2 at (-5, -6)"; end-to-end test wrote 5.0 | 3cf0fbb5 |
| The ninth door | table 2/258 | Opened and Upstream: Point 2 saved at −5 | cef44177 |

**Windows** (release build, hidden; every window quit and seen gone):
- Loss case, Undo and Redo × Line Return, Line Escape, Path Return, numpad Enter: all 8 refused, then kept the draft. Results: 9 curves / 3675, 8 / 3600, 8 / 3600, 9 / 3675; after Redo 4275, 4200, 4200, 4275.
- Rolled back, 3 starts: the sentence at opening and at the Dimension click, label "(updating...)". After Roll Forward: 22.5 mm, Cut 2 75269.425 mm³.

**Runs on 1cad8f46** (release, offline, four threads):

| Run | Result | Time |
|---|---|---|
| `edit_gate` tests (at 3cf0fbb5) | 8 passed | 149 s |
| Source guards | 34 passed | 82 s |
| Whole app crate, `--no-fail-fast` | 1356 + 2 + 5 passed, 0 failed, 4 ignored; both of `main`'s red tests now pass | 11 692 s |
| `tools/gate/demos.sh`, scripts as they stand | 34 passed | 16:14–16:37 |

Before the second merge, the source guards had `main`'s known red seam test (32 passed, 1 failed).

**Not run:** the model and engine crates, and the volumes (not touched). The put-backs for rule 1 and the ninth door ran before the last fixture change, which touches only the rolled-back setup.

**Changelog:** the piece now says nothing is lost (the draft included), lists what is not refused during a check (Backspace, rename, picks, view, tools, Undo/Redo, and Finish, a tree row or Save, which keep the drawn corners), mentions the toolbar hint and gives the rolled-back sentence. Under Still open it says a field left by clicking a line shows the selection instead of the refusal. The piece is still under the v0.34.5 heading, though N-344 moves it to v0.34.6.

The tree is clean and nothing of mine is running. One `solid` process is running from the main checkout; it is not mine.
