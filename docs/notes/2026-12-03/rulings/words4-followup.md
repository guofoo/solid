# Follow-up to the words engineer (Claude), sent as a message at 04:15: the status while a part is checked

Branch `words4` in `.worktrees/reviewA`, cut from `main`. The engineer's first branch,
`words3`, is v0.33.3.

The seventh by-hand session's finding 3 (`../by-hand-7-on-v0.33.5.md`): on
`../by-hand-7/bracket.solid` (Extrude 1, Union 1, Mirror 1, Chamfer 1, Hole 1, Cut 1,
Fillet 1; the chamfer put in before the hole with Roll Back), Chamfer 1's Size set to 15:
the status read "Size 15 mm. Hole 1 failed. The features after it are being checked", the
rows "Hole 1 (failed)" and "Fillet 1 (failed)", and only then "Chamfer 1 failed and is
left out". v0.33.3 says the status no longer does this.

Rulings:
1. The cause first, with that file in a test, in two sentences.
2. While any feature of a part is still being built or checked, no row and no status says
   "failed" for a feature whose own build has not said so in this round; a row that waits
   says that it is being checked; the status names a failure only when it is this round's
   answer, and names the feature that failed.
3. When the round is over the status and the rows say exactly what failed and what was
   left out, as today.
4. Neighbours: a failure in the first, a middle and the last feature; two failures in one
   round; a failure that an Undo removes while the round runs; the same while rolled
   back; a Mirror or a pattern after the failure; a value typed twice quickly; an
   approximate feature in the middle, which must not read "failed".
5. Checked on the hidden window with the designer's file while the round runs.

Rules as in `words3-brief.md`; the changelog heading
`## v0.33.6: the status while a part is checked (2026-12-03)`, numbered by the architect
at the merge; ninety minutes; hand back at most 200 words, leading with "Can this be
merged".
