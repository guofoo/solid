# dimvalue1, the piece of N-389 (the table's kind and name written by hand; the merge of main): hand-back of the Opus engineer, 2026-12-15, 17:05

Kept as it came. Ruled in decision N-391.

---

dimvalue1, N-389: done. The table now has each maker's kind and name written by hand, and every run you listed is green at my final head. Two things to know first:
- **The merge of `main` (`5b57745f`) did not compile as committed.** Both sides had added a row to `tests::sources::CALLERS`, so the table holds 24 rows while the array still said 23. I fixed the size in a commit of its own.
- **Writing the names by hand found a fault in the table, not in the laws.** The centreline cells made a radius while the table called them a diameter. I repaired the table's label placement; details below.

**Head:** `87ea419a` on `dimvalue1`. The tree is clean. Main has since moved to `2289fadd` (N-390); I have not merged that.

**New commits:**
- `a3610c08`: merge of main at `5b57745f`. No conflict; both changelog pieces under "v0.34.6 (in work, untagged)" are whole.
- `af59d0d9`: CALLERS size 23 → 24, for slotcorners1's row plus `ask_take`'s.
- `87ea419a`: the hand-written kinds and names.

**What the hand-written names found.**
- The table placed the centreline label on the point's side. The program then makes a radius, a `DistanceToLine` named "Radius Point 13 to Line 5" (`axis_dimension_measure` decides by the label's side). The table named those cells a `DiameterToLine` but never checked the kind, so they passed.
- Repair, in the table only: the tool's label now goes across the centreline. That makes "Diameter 1 = Ø40 mm", a `DiameterToLine`.
- Picks then the command have no label to place, so they make the radius, and the table now expects the radius from them.
- So the kind for the same picks depends on the label's side, which only the tool route has. I read that as consistent with law 8 (the kind from the picks alone is the radius on both routes), but you may want to rule on it.
- Two expectations in the table also needed correcting:
  - after a typed 12, a diameter's words carry its sign ("= Ø12");
  - digits typed before the frame after a reference are answered by its own sentence ("<name> is a reference dimension…").
- No code of the laws changed.

**Each maker's hand-written kind and name** (Tool and Picks are the same unless split):

| Maker | Kind | Name by state |
| --- | --- | --- |
| Line | Length | "Length 1"; Reference "Length 3" |
| Points | Distance | "Distance 1", Reference included |
| PointLine | DistanceToLine | Free/Unreachable "Distance Point 13 to Line 2"; Last/Over "Distance Point 5 to Line 1"; Reference "Distance Point 7 to Extrude 1 edge (Line 1 / end)" |
| Gap | DistanceToLine | "Distance Point 1 to Line 2"; Reference by the tool "Distance Point 11 to Extrude 1 edge (Line 3 / end)", by picks "Distance Point 5 to Extrude 1 edge (Line 3 / end)" |
| AcrossCentreline, Tool | DiameterToLine | "Diameter 1"; Unreachable "Diameter 2" |
| AcrossCentreline, Picks | DistanceToLine | Free/Unreachable "Radius Point 13 to Line 5"; Last "Radius Point 3 to Line 2"; Over is the tool's DiameterToLine "Diameter 1" placed first |
| Arc | Radius | "Radius 1" |
| Lines | Angle | "Angle 1" |
| Circle | Diameter | "Diameter 1"; Unreachable "Diameter 2" |
| ToAxis | DistanceToLine | Free/Unreachable "Distance Point 13 to Horizontal axis"; Last/Over "Distance Point 3 to Horizontal axis" |
| ToPartEdge | DistanceToLine | "Distance Point 11 to Extrude 1 edge (Line 3 / end)" |
| Double click | Length | "Length 1"; Reference "Length 2" |

**What each cell checks.**
- In every state and key, the made kind (`kind_of`) and the made name are compared with these literals.
- The bar must name the dimension as follows:
  - asks states and a double click: "<name> = …" first;
  - one too many: "Conflicts with <name> = …";
  - a reference by the tool: "Added <name> = …".
- Two bars do not name the dimension, and each carries its reason in the table:
  - a reference by picks says "Dimension added (reference)", as on main;
  - one too many on a part edge is refused as on main, whose sentence names it "Distance Point 11 to Line 8" by the tool and not at all by picks.
- That second one is main's sentence, not mine; I record it as a finding.

**The two take-outs**, rerun 16:42:57–16:47:24:
- **law8-one-function:** 75 of 75 cells red. Every state of Gap by picks fails: Free, Last, Over, Reference and Unreachable. Result: 26 passed, 1 failed, 114.65 s. Before this change it was 6 of 75.
  - One fault: "RED Made(Gap, Picks) Free None: made a Some(Angle), not a DistanceToLine".
  - In Over the bar says "Conflicts with Parallel: Line 1, Line 2" in place of the gap.
- **law1-placements:** 945 of 1,380 cells red, the same as before. Result: 4 passed, 23 failed, 125.30 s.
  - One fault: "RED Made(Line, Tool) Free None: the bar names "Dimension added. …", not "Length 1" first".
- Neither take-out had a build failure or a panicked cell, and the tree was restored after each.

**Runs at `87ea419a`** (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, each a background task waited for):

| Run | Command | Result |
| --- | --- | --- |
| Build | `cargo build --release --offline -p solid -p solid-remote-client` | finished, 5.77 s |
| Tests | `cargo test --release --offline -p solid -- dimensions:: dimension_edit:: fields:: edit_gate::` | 202 passed, 0 failed, 0 ignored, 927.18 s |
| Source guards | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 38 passed, 0 failed, 0 ignored, 51.03 s |

The table alone, `dimensions::ask_table::`, before the commit: 27 passed, 0 failed, 87.36 s. The 202 also include it.

**Not run:** the app's whole crate, the volumes and the demos at this head (yours, on the node), and no hidden window was needed.

The tree is clean and nothing of mine is running; pgrep finds no solid from trialC.
