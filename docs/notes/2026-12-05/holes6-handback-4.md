# holes6 after the second replay: the engineer's hand-back (fourth), and the architect's reading

Branch `holes6`, worktree `.worktrees/v017`, head `1255dc7b` (commits `3cc36cd3`,
`09b84d70`, the merge of `main` `a676599e` with `kernel1` in it, `7ccc3063`,
`1255dc7b`). The Codex engineer (session `01a24525-42ef-7441-9e49-3397d7c7863f`), from
`holes6-followup-3.md`, 08:48 to 09:45.

## The engineer's message, as it came

> Can this be merged: Yes. All three replay presses saved Circular Pattern 1 and reported “6 of 12 holes cut.”
> 
> **G2.** While display was pending or had returned its first answer, the source worker freshly built untagged Row 5 and returned “makes nothing: its copy, Hole copy 2 …”. After the final answer, a cached omission gave the same worker Hole 3 alone, which built successfully.
> 
> Linear Pattern, Circular Pattern and Mirror now use measured stock and repeat every nominal drill. All 27 command × cut-state × timing cells passed. Removing the repair failed 18. At zero cuts, “Hole: the drill lands off the part …” or an unwanted row became “Circular Pattern was not made: Row 5 cuts no hole. The mirrored copy lands off the part …”.
> 
> **G1.** `publish_build_notices` reports each row once. Across 47,875 status checks, no sentence repeated and joined messages had stops. Removing the repair failed 6/6 targeted statuses. “Row 5 failed … Row 5: …” became one report. “The saved pick needs a replacement” appears once, retaining the repair advice.
> 
> “Begins inside … 0.009143164 mm below” became “meets the round face at a different angle from the seed”. One writer changed “0.000100000 mm” to “0.0001 mm” and “turned 0.001°” to “turned 0.0005°”.
> 
> Commits: `3cc36cd3`, `09b84d70`, `a676599e`, `7ccc3063`, `1255dc7b`. Main brought kernel `072e72d9`. Only CHANGELOG conflicted. Both entries survived.
> 
> 113 targets built. Engine 442 passed, model 90 passed (3,740 Hole cells), app 914 passed, four ignored. Volumes 39/39 matched. Demos 34/34 passed. Independent reread remains.

## The architect's reading (09:46)

- G2's cause is a real one and not a timing patch: the pattern's source stage asked a
  worker for the row's body by two routes (a fresh untagged build, which fails the
  row; a cached one that left the failed copy out, which builds). One route now, on
  measured stock, for the three commands that have a source stage; the timing table
  holds the display worker and uses its real replies (27 cells, 18 fail with the
  repair out).
- A change of behaviour to have checked against a hand figure: a pattern of a row that
  cut some of its holes "repeats every nominal drill" (6 of 12 on the reviewer's part).
- G1 as an invariant over 47,875 statuses.
- `main` with the kernel's repair is merged in; only the changelog conflicted. Two
  Hole test files changed in this round: the reviewer says what and why.
- Goes to reviewer R for a read of what changed (`review-r-replay3-brief.md`).
