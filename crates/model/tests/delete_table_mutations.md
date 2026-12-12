# Faults put back, for `delete_table.rs`

Each line is a known fault restored by a small change. The table must fail on the cells named,
run with `DELETE_TABLE_CELLS='<cells>' cargo test --release --offline -p solid-model --test delete_table`.
`file :: old => new` is the change (the first match). Revert after each.

| Id | The fault (where it was found) | Change | Cells that must fail | Result (2026-12-04, 04:32, every fault on the table as committed in delete6) |
|---|---|---|---|---|
| T2 | A tool's subtree not taken with its Cut: a filleted cutter's box stays or goes unnamed (review I, second pass, 2) | `crates/model/src/document/delete_plan.rs :: tree.extend(self.inputs_of(row).into_iter().map(\|i\| i.id));\n                    } => }` (only the first match: the tool's own subtree) | `by FilletedCutter, StoodOn` | caught, 4 cells (Seed, Attachment, PlaneSupport, CylinderEnd by FilletedCutter, StoodOn, All) |
| T9 | What stays does not keep its place: an Intersect's operand moves (second pass, 9) | `delete_plan.rs :: (item.position, item.rotation) = pose; => let _ = pose;` | `by IntersectTop, First` | caught, 3 cells (Stock, Attachment and Projection by IntersectTop, First, All) |
| T11 | A radial Hole's end not looked for (second pass, 11) | `delete_plan.rs :: out.push((Reference::CylinderEnd, row)); => let _ = row;` | `CylinderEnd by` | caught, 17 cells |
| T13 | A projection through a finish that goes not re-pointed (second pass, 13) | `attachment.rs :: if let Some(n) = to(Reference::Projection, *t, name(slot)) { *t = n; } => let _ = (t, slot);` (since delete6 every support is re-pointed by `Item::repoint_supports`) | `Projection by FinishBetween, Between` | caught, 1 cell (Projection by FinishBetween, Between, All; with `Projection by` also Projection by IntersectTop, StoodOn, All) |
| T14 | An edge's end faces not read (second pass, 14) | withdrawn by N-142: that an end's maker going does not hold the row is now the rule (the ends are no longer read by `named_items`); the table asserts the bar against the build in every cell instead | `EdgeEnd by` | not a fault since N-142 |
| T15 | A row with its own sketch selected refused (second pass, 15) | `deletion.rs :: if plan.asks() { return Err(refusal); } => return Err(refusal);` | `Extrude with its own sketch` | caught, 1 cell |
| U3 | A receipt without the row's own sketches (third pass, 3) | `deletion.rs :: objects.push(match under.as_slice() { => objects.push(name.clone()); drop(match under.as_slice() {` | `Loft` | caught, 2 cells (Loft, Sweep) |
| U4 | A radial end on the stock chain only (third pass, 4) | `delete_plan.rs :: below.extend(self.inputs_of(row).into_iter().map(\|i\| i.id)); => below.extend(self.item(row).and_then(\|i\| i.stock_input()));` | `CylinderEnd by ToolBranch` | caught, 2 cells (CylinderEnd by ToolBranch, StoodOn and Maker, All) |
| U9 | A projection re-pointed to the stock, not the operand that makes the edge (third pass, 9) | `finish.rs :: self.surviving_operand(id, name, &\|r\| r == id).unwrap_or(source) => { let _ = name; source }` (every support re-pointed to the stock, not the operand: `surviving_operand` since delete6) | `Projection by IntersectTop, StoodOn` | caught, 1 cell (Projection by IntersectTop, StoodOn, All) |
| L4 | A moved part jumps when its top Cut goes (review L) | `finish.rs :: let (p, r) = compose_placements((m.position, m.rotation), (child.position, child.rotation)); => let (p, r) = (child.position, child.rotation);` | `by StockChain, StoodOn` | caught, 4 cells (Tool, All; Attachment, PlaneSupport, Projection, Only; by StockChain, StoodOn) |
| D4 | A Cut's tool read as gone when a feature inside it is taken out (found by the table in delete4) | `delete_plan.rs :: Self::Stock \| Self::Tool \| => Self::Stock \|` | `by ToolBranch, StoodOn` | caught, 4 cells (Stock, Tool, PlaneSupport, CylinderEnd by ToolBranch, StoodOn, All) |
| H1 | A Hole that stays moves 0.05 mm inside its part on Delete (review L, second round: the blind spot) | `finish.rs :: (in splice_source's loop) after if let Some(kind) = repointed.get(&item.id) { item.kind = kind.clone(); } add if let Kind::Hole { at, .. } = &mut item.kind { at.point[0] += 0.05; }` | `Stock by` | caught, 15 cells (every Stock cell whose Hole stays, on the four routes that have it: by its part's centre of mass, and by hand where the Fillet goes) |
| H2 | The same Hole moved 4 mm | as H1, with `at.point[0] -= 4.` | `Stock by` | caught, 15 cells |
| O3 | A receipt one row short on the path with no question (review L, second round, O3) | `deletion.rs :: messages.push(format!("Deleted {}", objects.join(", "))); =>` the list without its last name | `Two sketches selected together` | caught, 1 cell ("Sketch 2 went unnamed") |
| CP | `compose_placements`, which Delete and the oracle share, composes in the wrong order (review L, second round) | `crates/engine/src/placement.rs :: placement_matrix(outer.0, outer.1), placement_matrix(inner.0, inner.1), =>` the two swapped | `by IntersectTop, First` | caught, 3 cells (Stock by IntersectTop, First, against the operand's place worked out by hand; Attachment and Projection by IntersectTop, First) |
| F1 | A face a Fillet's round face had split is not found whole again when the Fillet is deleted (found by the table in delete6) | `crates/engine/src/bindings.rs :: if hits.0.is_none() && !name.ends.is_empty() && name.ends.iter().flatten().all(\|f\| name.faces.contains(f)) { => if false {` | `Stock by` | caught, 4 cells (Stock by StockChain, ToolBranch, FinishBetween and IntersectTop, Standing, All) |
| F2 | A sketch on an Intersect's other body deleted with the part's first feature (found by the table in delete6) | `delete_plan.rs :: if kept.contains(&(kind, other)) && !lost.contains(&(kind, other)) { return false; } => let _ = (&kept, &lost);` | `Attachment by IntersectTop, First\|Projection by IntersectTop, First` | caught, 2 cells (Attachment and Projection by IntersectTop, First, All) |
| T12 | A "(fixed)" sketch keeps a deleted body as its owner (second pass, 12) | not in this table: a "(fixed)" sketch needs a face that cannot be named, which a document built from named primitives does not have; `delete_plan.rs`'s unit test `a_fixed_sketch_on_a_body_that_goes_...` holds it | — | — |

Each was run with only its cells (`DELETE_TABLE_CELLS`), on the finished table: all sixteen
that the table can reach are caught; T12 is held by the unit test in `delete_plan.rs`. No cell
is listed as failing.

The smallest move the comparison sees: a part's centre of mass is held to 1e-7 mm (the largest
difference shown by a cell that passes is 1.6e-12 mm), so a feature of volume v in a part of
volume V is seen moved by 1e-7 V / v: the Stock Hole (226.2 mm3 in a part of 17,865 mm3) by
8e-6 mm. The second moments are held to 1e-7 of the largest (largest shown, 2.7e-8).

T13 and U9 are reached since the FinishBetween route's finish rounds the edge between two of
the maker's own faces (built exactly, so the part's edges project) and the IntersectTop route's
maker is a box turned on its edge (so the Intersect has an edge the maker alone made, whose
projection must follow the operand when the Intersect goes). The Projection cell puts a point
3 mm off the projected line with a dimension to it.
