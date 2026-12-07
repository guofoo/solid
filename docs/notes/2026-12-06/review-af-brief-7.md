# Review AF, seventh read (short): `sketch9d` at `d81ef4f2`

To reviewer AF (`a5d80eb556306b0e9`). Your sixth read's C1 and T1, repaired on a branch
from `main` (which holds `sketch9`). Your worktree `.worktrees/v017` is detached at
`d81ef4f2`; the change is `git diff main...d81ef4f2` (8 files, 328 lines, half of them
tests). Decision N-153 (2) and (3); `sketch9d-brief.md` and `sketch9d-handback.md` in
/Users/edwardtan/git/solid-new/docs/notes/2026-12-06/ .

1. **C1 by your own steps** on the hidden window, on this head: the resize; Fit; a
   standard view; a zoom by the wheel and by a key; a pan and a turn (the release); each
   status word for word and what a press with no move then does. The cue and the click
   agree in each.
2. **The rule is said by state**: the view keeps what decides the place under a still
   pointer (rectangle, camera, the place) as it was when last told, and tells it again
   at a draw when that changed (`sketch_rehover`, `view_key`, `saw_the_view`). Hunt for
   a change of what is under the pointer that does not change the key (the plane of the
   sketch moved by an edit of the part; the sketch's own points moved by an edit or an
   Undo while the pointer rests on one: the place is the same and what is there is not);
   and for a change of the key that should not send a hover (during a press or a drag;
   with no tool; with a size being typed: does the field keep its text and the cue its
   typed size). Does a draw with nothing changed send nothing (count the hovers over
   idle draws)? Can it loop (a hover that causes a draw that sends a hover)?
3. **T1.** The new test on the real path: put the window's rule wrong three ways in a
   private copy (your Alt-only mutant; 16 px for 8; the reach taken in millimetres at
   another zoom) and see it fail each time.
4. **The four `..._for_test` calls on the view** (`#[doc(hidden)]`): that nothing but
   tests calls them, and that they go through the same functions as the window's events
   (the engineer says the one line in the view's draw that sends the hover is held only
   by the window rows: confirm that a window row of yours fails with that line out).
5. The tail guard taken out of `sketch_ui.rs`: your sixth read said it guards nothing;
   confirm on E2 and the Alt tie.
6. **Runs**: the viewport's crate; the app's sketch tables (the stay tests, the new
   `view_change_tests`); the model's two file tests. The engineer ran the app's whole
   crate (1008 passed) and 34 demos on `1d7cd8e1` (the head adds only the changelog):
   rely on them unless a finding needs otherwise.

The rules are the ones you have worked under (the app only hidden with `--remote` on a
copy, stopped with `quit`; never `patch`; nothing changed in the shared checkout or
under `docs/notes/`; a refused command is listed, not worked round; "stand still" and
"go on"; times from `date`).

About forty minutes. The report to
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAF/review-af-sketch9-7.md . Your
final message, at most 200 words, leads with **Clean** or **Not clean**.
