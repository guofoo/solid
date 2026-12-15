# slotcorners1, stage 2 (the repair: typed Corners held while what is linked follows): the hand-back (Codex, gpt-6.3-astra, high effort; 01:30 to 06:36 on 2026-12-15)

Session `01a2776f-ecd1-7bd2-be10-5ab149b9b5f3`, in `.worktrees/new/reviewP` on branch `slotcorners1`, head `c17c9d3d`, one commit on `main` at `b27e7605`. The last message first, then the report's stage 2 section as written (its links point into the session's folder; the cut, the checks, the windows' comparisons and the run records are in `slotcorners1-stage2-evidence/`).

## Last message

**Repaired and committed** on `slotcorners1` at `c17c9d3d352c4c38a51ac182ae3db0dc69de0b8a`. One commit after the requested merge of `main`.

[Stage 2 report](</private/tmp/claude-501/s/283008210176/scratchpad/codex/slotcorners1/report.md>) · [Run records](</private/tmp/claude-501/s/283008210176/scratchpad/codex/slotcorners1/stage2/runs.txt>) · [Saved parts](</private/tmp/claude-501/s/283008210176/scratchpad/codex/slotcorners1/stage2/parts/>)

### Grid

| 273 cases | Before | After |
|---|---:|---:|
| Ordinary reach | 157 | 174 |
| Reach with sentence | 26 | 26 |
| Refused | 90 | 73 |
| Excess refusals | 17 | **0** |

All three runs agreed through three Returns. Ten additional legitimate Slot refusals passed.

Removing the hold alone reproduced exactly **17 content failures** in 22 seconds — ten copies, five seeds and both fillet lengths. Restoring it cleared all 17.

The model temporarily holds the edited loop's vertices and arc centres. Rounded arcs sometimes require a retry with vertices held while existing relations recover the centres. The whole settled tuple must still match before commit. No temporary constraint or identity remains.

The 57 new cases use drawing and copy commands. The three older synthetic fixtures remain to isolate individual holds, with their limitations documented.

### Release windows

| Edit | Saved result matching Dimension |
|---|---|
| Row copy | 60 mm, spacing 45 |
| Row seed | 44 mm, spacing 45 |
| Fillet 54 | Sharp corner (54, 30), R5 |
| Fillet 60 | Sharp corner (55.714286, 30), R5 |
| Offset slot | 60 mm, R6 and R11 |

Maximum difference was 0.000000286 mm. Each Undo restored the original file. Both pointer drags were byte-identical across builds. Convert and both constrained topology changes remained refused and unchanged.

### Runs

| Release, offline | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| Grid ×3 | 9 each | 0 | 0 | 18 / 10 / 10 |
| App modules | 483 | 0 | 0 | 259 |
| Model sketch integration | 180 | 0 | 0 | 180 |
| Model sketch unit | 4 | 0 | 0 | 6 |
| Guards | 34 | 0 | 0 | 122 |
| Whole model | 892 | 0 | 4 | 5,684 |
| Whole app | 1,375 | 0 | 4 | 10,394 |
| Volumes | 39 bodies | 0 | 0 | 141 |
| Demos | 34 | 0 | 0 | 965 |

The warm release build took 0.17 seconds. Exact commands and exploratory failures are recorded in the report. No requested run was skipped.

**Tree clean.** All 16 private windows acknowledged `quit` and were confirmed gone with `pgrep`. Nothing of mine remains running.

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


| Output | Command | Passed | Failed | Ignored | Seconds | Exit |
|---|---|---:|---:|---:|---:|---:|
| [baseline](stage2/baseline.out) | `cargo build --release --offline -p solid -p solid-remote-client` | — | — | — | 3 | 0 |
| [red1](stage2/red1.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools:: --nocapture` | — | — | — | 13 | 101 |
| [red2](stage2/red2.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools:: --nocapture` | 0 | 1 | 0 | 18 | 101 |
| [held](stage2/held.out) | `cargo test --release --offline -p solid -- fields::tests::size:: --nocapture` | 6 | 1 | 0 | 24 | 101 |
| [rounded](stage2/rounded.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools:: --nocapture` | — | — | — | 1 | 101 |
| [rounded2](stage2/rounded2.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools:: --nocapture` | 1 | 0 | 0 | 19 | 0 |
| [preliminary](stage2/preliminary.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields --nocapture` | 9 | 0 | 0 | 28 | 0 |
| [build](stage2/build.out) | `cargo build --release --offline -p solid -p solid-remote-client` | — | — | — | 0 | 0 |
| [windows](stage2/windows.out) | `python3 -u $STAGE/windows.py fixed` | 5 | 0 | 0 | 24 | 0 |
| [drag](stage2/drag.out) | `python3 -u $STAGE/drag.py fixed` | 2 | 0 | 0 | 3 | 0 |
| [converted](stage2/converted.out) | `python3 -u $STAGE/convert.py converted` | 1 | 0 | 0 | 4 | 0 |
| [guards](stage2/guards.out) | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 34 | 0 | 0 | 122 | 0 |
| [modules](stage2/modules.out) | `cargo test --release --offline -p solid -- fields:: dimensions:: sketch_tools:: features:: dimension_edit:: sketch_ui:: sketch_copies::` | 483 | 0 | 0 | 259 | 0 |
| [sketch-model](stage2/sketch-model.out) | `cargo test --release --offline -p solid-model --test outlines --test sketch --test sketch_review --test sketch_tools --test sketch_anchors --test face_sketch --test sketch_file_roundtrip --test sketch_holes --test sketch_miss --test sketch_more --test sketch_motion_advice --test take_sketch_edit` | 180 | 0 | 0 | 180 | 0 |
| [sketch-unit](stage2/sketch-unit.out) | `cargo test --release --offline -p solid-model --lib -- document::sketch` | 4 | 0 | 0 | 6 | 0 |
| [edges](stage2/edges.out) | `python3 -u $STAGE/edges.py` | 2 | 0 | 0 | 4 | 0 |
| [cut](stage2/cut.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields --nocapture` | 8 | 1 | 0 | 22 | 101 |
| [grid1](stage2/grid1.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields --nocapture` | 9 | 0 | 0 | 18 | 0 |
| [grid2](stage2/grid2.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields --nocapture` | 9 | 0 | 0 | 10 | 0 |
| [grid3](stage2/grid3.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields --nocapture` | 9 | 0 | 0 | 10 | 0 |
| [model](stage2/model.out) | `cargo test --release --offline -p solid-model --no-fail-fast` | 892 | 0 | 4 | 5684 | 0 |
| [app](stage2/app.out) | `cargo test --release --offline -p solid --no-fail-fast` | 1375 | 0 | 4 | 10394 | 0 |
| [volumes](stage2/volumes.out) | `tools/gate/volumes.sh` | 1 | 0 | 0 | 141 | 0 |
| [demos](stage2/demos.out) | `tools/gate/demos.sh` | 34 | 0 | 0 | 965 | 0 |

The two baseline drags used `python3 -u $STAGE/drag.py before` and both passed. The volume gate compared 39 bodies, skipped none and matched the record for all 39. The unchanged demo gate passed 34 scripts. I ran both whole crates once on the restored head. The four ignored model tests are measurements. The four ignored app tests are three timings and the separate reference-solver replay of the demos. I did not enable ignored tests or run a separate engine suite. No requested run was skipped.

All 16 private manual windows acknowledged remote quit and were checked gone with pgrep, individually and again at hand-back. The gate handled its own windows. All foreground tasks ended. No process of mine is left running. The worktree is clean and the commit diff passes the whitespace check.
