# repeattoggle1: two items from review CG, to go in with the toggle repair (decision N-504)

Review CG read `repeatin1` at `eed457b2` and is **not clean on one
finding: the ten cells you found yourself** (Whole body unticked after
an insert), reproduced independently. Everything else held by the
reviewer's own documents: 140 inserts with no landing anywhere but on
the original, the five take-outs, old files, 387 tracked parts, Undo.
Your stage 2 here is the repair. Two smaller items come with it, on the
same branch (`repeattoggle1`, worktree `agyF`).

**Run every command in the foreground and wait for it in the same
turn; no background tasks at all.** Read nothing outside your worktree
and your report folder with your file tool, and nothing under
`.worktrees/new/agyE` by any means.

## 1. A gap in the tests: the ends of a pick

A version of the insert that writes the mark on a pick's faces and
skips its ends passes all four permanent tests of `repeatin1.rs`. The
reviewer's case catches it: a plate with a notch in its front that
leaves two edges on one line (44 mm each); a Chamfer on one of them;
then the repeat put in. With the ends unmarked the row says "has
changed its ends" and the body is 198848 where the right one is 5.5
less on the chosen side.

Add it as a permanent test, generated for both pieces and for the
repeats of your matrix, asserting on what was built (the volume against
the hand figure and which side the bevel is on). Show its take-out: the
ends skipped in `qualify_picks_for_inserted_repeat`, with the panic
line. Do the same for the piece beside a pick (`piece_beside`), which
the reviewer did not take out: a case in which it matters, or a
sentence saying no document reaches it.

The reviewer's probe is copied into your report folder as
`review-cg-cgprobe.rs` (its split-edge case is near line 631); it is
the reviewer's own code, for reading.

## 2. The changelog's words

- Undo: the document is as it was except the id counter, which stays
  raised as it does after any Undo. Say it without the internal name,
  or leave the claim at what a person sees.
- "Turning Keep original back on … breaks rows" overstated it: those
  rows had failed already and stayed failed. With law R (e) the
  sentence changes anyway; write what a person now meets.
- The counts for Whole body hid the ten cells; with the repair there is
  nothing to count. Check every figure in the entry against your final
  tables.

## Hand back

In the same `report2.md` as stage 2 if you have not handed back yet,
otherwise `report3.md`: the new test, its take-out's panic line, the
changelog's changed sentences, the runs again on the final head if the
head moved (the model's `repeatin1` and `removealone1` binaries and the
app's guards are enough for this item; the whole crates only if you had
not yet run them on this head). `git log --oneline eed457b2..HEAD`;
`git status --short` (empty).
