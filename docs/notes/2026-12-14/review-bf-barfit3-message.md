# Review BF, second read: `barfit3` (to the reviewer of `barfit2`), 2026-12-14

`barfit2` is merged on your clean read (decision N-333). The edge you put to me is ruled:
it does not hold the merge, and it is repaired, since a no-break space says by its own
definition that nothing breaks there. `barfit3` is that repair with your point 3 and your
extra put-back, by the same engineer:
`docs/notes/2026-12-14/barfit3-message.md` (what was asked),
`docs/notes/2026-12-14/barfit3-handback-codex.md` (what it says it did; its folder is
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/barfit3/`).

Your worktree `/Users/edwardtan/git/solid-new/.worktrees/tester` is now detached at the
branch's head, `ae789ae5`; `main` has moved only in `docs/` since the branch was cut, so
that is what would land. The branch's own diff is `git diff fa8f2ccb..ae789ae5 -- app
CHANGELOG.md` (five files, 72 lines in, 11 out). Same rules as before; evidence in your
folder under `second/`.

Read and run only this:

1. **The cut.** `bar_word_break` in `app/src/refresh.rs`: whitespace that is not U+00A0,
   U+2007 or U+202F. It is used by the readout's cut and by the status's (`cap_status`),
   which the engineer says had the same fault. On hidden windows: your two names
   ("Load 1 400 N" with U+00A0, "2 500" with U+202F) and one with U+2007, swept as you
   swept them before: the number is whole or absent, never part of it. One status that
   needs the cap (over three lines) and holds such a number at the cut: the same.
   `cap_status` also changed its fallback where not one word fits: say what a first
   token that holds a no-break space and does not fit gives now, and whether anything
   else of that fallback changed from `main`.
2. **The expectations typed by hand** (`bar_fit/readout.rs`, nine cells): they are
   literal strings and not computed from the token rule; make three of them again
   yourself from a window.
3. **The put-backs**: the old whitespace rule back fails the grouped-number cells on
   content; the refit at Finish out fails the first-draw cells (you found nothing
   failed before: the engineer says the nine cells now hold it on the first draw, and
   that it took out only the cache reset. Say whether that is so).
4. **Nothing else moved**: your 21 states outside a sketch, pixel for pixel against
   `main` (`fa8f2ccb` now), and the three "14" documents at their widths.
5. **Runs**: `refresh::tests::bar_fit` and `bar_history`, `combine`, `savehand`,
   `part_sketch::tests`, `dimensions::tests`; `tools/gate/demos.sh demos/v0.21.sh
   demos/v0.34.sh`.
6. **The changelog**: the no-break line is gone from "Still open" and nothing false is
   left.

Your first line is "Clean by N-101" or "Not clean" and which fault. At most 300 words,
with every probe you did not run, `git status` empty and nothing of yours running.
