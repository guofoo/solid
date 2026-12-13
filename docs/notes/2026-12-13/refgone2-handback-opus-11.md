# `refgone2`, round 8: the engineer's hand-back (Opus), 2026-12-13, head `8ec6f8e5`

Word for word, as it reached the architect at 02:11 (the round: 00:55 to 02:11). The
message it answers: `refgone2-round8-message.md` (decision N-267). What followed: decision
N-270: one addition asked before the eighth read (the table has no state with two split
picks), `refgone2-round8-addition.md`.

---

refgone2 round 8 (N-267) is done. Every final run passed; nothing was brought back for your decision; head `8ec6f8e5`, tree clean.

**Item 1.** `click_answer` decides each click: Refused, TakenOut, Every, PutBack(stored), TakesPlace(i, slot), Added, AlreadyIn, NotAnEdge. `TakeAway::next` decides each Take Away Lost press: Takes(i), KeepsLast, NoneLost. The handler only applies the answer. `status_lost(count, &[LostPick], presses)` writes the clause from the answers for every piece of every lost pick.
- **Table** (`tests/promises.rs`): 1,052 states (918 made by a click), 7,860 promises carried out. The other 134 are printed as what they are: a lost pick that is not first lost, or the last edge.
- **Sentences now:**
  - `tag42`, lower out: "has split; a click on the piece taken away puts it back; a click on another of its pieces takes its place".
  - `fresh-mixed`: "is gone, and 1 more is lost; a click on one of the pieces of the second takes its place; the first stays as saved; Take Away Lost takes out all but the last, one a press".
  - `two-lost`: "a click on one of the pieces of a lost edge takes that edge's place; Take Away Lost takes out all but the last". The second press refuses. The table has no two-split state, so this wording is window-checked only.
- **Rule-outs:** hand table back 446 faults; put-back answered as taking a place 204; one press too many 148.
- A put-back's receipt now reads "Put back in … as it was stored", not "Added".

**Item 2.** The hint uses the click's hit when the click leaves its edge lit, otherwise the last arrival. Rule-out (last arrival as the source): 74 faults, all two-arrival clicks, both orders, both tools. Window: 18 mm on fresh-reverse, Fillet and Chamfer; 15 on swapped tag42.

**Item 3.** The mark is taken out wherever it stands. 40 cells. Mark stripped from the end only: 108 faults. Verbatim text: 312 (was 180). No letter/number test: 72.

**Item 4.**
- Guard: sketch refusals now go through the reading block; `shadow.diff` stops the table at the guard. The comment and changelog now say the check is of seven spellings and that the Delete/Suppress refusals are held by the table's comparison.
- Put back: "as it was stored" is qualified; a new cell holds the names saved after a piece goes out and back.
- Counts re-run: click rule 584 (not 470 or 484); 12/8, 14/guard/8, 24 and 11 hold. The Delete walk's 22 was not re-run.

**Runs** (elapsed, user s, sys s):
- Model `--lib`, `refgone`, `delete_table`, `finish_edges`: 148 passed; 18:44, 1536, 6.
- Round trips: 1 passed; 15 s, 11, 0.5.
- App filters: 82 passed; 3:18, 397, 26.
- Volumes: 39, all as recorded; 2:15, 232, 3.

**Not run:** the engine (untouched), the whole crates, the demos.
