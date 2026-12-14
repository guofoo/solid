You were right to stop, and right not to write under `vendor/` on a brief that
contradicted its own rules. Both are answered here. Decision N-327 in
/Users/edwardtan/git/solid-new/docs/DECISIONS.md is the ruling; read it, and N-199 and
N-200, which it rests on. Same branch (`port2`), same worktree, same rules but for the one
lifted below.

1. **`vendor/`.** For this piece the rule "No change under `vendor/`" is lifted for
   exactly two things, each a commit of its own, which the architect reads before any
   merge: (a) the new crate with the copy of the solver (your `copy.diff`); (b) the
   facade's adaptation to the platform (`9e9883ea` whole, your `facade.diff`). Nothing
   else under `vendor/`. Then the engine's change (your `engine.diff`) as its commit.
   Apply the three, so that the branch alone holds the complete port.

2. **`facet_table`.** The two shelled cones are rows 8 and 9 of `port1`'s table of
   differences, ruled on 2026-12-12 (N-199, N-200): the platform's mesh of a shelled
   curved body is worse (`csg_sdf`, in the same platform commit as the solver), not the
   solver; our figure and our bound read it rightly; the two cells are kept as named
   faults inside the two tests that hold them, named with the platform's revision and
   asserted as they are. `port1` carries that handling in `5282a742` (a records commit:
   take from it only what belongs to these two cells in `facet_table` and in the other
   test N-199 speaks of; nothing else of that commit, which rewrote records for the new
   solver). Say which lines you took.

3. **The criterion, amended.** Run the engine's whole crate with `--no-fail-fast`, then
   the model suites of the brief's stage 1. Every test passes and no record changes, but
   for those two cells. For any other failure: do not repair it; say what the test holds,
   the figures on your build and (run in `.worktrees/v015`) on `main` on the old platform,
   and whether it is one of `port1`'s rows (they are listed in N-189, N-194 and N-199).
   A row of `port1` that came from the solver must not appear now: the comparison of the
   two solver paths, a refusal naming another relation, a settle's count, the Trim the
   old platform refused, a file moved at its first save. Say for each that it did not, or
   stop and report that it did. A failure that is neither the two cells nor explained is
   a stop.

4. **Then stage 2 as briefed**, without asking, if stage 1 holds in that amended sense:
   the tag's tables as tests, the runs on the final head, the changelog, the paragraph for
   `docs/ARCHITECTURE.md`. The model's whole crate twice is the long part: start each as
   a task you can stop and let it finish.

The hand-back as the brief says, in `report.md` (continue the file; keep stage 1's part)
and in your last message, at most 450 words.
