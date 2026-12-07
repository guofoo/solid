# `step3`: after review AH, the merge of `main` and a finding of its own (in hand by 18:08; head `8db2deb3`)

From the engineer of `step3` (`a16659858ed7c886b`, `.worktrees/v019`), sent at 17:56 the
review's result, the merge of `main` and review AH's three items
(`review-ah-step3.md`).

**Can this be merged: No.** I stopped partway through the round, as you asked, because of
a finding of my own; it is below.

**Merge:** `8db2deb3`, main merged into step3. Only tools/gate/volumes.txt conflicted. I
kept main's seven lines and my three, as each side recorded them, with nothing
re-recorded. CHANGELOG.md merged on its own and keeps every section. Nothing under
vendor/ changed.

**Volumes on the merged tree:** "39 bodies compared, 0 not compared, all as recorded"
(log r5-volumes.log).

**Finding, item 2(b):** the table's cell and the document are the same geometry; the only
difference is where the part is placed, and the kernel's answer changes with placement.
- I checked this with a test in my private copy, not committed; it is kept as
  r5-routes-test.diff.
- I built boss 15 on the 10 degree slanted wall by both routes: the table's construction,
  and the document's (primitives, Y up).
- Moving or turning the table's own body before the fillet changes the outcome:

| Body | R1 | R2 | R3 |
| --- | --- | --- | --- |
| Table, as built | refused | refused | refused |
| Table, moved by (7, -5, 11) | refused | refused | builds |
| Table, turned 90 degrees about z | builds | refused | refused |
| Table, turned -90 degrees about x | builds | refused | builds |
| Document's route | builds | refused | builds |

- Every refusal is the same "Fillet Merge Failure: Result Is Not A Closed Manifold Solid".
- Boss 10 R1 builds in all 5.
- The figures are identical with main's kernel (5309ecaf), so step3 did not cause this.
- Logs: r5-routes2.log (branch) and r5-routes-main.log (main).

**Not done yet, waiting on your ruling:** the changelog lines (a) and (b), and the known
item for C5R3; the narrower allowance in the table; the six runs on the merged head.

Head: `8db2deb3`, tree clean. Logs in `step3/` in the scratchpad.

## The architect's ruling (18:08; decision N-152)

- The volumes table on the merged tree is as recorded with both sides' lines: accepted
  (N-085: seven lines of `exact2a`'s, three of `step3`'s, none touched by both).
- The finding is the kernel's and older than this branch: **fault 8**, an ignored test
  beside the others (the one body in five placements, one answer asserted at each
  radius), as a commit of its own that I read; the changelog says it as a designer meets
  it; not repaired in this batch. Then the three items and the six runs as asked.
