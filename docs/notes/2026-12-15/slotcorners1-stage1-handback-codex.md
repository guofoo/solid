# slotcorners1, stage 1 (the cause and the class): the hand-back (Codex, gpt-6.3-astra, high effort; 01:14 to 01:27 on 2026-12-15)

Session `01a2776f-ecd1-7bd2-be10-5ab149b9b5f3` (rectsize1's engineer), working in `.worktrees/new/reviewP` on branch `slotcorners1` at `main` `44143e64`; no source changed. The last message first, then the report as written (its links point into the session's folder; the readings and a few parts kept are in `slotcorners1-stage1-evidence/`).

## Last message

**The standalone Slot works. The review driver caused the reported refusal.** I found a separate, genuine class of excessive refusals affecting linked outlines and fillets.

[Full report](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/slotcorners1/report.md) · [Measurements](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/slotcorners1/readings.csv)

### Cause

Makepad’s compact UI tree truncates field values to 40 characters plus an ellipsis (`libs/a11y/src/render.rs:12–28`). The review driver used that preview’s length to replace a 42-character Corners value.

The final `6` survived. The submitted tuple ended in `0,-66` instead of `0,-6`. That creates a fifth closing edge, so `loops.rs:138,237–260,369–399` takes the replacement path and the constraint-preservation check correctly refuses it.

I reproduced both outcomes on the same slot. Replacing all 42 characters reached 60, retained all nine constraints and preserved every identity.

### Dimension-backed table

Each cell was entered three times, with saved geometry checked against Properties.

| Drawing | Reached | Sentence | Excess refusal |
|---|---:|---:|---:|
| Rectangles | 8 | 2 | 0 |
| Circle and Point | 5 | 0 | 0 |
| Slot variants | 7 | 0 | 0 |
| Line, Path and Trim | 6 | 0 | 0 |
| Linked circles | 12 | 0 | 0 |
| Linked rectangle and slot copies | 0 | 0 | 10 |
| Linked original outlines | 0 | 0 | 5 |
| Fillets | 0 | 0 | 2 |
| **Total** | **38** | **2** | **17** |

All 17 refusals preserved the original file byte-for-byte. A hand Dimension reached each requested tuple.

### Fixtures and proposal

The grid’s slot matches the tool with **Size 12 typed**. Clicking the width omits Diameter. The existing grid correctly expects SlotLength to reach. Its Mirror fixture constructs symmetry directly, Row copies one side, and Corners uses straight paths. These miss the linked-loop failures.

Correct the remote helper first. For the genuine refusals, try holding ordered Corners points and arc centres during one solve, allowing linked partners and hidden fillet corners to follow. Build future fixtures through the drawing and copy commands.

No Polygon exists. Open paths and centrelines expose no outline field. I did not exhaust every hold combination or test a repair.

Release build passed. All 170 hidden windows quit and were confirmed gone. No source changes, commits or test suites. `slotcorners1` is clean at `44143e64`; nothing of mine remains running.

## The report

# slotcorners1 · Stage 1 · 15 December 2026

**The ordinary Slot works. The review replaced 41 characters of a 42-character field.** I got the reported refusal, then 60 on the same outline by replacing the full text. The actual repeatable problem is Corners on linked outlines and on a fillet whose hidden corner has to move. A plain four-line loop can show it. No source changes.

## What went into Return

Review BK finding 2 used `reviewBK/p18b.py:7–12` and `reviewBK/drv.py:59–73` in the session scratchpad. The latter parses the compact tree with a regex, then uses the captured length as the end of the replacement. Makepad `../mp/makepad/libs/a11y/src/render.rs:12–17,21–29` prints at most 40 characters of a value and adds an ellipsis. The actual input has no ellipsis. This affects any long text read this way. With 41 ASCII characters the length happens to work. Above 41 a suffix survives. Do not infer a replacement range from that rendering.

| Stage | Value |
|---|---|
| [Picked preview](parts/length-probe/pick.txt), length 41 | `0,-6; 40,-6; 46,0 ~ 40,6; 0,6; -6,0 ~ 0,…` |
| Full old field, length 42 | `0,-6; 40,-6; 46,0 ~ 40,6; 0,6; -6,0 ~ 0,-6` |
| [Actual text before Return, end 41](parts/length-probe/short-before.json), length 43 | `0,-6; 60,-6; 66,0 ~ 60,6; 0,6; -6,0 ~ 0,-66` |
| [Actual text before Return, end 42](parts/length-probe/full-before.json), length 42 | `0,-6; 60,-6; 66,0 ~ 60,6; 0,6; -6,0 ~ 0,-6` |

[Base](parts/length-probe/base.solid) and [short replacement](parts/length-probe/short.solid) were byte-identical. The bar ended “Changing those corners would remove or change a constraint.” The [full replacement](parts/length-probe/full.solid) said “Updated outline”. [Distance 60](parts/dim_slot_long/after.solid) on the two arc centres gave the same Corners at field precision. [Raw geometry checks](geometry.txt) and [probe](probe.py).

### Value and identity trace

The Slot clicks are centres A (0,0), B (40,0), then (40,6) for full width 12. See `app/src/sketch_tools.rs:192–205,370–377`, `app/src/sketch_tools/relations.rs:904–921,1043–1047,1354–1356`, `crates/model/src/document/sketch/drawing.rs:342–349` and `loops.rs:23–39,327–367`. Outline 1 owns curves [1,2,3,4]. Starting corners are P1 (0,−6), P2 (40,−6), P3 (40,6), P4 (0,6). The two cap centres are allocated **right first**, P5 at B and P6 at A. P7 is a separate fixed origin. Relations address clicked centres in **A,B** order, so Origin(0) lands on P6.

| Stored edge | Old Corners endpoint or through → endpoint | Complete edit | Actual short replacement |
|---|---|---|---|
| C1 line P1→P2 | (40,−6) | (60,−6) | same as complete |
| C2 CCW P2→P3, P5 | (46,0) → (40,6) | (66,0) → (60,6), centre (60,0) | same as complete |
| C3 line P3→P4 | (0,6) | (0,6) | (0,6) |
| C4 CCW P4→P1, P6 | (−6,0) → (0,−6) | unchanged, centre (0,0) | (−6,0) → (0,−66), centre (30,−30) |
| Closing line | absent | absent | (0,−66) → (0,−6) |

Constraint IDs 1,2 are Horizontal on C1,C3. 3 fixes P7. 4 is Coincident P6,P7. 5–8 are Tangent on (1,2), (2,3), (3,4), (4,1). 9 is Parallel (1,3). Next IDs [8,5,10]. The full edit moved P2, P3 and P5 by +20 in u, kept all nine relations and IDs and recorded the two through-points on the same arcs. The tool originally stored only the centres and sweep sense. The field can reconstruct the through-points from them.

1. `app/src/commands.rs:38` → `fields.rs:201–202` → `features.rs:581–629` → `sketch_tools.rs:553–586`. The parser reads the start, then lines and through/end pairs. `sketch_ui.rs:886–915` formats the field. The engine drops only a straight closing edge in `crates/engine/src/sketch/geometry.rs:135–163`. The model may restore a stored click or explicit straight closure in `crates/model/src/document/sketch.rs:166–185`.
2. `crates/model/src/document/sketch/loops.rs:103–146` gets centres from `crates/engine/src/sketch/geometry.rs:58–62`. If the last endpoint differs from the start, it adds a straight closing edge. The true four-edge tuple passes `matches` at lines 237–260 and `retype` at 262–284 keeps the ordered IDs. The shortened replacement produces **five** edges. At 369–399 that goes through replacement. No old directed side survives the changed adjacent points in this length example. Lines 409–451 remove unused curves and their constraints in the candidate.
3. The post-solve check in `sketch/fields.rs:46–63` rejects that candidate because the constraint or datum list changed. `sketch.rs:814–881` checks before writing. This is the intended protection. Never discard the last arc endpoint, assume the user meant to close at the start, or bypass this check.

## Measurements

The tool list is `app/src/sketch_tools.rs:7–21`, with command variants in `features.rs:22–36`, copies in `sketch_copies.rs:7–12` and buttons in `layout.rs:181–195,216–225`. No Polygon tool. Arc is a mode of a chain. Pick and Dimension select or constrain. Point is separate and included below. A picked [Centreline](parts/scout-centreline/pick.txt) and [open Path with an arc](parts/scout-openarc/pick.txt) expose no outline field. A closed chain exposes Corners. Trim and Sketch Fillet can produce paths too. Convert is covered separately because the part holds the result.

Each cell starts twice from fresh hidden release windows. I drew through the tools, picked the geometry, placed and edited a Dimension on one copy, and read back its actual field. The other copy had to save **byte-identically before the edit**. I used the entire JSON node value in `ui node=… json=1`, checked the replacement before Return, then typed the same target three times with Save after each. The scripts check all three files against Properties from points, radii and arc geometry, ordered point/curve identities and connectivity, outlines, constraints including dimensions, datums, patterns and next IDs. An arc's optional through-point may be newly stored. All three files matched one another in every cell. Every refusal matched its base byte for byte. The control preserved all initial constraints and added its own drivers. [Readings with receipts and paths](readings.csv) · [checks](checks.txt) · [driver](driver.py) · [main](table.py) · [extra](extra.py) · [seeds](seed.py) · [verification](readings.py) · [counts](checkall.py).

| Dimension-backed cases | Ordinary | With centre sentence | Excess refusals |
|---|---:|---:|---:|
| Rectangle and Centre Rectangle, four fields each | 8 | 0 | 0 |
| Origin rectangle, Width and Height | 0 | 2 | 0 |
| Circle, Centre u/v and Diameter | 3 | 0 | 0 |
| Point, U and V | 2 | 0 | 0 |
| Slot and hold variants, Corners | 7 | 0 | 0 |
| Closed Line and Path, including arcs | 5 | 0 | 0 |
| Trim | 1 | 0 | 0 |
| Sketch Fillet, two lengths | 0 | 0 | 2 |
| Offset, Mirror, Row and Ring circle copies | 12 | 0 | 0 |
| Same four operations on rectangles and slots, plus two disjoint Mirror controls | 0 | 0 | 10 |
| Original slot behind each operation and original Line behind Row | 0 | 0 | 5 |
| **57 cells, 171 entries** | **38** | **2** | **17** |

Each row is classified by the first Return. All 40 successful values held on the next two entries. An unchanged re-entry left the preceding Save message on the bar. All 17 refusals repeated. Width 60 from the origin said “Width 60 mm. The centre moved to (30, 10) mm. Held by Coincident: Point 1, Origin.” Height 40 said the same for (20, 20). Ordinary successes said “Updated outline” or gave the point's position.

A Dimension witnesses the **field quantity**. For Corners this means the whole displayed tuple. Length, Diameter and axis Distance may leave other degrees of freedom in a different pose. For instance the free rectangle's side Length 60 put its centre at (40,20), while Width 60 kept (30,20). On the offset circle, the U control also changed the outer diameter from 30 to 20 and the Diameter 40 control moved u to 26.666667. Properties reached the requested scalar without those secondary changes. The Row V and Centre Rectangle V controls left u at 65.00003 and 30.000001 respectively. For the corner rectangle's centre controls I dimensioned the relevant side at its starting length and moved a corner by Distance to the axis.

### The actual excess refusals

* The simplest pair is [Line by itself](parts/edit_line_C/1.solid) versus [Line as a Row seed](parts/seededit_row-chain_C/base.solid). With the Row, a hand [Length 44](parts/seeddim_row-chain_C/after.solid) reaches `10,10; 54,10; 54,30; 10,30`. Typed [Corners](parts/seededit_row-chain_C/1.solid) keeps the right side at 50. No arcs or long value involved. The translated partners must move too.
* All four copied rectangles are paths with four lines. On the offset copy, [Length 70](parts/dim_offset-box_C/after.solid) takes the horizontal bounds from 5…55 to −5…65. The field refuses. Mirror, Row and Ring copies likewise refuse a hand-reached 60. The four copied slots refuse 60 between tangencies. The Mirror 60 controls meet or overlap the seed, so I repeated both with 44 and clear separation. Both still refuse. Each original slot with these links refuses 44 as well.
* After a radius-5 Sketch Fillet, Length 60 and 54 reach in the Dimension controls. The 54 case needs the old sharp corner P3 at (54,30) instead of (50,30). P3 is outside the new loop. I also typed [an exact through-point](parts/rationaledit_fillet_C/1-typed.json) (52,29) on the radius-5 arc about (49,25) to exclude midpoint rounding. Refused. Moving just the left edge with [the sharp corner stationary](parts/staysedit_fillet_C/1.solid) and the corresponding exact (48,29) succeeded.
* These edits retain the edge count and kinds. They reach a different check from the review. Most end with “The sketch cannot take that shape.” The Row slot seed's long message is clipped. The offset slot copy reports the absolute tolerance and the original slot tangencies. Its cap centres are shared with the seed. The hand Dimension moves its other tangent contacts as well.

**Cause inferred from the code and paired files.** In `crates/model/src/document/sketch/fields.rs:31–49,110–151` only rectangle extents and circle diameter get the size preference. A path takes no hold. `loops.rs:262–284,369–399` seeds the loop vertices and arc centres. Other points, including the original sharp corner of a fillet and the partners of a copy, start at the old pose. In `sketch.rs:208–236,538–565,856–881`, None calls `solve_edit` with no protected points, then settles with an empty held list. Compare `crates/engine/src/sketch/solver.rs:703–705,766–789`. The solver is free to move the requested points back as it satisfies the links. `features.rs:623–629` compares all of Corners after solving. Where the tuple changes, acceptance fails in `sketch/fields.rs:59–62`. The refused intermediate coordinates are private to the transaction. I did not instrument them. An early solver error such as the offset slot's tolerance failure precedes acceptance.

### Every Dimension control and field result

The first link is the fresh drawing, the Dimension link is its solved control and the last link is the first field Save. The second and third Saves are alongside it. U/V denote Centre u/v except on Point. A box is a Rectangle copy, a cap is a Slot copy. “Clear” means the separated Mirror check. Chain means Line. “arc” is Path with an interior arc and “closearc” is Line closed by an arc. “line” uses Return, “lineclick” clicks the first point, “pathline” closes Path with straight edges. Slotminus removes Parallel, slotdiam types Size 12, slotrad adds Radius 6 and slotfree is away from the origin. All lengths are mm.

| Drawing | Field | Before | Typed | Dimension | Result on all three |
|---|---|---|---|---|---|
| [mirror-box clear](parts/clearedit_mirror-box_C/base.solid) | Corners | -10,10; -50,10; -50,30; -10,30 | -8,10; -52,10; -52,30; -8,30 | [length 44](parts/cleardim_mirror-box_C/after.solid) | [refused](parts/clearedit_mirror-box_C/1.solid) |
| [mirror-cap clear](parts/clearedit_mirror-cap_C/base.solid) | Corners | -10,14; -50,14; -56,20 ~ -50,26; -10,26; -4,20 ~ -10,14 | -8,14; -52,14; -58,20 ~ -52,26; -8,26; -2,20 ~ -8,14 | [length 44](parts/cleardim_mirror-cap_C/after.solid) | [refused](parts/clearedit_mirror-cap_C/1.solid) |
| [arc](parts/edit_arc_C/base.solid) | Corners | 10,10; 50,10; 60,20 ~ 50,30; 10,30 | -2,10; 58,10; 68,20 ~ 58,30; -2,30 | [length 60](parts/dim_arc_C/after.solid) | [reached](parts/edit_arc_C/1.solid) |
| [centre](parts/edit_centre_H/base.solid) | Height | 20 | 40 | [length 40](parts/dim_centre_H/after.solid) | [reached](parts/edit_centre_H/1.solid) |
| [centre](parts/edit_centre_U/base.solid) | U | 30 | 40 | [to axis 40](parts/dim_centre_U/after.solid) | [reached](parts/edit_centre_U/1.solid) |
| [centre](parts/edit_centre_W/base.solid) | Width | 40 | 60 | [length 60](parts/dim_centre_W/after.solid) | [reached](parts/edit_centre_W/1.solid) |
| [circle](parts/edit_circle_D/base.solid) | Diameter | 20 | 30 | [diameter 30](parts/dim_circle_D/after.solid) | [reached](parts/edit_circle_D/1.solid) |
| [circle](parts/edit_circle_U/base.solid) | U | 30 | 40 | [to axis 40](parts/dim_circle_U/after.solid) | [reached](parts/edit_circle_U/1.solid) |
| [circle](parts/edit_circle_V/base.solid) | V | 20 | 30 | [to axis 30](parts/dim_circle_V/after.solid) | [reached](parts/edit_circle_V/1.solid) |
| [closearc](parts/edit_closearc_C/base.solid) | Corners | 10,10; 50,10; 50,30; 10,30; 0,20 ~ 10,10 | 2,10; 62,10; 62,30; 2,30; -8,20 ~ 2,10 | [length 60](parts/dim_closearc_C/after.solid) | [reached](parts/edit_closearc_C/1.solid) |
| [fillet](parts/edit_fillet_C/base.solid) | Corners | 10,10; 50,10; 50,25; 48.535534,28.535534 ~ 45,30; 10,30 | -4.285714,10; 55.714286,10; 55.714286,25; 54.24982,28.535534 ~ 50.714286,30; -4.285714,30 | [length 60](parts/dim_fillet_C/after.solid) | [refused](parts/edit_fillet_C/1.solid) |
| [line](parts/edit_line_C/base.solid) | Corners | 10,10; 50,10; 50,30; 10,30 | 10,10; 70,10; 70,30; 10,30 | [length 60](parts/dim_line_C/after.solid) | [reached](parts/edit_line_C/1.solid) |
| [lineclick](parts/edit_lineclick_C/base.solid) | Corners | 10,10; 50,10; 50,30; 10,30 | 10,10; 70,10; 70,30; 10,30 | [length 60](parts/dim_lineclick_C/after.solid) | [reached](parts/edit_lineclick_C/1.solid) |
| [mirror-box](parts/edit_mirror-box_C/base.solid) | Corners | -10,10; -50,10; -50,30; -10,30 | 0,10; -60,10; -60,30; 0,30 | [length 60](parts/dim_mirror-box_C/after.solid) | [refused](parts/edit_mirror-box_C/1.solid) |
| [mirror-cap](parts/edit_mirror-cap_C/base.solid) | Corners | -10,14; -50,14; -56,20 ~ -50,26; -10,26; -4,20 ~ -10,14 | 0,14; -60,14; -66,20 ~ -60,26; 0,26; 6,20 ~ 0,14 | [length 60](parts/dim_mirror-cap_C/after.solid) | [refused](parts/edit_mirror-cap_C/1.solid) |
| [mirror circle](parts/edit_mirror_D/base.solid) | Diameter | 20 | 30 | [diameter 30](parts/dim_mirror_D/after.solid) | [reached](parts/edit_mirror_D/1.solid) |
| [mirror circle](parts/edit_mirror_U/base.solid) | U | -30 | -40 | [to axis 40](parts/dim_mirror_U/after.solid) | [reached](parts/edit_mirror_U/1.solid) |
| [mirror circle](parts/edit_mirror_V/base.solid) | V | 20 | 30 | [to axis 30](parts/dim_mirror_V/after.solid) | [reached](parts/edit_mirror_V/1.solid) |
| [offset-box](parts/edit_offset-box_C/base.solid) | Corners | 5,5; 55,5; 55,35; 5,35 | -5,5; 65,5; 65,35; -5,35 | [length 70](parts/dim_offset-box_C/after.solid) | [refused](parts/edit_offset-box_C/1.solid) |
| [offset-cap](parts/edit_offset-cap_C/base.solid) | Corners | 10,9; 50,9; 61,20 ~ 50,31; 10,31; -1,20 ~ 10,9 | 0,9; 60,9; 71,20 ~ 60,31; 0,31; -11,20 ~ 0,9 | [length 60](parts/dim_offset-cap_C/after.solid) | [refused](parts/edit_offset-cap_C/1.solid) |
| [offset circle](parts/edit_offset_D/base.solid) | Diameter | 30 | 40 | [diameter 40](parts/dim_offset_D/after.solid) | [reached](parts/edit_offset_D/1.solid) |
| [offset circle](parts/edit_offset_U/base.solid) | U | 30 | 40 | [to axis 40](parts/dim_offset_U/after.solid) | [reached](parts/edit_offset_U/1.solid) |
| [offset circle](parts/edit_offset_V/base.solid) | V | 20 | 30 | [to axis 30](parts/dim_offset_V/after.solid) | [reached](parts/edit_offset_V/1.solid) |
| [origin](parts/edit_origin_H/base.solid) | Height | 20 | 40 | [length 40](parts/dim_origin_H/after.solid) | [sentence](parts/edit_origin_H/1.solid) |
| [origin](parts/edit_origin_W/base.solid) | Width | 40 | 60 | [length 60](parts/dim_origin_W/after.solid) | [sentence](parts/edit_origin_W/1.solid) |
| [pathline](parts/edit_pathline_C/base.solid) | Corners | 10,10; 50,10; 50,30; 10,30 | 10,10; 70,10; 70,30; 10,30 | [length 60](parts/dim_pathline_C/after.solid) | [reached](parts/edit_pathline_C/1.solid) |
| [point](parts/edit_point_U/base.solid) | U | 30 | 40 | [to axis 40](parts/dim_point_U/after.solid) | [reached](parts/edit_point_U/1.solid) |
| [point](parts/edit_point_V/base.solid) | V | 20 | 30 | [to axis 30](parts/dim_point_V/after.solid) | [reached](parts/edit_point_V/1.solid) |
| [rect](parts/edit_rect_H/base.solid) | Height | 20 | 40 | [length 40](parts/dim_rect_H/after.solid) | [reached](parts/edit_rect_H/1.solid) |
| [rect](parts/edit_rect_U/base.solid) | U | 30 | 40 | [length 40, to axis 20](parts/dim_rect_U/after.solid) | [reached](parts/edit_rect_U/1.solid) |
| [rect](parts/edit_rect_V/base.solid) | V | 20 | 30 | [length 20, to axis 20](parts/dim_rect_V/after.solid) | [reached](parts/edit_rect_V/1.solid) |
| [rect](parts/edit_rect_W/base.solid) | Width | 40 | 60 | [length 60](parts/dim_rect_W/after.solid) | [reached](parts/edit_rect_W/1.solid) |
| [ring-box](parts/edit_ring-box_C/base.solid) | Corners | -10,-10; -50,-10; -50,-30; -10,-30 | 0,-10; -60,-10; -60,-30; 0,-30 | [length 60](parts/dim_ring-box_C/after.solid) | [refused](parts/edit_ring-box_C/1.solid) |
| [ring-cap](parts/edit_ring-cap_C/base.solid) | Corners | -10,-14; -50,-14; -56,-20 ~ -50,-26; -10,-26; -4,-20 ~ -10,-14 | 0,-14; -60,-14; -66,-20 ~ -60,-26; 0,-26; 6,-20 ~ 0,-14 | [length 60](parts/dim_ring-cap_C/after.solid) | [refused](parts/edit_ring-cap_C/1.solid) |
| [ring circle](parts/edit_ring_D/base.solid) | Diameter | 20 | 30 | [diameter 30](parts/dim_ring_D/after.solid) | [reached](parts/edit_ring_D/1.solid) |
| [ring circle](parts/edit_ring_U/base.solid) | U | -30 | -40 | [to axis 40](parts/dim_ring_U/after.solid) | [reached](parts/edit_ring_U/1.solid) |
| [ring circle](parts/edit_ring_V/base.solid) | V | -20 | -30 | [to axis 30](parts/dim_ring_V/after.solid) | [reached](parts/edit_ring_V/1.solid) |
| [row-box](parts/edit_row-box_C/base.solid) | Corners | 10,55; 50,55; 50,75; 10,75 | 0,55; 60,55; 60,75; 0,75 | [length 60](parts/dim_row-box_C/after.solid) | [refused](parts/edit_row-box_C/1.solid) |
| [row-cap](parts/edit_row-cap_C/base.solid) | Corners | 10,59; 50,59; 56,65 ~ 50,71; 10,71; 4,65 ~ 10,59 | 0,59; 60,59; 66,65 ~ 60,71; 0,71; -6,65 ~ 0,59 | [length 60](parts/dim_row-cap_C/after.solid) | [refused](parts/edit_row-cap_C/1.solid) |
| [row circle](parts/edit_row_D/base.solid) | Diameter | 20 | 30 | [diameter 30](parts/dim_row_D/after.solid) | [reached](parts/edit_row_D/1.solid) |
| [row circle](parts/edit_row_U/base.solid) | U | 65 | 75 | [to axis 75](parts/dim_row_U/after.solid) | [reached](parts/edit_row_U/1.solid) |
| [row circle](parts/edit_row_V/base.solid) | V | 20 | 30 | [to axis 30](parts/dim_row_V/after.solid) | [reached](parts/edit_row_V/1.solid) |
| [slot](parts/edit_slot_long/base.solid) | Corners | 0,-6; 40,-6; 46,0 ~ 40,6; 0,6; -6,0 ~ 0,-6 | 0,-6; 60,-6; 66,0 ~ 60,6; 0,6; -6,0 ~ 0,-6 | [distance 60](parts/dim_slot_long/after.solid) | [reached](parts/edit_slot_long/1.solid) |
| [slot](parts/edit_slot_wide/base.solid) | Corners | 0,-6; 40,-6; 46,0 ~ 40,6; 0,6; -6,0 ~ 0,-6 | 0,-8; 40,-8; 48,0 ~ 40,8; 0,8; -8,0 ~ 0,-8 | [radius 8](parts/dim_slot_wide/after.solid) | [reached](parts/edit_slot_wide/1.solid) |
| [slotdiam](parts/edit_slotdiam_long/base.solid) | Corners | 0,-6; 40,-6; 46,0 ~ 40,6; 0,6; -6,0 ~ 0,-6 | 0,-6; 60,-6; 66,0 ~ 60,6; 0,6; -6,0 ~ 0,-6 | [distance 60](parts/dim_slotdiam_long/after.solid) | [reached](parts/edit_slotdiam_long/1.solid) |
| [slotfree](parts/edit_slotfree_shift/base.solid) | Corners | 10,14; 50,14; 56,20 ~ 50,26; 10,26; 4,20 ~ 10,14 | 20,14; 60,14; 66,20 ~ 60,26; 20,26; 14,20 ~ 20,14 | [to axis 20, to axis 60](parts/dim_slotfree_shift/after.solid) | [reached](parts/edit_slotfree_shift/1.solid) |
| [slotminus](parts/edit_slotminus_long/base.solid) | Corners | 0,-6; 40,-6; 46,0 ~ 40,6; 0,6; -6,0 ~ 0,-6 | 0,-6; 60,-6; 66,0 ~ 60,6; 0,6; -6,0 ~ 0,-6 | [distance 60](parts/dim_slotminus_long/after.solid) | [reached](parts/edit_slotminus_long/1.solid) |
| [slotrad](parts/edit_slotrad_long/base.solid) | Corners | 0,-6; 40,-6; 46,0 ~ 40,6; 0,6; -6,0 ~ 0,-6 | 0,-6; 60,-6; 66,0 ~ 60,6; 0,6; -6,0 ~ 0,-6 | [distance 60](parts/dim_slotrad_long/after.solid) | [reached](parts/edit_slotrad_long/1.solid) |
| [trim](parts/edit_trim_C/base.solid) | Corners | 16,-24; 40,-24; 40,24; 16,24; 16,12; -20,0 ~ 16,-12 | 12.92945,-24; 46.92945,-24; 46.92945,24; 12.92945,24; 12.92945,12.582105; -18.041065,0 ~ 12.92945,-12.582105 | [length 34](parts/dim_trim_C/after.solid) | [reached](parts/edit_trim_C/1.solid) |
| [fillet 54](parts/exactedit_fillet_C/base.solid) | Corners | 10,10; 50,10; 50,25; 48.535534,28.535534 ~ 45,30; 10,30 | 0,10; 54,10; 54,25; 52.535534,28.535534 ~ 49,30; 0,30 | [length 54](parts/exactdim_fillet_C/after.solid) | [refused](parts/exactedit_fillet_C/1.solid) |
| [slotminus](parts/extraedit_slotminus_width/base.solid) | Corners | 0,-6; 40,-6; 46,0 ~ 40,6; 0,6; -6,0 ~ 0,-6 | 0,-8; 40,-8; 48,0 ~ 40,8; 0,8; -8,0 ~ 0,-8 | [radius 8](parts/extradim_slotminus_width/after.solid) | [reached](parts/extraedit_slotminus_width/1.solid) |
| [centre](parts/retryedit_centre_V/base.solid) | V | 20 | 30 | [to axis 30](parts/retrydim_centre_V/after.solid) | [reached](parts/retryedit_centre_V/1.solid) |
| [mirror-cap seed](parts/seededit_mirror-cap_C/base.solid) | Corners | 10,14; 50,14; 56,20 ~ 50,26; 10,26; 4,20 ~ 10,14 | 8,14; 52,14; 58,20 ~ 52,26; 8,26; 2,20 ~ 8,14 | [length 44](parts/seeddim_mirror-cap_C/after.solid) | [refused](parts/seededit_mirror-cap_C/1.solid) |
| [offset-cap seed](parts/seededit_offset-cap_C/base.solid) | Corners | 10,14; 50,14; 56,20 ~ 50,26; 10,26; 4,20 ~ 10,14 | 8,14; 52,14; 58,20 ~ 52,26; 8,26; 2,20 ~ 8,14 | [length 44](parts/seeddim_offset-cap_C/after.solid) | [refused](parts/seededit_offset-cap_C/1.solid) |
| [ring-cap seed](parts/seededit_ring-cap_C/base.solid) | Corners | 10,14; 50,14; 56,20 ~ 50,26; 10,26; 4,20 ~ 10,14 | 8,14; 52,14; 58,20 ~ 52,26; 8,26; 2,20 ~ 8,14 | [length 44](parts/seeddim_ring-cap_C/after.solid) | [refused](parts/seededit_ring-cap_C/1.solid) |
| [row-cap seed](parts/seededit_row-cap_C/base.solid) | Corners | 10,14; 50,14; 56,20 ~ 50,26; 10,26; 4,20 ~ 10,14 | 8,14; 52,14; 58,20 ~ 52,26; 8,26; 2,20 ~ 8,14 | [length 44](parts/seeddim_row-cap_C/after.solid) | [refused](parts/seededit_row-cap_C/1.solid) |
| [row-chain seed](parts/seededit_row-chain_C/base.solid) | Corners | 10,10; 50,10; 50,30; 10,30 | 10,10; 54,10; 54,30; 10,30 | [length 44](parts/seeddim_row-chain_C/after.solid) | [refused](parts/seededit_row-chain_C/1.solid) |

### Additional checks outside the 57

* [Slot variants](extra.out) reproduce the four requested edits across the clicked origin slot, the same without Parallel, with Radius 6 added and with Size 12 typed. Length 60 reached on all four. Full width 16 reached on the first two. Diameter 12 and Radius 6 each preclude it on the other two. All four shifts +10 contradict the left centre's Coincident with the origin. All four single-arc edits through (48,0) with endpoints (40,±6) give centre (41.75,0), radius 6.25. That breaks tangency to the horizontal sides even without Parallel. Those **10 legitimate refusals** repeated three times, all unchanged, with “The sketch cannot take that shape.” The six positive cases and an untied-to-origin translated slot are in the main table. The two exact through-point fillet comparisons above are supplementary.
* [Convert](parts/converted1/pick.txt) on all four edges of an extruded 80 × 60 rectangle shows Corners. Changing both ±40 to ±50 three times gave [the same file](parts/converted1/1.solid) and “This outline follows the part. Release the reference before changing its size.” A legitimate refusal. No changed value is reachable with that reference intact. I did not release it.
* The selected Row and Ring have pattern controls above the outline fields. These edit the layout by Apply. They are separate from `Field::Outline` and a Dimension cannot express a count. [Ring count](parts/pattern_ring0/1.solid) 2→4, [Row count](parts/pattern_row0/1.solid) 2→3, [spacing](parts/pattern_row1/1.solid) 35→45, [second count](parts/pattern_row3/1.solid) 2→3 and [second spacing](parts/pattern_row4/1.solid) 35→45 all reached on three applications, with saved counts and actual circle positions checked. Direction is disabled when editing (`app/src/sketch_copies/panel.rs:61,233–264`).
* Altogether the supplementary entries are five pattern reaches, one stationary-corner fillet reach, one excess fillet refusal and eleven justified refusals including Convert. The deliberately malformed partial replacement is only the input reproduction.

## The grid against the window

This is a constructor and identity audit of `app/src/fields/tests/size/documents.rs` against `size.rs:109–198,230–266`, checked against representative saved drawings. I did not run the Rust tests or rebuild each of the 216 hold combinations in a window. The fixture opens the editor and selects the point or curve directly (lines 47–60). Its exits do pass through `commit_fields` (`size.rs:212–227`). Creation and selection are the gaps. Here “matches” means the specified gesture and relation choices produce that topology and order. It does not assume that a default click with different snaps does so.

| Fixture or layer | Comparison |
|---|---|
| Rectangle, Width/Height, RectU/V, PointU/V and rectangle-based Row | Lines 63–65, 130–133. [Free](parts/scout-rect/base.solid) has P1–4 bottom left, bottom right, top right, top left. Lines 1–4 cycle in this order, rectangle flag and H,V,H,V. [Origin](parts/edit_origin_W/base.solid) adds fixed P5 and Coincident P1,P5. Matches. “Free” retains the tool's directions. Point entries select P1 unless an earlier object changes the index. |
| Drawn, Full and overlaps | Lines 87–89, 110–113, 153–161. [Size 40 × 20](parts/compare_drawn/base.solid) and [two hand Lengths](parts/compare_full/base.solid) gave equal sketch records including IDs 7,8 after Fix and Coincident. Full circle adds Diameter instead. Overlap changes input, not construction. |
| Centre | Lines 91–93. [Origin Centre Rectangle](parts/compare_centre/base.solid) matches. P1 centre, P2–5 corners, C1–4 perimeter, construction guide C5 P2→P4, Midpoint, fixed P6 and Coincident. See `centre_rectangle.rs:7–50`. |
| Point1 crossed cases | Lines 66–85. Same ordered rectangle plus model drag, perpendicular Length and optional Fix P1. Identity order is deliberately retained across either axis. This models a later drag, not a fresh rectangle clicked in reverse. The pointer's snap acquisition is bypassed. |
| Horizontal, Vertical, Loose, LooseOrigin | Lines 133–139. Delete all directions except ID 1 or 2, or all four. IDs are left with gaps. Reproduces deleting individual relations. An Alt rectangle can instead be emitted as a Path (`relations.rs:1340–1346`), without the rectangle flag. |
| Corners | Lines 116–130. A four-line Path P1–4, implicit straight close, no rectangle flag. [Line](parts/scout-line/base.solid), [closed Path](parts/scout-pathline/base.solid) and [origin Line](parts/compare_lineorigin/base.solid) agree with the directed cases. Free omits all four directions. [Alt Line](parts/compare_free/base.solid) does this with unsnapped coordinates. Ordinary square Line adds H,V,H,V. The fixture represents no linked copies, fillet, arc chain or trim. Horizontal and Vertical remove the other three as above. |
| CircleU/V, Diameter | Lines 114–115. [Free](parts/scout-circle/base.solid) P1 centre and C1 only, radius 10. [Origin](parts/compare_origincircle/base.solid) adds fixed P2 and Coincident. Matches a clicked radius. Typing Size also adds Diameter. Own and Full supply that driver explicitly. Radius is an alternative hold, not the ordinary Circle Dimension, which gives Diameter. |
| Held, Rim | Lines 141–145, 162–167. Adds a second, fixed point after drawing, then Coincident or PointOn. A deliberate two-point graph. Clicking an existing point first changes ID order. A snap to an existing outline vertex may share the ID instead (`relations.rs:1311–1328`). Neither case follows automatically from a free tool. |
| Converted, On, Along | Lines 12–26, 95–109, 146–152. Real support and named edge. One converted line P1,P2 and C1 precedes the drawing, which begins at P3 and C2. Converted explicitly ties P3 to an endpoint. On and Along use a construction edge and PointOn with a different edit direction. These model chosen relations while skipping landing, possible Shared endpoints, origin or additional edge snaps. They do not exercise editing a converted loop itself. |
| Own, Opposite, Span, Equal | Lines 153–171. Explicit side Length on the selected or opposite line, endpoint Distance or adjacent Equal on a square. Equal circles add C2/P2 and Equal. Represent subsequent commands, not tool defaults. A typed rectangle Size supplies both side drivers. |
| Mirror | Lines 172–188. Extra fixed-end construction line and one Symmetric pair, with a second circle for circles. No UI Symmetric command in `app/src/dimensions.rs:275–287`. Different from Sketch Mirror. [Actual mirrored circle](parts/scout-mirror/base.solid) has a centreline, Symmetric and Equal. [Mirrored rectangle](parts/scout-mirror-box/base.solid) has a whole second loop and four Symmetric pairs. |
| RowX/Y | Lines 41–46. Same pattern machinery for the selected single side (`copies/editable.rs:293–318`). [Tool Row](parts/compare_row/base.solid) 2 × 2, spacing 65,55, seed C1, copies C5–7, translation constraints 5–16. Matches the horizontal example. RowY selects the vertical side. These are three loose copied lines. Selecting a whole loop creates closed copies and additional linked points. Neither Ring nor Offset is in this fixture. |
| SlotLength, SlotWidth, SlotShift | Lines 27–39. Same `sketch_slot_with` call as the tool. **Exactly the Size 12 variant**. [Typed width](parts/edit_slotdiam_long/base.solid) has Diameter 1 on C2, constraint 5, before tangencies 6–9 and Parallel 10. `drawing.rs:84–85` puts dimensions after other supplied relations. [Clicked width](parts/edit_slot_long/base.solid) omits Diameter. The point and curve IDs match. The name Full here still leaves length free. `size.rs:176–198,370–377` expects length to reach. The previous run's `rectsize1/crossed/grid1.out:808–816` records exactly that three times and justified width and shift refusals. The test called `retyping_corners_preserves_slots_and_refuses_to_discard_a_held_edge` at 649 actually uses a four-line Corners fixture. |

## Proposal

**Correct the observation first.** Replace the review helper's preview-length calculation with the full JSON text range and verify the resulting text before Return. This is a small harness change. Correct the Slot blanket limitation in the changelog and decision record. No product change is indicated for the standalone slot.

**For the actual refusals**, give same-topology Corners one solve holding the requested loop positions including arc centres while unlisted partners follow, then keep the settled tuple and identity checks. A model-sized change in `sketch/fields.rs` and `sketch.rs`, with ordered point extraction beside `loops.rs`. Reuse `solve_edit_holding` or `solve_relation_holding` and pass the holds into settle. Start with a held trial on a clone, retain the existing route for an already successful edit or if a rounded tuple needs accommodation. Check requested against achieved coordinates even for fixed points skipped by `seed_point`. Keep topology changes on their own route. Exact point clamping alone may overconstrain rounded arcs. Test the six-decimal fillet, the rational arc, the shared-centre offset and the Trim success before calling the existing engine sufficient. This is a proposal, not an implemented or timed repair.

**Prevent fixture drift.** Make the fixture a gesture list using the window's existing editor. Start from the shared drawing helper pattern in `app/src/sketch_tools/demo_tests.rs:9–31`. Feed real landing data through `actions.rs:378–397`, `sketch_ui.rs:517,636–682,808` and `Drawing::place_landed`, typed Size or Return and `commit_receipt` in `sketch_tools/relations.rs:1186–1231,1272–1360`. Select through picks, add holds with the same commands, and copy whole loops through `sketch_copies.rs`. Keep deliberately synthetic holds explicitly labelled. Compare the initial saved topology, IDs and relations against hand records before the existing Return grid. Include clicked and typed slots, unlinked and linked paths, both seed and copy, and a remote long-text check. This is a separate test refactor. No duplicate relation builder.

## Scope and cleanup

Built once with `cargo build --release --offline -p solid -p solid-remote-client`, four build jobs and four test threads. [Build output](build.out) reports 5.58 s and existing Makepad configuration warnings. Branch `slotcorners1`, HEAD `44143e64ac0d535e9f5bf0b3feaaac75e7305c0a`. No app or crate diff against the merge `c3e6a333`. No source edits, commits, suites, demos or gates.

All listed tool families with editable outline fields have three entries per measured cell. No Polygon, no outline field for an open chain or centreline, no changed reachable value on the converted reference and no numeric Direction on an existing pattern. I did not exhaust every possible chain, direction, pattern count or hold combination, exercise every point of each outline, or test a repair. I measured standalone Point separately within the 57. The 57 include separate targets on the same tool, not 57 distinct field names. Sketch name, part transforms, drawing-time Size and Dimension's own Value are outside the outline-field count. Initial scouting included a redundant line-to-axis angle, an edit of the Radius selector instead of Value, and an unchanged Centre V control. These were excluded and the controls rerun with a point-to-axis Distance, the Value input and a changed V. [Main output](table.out) retains the discarded V attempt. [Additional output](extra.out) has its replacement.

All 170 private hidden windows were ended by remote quit and checked gone by PID against pgrep. [Process records](processes.txt) and [checks](checks.txt) include the exploratory windows. The trial worktree is clean. No process from this measurement remains running.
