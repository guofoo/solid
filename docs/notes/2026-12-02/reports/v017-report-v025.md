Can this be merged: Yes

**`v025` at `007a083` includes `main` at `4a04e67`.** The release build passed five consecutive runs of the new demo and all 22 earlier demos. The offline release suite passed **1,135 tests**, with one existing manual timing test ignored. An earlier v0.6 run timed out waiting for the flange trace while a timing run had the same sample open. Its isolated rerun passed. All hidden app processes exited. [Demo results](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017/v025/history-gate/results.log) · [Test results](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017/v025/history-gate/suite.log)

### Audit repair

Drawing, dimensions and the panel share one inspection per accepted sketch pose. Undo reuses the previous pose’s report. A refused solve leaves both the report and undo history intact. The repair and its measurements are in `5b19bc5`.

| Hidden-window edit | Before | After |
|---|---:|---:|
| 20 lines with shared endpoints | 82.3 ms | 45.9 ms |
| 200 lines with shared endpoints | 1,816.8 ms | 1,753.5 ms |
| 200 lines joined by coincidence relations | 15,805.6 ms | 15,366.3 ms |

Each entry is the median of six length edits, from Return to the updated dimension appearing in the window. The audit’s 46 ms and 480 ms figures measured the solve alone. Solving, the first inspection, drawing and panel updates still run on the UI thread. [Before](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017/v025/before.log) · [After](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017/v025/after.log)

### Rulings and proof

| Ruling | What was verified |
|---|---|
| 1. Diameter | Circle accepts a diameter and Dimension draws Ø. Arcs retain R. A v5 circle opened with R5, edited to R6, extruded and reopened with its radius driver intact. |
| 2. Centre Rectangle and Midpoint | The demo widened a centred 100 × 70 rectangle to 120 × 70 and checked all four corners at (±60, ±35). Tests cover click and typed sizes, height edits and standalone Midpoint on a sloped line. |
| 3. Mirror | Two mirrors made four bosses. Moving the seed to (26, 20) placed all four at (±26, ±20). Tests also cover resizing and reflected arcs with endpoints on the axis. |
| 4. Pattern | A row made five vents from one slot. Tests cover X, Y, picked-line rows and odd and even rings. A window check combined a four-instance ring with a row along a sloped centreline. An overlapping generated guide initially reversed that row. The original click now passes after a hit-testing fix. **Count is fixed at creation.** Relations and dimensions link the copies. Changing one count or spacing field across an existing pattern was cut. |
| 5. Offset | Changing a groove’s seed from Ø40 to Ø50 kept its 4 mm gap. Tests cover open lines and arcs, closed chains and slots. A collapsing arc or an offset that crosses itself is refused. |
| 6. Trim | Lines, circles and arcs split at shared crossings. The longest retained piece keeps the curve ID and named side face. Equal lengths use the first piece in stored curve direction. Tests cover both keyhole trim orders, crossing circles, surviving corner relations and counts of discarded drivers. Tangencies and overlapping spans supply no cut. |
| 7–9. History, files and demo | Each tool produces one named undo step. The demo undid four documents to empty, redid, saved and reopened them. Exact volumes were **73,486.726 mm³** for the vents, **3,141.593 mm³** for the bosses, **6,785.840 mm³** for the groove and **23,432.366 mm³** for the keyhole. The keyhole check uses circle area plus rectangle area minus the circular segment, multiplied by depth. |
| 10. Scope | The delivered tools operate on sketch geometry. Polygon, ellipse, spline, text, Extend and references to part edges remain outside this version. |

New constraint kinds and generated construction guides select **file version 21**. A legacy radius extrusion saved as v10. A reference-plane sketch saved as v19, advanced with a diameter driver, then returned to v19 when the driver was removed. Generated guides stay out of Sweep paths. [Window demo](/Users/edwardtan/git/solid-new/.worktrees/v017/demos/v0.25.sh) · [Neighbour tests](/Users/edwardtan/git/solid-new/.worktrees/v017/crates/model/tests/sketch_more.rs) · [Additional window checks](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017/v025/history-gate/extra/results.log)

### Exact build timings

Median of three fresh hidden-window launches per sample and build, with `SOLID_ENGINE_TRACE=1` and alternating run order. The paired reference captures machine load during this run. The three volumes matched between builds.

| Sample | v0.14.5 supplied idle | v0.14.5 paired | v0.25 | Exact volume |
|---|---:|---:|---:|---:|
| Flange | 926 ms | 1,793 ms | 1,993 ms | 77,851.393 mm³ |
| Bracket | 954 ms | 2,022 ms | 2,130 ms | 116,586.568 mm³ |
| Plate | 201 ms | 387 ms | 354 ms | 39,001.150 mm³ |

Both builds ran above the supplied idle timings. These samples exercise existing geometry, and the paired runs varied under shared load. The spread across runs prevents attributing these differences to the sketch tools. [Raw timings](/private/tmp/claude-501/-Users-edwardtan-git-solid-new/e653c8ab-5a1e-4355-9e31-e349e226bf59/scratchpad/codex/v017/v025/history-gate/timings/measurements.json)

### Merge handoff

- Merged Exchange, Measure and mirror, Planes, Enclosure and History. Resolved file-version selection in landing order, preserved the model exports, adjusted the future-version refusal test and combined the changelog entries. The History merge kept both its history-row exports and the sketch row direction export. Version 21 is free on this main. If v0.22 lands first, the second branch must reconcile the two file formats before merging.
- Earlier demo edits were limited to **v0.3** and **v0.5** for circle entry and labels, **v0.10** for three typed circle sizes, **v0.12** for counting diameter dimensions alongside radii, **v0.15** for its circle helper and **v0.21** for boss and bore diameters.
- Shared app files changed under `app/src/` were `main.rs`, `features.rs`, `dimensions.rs`, `dimensions/{display,display/guides,tests}.rs`, `sketch_ui.rs`, `sketch_tools.rs` and `sketch_tools/{relations,demo_tests}.rs`.
- Shared engine files were `sketch/solver.rs` and `sketch/solver/accuracy.rs`. Shared model files were `document.rs`, `document/sketch.rs`, `document/sketch/{drawing,loops,names,paths,relations,topology}.rs`, `file.rs`, `file/sketch.rs`, `lib.rs`, `tests.rs` under `crates/model/src/` and the `sketch` and `sketch_tools` integration tests.
- Updated `CHANGELOG.md`, `README.md` and `docs/ARCHITECTURE.md`. For the architect, record the demo and fixed pattern count in the roadmap, and the Trim identity rule and conditional file version in decisions. AGENTS.md needs no change.

**Three things to try by hand**

1. Move and resize one boss after two mirrors, then put a row along a centreline that overlaps a ring guide. Check all centres after reopening.
2. Trim the keyhole in reverse order with a feature on the retained side. Undo the cut and check its face pick and dimensions.
3. Offset a slot inward until an arc would collapse. Check that the refusal preserves the last solved shape and the previous undo step.
