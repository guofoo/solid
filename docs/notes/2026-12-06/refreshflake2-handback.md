# `refreshflake2`: standing still at `d5f4a9bd`, its runs owed (received 06:29)

On `refreshflake2-brief.md` (rulings S1 to S6). Told at 06:27 to stand still for the
release check of v0.34.1.

## The hand-back, as received

Standing still at d5f4a9bd (branch refreshflake2, worktree /Users/edwardtan/git/solid-new/.worktrees/v018), waiting for "go on". Can this be merged: No, because these runs are still owed:
- The full order tables (14 rounds) on d5f4a9bd. They last passed at 28d6d4d4, before the S4 change.
- The whole app test crate on d5f4a9bd. On 28d6d4d4 it passed: 936 + 2 + 5 tests, 0 failed. No test expectation was changed.
- The 11 demos that fail a feature: v0.6, v0.7, v0.10, v0.11, v0.14, v0.15, v0.16, v0.17, v0.22, v0.23, v0.24.
- The two reviewer files (copies) on the hidden window. The script is ready at /private/tmp/claude-501/s/283008210176/scratchpad/refreshflake2/window.py; the release app still has to be built.

Commits: 28d6d4d4 (S1, S2, S3, S5), d5f4a9bd (S4).

Results so far:
- S1: Each failing part keeps its latest sentence for the current revision (history::Sayings: its history's sentence, or its raw failures until a history covers it). The status is rebuilt from those sentences in publish_notices at each take that changes the window, in the tree's order of parts, with each part's waiting count read from the tree. A sentence another part already said joins the one before it, so no sentence is said twice. In the two-part rounds every order settles on "Size 15 mm. Chamfer 1 failed and is left out. Every other feature of Part 1 is built. Chamfer 2 failed and is left out. Every other feature of Part 2 is built".
- S2: The suspected fault is real. In the two-first-solids round, Plane 1, which waits for Extrude 1, was answered with "Extrude 4 failed. 11 features wait for it"; the tree showed 12 rows waiting for Extrude 1, and the status never named Extrude 1. one_wait_summary, the single wait-summary slot and refresh_wait_count are removed.
- S3: Rounds with one history get 11 orders, two histories 14, three histories 16. Fourteen rounds in all; all held at 28d6d4d4.
- S4, cost over the same 28 two-part rounds:
  - Takes that changed the window: 634 before, 659 after.
  - Walks of the document to say the failures: 66 before, 28 after (one pass over the parts per revision).
  - Walks the tree's rows made: 87 before, 87 after.
  - The repair now reads only the failing rows: 3176 looks in all.
- Repairs taken out:
  - S1 out (the program at 1163069b): the bracket and a box gives 16 faults in 14 orders, two brackets 14 in 14.
  - S2 out (a waiting row counted under its own part): the first solid beside a box gives 14 in 14, two first solids 14 in 14.
- S5: The edges-open round is taken out. It held that a failure inside a body shown as a part of its own is named once; the rolled-back round reaches that same case the way a person does.

## The architect's reading

- **S2's suspected fault was real and worse than the reviewer guessed**: with two first
  solids failing, a row waiting for one part was answered with the other part's summary
  and the status never named the first failure. That is a failure left unsaid in a case
  a person can make (two parts whose first feature fails): it joins the changelog's
  known problems for v0.34.1 with these words.
- It waits for "go on" (after the release check), then its owed runs, then a reviewer
  who wrote none of it (review AD's reviewer wrote the one-message gate it grew from and
  none of the repair: it may read it).
