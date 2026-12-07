# `solver1`: what closing a heavy sketch costs since `sketch9` and `exact2a` met (sent 19:04)

To the engineer of `exact2a` (`aab6fa6ab45807002`, `.worktrees/v015`), the solver's
engineer. Decision N-153, point 1. A new branch `solver1` from `main` as it stands
(`main` now holds `exact2a` and `sketch9`).

## The fault

Reviewer AF's sixth read of `sketch9` (`review-af-sketch9-6.md`, item 8; the probe is
`reviewAF/py/stair6.py` in the scratchpad, the finished document
`review-af-6-parts/channel-staircase-head.solid`): closing a chain of 20 segments in the
channel's Sketch 2 (Return after the last segment):

| Build | Process CPU | Window's thread | Clock |
| --- | --- | --- | --- |
| `sketch9` with `main` (now `main`) | 42.9 s | 0.13 s | 20.1 s |
| `main` before (`1a6a9598`, with `exact2a`) | 24.2 s | 0.06 s | 7.3 s |

Opening and editing the finished document costs about 0.6 s on either. The rounds before
`exact2a` measured 16 to 17 s on `sketch9` and 8 s on `main`. The reviewer's reading,
not measured: the two trial inspections of N-144's rule 2 (is this segment's direction
redundant: N-145), each now paying the settle.

## Asked

1. **Measure first, in counts** (N-078: CPU or counts, never the clock): for that one
   close, on `main` as it stands, on `1a6a9598` and on v0.34.1's tag if it is cheap: how
   many inspections, solves and settles, each with its size and its CPU; which of them
   store something and which only answer a question. A first word with that table before
   anything is changed (hand back; resumed with the answer).
2. **The rule:** a solve whose result is not stored is not settled to the floor (N-119 is
   about what is stored); and one edit does not solve one system twice with the same
   inputs (keep the answer for the length of the edit). Say where each applies and what
   it saves, from the table; and what else the table shows (24 s of CPU on `main` for a
   close of a sketch that opens in 0.6 s is itself the old item of the list: the
   inspection's cost).
3. **No answer changes:** the receipts and the relations made by the close (11 H, 10 V
   for the clicked chain), the stored bytes (the model's corpus tests), the compare
   switch (`SOLID_SKETCH_COMPARE=1`), the designer's profile (49008.845 mm3).
4. **Held by a test of counts** beside `settle_cost.rs`: a close of N segments costs at
   most so many settles and inspections; it fails with the repair out.
5. Runs: the model's whole crate (plain and with the compare switch), the engine's, the
   app's sketch tables and the sketching demos; the same close measured again by the
   reviewer's probe or your own.

Box: about ninety minutes after the first word. What does not fit is listed with its
figures. A fresh reviewer reads it before the merge.

## The first word (in hand by 19:18) and the ruling (decision N-156)

First word on solver1 (branch at ef40dccc; nothing changed yet). I measured one close in
counts: a temporary probe, now removed, drew the reviewer's 21 sides in the channel's
Sketch 2 and closed with Return. The receipt was 11 H, 10 V; 21 freedoms left. CPU is the
probe thread's own; the probe ran Drawing::commit inside edit_on_part, not on the window.
The diff is at `exact2/f8/zz-probe.diff` in the scratchpad.

| Step (main, ef40dccc) | Stores? | Solver calls / iterations / rows | Settles | CPU |
|---|---|---|---|---|
| Trial 1: the whole edit on a copy (20 relations) | no, copy thrown away | 12 / 45 / 26,381 | 1 | 5.9 to 7.5 s |
| Inspection of that copy | no, answers freedom | 1 / 0 / 407 | 0 | 0.03 s |
| Trial 2 (21 relations) | no | 12 / 45 / 26,432 | 1 | 6.1 to 7.6 s |
| Inspection of that copy | no | 1 / 0 / 408 | 0 | 0.03 s |
| Final insert (the same 21 relations) | yes | 12 / 45 / 26,432 | 1 | 6.5 to 7.7 s |
| Display inspection | no | 1 / 0 / 408 | 0 | 0.03 s |
| **1a6a9598**: final insert only | yes | 12 / 45 / 26,432 | 1 | 6.6 s |

v0.34.1: not run.

**Inside each 6 to 7 s edit:** the first attempt holds every old point, fails after 38
iterations (4 calls, about 21,900 rows) and costs about 5.4 s. The fallback solve that is
taken costs 0.05 s. The settle costs 0.33 to 0.37 s (7 calls, 6 iterations, about 4,100
rows).

**What the table supports:**
- Not settling the trials saves only about 0.7 s. The reviewer's reading (the settle)
  explains about 5%; the trials themselves are the cost.
- Reusing trial 2's copy for the final insert, since it solves the same system with the
  same inputs, saves about 6.5 s.
- The failed held-points attempt (about 5.4 s an edit) is the old item, and is on
  1a6a9598 too. Repairing it would change the solver's first try, so that waits for your
  word.

### Ruled (N-156)

1. The final insert takes the result of the trial that solved the same relations.
2. One solved copy answers the trial: solved with the direction, inspected with and
   without its rows; a second solve only when the direction is dropped. Built only if
   every table of `sketch9` holds; the cells that turn, if any, are named.
3. Not settling a trial: dropped.
4. The failed first attempt: a few lines of diagnosis, not repaired here; the solver's
   first piece after v0.34.2.
