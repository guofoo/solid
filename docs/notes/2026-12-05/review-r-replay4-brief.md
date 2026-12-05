# Review R, fourth read: `holes6` at `8bcd35f9`, with no hand-back

To reviewer R. The Codex engineer of `holes6` was stopped by its provider's usage limit
at 12:09, during its final runs, before it could hand back. Its work is committed and
its worktree is clean; its commits are all there is. So this read has two parts: say
what was done, then review it. Read-only as before.

- What was sent (the rulings): /Users/edwardtan/git/solid-new/docs/notes/2026-12-05/holes6-followup-4.md
  and decision N-116 in `docs/DECISIONS.md`.
- Your own third read: `review-r-replay3.md` beside it.
- In `.worktrees/tester`: `git checkout --detach 8bcd35f9`, then build. The round is
  the commits after `1255dc7b`: `c25a5326` (Build the measured Hole row for every
  consumer and retain the command receipt), `26f7c749`, `fd629325`, `8e763b35`,
  `f08971ed`, `b3ccbf23`, `e4a4304c` (Finish a command worker's unfinished Hole
  measurement under the final allowance), `8bcd35f9` (Give exact callers the same
  final drill measurement as preview callers), and merges of `main` (notes and
  decisions only). `git diff 1255dc7b 8bcd35f9 -- app crates demos`.
- The engineer's own tables and logs, half-finished, are in
  /private/tmp/claude-501/s/283008210176/scratchpad/holes6/ (take nothing from them on
  trust; they may tell you what it was still chasing at the end).
- The report goes to your scratch folder as `review-r-replay4.md`.

## Part one: what was done (ten lines in the report)

Against each ruling of `holes6-followup-4.md`:
1. **One body, whoever asks and whenever.** Is the answer now decided in one place
   below the commands? Which of the two ways (the Hole row's own build leaves out and
   reports the copy that removes nothing; or every request goes through one function
   that returns only the measured answer and makes the asker wait)? What became of
   `source::submit`? Is there still any caller that gets a body another way (list them
   from the code: every place that asks the engine for a part's body or its exact
   body)?
2. **The timing table over every tool**: does it exist, is its list of tools the one
   the visit's tables walk or one written for it, how many cells, what it asserts.
3. **The settled status is the receipt of the row the command made**: the rule, where
   it is held.
4. **One opening, one name** (your finding 3).
5. The last two commits change which drill measurement "exact callers" and "a command
   worker" get: say what changed, and whether any number a person reads can move.

## Part two: the review

1. Your Chamfer presses (`chamfer.py`), ten at once and four after the final answer,
   and the same for every other tool that takes a body from the failed row's part
   (Fillet, Shell, Draft, a Hole, Extrude Cut from a face of it, Mirror, both
   patterns, Measure or Section if they exist, Export through the command line): made
   every time or refused every time, in words that stay.
2. Your pattern of a pattern (`patwatch.py`): whose receipt the settled status begins
   with; then a mirror of a pattern and a pattern of a mirror.
3. Put each repair back in a private copy: the cells that fail, by command.
4. One step to the side: a row that is edited (a size typed in Properties) while a
   command pressed on it is still waiting; Undo pressed while it waits; the document
   saved while it waits (the bytes); two commands pressed one after the other at
   once.
5. No loss of work and no wrong number: your reopen-and-save checks, your volumes
   against hand figures (the three of your last read and one for each new tool that
   builds), your close-bore cells.
6. **The runs, which the engineer did not finish**: the engine's tests; the model's
   `hole_copies`, `patterns`, `holes_from_planes`, `review_h_grid`, `sketch_holes`;
   the app's whole test crate; `tools/gate/volumes.sh`; `tools/gate/demos.sh` on
   every demo. One at a time: the machine is shared by five workers and was at a load
   of a hundred this morning from tables run side by side.

## What the verdict decides

The engineer cannot be resumed (its provider is out until the ninth). What you find
goes to a Claude engineer who wrote none of it. So say plainly: **"Clean"**; or what
holds the merge and whether each thing is a short repair (name the file and the rule)
or shows that the one place is not there.

## Rules

As in your earlier briefs: read-only, private copies for repairs taken out; the hidden
window only, on a copy of a file, with private data and lock folders; `quit` and never
kill; never a `solid` process you did not start; no network, no installs;
`CARGO_BUILD_JOBS=6`; times from `date`; wait for your own runs to end.

About an hour and a quarter.

## What to hand back

At most 300 words: first line "Clean" or what holds the merge; part one in five lines;
the findings worst first, a line each, each marked short or not; the presses; the
repairs put back; the runs with counts; the path of the report, which lists every
probe not run and why. Hand back as before; if that way is closed to you, send the
same text with SendMessage to "main".
