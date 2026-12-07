# `solver1`: hand-back (in hand by 22:41; head `01678114`)

From the solver's engineer (`aab6fa6ab45807002`, `.worktrees/v015`), decision N-156.

Can this be merged: Yes, after review. The branch has point (1) only. Point (2) is not built.

**Commits on `solver1`** (on top of main 7ba3d9c0):
- 6522c69a: the repair and its tests.
- 01678114: the changelog, under v0.34.2.

**The repair.** Each trial now holds its relations in the order the edit stores them. The
final insert takes the trial copy whose relations match exactly (new
`Document::take_sketch_edit` in the model).

**Counts in whole edits, before and after:**
- Review AF's close: 3 before, 2 after (settles 3 to 2).
- The designer's profile, whose closing direction is dropped: 3 before, 2 after.
- A chain that snaps to what is there at every corner (point 3): n+2 before, n+1 after. It
  was never two a segment. For 20 segments that is 22 before and 21 after. Settles are 2
  per edit.
- Each count test fails with the repair taken out (3, 3 and 6 for n=4).

**Bytes.** Unchanged. In tests, every close that takes a copy also makes the edit again
and asserts the saved file is the same byte for byte. `commit_both_ways` compares both
paths again.

**CPU of the close.** 20.4 s before, 13.6 s after. This was measured by my test on the
worker's path, not on the hidden window; the reviewer's probe was not run.

**Point 5, diagnosis only.**
- The attempt that holds every old point adds about 168 rows (576 against 408), at about
  0.14 s an iteration of dense factorization, and never reaches tolerance.
- A likely cause, not proven: Sketch 2's stored points do not quite satisfy its relations
  (a sketch kept at its first pose).
- Smallest safe repair: stop after a round that does not halve the residual, as the
  settle does.

**Runs on 01678114:**
- Model crate: 820 passed, 0 failed, 4 ignored. The same with `SOLID_SKETCH_COMPARE=1`.
- Engine crate: 451 passed.
- App sketch tables: 137 passed. The app's whole crate was not run.
- Sketching demos: 30 passed, 0 did not.

Logs are in `exact2/f8/` in the scratchpad (the files whose names start with `s-`).

## The architect's reading (22:42)

- I read `6522c69a`. The model's part is the old commit of a candidate lifted into a
  public `Document::take_sketch_edit` (the sketch's row, the undo step's name and
  motions, the allocators); that the copy was made from this document, unchanged since,
  is a sentence in its comment and nothing checks it. In the app the trials are now made
  with their relations in the stored order (before: the asked directions last), every
  trial's copy of the document is kept until the edit is made, and the last one whose
  relations equal the plan's is taken.
- For the reviewer: (a) the order of a trial's relations changed: any answer of a trial
  (freedom, ties) that turns with it; (b) every copy is held at once (n + 1 documents for
  a chain that snaps at every corner): what one costs on the heavy document and whether
  two would do; (c) a stale or foreign copy given to `take_sketch_edit`; (d) Undo and
  Redo after a taken close against the same close solved again (the tests compare the
  saved file, which does not hold the undo step); (e) the cost on the window by review
  AF's own probe, for the changelog's figure.
- Not run by the engineer: the app's whole crate (owed by N-130: it added tests to the
  app's crate), every demo (30 sketching demos ran), anything on a head that holds
  `main` as it is now. Every place is taken, so the engineer merges `main` and the
  reviewer runs the app's crate and the demos on that head.
- Point (2) of N-156 is not built: asked why.
- Point 5's diagnosis goes on the solver's list after v0.34.2 as written.

## The merge of `main` and the answer on point (2) (in hand by 22:45)

I merged main into `solver1` as baafda31. The merge was clean.

On the merge, the app's release build succeeded, and its sketch tables passed: 139 passed,
0 failed. That is 137 plus 2 that came with main. The app's whole crate and the demos
were not run.

Point (2) was not built because of time, not a turned cell. The runs for (1) used up the
box, so no `sketch9` table was run against (2).

Logs: `exact2/f8/m-tables.log` and `exact2/f8/m-build.log` in the scratchpad.

**The architect (22:45):** point (2) of N-156 is cut from v0.34.2 by its timebox (AGENTS.md
rule 1) and goes on the solver's list after the tag, with point 5's diagnosis (the
attempt that holds every old point: stop after a round that does not halve the
residual). What the close costs then is what review Z measures on the window, and the
changelog's known problem says that figure. Review Z started at 22:45 on `baafda31`
(`review-z4-brief.md`); it runs the app's whole crate and every demo, which the
engineer did not.
