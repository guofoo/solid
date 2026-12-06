# Review AF, second read, sent at 12:39: `sketch9` after rounds 2 and 3 (head `e6ddb809`)

To reviewer AF (the same reviewer; it wrote none of the code), resumed in
`.worktrees/v017`, detached at `e6ddb809`. The delta: `git diff 616527a2..e6ddb809` (11
files). Read: `sketch9-round2.md`, `sketch9-handback-2.md`, `sketch9-round3.md`,
`sketch9-handback-3.md`, decision N-140.

The claim: a typed segment is square within 8 px of the axis through its start or 2
degrees; a clicked one within 2 degrees, unchanged; one function (`Drawing::square_by`)
decides the cue and the segment, given the next act; within reach of both axes only the
2 degrees count; a direction is added only if the sketch has one freedom fewer with it;
the fallback is guarded; the typed close has its receipt.

Asked, in this order:
1. Finding A replayed on the hidden window (the reviewer's own run of round 1), then the
   designer's seven typed lengths and the revolve (49008.845).
2. Finding B: each repair put out in a private copy, the counts against the engineer's
   (reach 10 of 48; cue 22 of 48; typed rule 22 of 48, 72 of 216, 9 of 15; trial 9 of 15
   plus 5 named; the act out of the cue 10 of 96 plus 3 named; typed-close receipt 3 of
   15).
3. N-140 on the window: between 2 degrees and the reach, clicked and typed: the status,
   a frame of the preview, the segment made. The edges: a digit typed and deleted; the
   pointer moved out of the reach before Return; Alt; both axes at once; zoomed far out
   and far in.
4. With "50" typed the status reads "Segment 30 mm, horizontal" and the line made is
   50 mm: what the preview shows, and whether the length said misleads.
5. The trial solve: the implied axis tie; a redundant or conflicting relation by drawing
   alone; its cost in a sketch that already holds much (solves, CPU time).
6. The changed expectations, each true (`demos/v0.10.sh` line 524; two status tests;
   the knob's receipt).
7. Nothing stored changes (`opens_as_main`, `sketch_file_roundtrip`).
8. Runs: the new tests and item 7; the engineer's whole crate (952 and 0, 2, 5) and 25
   sketch demos are relied on, not repeated.

About sixty minutes. Report: `reviewAF/review-af-sketch9-2.md` in the scratchpad; at most
300 words back, leading with Clean or Not clean.
