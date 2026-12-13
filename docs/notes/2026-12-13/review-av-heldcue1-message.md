# Review AV, read of `heldcue1`: the message to the reviewer (Opus), 2026-12-13

Sent after the fresh engineer's hand-back (`74adcff5`). Decisions N-284, N-287.

---

A new, small read: `heldcue1` at `74adcff5`, the repair of the fault your fourth read found
(F behind a held Save with a Path in progress loses the receipt). It was written by a fresh
Codex engineer who had none of `closework1`'s context. Your worktree
/Users/edwardtan/git/solid-new/.worktrees/v017 is detached there and clean. `closework1`
itself is merged (`main`, `f9593b5a`); `git diff main...HEAD` is this piece: 306 lines, 207
of them the new table `app/src/sketch_tools/held_view_tests.rs`.

Same rules as before (four threads: `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`; hidden
windows only, closed with `quit`; never Open, Save As, Import or Export on a window; the
binary has no `--help`; `patch` never typed bare; nothing of yours left in the tree).

**How a read is judged now** (decision N-284, docs/DECISIONS.md on `main`): the verdict
that decides a merge is N-101's. A read is clean when it confirms **no loss of work and no
wrong part or number**, and no red test. Whatever else you find (a false or missing
sentence, a gap in a table, the record), list it, worst first, with its steps: I rule each
one as repaired now or listed in the changelog. Your first line is one of "Clean by N-101"
or "Not clean" with which of the three.

The engineer's hand-back:
/Users/edwardtan/git/solid-new/docs/notes/2026-12-13/heldcue1-handback-codex.md (its brief:
`heldcue1-brief.txt` beside it; its folder:
/private/tmp/claude-501/s/283008210176/scratchpad/codex/heldcue1/ , read only). Its cause:
the Save's reply and `collect_answer` wrote the whole receipt ending in "Fit to view", and
on the redraw the hover under the still pointer published its cue as a fresh status over
all of it. Its repair: the replay remembers which answer was the camera press's and where
the pointer was; the hover that follows with the pointer still replaces that one answer
with the cue, once; a pointer that moves publishes as before.

What to do, in this order:

1. **Your finding, replayed on the window** against the tag binary
   (/Users/edwardtan/git/solid-new/.worktrees/keep/main-bin-v0.34.3/solid): Save then F
   (plain and Shift) on `arcs63-row-pt` and `comp32-row-pt`. The bar shows "Path added ...",
   "Saved <file>" and then what F says alone on this build with the pointer where it was
   (the engineer: the Path's cue). The saved files are the tag's.
2. **Put the fault back** (reverse `90b9bbbc` in a private copy or with nothing running):
   the table loses its receipts where the hand-back says (30 cells, and Save, F, W on
   text); restore.
3. **One step to the side, on the window:** (a) the pointer moved between the press and
   the answer: the cue takes the bar, as it always has; (b) F behind Save with the pointer
   off the drawing (over the tree or the toolbar): no cue, "Fit to view" stays after the
   receipt; (c) a second press behind F (W, or a row): every answer there, in order;
   (d) one of the six other acts of the table with one of the view buttons, your choice.
4. **The everyday path is not changed.** With nothing held: three hover sequences in a live
   Line and a live Path (onto a point, onto a curve, off it again), head against tag: the
   bar's words are the same at every step. `sketch_hover_at`, `hover_sketch` and
   `show_on_curve` are on every pointer move in a sketch: read what they do when
   `view_answer` is `None`.
5. **The toolbar's list** was moved out of its loop into a constant
   (`TOOLBAR_COMMANDS` in `app/src/actions.rs`): the same entries in the same order
   (`git diff -w --color-moved` or by eye), and one toolbar press of your choice still
   works on the window.
6. **The record:** the piece sits under a new heading `## v0.34.5 (in work, untagged)`; the
   "Still open" item of v0.34.4 is as it was. Both true to what you saw.
7. **The engineer's counts against its logs** (app outside the three status modules: 1,186
   passed).

Not to run: the app's whole crate, the status tables, the other demos, the volumes.

Your final message is the report, at most 350 words: the verdict line; findings worst
first with steps, what was seen and what the tag does; items 1 to 7 in a line or two each;
runs with counts and seconds; every probe you did not run; the state of the worktree
(clean, detached at `74adcff5`, nothing of yours running). Hand it back as before; if the
hand-back call is refused, send it to "main" by SendMessage.
