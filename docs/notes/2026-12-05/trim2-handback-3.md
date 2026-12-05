# trim2, third round: the engineer's hand-back, and the architect's reading

Branch `trim2`, worktree `.worktrees/fixhist`, head `64ba9e22` (the round's commits
`9c336253` F, G, H and J's receipt; `73baaa85` I; `ba2954f4` K; `15b73e02` the
changelog; merges of `main` `0b510e3d`, `4902c332`, `bad2c89a`, `64ba9e22`, the last
of notes only: nothing under `app`, `crates`, `vendor`, `demos` or `tools` differs
between `bad2c89a`, where the runs were made, and the head). The Claude engineer
(`a535df2f9f5780dd8`), from `trim2-round3-brief.md`, 06:56 to 11:27; by a message, its
one hand-back being spent.

## The engineer's message, as it came

> trim2, round three: Can this be merged: Yes. F, G and H each hold their whole class. Each table fails when its repair is taken out, and every run on the merged head passed.
>
> **Commits after 2551aba9:** 0b510e3d (merge), 9c336253 (F, G, H, J's receipt), 73baaa85 (I), ba2954f4 (K), 15b73e02 (changelog), then merges of main 4902c332, bad2c89a and 64ba9e22 (head). The 64ba9e22 merge brought in docs only.
>
> **F.**
> - **The one place:** `Document::edit_sketch`. Every sketch edit passes it, including Trim, pattern and mirror; Undo and Redo restore states that passed it. One function, `held_on` (holds.rs), says whether the point is held.
> - **What a person reads:** "Tangent: Line 1, Circle 1 no longer names Point 3: nothing holds Point 3 on Circle 1 now. The curves stay tangent".
> - **An unheld file:** it opens as the plain Tangent with a note at opening. If the plain Tangent cannot hold with the other relations, the file is refused as damaged and the conflict is named. The reviewer's `round-gap.solid` is refused this way. A test holds this.
> - **Table:** 226 cells; all 226 fail with F taken out.
> - **Hidden window:**
>   - line case: the gap is 6.7e-11 mm after Ø12;
>   - round case: after the delete, Ø6 is refused and no gap is saved.
>
> **G.** One function, `fate`, with no catch-all arm; `trim_relations` and `hand_on` both call it. Table of 117 cells; 6 fail with the Tangent at a point's arm taken out.
>
> **H.**
> - **What Trim writes between pieces:**
>   - a line: both ends Point on the piece kept;
>   - a Horizontal or Vertical line: the same Horizontal or Vertical, and one end Point on;
>   - a round: a shared centre, with Equal or a shared end.
> - **"Already true" test:** the relation, added to the sketch as it was before the cut, leaves the freedoms unchanged or is named redundant.
> - **The invariant:** it runs on every Trim of every table and checked 44 moves.
> - **Cells:** 44. With the "lying along" rule put back, 6 fail, and the reviewer's finding-4 test fails too.
>
> **I.** Every curve under the pointer is ranked. 4 of the 8 cells fail with the old filter put back. On the hidden window, `near-guide-thin` gives the model's refusal, and the file saved after the click is the same bytes as before it.
>
> **J.**
> - The Row/Ring sentence now says which of its curves the remaining ties still place, read from the saved sketch. 12 cells: lines and circles, source and copy, cut whole and in part. Trim never takes a circle whole, so circles have no "whole" cells.
> - The lever's workaround is corrected. Deleting the chords first, on the designer's own snapshot on the hidden window, gives 2514.416 mm2.
>
> **K.** Where the save differs from the input, the record now keeps a hash of the saved bytes. Recorded on main's build: the same nine lines change.
>
> **Ruling A:** all 537 files and 288 cells are the same as on main.
>
> **Runs on bad2c89a:**
> - model with SOLID_SKETCH_COMPARE=1: 740 passed, 4 ignored;
> - engine: 442 passed;
> - app: 905 passed;
> - volumes: 39 bodies, all as recorded;
> - demos: 34 passed.
>
> **Expectations changed:**
> - Row/Ring receipt: "its curves keep their equal sizes and spacing" became "its ties still fully place …".
> - Opens-as-main record: nine `same_bytes false` lines became `saved_bytes fnv… length…`.
> - A Trim refusal that already ends "to trim" no longer has "Click the next piece to trim" added.
>
> **Left:** findings 6, 11 and 13 stay listed in the changelog.
>
> All my apps are stopped and the worktree is clean.

## The architect's reading (11:28)

Each ruling is answered in the form asked: one place, one function, a table from lists,
a count with the repair out. Four things the replay checks rather than takes:

1. **F's "one place" is a claim about every edit.** `Document::edit_sketch` is said to
   be passed by every sketch edit. An edit that reaches a sketch another way (a drag
   while it is solved, a dimension typed in Properties, a conversion to construction, a
   change made by a feature's rebuild, a file read) is where the next case would fall
   through. The reviewer tries the edits that are not in the table.
2. **A file refused as damaged** (the reviewer's `round-gap`): no released build writes
   such a file, so nothing of a user's is lost; the reviewer confirms the file on disk
   is untouched and the words name the conflict.
3. **"Ø6 is refused"** in the round case: a change of size refused where the plain
   Tangent cannot hold. In what words, and is it what `main` would say of the same
   sketch with a plain Tangent?
4. **H's test of "already true" is the solver's own answer** (freedoms unchanged or
   named redundant), not a second opinion: good, if it is so in the code. 44 moves is
   every move the tables make; the neighbours that are nearly pieces are the replay's.

The replay goes to reviewer T (`review-t-replay2-brief.md`). This was the third round:
a fault of the class that held it twice sends the work to a fresh engineer (N-103).
