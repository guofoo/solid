Clean: no loss of work, and no wrong part or number confirmed in Delete. The one product repair (`needs_body` with `Tool`) and the nine cells' account both check out by hand.

The table can now be trusted for the class, with one blind spot. **By my own hand it catches 13 of 14 faults put back**: all 11 listed, with the same cell counts as the author's, and 2 of my 3. The third, a receipt one row short, is caught on the planned path in 1 cell; on the unasked path no cell I ran reaches it.

The blind spot: a feature that stays and moves inside its part. A radial Hole moved 4 mm, or 0.05 mm, along a cylinder gives the same volume and the same bounds, so the table cannot see it.

# Review L: delete4, the rebuilt table (head a78b3c7a)

- **Clock:** start 02:01:29 PST; the end is in the last line.
- **Worktree:** /Users/edwardtan/git/solid-new/.worktrees/v018, clean at the end.
- **Probes**, in `probes-delete/r2/`:
  - `mutate.py` and the `m-*.log` files: the faults put back;
  - `l_delete_probe_extra.rs` and `l_delete_probe.rs`: the table's own code with my probes added;
  - `full-table.log`: the whole table, run in a separate copy and target;
  - `nine.log`, `probe.log`, `model-suite.log`.

## My five findings about the old table, against the new one

1. **Cells that built nothing real: repaired.** Before the delete, a cell must have every row of every part's history and every sketch and plane building with no failure (`failed()`), or it fails.
2. **"Nothing moved" read from stored placements: repaired in part.**
   - It is now measured on built bodies: each part's volume, and its bounds in the world from the mesh's own vertices.
   - Every row has a move and a turn of its own.
   - A body moved by 0.01 mm or turned by one degree is caught: my fault O1, a released body turned by 1°, fails 15 cells.
   - **But a feature that stays and moves inside a part is not seen.** A radial Hole of Ø4 in a 24 × 40 cylinder, moved 4 mm along the axis, or 0.05 mm, gives the same volume and the same bounds; the table's own `close()` says the two are equal (`probe.log`). That is the class of the third pass's finding 4: there the volume changed too, but a pure move would not change it.
   - A vertex-by-vertex comparison, or the surviving Hole's axis measured on the built body, would hold it.
3. **The circular check of dangling references: gone.** What goes is a hand table (`goes()`), and nothing is read from the planner.
4. **Only the route's Cut deleted: repaired.**
   - Five positions are deleted: the row stood on, the row standing, the row between (a finish or an outer Cut), the maker, and the part's first feature.
   - Nine routes, including Union and Intersect on top and a filleted cutter.
   - Owners deleted with their sketches: Loft, Sweep, and an Extrude with its sketch selected.
5. **Cells that cannot be built:** 141 of 318.
   - The document refuses 20: "repeats only the last feature".
   - 37 have no row between.
   - 84 are not made by the builder:
     - 44: First, taken for the Stock entry alone;
     - 30: EdgeEnd, "no edge ends on a face the maker made";
     - 5: no maker edge to project;
     - 5: no maker edge, on FilletedCutter.
   - The five I would most want built:
     - **(a) Seed by ToolBranch.** A Mirror of the inner Cut made before the outer Cut uses it. I built it by hand in my first review, and it behaves right. The table counts it as refused by the document, which it is not.
     - **(b) EdgeEnd on StockChain and ToolBranch.** The edge-end class of the second pass's finding 14 is built only on UnionTop.
     - **(c) CylinderEnd at First.** The part's first feature deleted with a radial Hole measured from its end.
     - **(d) Attachment and Projection at First.** A sketch on, or projecting, the base deleted with the part.
     - **(e) Face and Projection on FilletedCutter.**

## The faults put back, by my hand

Each run used `DELETE_TABLE_CELLS` for its cells and was reverted after.

| Fault | What failed |
|---|---|
| T2 | caught, 4 |
| T9 | caught, 1 |
| T11 | caught, 17 |
| T13 | caught, 1 |
| T14 | caught, 2 |
| T15 | caught, 1 |
| U3 | caught, 2 |
| U4 | caught, 2 |
| U9 | caught, 1 |
| L4 | caught, 4 |
| D4 | caught, 4 |
| **O1** (mine): a released body turned by 1° (`splice_source`) | caught, 15 |
| **O2** (mine): a row left waiting for a row that went (the planner ignores a Seed reference, so the Mirror stays) | caught, 6 |
| **O3** (mine): a receipt one row short, on the unasked path (`deletion.rs`, "Deleted …") | **not caught**: none of the cells run (StoodOn, Maker, Loft, Sweep) reaches that path with two or more rows |
| **O3**, on the planned path (`delete_planned`'s list) | caught in 1 cell: the Extrude with its own sketch, "Deleted 2 rows: Extrude 1" |

On the planned path elsewhere, the bar's question names every row beforehand, and the table accepts that.

## The nine cells' repair: "the comparison was wrong, not Delete"

**True.** Stock by StockChain, StoodOn, All, by hand:

- Delete the Cut. The receipt reads "Removed Cut 1 with its tool Box 1. Cylinder 1 stays".
- The surviving part measures 18,091.566184. The closed form is πR²h less the ring the rim's fillet removes, 2π·(R − a(10 − 3π)/(3(4 − π)))·a²(1 − π/4), with R = 12, h = 40, a = 0.5: also 18,091.566184.
- I built my own body: a cylinder at the base's world place from before the delete, with the fillet of 0.5 on the upper rim. Its bounds agree with Delete's to 3.9e-7 mm.
- The same body with the fillet on the lower rim: the volume is equal, and the bounds are 7.85e-2 off. That is the 0.078 the nine cells had.

The comparison was not weakened: the tolerance is still 1e-3 mm on bounds and 1e-6 relative on volume. But as shown above it cannot see a Hole moved inside its part by 4 mm, or by 0.05 mm.

## The oracle

The oracle is the same route built without what went. It shares the builder, and on IntersectTop, First it shares `compose_placements`: the oracle places the operand with that function, and so does the product's release of an Intersect's operand.

If that function turned a body wrongly, Delete and the oracle would agree, and no hand figure guards the bounds (the volume does not change under a placement). Read from the code; not run.

## The Chamfer of 0.1 that reads 20.86 below

**FinishBetween, Face entry:**

- The Chamfer is built only approximately ("the exact kernel could not verify this shape").
- The mesh holds 15,978.010; the plain cut, exact, is 15,998.858.
- The window would write "16000": the value 15,969.17 ± 44.95.
- The truth, about 15,998.76 (the plain cut less about 0.1), is inside that bound and rounds to the written 16000.

So this is not a wrong number, but the figure is coarse.

On every other route the 0.1 Chamfer is exact and removes 0.03 to 0.15. The PatternCopy case does not fit: "A 0.1 mm chamfer does not fit".

## Time

- **The table alone,** in the separate copy: 413 s of test time on one thread (wall 579 s including its build; 1072 s user CPU with the build).
- **The model's whole suite with the table** (`cargo test --release --offline -p solid-model`, including its build): 705 passed, 0 failed, across 67 test binaries. Wall 1551 s; CPU 2222 s user and 35 s system. The machine's load average was 10 to 22 throughout.

## Not run

- O3 on any cell that deletes unasked with two or more rows (none found).
- A fault in `compose_placements` (the shared function).
- A vertex-level check of a surviving Hole's place through Delete.
- The window.

Clock: start 02:01:29 PST, end 02:41:10 PST.
