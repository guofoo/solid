Clean for the product change: the repair (`Reference::needs_body` with `Tool`) is right by hand, and I confirmed no loss of work and no wrong part or number. But the table cannot be trusted to hold the class. With each of the third pass's three faults put back, it catches one (finding 4) and passes with the other two (findings 3 and 9). It also passes when a moved part jumps 30 mm on Delete.

# Review L: delete4 (commit deed38dc), read and run before merge

Clock: start 22:30:24 PST, end 22:37:30 PST (read with `date`). Worktree /Users/edwardtan/git/solid-new/.worktrees/v018, clean at the end; no app started. Probes are in `probes-delete/`:

- `l_delete.rs`, `l_vacuous.rs`, `l_heading.rs`: the throw-away tests.
- `installed-probes.diff`: everything I added to `delete_table.rs` and then removed.
- `mutations.md`: what was put back each time.

## The repair, by hand

The 11 cells' case is a Cut inside a Boolean's tool, deleted. My boxes are all centred: base 40, slab 20, maker 6.

| Case | The bar | What goes | Volume, before → after | Hand figure | Undo |
|---|---|---|---|---|---|
| Inner Cut deleted, tool of an outer Cut | does not ask | Cut 1 and its tool Box 3 | 56,216 → 56,000 | 64000 − 20³ = 56,000 | same bytes |
| One step to the side: the tool is an Intersect's operand | as above | as above | 7,784 → 8,000 | 20³ = 8,000 | same bytes |
| The tool's only feature is a Fillet, deleted | does not ask | Fillet 1 | 56,004.292 → 56,000 | 56,000 | same bytes |
| The tool is a bare primitive, deleted | asks, names Cut 1 | both | — | Box 1 left at 64,000 | same bytes |
| "Delete … only" on the inner Cut | not offered (no "only" label) | same rows as without it | same | same | same bytes |

Observation: when the inner Cut is deleted, the receipt ("Removed Cut 1 with its tool Box 3. Box 2 stays") does not say that Cut 2 now cuts more. That is as the changelog intends; it is not a fault.

## Is the table what it says?

1. **Most cells build nothing real. CONFIRMED.**
   - The cells' references are synthetic: faces named with the role "side", and finishes picked at (0, 0, 0).
   - Before anything is deleted, 67 of the 98 buildable cells' own rows already fail or wait. For example, Stock's Fillet says "edge no longer at the stored point", every Sketch owner waits on "the side of Box 1 is gone", and so do Face, EdgeEnd and CylinderEnd.
   - Another 26 cells' rows (sketches and planes) are in no part's history at all.
   - Only the Seed cell and 5 of the 6 Tool cells build their row.
   - The history check ("nothing waits for a row that did not fail on its own") passes any row that fails by itself, so for those cells it can tell nothing.
2. **"Nothing that stays has moved" reads stored placements (`world_matrix`), not built bodies. CONFIRMED.**
   - Every feature in every route sits at the identity placement.
   - Mutation M4: `splice_source` keeps the child's own placement, so a part whose top Cut was moved to x = 30 and 30° jumps back to the origin when that Cut is deleted (probe L4).
   - With M4 in, the table passes. So do all 110 model library tests and the `delete_only_states`, `delete_references` and `delete_with_dependents` tests.
   - A body or Hole moved by a changed datum, as in finding 4, cannot be seen by this assertion at all.
3. **The check "keeps a reference to a row that went" uses `references_of`, the same list the planner reads.** It is circular. What actually catches a fault is each entry's `Expect` (goes or stays), which is set by hand per entry and the same on every route.
4. **"What went equals what the bar named"** compares the observed removals with `plan.rows`. That is observed, and right as far as it goes.
5. **"Same bytes after one Undo"** is observed and real.
6. **The table only ever deletes the route's Cut, or the plane.** It never deletes a row with its own sketches (Loft, Sweep), and never an Intersect, so findings 3 and 9 are out of its reach by construction.

## Putting the faults back (each reverted after)

| Put back | The table | A control test |
|---|---|---|
| Finding 4: the radial end is looked for on the stock chain only | **fails**, 2 cells (CylinderEnd by ToolBranch and ToolBranchTwoDeep, through Expect::Goes) | — |
| Finding 3: the receipt without the row's own sketches | **passes** | `delete_references` fails |
| Finding 9: the projection re-pointed to the stock | **passes** | `an_inner_operands_projected_edge…` fails |
| The branch's repair undone | fails, 11 cells, as the author says | — |
| M4: placement not composed | **passes** | nothing in model tests fails |

**It catches 1 of the 3 faults.**

## The ten cells that cannot be built

- **Seed by ToolBranch: buildable by hand.** Mirror the inner Cut before the outer Cut uses the Mirror as its tool. Deleting the inner Cut:
  - The bar asks and names Mirror 1.
  - Cut 1, Box 3 and Mirror 1 go.
  - The outer Cut keeps the slab: 63,027 → 63,000 (hand 64000 − 1000).
  - Undo gives the same bytes.

  So the table's builder is the limit here, not the document. Its reason, "not the last of its history", comes only from its order of building.
- **Seed by FinishBetween** (a Mirror of the Fillet over the deleted Cut): the document refuses to make it (`mirror_with_mode` returns None), so in that form it truly cannot be built.
- **PlaneLink on 5 routes:** a reference plane is only ever deleted directly, so I accept these.

## Routes and entries the lists lack (built, deleted, observed, Undo)

Consistent in every case: what was named is what went, no reference is left dangling, and Undo gives the same bytes.

- **A pattern of a Mirror of a Cut, deleting the Cut:** names Mirror 1 and Linear Pattern 1. 63,872 → 64,000.
- **A suppressed Fillet between, with a sketch on the maker's face:** the sketch is named and goes.
- **Deleting the original after a Duplicate:** the copy stays at 63,968.
- **A moved part with its top Cut deleted:** the base keeps x = 30 and 30°.
- **The whole part by its heading (Shift+Delete) while Part 2's sketch is attached to it and projects its edge:** asks, naming the Extrude and the Sketch in Part 2, "That is all of Part 2"; all of them go.
- **Not run:**
  - A rolled-back row.
  - A Hole on a round face whose end a pattern's copy makes.
  - The hidden window. Everything here was through the document; the window's Delete was checked on main by review K.

## Verdict on the table

It holds the routes to the rows it builds by membership: what goes and what stays, what was named, and the bytes after Undo. It does not hold the class N-100 names, for three reasons:

- Its geometry is mostly broken before the delete.
- "Moved" is read from stored placements that never vary.
- Its reference check is the planner's own list.

To be trusted, it needs three things:

- Cells built from real picks (lasting names taken from built bodies, finishes on real edges), with every row built before the delete.
- "Moved" measured on built bodies, with routes that include a moved part.
- Entries that delete a Loft or Sweep and an Intersect.
