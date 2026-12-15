## Stage 2

### Repair and scope

Branch `slotcorners1` in `.worktrees/new/reviewP`. The requested merge fast-forwarded to `b27e7605cd76cdccf545788ef20cc23dba18b334`. One local commit `c17c9d3d352c4c38a51ac182ae3db0dc69de0b8a` after that. [Diff summary](stage2/changes.txt).

In `crates/model/src/document/sketch/fields.rs`, `set_outline_checked` now selects `SketchEdit::Corners` for an ordered Path. `Sketch::solve` dispatches it to `solve_corners` after retyping. The solver temporarily holds the distinct loop vertices and arc centres, including shared centres only once. Other points, including the fillet’s hidden corner, follow the existing relations. The hold uses existing IDs and creates no relation, datum, label or allocator entry.

**Rounded arcs need a second attempt in some cases.** The [first implementation](stage2/held.out) fixed all 15 linked cases but rejected the two fillet edits and Trim. Reconstructing an exact centre from a through-point displayed to six decimals can disagree with tangency or radius. On an arc loop the model tries the full hold on a private clone. If that fails, it holds all vertices while the permanent relations recover the centres. It protects the resulting centres as well as the vertices during settling. This retry is available on any failed arc-loop trial. Acceptance still requires the entire ordered field at display precision, with the original constraints and datums. Only the accepted pose reaches the document and Undo.

The change is confined to that model edit and its dispatch. `app/src/features.rs` compares the full field after settling. Width, Height and Diameter still use Size or their own driver. A rectangle or circle Centre stays on its prior route. U and V and a pointer move use Drag. Row Apply calls `edit_sketch_pattern_members` from `app/src/sketch_copies/panel.rs`. The unordered model call passes false. No engine, worker, file format or remote-client change. The changelog retains the limits on which related constraints the bar names and the difference between stored and displayed geometry on a part reference.

### The grid

Counts are per case. Each successful grid run repeats each input three times. The before row combines the 216 existing cases with the 57 first Returns. The pre-repair run stops a failing case at its first wrong receipt. The cut runs the old cases too.

| Cases | Ordinary reach | Reach with sentence | Refused | Excess refusals |
|---|---:|---:|---:|---:|
| Original 216 | 119 | 24 | 73 | 0 |
| Tool 57 before / cut | 38 | 2 | 17 | 17 |
| Tool 57 repaired | 55 | 2 | 0 | 0 |
| Combined 273 before / cut | 157 | 26 | 90 | 17 |
| Combined 273 repaired | 174 | 26 | 73 | 0 |
| Repaired including 10 extra refusal checks | 174 | 26 | 83 | 0 |

Of the 26 sentences, 21 say the centre moved and five say the outline lost Width and Height. Ten additional Slot controls cover four origin shifts, four broken tangencies and two widths held by Diameter or Radius. They assert the old full text, reason, revision and saved bytes on each Return. Convert and the additional manual edge changes are outside these counts.

`app/src/fields/tests/size/tools.rs` uses the app widget tree, sketch commands, drawing clicks in plane coordinates, drawing effects and selection. The Parallel deletion selects its existing label. Copy commands get picked sides, an axis or pivot where needed, and the actual Size input. Field Return goes through `commit_fields`. The tests parse serialized documents and compare the hand figures for each numbered point of both partners, circle radii and the displayed tuple. They also check relations and dimensions, datums, identities, counters, pattern recipes, repeat stability and one Undo to the original bytes. The window samples below check actual disk saves.

I kept three earlier fixtures to isolate individual holds. A single Symmetric pair tests one symmetry relation and cannot represent a whole mirrored loop. The single-edge 2×2 Row isolates both spacing controls and cannot represent a closed copy. Straight Corners allows dropping individual direction ties and cannot exercise arcs, shared centres or a hidden sharp corner. The new command cases cover these gaps.

### Evidence for the 17

[First red run](stage2/red2.out) · [removed dispatch only](stage2/cut.diff) · [cut output](stage2/cut.out) · [failed tuples](stage2/cut.failed) · [first run](stage2/grid1.csv) · [second](stage2/grid2.csv) · [third](stage2/grid3.csv) · [checks](stage2/checks.txt)

The failing aggregate reports all 17 wrong “Corners stay at” receipts. The list was identical before repair and with only the new hold selection removed. The other 40 tool cases passed. The cut left the settled-value and constraint checks in place.

| Edited geometry | Requested figures in mm | Cases |
|---|---|---:|
| Rectangle and slot copies, each by Offset, Mirror, Row and Ring | Seed span 60. Offset rectangle spans −5 to 65, slot caps R11. Mirror negates U, Row adds 45 to V, Ring negates both coordinates. | 8 |
| Separated Mirror copy of rectangle and slot | 44 span from −8 to −52 | 2 |
| Closed Line seed of Row | 44 span from 10 to 54, copy at V + 45 | 1 |
| Slot seed of Offset, Mirror, Row and Ring | 44 span from 8 to 52, R6 | 4 |
| Sketch Fillet R5 | 54 and 60, sharp corner follows | 2 |

### Release windows

[Saved files, field readbacks and receipts](stage2/parts/) · [Dimension comparisons](stage2/windows.out) · [driver](stage2/driver.py) · [process records](stage2/processes.txt)

Separate drawings for Corners and Length started with identical files. I read the complete value with `json=1` and verified each replacement before Return. The first Return said “Updated outline”. Two further Returns left the saved bytes unchanged. One Undo restored the starting file. The last column compares corresponding saved point IDs with the independent Length control.

| Directory stem under `parts/fixed-` | Saved geometry in mm, both routes at field precision | Maximum point difference in mm |
|---|---|---:|
| row-copy | 60 from 0 to 60. Seed V 10–30, copy 55–75 | 1.11 × 10⁻¹⁵ or less |
| row-seed | 44 from 10 to 54, same 45 spacing | 0 |
| fillet54 | 0 to 54, sharp (54,30), R5 centre (49,25) | 4.24 × 10⁻¹⁵ or less |
| fillet60 | −4.285714 to 55.714286, sharp (55.714286,30), R5 centre (50.714286,25) | 2.86 × 10⁻⁷ or less |
| offset-slot | Shared centres (0,20) and (60,20), R6 seed and R11 copy | 3.56 × 10⁻¹⁵ or less |

[Pre-repair drags](stage2/drag-before.out) and [repaired drags](stage2/drag.out) had byte-identical starting and final files across builds. Row point 3 moved from (50,30) to (58,30), partner 7 to (58,75). Fillet point 1 moved from (10,10) to (18,10). [Convert](stage2/converted.out) kept the 80 × 60 profile for all three Returns with “This outline follows the part.” [An added edge and an arc replaced by a line](stage2/edges.out) on a held Slot each left the file byte-identical three times. The bar gave the prior tuple, related constraints and “Changing those corners would remove or change a constraint.”

### Runs

The [runner](stage2/run.sh) exported `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` for all work. [Start and end readings](stage2/runs.txt) are from `date +%s`. Seconds include compilation. The warm release build reported 0.17 s within one clock second. The pre-repair pointer capture ran without a timer. The first test compilation failed on an ambiguous Shape import and the first rounded-arc compilation on method visibility. Both were corrected. The failed red, exact-centre and cut tests above were content failures. Build rows have no test counts. Window rows count cases, the volume row counts the gate, and the demo row counts scripts. `$STAGE` is this report's `stage2` directory.


