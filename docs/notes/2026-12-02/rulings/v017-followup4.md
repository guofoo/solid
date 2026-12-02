v0.25 "Sketch more" is merged into `main` and at the gate. Six tools, honest cuts, and
identities kept through Trim: thank you. The most important thing in your hand-back is the
small table under "Audit repair", and it changes what comes next.

## What your table says

One edit of a length, from Return to the new picture: 46 ms on 20 lines; **1.75 s on 200
lines that share points; 15 s when they are joined by coincidence relations.** The audit had
measured the solve alone at 46 ms and 480 ms for the same two sketches. So most of the time
is not the solve, and sharing the inspection (what I asked for) could not have been enough.
And your own v0.25 has just made large sketches ordinary: five vents from a pattern and four
bosses from two mirrors are already forty curves with their guides and relations. A person
will feel this within a day. So the repair is now a version of its own:
**v0.25.1 "A sketch that keeps up"**.

## In your worktree

You are on a new branch `v0251`, cut from `main` (with v0.25 and v0.16).

## Rulings

1. **Find where the time goes before changing anything.** Profile one edit on the two
   200-line sketches and on a sketch of about sixty curves made with v0.25's own tools (a
   pattern, two mirrors, an offset). For each: how long the solve, the inspection of what is
   free, the lines and fill, the dimension labels and the panel take, and how many times
   each runs for one edit. Put that table first in your hand-back.
2. **The targets**, per edit of a dimension, from Return to the new picture, on this machine
   (say what load you measured under):

   | Sketch | Target |
   | --- | --- |
   | 20 lines | 10 ms |
   | 60 curves from v0.25's tools | 30 ms |
   | 200 lines sharing points | 100 ms |
   | 200 lines joined by coincidence | 300 ms |

   Dragging a point of the sixty-curve sketch follows the pointer at thirty frames a second
   or better.
3. **How is yours.** What I would look at: knowing what is free without one solve per point;
   solving only the part of a sketch that an edit can move; starting each solve from the
   last solution; doing each piece of work once per change and only when something shows
   it. If the targets cannot be met on the UI thread, solve off it, under these rules: only
   a converged edit enters undo; a reply that a later move has overtaken is dropped; the
   window never shows a sketch that is not solved (N-024). That would replace N-025 ("solving
   runs on the UI thread"): say so, and say what a person sees while a slow solve runs.
4. **Nothing changes in what a sketch means.** Every sketch test and every demo passes
   unchanged. A new test solves every sketch of the samples and of the demo scripts with the
   old path and the new, and the points agree to 1e-9; what is reported as free and as fully
   constrained is the same.
5. **The measurement stays.** A test that is ignored by default, like the bracket timing
   probe, prints the table of ruling 2, so that the next audit can run it with one command.
   Say the command.
6. **Not in this round:** new sketch tools, a pattern whose count can be changed afterwards.

## How to work

- v0.22 "Sketch on the part" is still being built in the sketch code (converted edges,
  points on the part, dimensions to edges): it will add fixed outside geometry to a solve.
  Leave room for that: a solve takes givens that the sketch does not own. Name every shared
  file you change.
- No new demo script; add the sixty-curve sketch to `demos/v0.25.sh` only if it is cheap. A
  changelog entry at the top (v0.25.1), with the table before and after and what is left.
  The lines of `docs/ARCHITECTURE.md` about solving on the UI thread made true.
- Before you hand back, on a release build: every `demos/*.sh` once, the whole suite;
  `CARGO_BUILD_JOBS=4`. About two hours. Hand back **leading with "Can this be merged: Yes"
  or "No"**, in your last message and in `DIR/report-v0251.md`.

The environment rules are the ones you were given. Commit on `v0251` only.

DIR is /private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017
