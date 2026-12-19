# chamferabout1, stage 1b: the same tables on the doubt-digits trial, the class by its list, and the body check measured (message to the agy engineer), 2026-12-19 (decision N-521)

Your stage 1 changed what this work is. The chain is not the cause (my
brief's reading, refuted by your probes): on a convex arc with Size at
or over its radius the cutter crosses itself, the mesh Boolean fails
without a word, and an **open mesh with none of the picked edges
bevelled is shown as the part**, with a figure (72 of 126 cells). And
on a face that curves across the bevel the rail is placed in the
tangent plane, the bevel is short, and the doubt does not know
(38 of 69). No tracked part and no demo builds a Chamfer from triangles
today.

Still a measurement: no source kept, nothing committed.

## What I mean to rule, and what must be measured before I do

- **(A) A finish built from triangles is shown only if it is a body:**
  closed and manifold, inside the mesh Boolean's volume check, and each
  picked chain no longer on it. Otherwise no part is shown and the row
  fails with its sentence. It refuses on what it measured.
- **(B) Where a face curves across the bevel the part is still built
  and its doubt is widened to hold** (your option ii-b: 0 right cells
  lost), not refused (your option iii loses 31 right cells for a
  threshold).
- Both must sit on `aboutdigits1`, which changes `finish.rs`,
  `finish_spread.rs`, `digits.rs`, `display.rs` and `mesh_engine.rs` and
  already allows, in the doubt, for the material a finish changed. Its
  round 4 is whole and in review. **I have put your worktree on its
  trial with today's `main`, detached at `18ea0829`**
  (`git status` will say "HEAD detached"; that is meant). Do not switch
  branches; do not commit.

## What I need, as tables (in your report folder, names `stage1b_*`)

1. **`stage1b_chain.tsv`, `stage1b_curved.tsv`:** your Tables 1 and 2
   again on this base, same cells, same verdicts, with a column for the
   verdict on `main`. Counts moved, by group. In particular: how many
   of the 25 and the 38 "outside its doubt" cells are now inside it, and
   whether any of the 72 "other part" cells is now refused.
2. **`stage1b_arms.tsv`: the class by its list.** Every arm of the
   triangle route in `crates/engine/src/mesh_engine.rs` that builds a
   mesh (each `Solid::…`): what checks its result (closed, manifold, the
   Boolean's volume check, bounds only, nothing), with file and line.
   Fillet shares the Chamfer's arm.
3. **`stage1b_fillet.tsv`:** Table 1's eight stocks with a Fillet in
   place of the Chamfer (radius under, at and over the neighbouring
   radius; the same picks), and Table 2's curved groups with a Fillet:
   the same columns and verdicts. And one probe for each other arm of
   table 2 that has no closure check, if you can make it produce an
   open mesh.
4. **`stage1b_checkA.tsv`: (A) as an uncommitted change on this base.**
   Over the cells of tables 1 and 2 and the Fillet table; over every
   Chamfer and Fillet row of the tracked parts
   (`git ls-files '*.solid'`), built once on the triangle route
   (`MeshEngine::mesh_only()`) and once as the app builds them; and
   over the demo fixtures. Per cell: before, after, the sentence said.
   Counts: other part → failed; **right → failed (must be 0)**; right →
   right with the same figure. Save the change as `checkA.diff` in your
   folder and put the worktree back (`git checkout -- <each file>`);
   `git status --short` empty at the end.
5. **`stage1b_sweep.tsv`:** the bent Sweep's own stock, no Chamfer: the
   true volume, the built one, the written figure and its doubt, on
   this base. Is the written figure outside its doubt?

## Stop and report instead of deciding

- (A) cannot be made without refusing a cell that is right.
- A tracked part or a demo fixture changes its figure or fails under (A).

## Hand back

`report1b.md` in your folder and your last message the same text: the
five tables with their counts; (A)'s change described by function and
line; what you did not run; `git status --short` (empty) and
`git log --oneline -1`. Times from `date`.

**Run every command in the foreground and wait for it in the same
turn; no background tasks at all.** If a command is refused by your
permission mode, do not end the turn on it: note it in `progress.md`
and do the step another way, or leave it out and list it. Read nothing
outside your worktree and your report folder with your file tool. The
rules at the end of your brief bind you as before.
