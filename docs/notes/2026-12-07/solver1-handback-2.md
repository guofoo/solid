# `solver1`: the repair of review Z's three items (hand-back in hand at 02:09; head `d7dd3ad2`)

From the solver's engineer (`aab6fa6ab45807002`, `.worktrees/v015`, branch `solver1`),
sent back at 00:17 with review Z's three items (`review-z4-solver1.md`).

**Can this be merged: Yes, once the reviewer has read the delta.** The commits are
8eeaa210 and d7dd3ad2, on top of baafda31.

1. **Changelog:** it now gives the hidden window's figures from review Z: `main`
   41.56/41.87/41.27 s CPU and 25.2/24.7/24.6 s on the clock; this branch
   27.97/29.13/29.06 s and 16.1/16.2/16.2 s. My test's 20.4 and 13.6 s stay beside them,
   named as the test's. The known problem now reads two whole edits, 28.7 s CPU, 16 s on
   the clock.
2. **Guard:** `build_snapshot` now records the revision it was cut from.
   `take_sketch_edit` returns `false` and changes nothing unless that equals the
   document's current revision; the close then solves again.
   - It checks the copy came from this document as it now stands. Revisions are never
     shared between documents, so this catches a stale copy, a foreign one, and one cut
     before an Undo and its Redo.
   - It cannot check what was done on the copy: only one edit, only to sketch `id`.
     Changes to other rows are dropped, and allocators are adopted either way.
   - Four model tests cover it; three fail with the guard taken out.
3. **Copies held:** done in a few lines. Two copies are held instead of n+1: 5 for n=4
   with the change taken out, and the test then fails.

**Runs:**
- Model crate: 825 passed, 0 failed, 4 ignored; the two file tests 3/3 and 7/7.
- App's whole crate: 1018 passed.
- Sketch tables: 139/139.
- Demos: not rerun.

## The architect's reading (02:12)

- The delta is six files, 159 lines in, 33 out; no kernel file; a trial merge with `main`
  is clean. I read the model's part: `cut_from: Option<u64>` on `Document`, set by
  `build_snapshot` to the revision of the document it was cut from;
  `take_sketch_edit(&mut self, id, candidate) -> bool` refuses unless
  `candidate.cut_from == Some(self.revision())`. The seam is the right one (the document
  answers for what it takes; the app does not compare revisions itself).
- **Three questions for the reviewer:**
  1. *Is the quick way still taken on the window?* The guard refuses when the document's
     revision moved between the trial and the take. If anything in the click's own
     handling moves it (a selection, a status, the cue), every close is refused and
     solved again: correct and slow, and the changelog's figures would be the old ones.
     The count tests say it is taken in the tests; the window's CPU figures say it there.
  2. *The two copies.* The copy kept is "the last trial whose relations are within the
     new one's" (a subsequence, in stored order). A close whose plan matches no held
     copy is solved again (cost, not a wrong part): is there a chain where the copy
     wanted was dropped (a direction refused between two kept; an arc; a tie)? The
     sketch tables with the `TAKEN` count are the place to look.
  3. *What the guard cannot check* is said honestly (what was done on the copy). No
     caller can do otherwise today; it is stated in the function's comment or it is not:
     read it.
- **Demos were not rerun on the delta.** The reviewer runs the 34 on `d7dd3ad2` (a place
  is free), since the app's `relations.rs` changed again.
- Reviewer Z's delta started 02:13 at `d7dd3ad2` (`.worktrees/reviewB`).
