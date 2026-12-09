# `close2`: hand-over to a fresh engineer on Fable 5.2 (decision N-184)

The engineer of `close2` (Opus 5.5) had worked for nine minutes when it was stopped at
15:13 on 2026-12-07: the owner paused all agents and then moved every worker to
Fable 5.2. It is not resumed. You take the branch. You have written none of it.

## Where it stands

- Worktree /Users/edwardtan/git/solid-new/.worktrees/v015 , branch `close2`, head
  `3543fbbe` (the head of `close1`, which is on `main` since 15:08 as `bd3727bd`).
- **Changed and not committed**: `app/src/sketch_tools/relations.rs` (158 lines) and
  `app/src/sketch_tools/close_tests.rs` (165 lines); a copy is
  `close2-uncommitted-at-3543fbbe.diff` beside this note. It was written in nine
  minutes, by an engineer whose brief asked for half an hour of reading first, and was
  never built. **Treat it as a stranger's draft**: read the brief and the code first,
  then read the draft, and keep of it only what you would have written. Putting it
  aside whole (`git stash push -u -m close2-draft`, never a bare `git stash`; or
  `git checkout -- <the two files>` once you have the copy) is a good answer.

## Read first

1. /Users/edwardtan/git/solid-new/AGENTS.md , whose rules bind you.
2. /Users/edwardtan/git/solid-new/docs/notes/2026-12-07/close2-brief.md : **your brief,
   whole. Every rule in it binds you.** It says what to read, what to build (the
   commit's check; the cue's order; the claim asserted with no exception), the cells,
   the order and what to hand back.
3. Review AK's fourth read, in
   /Users/edwardtan/git/solid-new/docs/notes/2026-12-07/review-ak-close1.md ("Fourth
   read": `close1` beside `main`, twenty window scripts), after the third read the
   brief names.

## One thing the brief does not say

Review AK's fourth read asks for one sentence of the changelog to be made exact: "no
corner moves by more than reads as nothing (less than 0.0005 mm); that holds where (b),
(c) or (d) answers": under (b) the last corner is moved, by the close itself and said.
"No corner but the last under (b), which is said" is exact. Your changelog commit says
the claim without its exception, so write it exactly.
