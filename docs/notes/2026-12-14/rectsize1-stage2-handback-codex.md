# rectsize1, stage 2: the hand-back (Codex, gpt-6.3-astra, high effort; 18:18 to 22:25 on 2026-12-14)

Session `01a2776f-ecd1-7bd2-be10-5ab149b9b5f3`, worktree `.worktrees/v018` (the old platform's copy), branch `rectsize1`, head `a0aa572b`. The last message first, then the report's second stage as written (its links point into the session's folder; the tables kept are in `rectsize1-stage2-evidence/`).

## Last message

**Stage 2 complete.** Both repair commits are on `rectsize1`, unmerged.

- `bc7a86d7` — laws 1 and 2, preserving identities and refusing incomplete edits.
- `a0aa572b` — law 3, temporary size holds and centre-movement receipts. Final head.

[Stage 2 report and evidence](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/rectsize1/report.md#stage-2)

### Results

| Outcome | Before | After |
|---|---:|---:|
| Ordinary reaches | 82 | 103 |
| Reached with centre movement reported | 0 | 11 |
| Reached with other unnamed changes | 36 | — |
| Refused unchanged, with explanation | 0 | 70 |
| Incompletely explained misses | 23 | 0 |
| Silent misses | 43 | **0** |

All 184 cells passed three consecutive entries. **No holds were lost.** The 22 permitted linked movements remain ordinary reaches.

Width 60 on the origin rectangle now reaches 60 immediately, with the corner fixed and centre (30, 10) reported. The held-rim circle reaches Diameter 30 with centre (15, 10). Both destructive Centre overlaps now refuse unchanged.

The common model transaction is `Document::edit_sketch_checked`. It checks the settled candidate before changing the document or Undo history. Large edits use the sketch worker. The displayed-pose wrapper remains unchanged.

### Independent put-backs

- Without law 1, all 14 overlaps lost holds.
- Without law 2, widths became 50, 55, 57.5.
- Without law 3, widths stayed 40, 40, 40.

Each failed on content.

### Verification

| Run | Passed | Seconds |
|---|---:|---:|
| Focused grid and worker checks | 7 | 15 |
| App modules | 466 | 212 |
| Model sketch checks | 99 | 183 |
| Source guards | 34 | 63 |
| Whole model | 889 | 4,657 |
| Whole app | 1,362 | 7,581 |
| Volumes | 39 | 128 |
| Demos | 34 | 959 |
| Hidden windows | 6 | 10 |

All six windows passed Save and Undo checks, exited through `quit`, and were confirmed gone.

Eight ignored measurement and parity tests remained ignored. The engine was unchanged. The bar can identify several related constraints without isolating a unique blocker.

The changelog is updated. Worktree clean, nothing left running.

## Report, stage 2

## Stage 2

The origin rectangle now takes **Width 60 mm on the first Return**. Its corner remains (0, 0) and its centre becomes (30, 10). Typing Centre u 60 on the fully dimensioned original leaves the centre at (20, 10), with the coincidence, both Lengths and the datum intact. No refused attempt appears in Undo.

### Branch and scope

Local branch `rectsize1` in v018, based on `main` at `57e67c776c8b02f266ada1917815075731e423d4`. This corrects my preliminary base reading of `702ea73a`, the parent of the notes and roadmap update. The two repair commits touch only the app, model and changelog. No merge or push.

* `bc7a86d72d4ce90ab3c46dd2a4b44513f21cfd2c` implements ordered identity and settled acceptance, laws 1 and 2, with the grid.
* `a0aa572b95a5deef14f16331cbf66cefeb28dc37` adds the temporary size hold, centre receipt, stronger grid checks and changelog. This is the tested head.

Properties goes through the unchanged `commit_fields` and displayed-pose wrapper. `features::edit_outline` checks Width, Height and Diameter at Properties precision, both coordinates and extents for a rigid Centre edit, and the entire formatted path for Corners. The point fields in `fields::apply_field` use the existing drag solve with its anchors and check the requested coordinate. Five point moves that used to reach but skew a rectangle are now refused. Pointer dragging is unchanged. Large sketch fields run on the existing sketch worker, covered by a test of the old document while a reply is pending and the one-step result afterwards.

The common transaction is `Document::edit_sketch_checked` in `crates/model/src/document/sketch.rs`. It checks the candidate after solving and settling, before changing the item, Undo or allocators. Field retyping keeps ordered vertices and edges even at an exact overlap. General path replacement retains its geometric matching. Changing the number or kind of Corners may change topology, but cannot take a hold away. The model's `sketch/fields.rs` prepares the typed line or circle at the new size. When a corner itself is fixed, on the part or coincident with a fixed point, the rectangle starts from there. This also preserves untied rectangles at the origin. The solver first tries to keep the seeded placement, then if necessary frees the temporary point holds while retaining the size via `solve_relation_holding`. No stored driver, datum, label or allocated ID is needed. Centre movement is reported at field precision. The bar names local constraints and retains solver explanations. Those names describe the related holds and need not be a minimal set of causes.

### What the 184 entries show

| Stage | Ordinary reaches | Reached with centre move reported | Reached with another change in the old classification | Refused unchanged with value and reason | Miss indicated incompletely | Silent miss |
|---|---:|---:|---:|---:|---:|---:|
| Measurement | 82 | 0 | 36 | 0 | 23 | 43 |
| Laws 1 and 2 | 101 | 0 | — | 83 | 0 | 0 |
| Final head | 103 | 11 | — | 70 | 0 | 0 |

The two repair rows have identical counts on each of three Returns per cell. Ordinary reaches include the 22 permitted linked changes, including sizes routed to their existing drivers. Those still have their own receipts. **No hold lost.** The fourteen overlaps now give twelve refusals and two rigid translations keeping their own Length. Width and Height each reach with a named centre move at Origin, Held, Converted, On and LooseOrigin. The remaining such case is Diameter with a fixed rim point. The Equal squares reach 60 × 60 about their centre. The Distance across a side and the circle Radius refuse the conflicting sizes.

The 70 refusals comprise 28 rectangle Centres including the 12 overlaps, 12 circle Centres, 15 point coordinates, 10 four-line Corners, two slot tuples, two spans and one radius. The five new skew refusals are Point U with Horizontal alone, both coordinates with Vertical alone and both with no ties. The rectangle must keep its fields even when a point could reach its number by distorting the outline.

[Final readings](stage2/table.csv) · [First commit](stage2/laws12.csv) · [Count output](stage2/counts.txt) · [Raw table run](stage2/table.out)

The lists in `app/src/fields/tests/size.rs` generate 160 Properties cases and 24 Sketch Row controls. The fixtures draw sketches and project real extrusion edges. To obtain a separate coincident endpoint, the fixture converts the edge before drawing the outline. The two Drawn cases use the drawing relations together, also repeated in fresh windows. Properties receives the widget's Return through `commit_fields`. Sketch Row uses its actual Apply Row action because its spacings are recipe controls outside Properties. Its regenerated translation rows are checked by seed, copy, direction, distance and count. The other entries compare the relation and dimension records including IDs, allowing only the selected existing driver to change value. Each pass reads the Save serialization back into a document and checks geometry, datums, part references and the bar. Refusals compare the entire serialized document and revision. Reaches verify one Undo. The grid uses the window controller, not 184 separate GPU processes. The checks below also save actual files from the release app.

### Independent put-backs

Each ran alone with the source restored by reverse application and a clean status before the next run. The first two used the green laws 1 and 2 commit, so holding the requested size could not mask an absent settled check.

* [Without ordered matching](stage2/without-order.out), 6 s. All **14** overlap cells failed their relation comparison. [Change](stage2/without-order.diff)
* [Without settled acceptance](stage2/without-measure.out), 7 s. The saved widths were **50, 55, 57.5** instead of three unchanged 40s. [Change](stage2/without-measure.diff)
* [Without size intent](stage2/without-size.out), 7 s on the final commit. The saved widths were **40, 40, 40** instead of 60, 60, 60. [Change](stage2/without-size.diff)

All three were assertion failures on content. [Runner](stage2/putback.py)

### Hidden release windows

Six passes in 10 s. Each had its own path, three entries, saved poses and one Undo. [Commands and checks](stage2/verify.py) · [Readings](stage2/windows.out) · [Launch, quit and pgrep records](stage2/processes.txt)

| Window | First Return and file | One Undo |
|---|---|---|
| [Origin rectangle](stage2/parts/width/) | Width 40 → 60. “Width 60 mm. The centre moved to (30, 10) mm. Held by Coincident: Point 1, Origin.” | Restored original 40 × 20 |
| [Original saved half step](stage2/parts/saved50/) | 50 → 60 with the same receipt | Restored 50 |
| [Drawn Centre u](stage2/parts/loss-RU/) | 60 refused. “Centre u stays 20 mm. Related constraints: Coincident: Point 1, Origin, Length 1 = 40 mm, Length 2 = 20 mm. The sketch cannot take that shape.” | Removed the preceding drawing |
| [Drawn Centre v](stage2/parts/loss-RV/) | 30 refused. “Centre v stays 10 mm” with the same three holds | Removed the preceding drawing |
| [Held rim](stage2/parts/rim/) | “Diameter 30 mm. The centre moved to (15, 10) mm. Held by Point on: Point 2, Circle 1 (Point 2 fixed).” Rim point stayed (0, 10). | Restored diameter 20 and centre (10, 10) |
| [Refused Centre](stage2/parts/refused/) | After changing Height to 30, Centre u 30 refused at 20, naming the origin coincidence. | Restored Height 20 |

The by-hand file available without a Length is the saved 50 mm result. I used it as saved and also restored the two right-hand x coordinates to 40 in a private input copy. The two fully defined overlap cases started with new paths, using Sketch Top, Rectangle from the origin and Size 40 × 20. All six remote quits returned success and the individual PIDs were absent from pgrep.

### Release verification

All commands were offline in v018, with CARGO_BUILD_JOBS=4 and RUST_TEST_THREADS=4. Durations are differences of date readings, including compilation. Counts overlap across the targeted and whole runs. [Command record](stage2/runs.txt) · [Count script](stage2/count.py)

| Run | Result | Seconds |
|---|---|---:|
| [First commit grid and focused checks](stage2/laws12.out) | 6 passed | 18 |
| [Final app and remote build](stage2/build.out) | Built | 5 |
| [Final grid, extra field and worker checks](stage2/table.out) | 7 passed | 15 |
| [Hidden release windows](stage2/windows.out) | 6 passed | 10 |
| [Model outlines, sketch, review, tools and anchors](stage2/sketch-model.out) | 95 passed | 175 |
| [Model document sketch unit tests](stage2/sketch-unit.out) | 4 passed | 8 |
| [App fields, dimensions, sketch tools, features, dimension edit and sketch UI](stage2/modules.out) | 466 passed | 212 |
| [Source guard command](stage2/guards.out) | 34 passed | 63 |
| [Whole solid-model, no fail fast](stage2/model.out) | 889 passed, 4 ignored | 4657 |
| [Whole solid, no fail fast](stage2/app.out) | 1362 passed, 4 ignored | 7581 |
| [Volume gate](stage2/volumes.out) | 39 compared, all as recorded, none skipped | 128 |
| [Demo gate, unchanged scripts](stage2/demos.out) | 34 passed, 0 failed | 959 |

Earlier development runs are retained. Two grid attempts failed while building fixtures. The first used the wrong world Z for the top face and expected the name of a nonincident Vertical relation where the reason is skew. The second converted an edge after drawing, which shared the vertex and made the additional coincidence redundant. Correcting the geometry and the expected explanation produced the green grid. The deliberate failures are listed separately above. A pre-existing unused-variable warning in `app/src/refresh/tests/field_numbers.rs` remains.

No engine changes, so no separate whole-engine run. I did not force the eight ignored tests (model measurements, app timing and a separate demo parity replay). The standard full demo gate ran. No change to drawing Size, driver edits, linked movement, pattern controls or the displayed-pose wrapper. The grid covers the specified holds and orientations, not every combination of constraints. The changelog records the limits of the bar's explanation.

The two full suites ran once each on the final head, model then app, followed by volumes and demos. All foreground runs exited. Final pgrep checks found none of my release windows or test processes. `git diff --check HEAD^^..HEAD` passed and `git status --short` was empty.
