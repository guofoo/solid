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
