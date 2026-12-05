# Review X, second read: `cpaxis` at `06c5402a`, with no hand-back

To reviewer Q. The Codex engineer of `cpaxis` was stopped by its provider's usage limit
at 12:09, during its final runs, before it could hand back its second round. Its work
is committed and its worktree is clean; its commits are all there is. So this read has
two parts: say what was done, then review it. Read-only as before.

- What was sent: /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/cpaxis-round2-brief.md
  (the straight edge, which the first brief wrongly refused; your F1, F3, F5, F7; the
  kinds of round thing) and decision N-115 in `docs/DECISIONS.md`.
- In `.worktrees/reviewA`: `git checkout --detach 06c5402a`, then build. The round is
  the commits after `e26b9aa9`: `f2859de0` (Use the named line of a straight edge and
  refuse a coincident pattern axis), `b95e7ec4` (Keep nested picked-axis patterns in
  the turned seed frame), `aa23e74b` (Exercise rollback with a seed whose copies add
  material), `0ac30804` (Ask the engine what the saved pattern edge means), `06c5402a`
  (Compare the live axis question with the actual menu table inventory), and merges of
  `main` (it holds the kernel's first repair, `kernel1`; not `holes6`, which is not
  merged yet). `git diff e26b9aa9 06c5402a -- app crates demos`.
- The engineer's own logs, half-finished:
  /private/tmp/claude-501/s/283008210176/scratchpad/cpaxis/ (nothing on trust).
- A build of `main` to compare with, frozen at `bcf42d04`:
  /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-bcf42d04/solid (with its
  `solid-remote`).
- The report goes to your scratch folder `reviewX` as `review-x2-cpaxis.md`.

## Part one: what was done (in the report, a line each)

1. **A straight edge gives its own line as the axis**, picked with the seed or clicked
   while the command waits: built, the volume against a hand figure on the four
   placings; the words of the question; Properties' Axis field ("about <the edge's
   name>", your F6); an older document about a straight edge: the same volume and the
   same bytes as on the frozen `main`.
2. F1 (an axis through the seed itself refused at the click: the seed's wall, its
   rim, a face or an edge coaxial with it), F3 (the waiting stage in the generated
   tables by construction: take the hand-written entry out, or add a stage: does a
   test fail now?), F5 (the words for two round things), F7 (why one click on the rim
   was taken for empty space: was a cause found, and is a round edge that Select takes
   now taken by the wait?).
3. The kinds of round thing as cells: a cylinder's face, a cone's, a torus's, a
   fillet's face, a ball (refused), a whole rim, an arc, a rim on a slant, a spline
   edge (refused): which are in the table, each built volume against a hand figure of
   your own for three of them.
4. **`b95e7ec4` was not asked for**: "Keep nested picked-axis patterns in the turned
   seed frame". What was wrong before it (a pattern of a pattern about a picked axis
   built in the wrong place? on `main` too?), what it changes, and the volume of a
   nested case against a hand figure before and after. If it repairs a wrong part,
   say so in the first lines; if it changes a part that was right, that holds the
   merge.

## Part two: the review

1. The bushing again beside the frozen `main`: waits, says so, the bore clicked,
   42,229.916; and a straight edge of your choosing on it.
2. Every tracked `.solid` with a Circular Pattern, opened and saved on both builds:
   the same volume, the same bytes (44 by your count).
3. The default about Y put back: the cells that fail. Each of this round's repairs
   taken out alone: what fails.
4. One step to the side of this round: a straight edge that is the seed's own edge; an
   edge parallel to the seed's axis and through it; a straight edge of another part;
   an edge that is deleted after the pattern is built (what does the row say?); Undo
   and Redo across the click; the click made while the exact build is pending.
5. **The runs, which the engineer did not finish**: the app's whole test crate, the
   model's and the engine's tests, `tools/gate/volumes.sh`, `tools/gate/demos.sh` on
   every demo. One at a time: the machine is shared by five workers.

## What the verdict decides

The engineer cannot be resumed (its provider is out until the ninth). The branch
merges after `holes6`, and a Claude engineer who wrote neither will merge `main` into
it then. So say plainly: **"Clean"**, or what holds the merge, each thing marked as a
short repair (the file and the rule) or not.

## Rules

As in `review-x-brief.md`: read-only, private copies for repairs taken out; the hidden
window only, on a copy of a file, with private data and lock folders; `quit` and never
kill; never a `solid` process you did not start; never Open, Import STEP, Save As,
Export STL or Export STEP in a window; no network, no installs; `CARGO_BUILD_JOBS=6`;
times from `date`; wait for your own runs to end.

About an hour and a quarter.

## What to hand back

At most 300 words: first line "Clean" or what holds the merge; part one in six lines;
the findings worst first, a line each, each marked short or not; the repairs put back;
the runs with counts; the path of the report, which lists every probe not run and why.
Hand back as before; if that way is closed to you, send the same text with SendMessage
to "main".
