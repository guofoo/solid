# `smalls2`, round 4: the message to the engineer (Opus), 2026-12-13

Written at 06:39 after review AS's second read of `f631ccb7` (not clean). Decision N-283.
Sent at 09:40, when the engineer's whole runs on that head had ended and it had handed them
back (`smalls2-handback-opus-6.md`), with section 6 added and item 1 marked as done.

---

Round 4 of `smalls2`, on top of `f631ccb7`, same branch, same worktree
(/Users/edwardtan/git/solid-new/.worktrees/tester), same rules. Review AS's second read is
**not clean**. Read it whole first:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-13/review-as-smalls2-second-read.md (the
frames of its findings and its scripts are beside it in `review-as-2-evidence/`; its folder
is /private/tmp/claude-501/s/283008210176/scratchpad/codex/review-smalls2/read2/ , read
only). Decision N-283 in /Users/edwardtan/git/solid-new/docs/DECISIONS.md is the ruling this
message carries.

What the read confirms, so that you do not spend time on it: the rename's exits, Delete's
dependents, the refused numbers and the finish's counts hold on the window; each repair
fails on content with its change out; all 16 picks match under one to nine lines and the
camera does not move; 16 demos, 39 volumes, six parts' saves equal to the tag's; the merge
kept both sides of `relations.rs`.

**`smalls2` is not in v0.34.4** (rule 1; N-283). That version is put together today from
what is clean now. This round is for the next one, so it is done properly and not fast: the
whole crate is run at its end.

## 1. Four tests are red on the merged head

**Done by you in `40aa2f87`, before this message reached you (your hand-back of 09:38): both
halves, as ruled below.** What is left of this item: the search in its first paragraph's
last sentence, and one line in your hand-back that the table's volumes are the same to the
digit before and after your four cells. The text below is kept as it was written.

Your own whole run says it (`merged/app.txt`: 1,215 passed, 4 failed): four cells of
`refresh::tests::seed_off` expect "... until Hole 1 is enabled" and the panel now ends the
sentence with the stop your round 2 added. The stop stays; the four expectations take it.
Look for the same in anything else `main` brought that reads a panel's words.

**And one test of the model is red on that head** (your own run, `merged/em.txt`, which
ended after the review): `refgone`'s
`the_designers_parts_edited_every_everyday_way_build_as_the_table_says`, 4 of 96 cells, all
on `link.solid`: the table holds "... is 1 mm wide beside this edge. A 3 mm fillet needs
3 mm." and your branch now says "... beside this edge, edge at Extrude 1 top / Extrude 3
Circle 1. A 3 mm fillet needs 3 mm." The sentence is the one N-261 asked for (the failure
names its edge); the record was not moved with it (N-130: a recorded table is checked
against what the branch changes). The four cells take the new sentence, each changed line
with its reason as the table's other changed lines carry theirs; nothing else in the table
moves, and its volumes are compared to the digit before and after. Then the model's whole
crate is run, and the engine's.

## 2. A receipt goes off the window behind a long hint (worse than the tag)

At 900 by 700: Box 1 renamed to ten words "Mounting" and "middle", its front picked. The
tag shows "Selected the front of Mounting ... middle" and cuts the hint after it. Your head
shows only the hint ("Flat face of Mounting ... Shell, Hole or Sk") and the receipt is off
the window (`review-as-2-evidence/more900headhint.png`, `more900taghint.png`). The same
takes Fillet's "Picked: ..." at 900. Cause, as the reviewer traced it: the status's box is
`Fill` and the hint is `Fit` with nothing to bound it (`layout.rs`, the bar's row).

**Ruled: the receipt has the first claim on the bar's line, as on the tag.** The hint takes
what the status leaves of that line and is cut there, or is not shown; it never takes width
from the status, at one line or at three. A cell for it at the three widths below, and the
demo step's check that something is *shown* asks that the label's rectangle lies inside the
window (the reviewer: the step reads the text of a label that is off the window).

## 3. Three lines is the most the bar ever takes (N-261 corrected)

N-261 ruled the receipt whole "whatever its length", a tip whole, and only the rows' pieces
left out. The reviewer shows what that has no bound on: a rename of 300 words covers the
view, the tree and the toolbar in 36 lines and loses its own beginning; a prompt alone takes
four lines at 900 and seven at 640; a selected row's own notice takes five and seven lines
(`long-900.png`, `more900sel9.png`). That was my ruling and it was wrong: a rule about how
much of the view the bar may cover cannot have a case with no limit.

**Ruled:** the bar shows at most `STATUS_LINES` lines, at every width, of everything.
- The pieces' fit stays as it is and comes first (rows' pieces whole or not at all, then
  the closing words).
- **A last step, in the one place the bar's text is made** (`bar_shows`), on what is about
  to be shown, whatever it is made of and whoever made it: if it still takes more than
  three lines, it is cut at the end of the last word that fits and ends in "…". The
  beginning is what is kept: a receipt's first words say what was done.
- The closing words are counted in the three lines, not added to them.
- **The selection's path gives its pieces** (the reviewer: `gesture_status` in
  `selection.rs` folds the row's notice into the receipt, so the fit has nothing to leave
  out; your cell of 637 characters supplies the split itself and so does not see it). The
  selected row's own notice is a row's piece like any other. A cell that goes by the real
  path: `reverse.solid`'s Sketch 4, and the Linear Pattern after Count 9, at 900.
- What is cut is not lost: a row's notice is whole in its panel (your round 2), a name is
  whole in its field. Nothing new is built for reading a cut tip; the changelog says a
  prompt can end in "…" in a narrow window.

**Held by a table from the lists that define the class**, on the real label at the real
font: every kind of thing the bar is given (a receipt, a prompt, a hover's tip, a selected
row with a notice, a receipt with rows' pieces, a worker's report) by three widths (640,
900, 1320), each with a text long enough to pass three lines: never more than three lines;
the first words are the receipt's; "…" or the closing words end it when something was left.
Rule-outs: the last step out fails the long receipt and the long prompt; the selection's
pieces folded again fails the two real-path cells.

## 4. One line of status sits three pixels higher than on the tag

Same node origin, different ink: rows 792 to 801 where the tag has 795 to 804 at 1320 by
820 (672 to 681 against 675 to 684 at 900 by 700; the reviewer's `ground.txt`). It is the
line a person looks at all day. Put the ink where the tag has it and show the two frames'
rows in the hand-back (the reviewer's `ground.swift` measures them).

## 5. The record

- The changelog's piece says the bar as it now is: three lines at most, the receipt first,
  "…" where it is cut; the narrow-window example with its 137 points is retired.
- Known and listed, not repaired: a long name in the tree can hide the row's mark behind its
  own "…" (the closing words then point at a mark that cannot be seen); no least size of
  window.
- Your round 2 said five cells of the fit fail with the pieces ignored; the reviewer got
  three with its version of that change. Say exactly what you take out and what fails, and
  let the hand-back's count be the one the command gives.

## 6. Added at 09:30 on 2026-12-13, before sending (decisions N-289, N-290)

- **`main` has moved since your last merge: merge it again first.** `heldcue1` (the cue
  under a still pointer finishes only its own camera answer) and `refgone2` (a click on a
  piece of a split edge) are merged and v0.34.4 is being tagged from them. As text only the
  changelog conflicts; `refresh.rs`, `edge_edit.rs`, `parts.rs`, `patterns.rs`, `fields.rs`,
  `sketch_ui.rs`, `deferred_input.rs`, `commands.rs`, `tests/status.rs` and three files of
  the engine and the model merge by themselves, which says nothing about what they mean
  together: `heldcue1` adds `cue_status(cx, text, view)` to `refresh.rs`, beside your
  `fit_status`. The model's `refgone` table, of which you re-recorded four cells in
  `40aa2f87`, is changed by `refgone2` as well: after the merge the record is `main`'s with
  your four cells in it, and the table is run on the merged head before anything else.
- **A row's failure is said twice after Return in Edges** (the fifteenth by-hand session,
  confirmed by review AV on this build and on the tag; decision N-290). The part:
  /Users/edwardtan/git/solid-new/docs/notes/2026-12-13/by-hand-15-parts/s9-lostplus4.solid.unchecked
  (copy it under a `.solid` name). Edges on Fillet 1 ("2 edges, 1 lost"): take the piece
  away, Return, add it back, Return. The bar: "Fillet 1 now has 2 edges, and it failed:
  Fillet 1: Extrude 1 edge (Line 1 / top) has changed its ends. The saved pick needs a
  replacement. Undo takes the edit back. Fillet 1 failed. Fillet 1: Extrude 1 edge
  (Line 1 / top) has changed its ends. The saved pick needs a replacement. Showing
  Mirror 1". A receipt that already carries the row's failure does not take the row's
  notice again: that is the fold you built in `gesture_status`, on one more path. Find
  where the second copy comes from before you change anything, and hold it with a cell
  that asserts the whole bar (`edge_edit/tests.rs`, about line 1042, checks only its
  start). The same on the tag, so it is a repair and not a step back.

## Runs, on the final head (four threads: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; one heavy run at a time)

- `refresh::tests::seed_off`, `bar_fit`, `rename_exits`, `field_numbers`, the notices' table,
  the new table and its rule-outs;
- **the app's whole crate, the three status modules included** (N-130: this round changes
  what the bar's text is; your last took 2 h 16 min): 0 failed;
- `tools/gate/demos.sh`, all 34;
- the model's whole crate and the engine's (the red table above is the model's).

## Hand back

Your final message is the report, at most 400 words: items 1 to 6 in the order above, each
with what was changed and what fails with it out; the hint's rule as you built it; the three
frames (the long name at 900, Sketch 4 at 900, one line against the tag) named by path; the
runs with counts and real/user/sys seconds; everything you did not run; the head; the tree
clean and nothing of yours running. If your hand-back call is refused, send it to "main" by
SendMessage.

This is the third round on the bar's fit (round 2, round 3, this). If the next read finds a
fault of that class, a fresh engineer takes the branch (N-103).
