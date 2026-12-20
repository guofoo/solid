# mirrorfuse1, round 2: go on with part 2; gate 1 corrected (message to the mirrored-copy engineer), 2026-12-19 (decision N-580)

Part 1 is taken: `81a1dbb8` on `mirrorfuse1`, tests only, the arm held
by `copy_path_before_sketch_holes_resolve_their_entries` and red with
the descent out. That head goes to its reviewer.

Your stop was right by the rule I wrote, and the rule was wrong. I
compared the two stage 2 tables myself: 1,058 states that fail truly
before and after, the same bodies, every one a pick only one copy
covers, say a different sentence once (m1) stores the row with that
copy's mark; no right state's words change. The new sentence is the one
a marked row has on `mirrorfuse1` today, and it says more: "the end of
Extrude 3, copy 3 of Circular Pattern 1 is gone" where the unmarked row
said "the end of Extrude 3 is gone" or "The hole entry is outside its
named face." I had both tables in hand and did not run my gate against
their sentence columns before sending it (N-571). My part.

**Gate 1, replacing the one in the round's message:**

1. Every state your table has as `right` before (18,030) is the same
   after, body and sentences. Every state it has as `true` before
   (9,520) is a true failure after with the same body. Its sentences
   are the same word for word **unless (m1) stored the row with a
   copy's mark**: there each sentence that names the support names
   that copy, or its removed repeat, in the words a marked row has on
   `mirrorfuse1`'s head, and the rows that wait for it follow. Those
   states are listed, before and after: 1,058 by your
   `gate1_changes.tsv` (Hole 602; Sketch, Plane, Extrude and Cut 114
   each). A changed sentence outside that list, or one in it that is
   not true of its state, is a finding.

Gate 2 stands and covers sentences: a document saved by `main` or by
`mirrorfuse1`'s head gives the same bytes, bodies and sentences. Gate 3
stands.

**Stop and report** if a right state changes, a true failure becomes
anything else or changes its body, a sentence changes for a row (m1)
did not mark, a byte of a file saved by an older build changes, or
(m3) cannot be told from the stored place alone.

The rest of the round's message stands as written: law M on
`fuseplace1`, the commits in its order, the tests and take-outs, the
runs, the hand back in `report8.md` (your `report7.md` stays as it is).
