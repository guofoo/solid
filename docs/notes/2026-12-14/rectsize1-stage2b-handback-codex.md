# rectsize1, the short round before the review: the hand-back (Codex, gpt-6.3-astra, high effort; 22:28 to 22:40 on 2026-12-14)

Session `01a2776f-ecd1-7bd2-be10-5ab149b9b5f3`, worktree `.worktrees/v018`, branch `rectsize1`, head `fc41bf49`. The last message first, then the report's section as written.

## Last message

**Committed `fc41bf49` on `rectsize1`.** N-358 is implemented. The changelog is updated.

[Report and saved files](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/rectsize1/report.md#before-review--n-358)

### Five restored reaches

| Coordinate | Remaining tie | Saved point |
|---|---|---|
| U | Horizontal | (18, 10) |
| U | Vertical | (18, 10) |
| U | None | (18, 10) |
| V | Vertical | (10, 18) |
| V | None | (10, 18) |

The receipt gives the point’s position, followed by “The outline is no longer a rectangle, so Width and Height are gone from Properties.”

All five typed moves were repeated by pointer drag in separate hidden windows. **Every pair of saved files matched byte for byte.** All holds survived, Properties showed Corners, and one Undo restored the original rectangle and file bytes.

### Grid

All three runs gave identical counts on all three Returns.

| Outcome | Cells |
|---|---:|
| Ordinary reaches | 103 |
| Reaches with a sentence | 16 |
| Unchanged refusals | 65 |
| **Total** | **184** |

Eleven sentences report centre movement and five report the change to a path. No silent misses or lost holds.

### Verification

| Run | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| Grid 1 | 7 | 0 | 0 | 24 |
| Grid 2 | 7 | 0 | 0 | 13 |
| Grid 3 | 7 | 0 | 0 | 8 |
| App modules | 466 | 0 | 0 | 276 |
| Model sketch integration | 95 | 0 | 0 | 164 |
| Model sketch unit | 4 | 0 | 0 | 3 |
| Source guards | 34 | 0 | 0 | 90 |
| Hidden-window comparisons | 10 | 0 | 0 | 13 |

The pre-fix regression check failed on exactly the five cells as intended. The initial window script also failed two overly strict floating-point comparisons, corrected at field precision and rerun successfully.

Whole suites were not repeated, as requested. All twelve windows were quit and confirmed gone. Worktree clean, nothing running.

## Report, the section of this round

## Before review · N-358

One commit on `rectsize1`, `fc41bf49f77679c6fb9bcf1a0c2394704054465b`, after `a0aa572b`. This replaces the Stage 2 ruling on five point edits. A coordinate that the drag solve reaches now commits even when the user removed enough ties for the corner to skew the rectangle. `Document::sketch_point_field` checks the settled coordinate as before, and returns whether an incident rectangle became a path. The field uses that answer for the receipt. The part-point refusal, all other refusals, pointer drag, ordered identities and the size solve are unchanged. The changelog describes the transition.

**184 cells, 103 ordinary reaches, 16 reaches with a sentence and 65 unchanged refusals.** Eleven sentences name a centre move and five name the loss of the rectangle fields. Each of the three independent runs gave those counts on each of the three Returns. No silent miss or hold loss. The five changed cells previously accounted for five of the 70 refusals. [Grid one](round3/grid1.csv) · [Grid two](round3/grid2.csv) · [Grid three](round3/grid3.csv)

### Window evidence

Point 1 began at (10, 10) on a 40 × 20 rectangle. Every typed receipt begins with the position below and continues “The outline is no longer a rectangle, so Width and Height are gone from Properties.” The existing freedom count and point hint follow. Seven freedoms remain with one tie, eight without ties. Selecting a side showed just Corners for the outline. The other vertices still displayed (50, 10), (50, 30) and (10, 30).

| Field and remaining tie | Receipt begins | Typed file | Drag file |
|---|---|---|---|
| U, Horizontal on Line 1 | Point 1 at (18, 10). | [Typed](round3/parts/typed-PU-H/after.solid) | [Drag](round3/parts/drag-PU-H/after.solid) |
| U, Vertical on Line 2 | Point 1 at (18, 10). | [Typed](round3/parts/typed-PU-V/after.solid) | [Drag](round3/parts/drag-PU-V/after.solid) |
| U, no ties | Point 1 at (18, 10). | [Typed](round3/parts/typed-PU-loose/after.solid) | [Drag](round3/parts/drag-PU-loose/after.solid) |
| V, Vertical on Line 2 | Point 1 at (10, 18). | [Typed](round3/parts/typed-PV-V/after.solid) | [Drag](round3/parts/drag-PV-V/after.solid) |
| V, no ties | Point 1 at (10, 18). | [Typed](round3/parts/typed-PV-loose/after.solid) | [Drag](round3/parts/drag-PV-loose/after.solid) |

All five pairs of saved files matched byte for byte. In all ten windows one Undo restored the original bytes, centre (30, 20), Width 40 and Height 20. Each folder also has the initial and Undo saves, UI readings and app frames. [Window script](round3/windows.py) · [First pair](round3/windows2.out) · [Other four pairs](round3/windows3.out) · [File comparisons and counts](round3/counts.txt)

### Runs

Release, offline, four build jobs and four test threads. Seconds come from date readings. The grid runs include seven tests each, including the large sketch worker. The selected app run includes the grid again. [Commands and times](round3/runs.txt)

| Check | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| [Pre-fix regression check](round3/before.out) | 0 | 1 | 0 | 18 |
| [Grid 1 and focused tests](round3/grid1.out) | 7 | 0 | 0 | 24 |
| [Grid 2 and focused tests](round3/grid2.out) | 7 | 0 | 0 | 13 |
| [Grid 3 and focused tests](round3/grid3.out) | 7 | 0 | 0 | 8 |
| [Initial window script](round3/windows1.out) | 0 | 2 | 0 | 3 |
| [Horizontal pair rerun](round3/windows2.out) | 2 | 0 | 0 | 2 |
| [Other four pairs](round3/windows3.out) | 8 | 0 | 0 | 11 |
| [App modules](round3/modules.out) | 466 | 0 | 0 | 276 |
| [Model sketch integration tests](round3/sketch-model.out) | 95 | 0 | 0 | 164 |
| [Model sketch unit tests](round3/sketch-unit.out) | 4 | 0 | 0 | 3 |
| [Source guards](round3/guards.out) | 34 | 0 | 0 | 90 |

The updated grid first ran on the old product code. The single table test failed on exactly the five expected cells, each showing 10 where 18 was requested. This was the regression check. The initial window script compared the Horizontal case to literal 10s and stopped before Undo on both windows. Both methods saved v coordinates 9.999999999999998 and 9.999999999999996 on the first two points. I changed only the script's comparison with the hand figures to field precision, retained the exact file comparison and reran the pair. [Original failures](round3/windows1.out)

The release app and remote client built in 1 second. No whole-crate reruns, demos or volumes in this round. All twelve windows, including the initial pair, exited by remote quit and were confirmed gone with pgrep. [Process record](round3/processes.txt)

All foreground runs ended. The worktree is clean. Nothing from this round is running.
