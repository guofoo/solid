# Faults put back, for `delete_table.rs`

Each line is a known fault restored by a small change. The table must fail on the cells named,
run with `DELETE_TABLE_CELLS='<cells>' cargo test --release --offline -p solid-model --test delete_table`.
`file :: old => new` is the change (the first match). Revert after each.

| Id | The fault (where it was found) | Change | Cells that must fail | Result (2026-12-04, run twice, the second at 02:00 on the table as committed) |
|---|---|---|---|---|
| T2 | A tool's subtree not taken with its Cut: a filleted cutter's box stays or goes unnamed (review I, second pass, 2) | `crates/model/src/document/delete_plan.rs :: tree.extend(self.inputs_of(row).into_iter().map(\|i\| i.id));\n                    } => }` (only the first match: the tool's own subtree) | `by FilletedCutter, StoodOn` | caught, 4 cells (Seed, Attachment, PlaneSupport, CylinderEnd by FilletedCutter, StoodOn, All) |
| T9 | What stays does not keep its place: an Intersect's operand moves (second pass, 9) | `delete_plan.rs :: (item.position, item.rotation) = pose; => let _ = pose;` | `by IntersectTop, First` | caught, 1 cell (Stock by IntersectTop, First, All) |
| T11 | A radial Hole's end not looked for (second pass, 11) | `delete_plan.rs :: out.push((Reference::CylinderEnd, row)); => let _ = row;` | `CylinderEnd by` | caught, 17 cells |
| T13 | A projection through a finish that goes not re-pointed (second pass, 13) | `finish.rs :: if *target == Some(id) { *target = Some(survivor(slot)); } => {}` | `Projection by FinishBetween, Between` | caught, 1 cell (Projection by FinishBetween, Between, All; with `Projection by` also Projection by IntersectTop, StoodOn, All) |
| T14 | An edge's end faces not read (second pass, 14) | `delete_plan.rs :: if name.faces.len() >= 2 { => if false {` | `EdgeEnd by` | caught, 2 cells (EdgeEnd by UnionTop, StoodOn and Maker, All) |
| T15 | A row with its own sketch selected refused (second pass, 15) | `deletion.rs :: if plan.asks() { return Err(refusal); } => return Err(refusal);` | `Extrude with its own sketch` | caught, 1 cell |
| U3 | A receipt without the row's own sketches (third pass, 3) | `deletion.rs :: objects.push(match under.as_slice() { => objects.push(name.clone()); drop(match under.as_slice() {` | `Loft` | caught, 2 cells (Loft, Sweep) |
| U4 | A radial end on the stock chain only (third pass, 4) | `delete_plan.rs :: below.extend(self.inputs_of(row).into_iter().map(\|i\| i.id)); => below.extend(self.item(row).and_then(\|i\| i.stock_input()));` | `CylinderEnd by ToolBranch` | caught, 2 cells (CylinderEnd by ToolBranch, StoodOn and Maker, All) |
| U9 | A projection re-pointed to the stock, not the operand that makes the edge (third pass, 9) | `finish.rs :: if *target == Some(id) { *target = Some(survivor(slot)); } => if *target == Some(id) { *target = Some(source); }` | `Projection by IntersectTop, StoodOn` | caught, 1 cell (Projection by IntersectTop, StoodOn, All) |
| L4 | A moved part jumps when its top Cut goes (review L) | `finish.rs :: let (p, r) = compose_placements((m.position, m.rotation), (child.position, child.rotation)); => let (p, r) = (child.position, child.rotation);` | `by StockChain, StoodOn` | caught, 4 cells (Tool, All; Attachment, PlaneSupport, Projection, Only; by StockChain, StoodOn) |
| D4 | A Cut's tool read as gone when a feature inside it is taken out (found by the table in delete4) | `delete_plan.rs :: Self::Stock \| Self::Tool \| => Self::Stock \|` | `by ToolBranch, StoodOn` | caught, 4 cells (Stock, Tool, PlaneSupport, CylinderEnd by ToolBranch, StoodOn, All) |
| T12 | A "(fixed)" sketch keeps a deleted body as its owner (second pass, 12) | not in this table: a "(fixed)" sketch needs a face that cannot be named, which a document built from named primitives does not have; `delete_plan.rs`'s unit test `a_fixed_sketch_on_a_body_that_goes_...` holds it | — | — |

Each was run with only its cells (`DELETE_TABLE_CELLS`), on the finished table, nothing set aside:
all ten that the table can reach are caught; T12 is held by the unit test in `delete_plan.rs`.
No cell is listed as failing (`FAILING` is empty), and the table passes whole with every fault
taken out again.

T13 and U9 are reached since the FinishBetween route's finish rounds the edge between two of
the maker's own faces (built exactly, so the part's edges project) and the IntersectTop route's
maker is a box turned on its edge (so the Intersect has an edge the maker alone made, whose
projection must follow the operand when the Intersect goes). The Projection cell puts a point
3 mm off the projected line with a dimension to it.
