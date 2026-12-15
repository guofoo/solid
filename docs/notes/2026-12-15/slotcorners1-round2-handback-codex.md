# slotcorners1, round 2 (N-371): hand-back of the Codex engineer, 2026-12-15, 12:50

Kept as it came: first the engineer's last message, then the round's section of its report
(`report.md` in its folder, lines 542 to the end). The links are to its session folder.

---

**Round 2 complete.** Head `418d5a1923815223edf8bd3b4a26213de7356d27` on `slotcorners1`. The tree is clean. All commits remain local.

[Full report and evidence](</private/tmp/claude-501/s/283008210176/scratchpad/codex/rectsize1/report.md>)

### Commits

- `fa77392d` — merged `main` at `f1a5bdd1`, including barfit4.
- `dcece453`, `5809ebcd` — red table and additional fixtures.
- `ef76fd52` — three laws and changelog.
- `418d5a19` — additional Diameter coverage.

### The three laws

**Keep the side.** `edit_sketch_checked` checks the settled sketch before committing. The exhaustive match in `sketch/fields/pose.rs` uses directed components for Horizontal and Vertical, dot products for Parallel and FilletCorner, cross products for Perpendicular, interior Angle and line-side relations, and contact type and enclosing radius for round tangencies. The remaining relations have a determined position, signed displacement or continuous family of solutions. Every arm is documented individually in the report.

Small trial movements predict where followers should start the full solve. The final check rejects a changed side. Prediction is bounded and cannot establish that every possible solution has been found.

**Former solve first.** `sketch/fields.rs` tries the original transaction before the temporary hold. The Corners fallback can be restricted at one condition.

**Keep recipes.** The same file checks Row and Ring records and the implicit Mirror and Offset links before accepting topology changes.

### Grid

| 702 cells | Before | After |
|---|---:|---:|
| Ordinary reaches | 397 | 500 |
| Reaches with sentence | 26 | 26 |
| Refused | 137 | 176 |
| Of which excessive | 16 | **0** |
| Wrong accepts | 142 | **0** |

The reviewed model had 163 failing cells, including five incomplete refusal receipts.

Against `main`, all 391 valid former reaches were byte-identical. Another 52 wrong shapes were corrected, 41 destructive or impossible edits refused, 83 newly reached and 135 remained unchanged. The 55 review snapshots also preserved every valid former reach.

Independent removals failed on content in 152 side cases, two former-solve cases, four recipe cases and 90 hold cases, including the original 17.

### Hidden windows

Moving either loop 30 mm produced seed `(40,10)–(80,30)` and copy `(35,5)–(85,35)`. Narrowing the copy to 38 gave seed X limits 16–44. Typing onto the seed gave `(15,15)–(45,25)`. The 8 mm narrowing refused unchanged and named Offset.

All five dimension comparisons passed after correcting a Python comparison error. Maximum geometric difference was below 10⁻¹¹ mm. Undo restored every successful starting file.

### Final runs

| Run | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|
| Release build | — | — | — | 5 |
| Grid | 18 | 0 | 0 | 23 |
| Source guards | 34 | 0 | 0 | 92 |
| Twelve sketch targets | 180 | 0 | 0 | 190 |
| Sketch unit tests | 4 | 0 | 0 | 4 |
| Whole model | 892 | 0 | 4 | 5,614 |
| Whole app | 1,390 | 0 | 4 | 12,161 |
| Volumes | 39 | 0 | 0 | 130 |
| Demos | 34 | 0 | 0 | 872 |

[Exact commands and timings](</private/tmp/claude-501/s/283008210176/scratchpad/codex/rectsize1/slot-round2/runs.txt>)

The changelog records the corrected Offset examples and the remaining rounded three-instance Ring copy refusal. The engine was unchanged, so its conditional run was unnecessary. All requested runs completed.

All 98 private windows acknowledged `quit` and were confirmed gone. Nothing I started remains running.
---

## slotcorners1, round 2 · 15 December 2026 · N-371

**Final head `418d5a1923815223edf8bd3b4a26213de7356d27` on `slotcorners1`**, in `.worktrees/new/reviewP`.

| Commit | Work |
|---|---|
| `fa77392d` | Merge of main `f1a5bdd1` into `c17c9d3d`, including barfit4 |
| `dcece453` | Red table through the drawing, copy and field commands |
| `5809ebcd` | Extend the table to a projected rim and following fillet |
| `ef76fd52` | Side check and reach, former solve first, recipe check and changelog |
| `418d5a19` | The same straight-side fixtures driven by a tangent circle's Diameter |

### Result

| Grid | Ordinary reach | Reach with sentence | Refused | Of which excessive | Wrong accepted | Correct refusals missing Offset |
|---|---:|---:|---:|---:|---:|---:|
| Original 273 plus 10 negative controls | 174 | 26 | 83 | 0 | 0 | 0 |
| New 419 on the reviewed model | 223 | 0 | 54 | 16 | 142 | 5 |
| New 419 repaired | 326 | 0 | 93 | 0 | 0 | 0 |
| All 702 before | 397 | 26 | 137 | 16 | 142 | 5 |
| **All 702 repaired** | **500** | **26** | **176** | **0** | **0** | **0** |

The original 283 retained the previous results. The first two rows combine the Stage 2 results with the new red cases. Excessive refusals and correct refusals missing Offset are included in Refused. Wrong accepted is separate and includes recipe losses. A sentence means the centre moved (21) or the outline lost Width and Height (5). Each green case takes three Returns. The table counts one case once. With the ten extra Slot controls outside the count as in Stage 2, the repaired 692 are 500, 26 and 166.

[Red cases](slot-round2/red6.csv) · [Additional red-build diameter controls](slot-round2/diameter-red.csv) · [Repaired cases](slot-round2/bytes-trial.csv) · [Additional repaired diameter cases](slot-round2/bytes-trial-diameter.csv) · [Checks](slot-round2/checks.txt)

The red run used the reviewed production code on the merged tree. The 349 cases in red6 had 163 failures. The further 70 tangent-diameter controls passed on both versions. There were 56 wrong Corners partners, 28 wrong Widths, 28 wrong Heights, 11 wrong U moves and 12 wrong V moves. Three externally tangent rounds became internal. Four topology edits lost links. Fourteen rectangle Centre translations, the triangle and the slanted slot were refused unnecessarily. Five otherwise correct point refusals omitted Offset.

### What changed

1. **Keep the side.** All typed outline and coordinate edits, including edits routed to a driving dimension, reach `Document::edit_sketch_checked` in `crates/model/src/document/sketch.rs`. It runs `prior.check_followers` on the settled answer at line 897 before the document change. Pointer drag remains outside this check. The comparison uses stable IDs and the operands of each surviving relation. It excludes the user's own points and curves and looks for movement of other operands, including a radius change. A typed loop can cross a fixed line. There is a special case for the free partner of an Offset. At exactly twice the gap it can land at its original coordinates on the wrong side. The tool's ordered Parallel and distance pair identifies that link even at zero partner displacement.
2. **Reach.** In `sketch/fields/pose.rs`, `solve_field` first tries the requested edit. A wrong branch or an unsuccessful straight Offset solve gets a small trial of the change. `predict` extrapolates the movement of followers from that trial and solves the full request from this starting pose. It tries fractions 1/16 and 1/256, then at most 1/4096, smaller for long movements across a narrow gap. These are private trials. Only the accepted final pose enters Undo. Fixed and part coordinates are excluded from extrapolation. The predictor is bounded, so it does not prove impossibility if all trials fail. The final check still refuses a changed side. No engine, platform, vendor, file format or pointer-path change.
3. **Former solve first.** `sketch/fields.rs:79–92` runs the original transaction including its settled-value check before trying the loop hold. Rounding can then be absorbed without changing a displayed coordinate. Rectangle Centre also gets the rigid hold if a straight Offset made the ordinary translation fail. The single place to restrict a future Corners fallback to a narrower predicate is the `Outline::Path` arm of `let hold` at line 83. The ordinary route runs ahead of that gate.
4. **Retain recipes.** In the same file `keeps_recipe` compares Row and Ring pattern records. Mirror and Offset have implicit links. It checks symmetric pairs across the outline and straight or radial offsets when the side list changes. The other checks still preserve constraints and datums. The receipt gives the old tuple and “Changing those corners would remove or change a constraint.”

### How the model decides the side

The exhaustive match is in `crates/model/src/document/sketch/fields/pose.rs`, in `Pose::branch`. It has no wildcard. A sign refers to an oriented curve, using its stored endpoint order. The cross product below is the 2D determinant. A continuous family of solutions needs no branch label. Other relations can still split a family, for example a horizontal line of given length.

| Constraint | Branch test or reason there is no separate side |
|---|---|
| Fix | One supplied position. |
| Coincident | One shared position. |
| PointOn | One continuous line or rim. |
| ArcContact | One surviving interval of the arc. |
| FilletCorner | Dot the contact-to-sharp vector with the contact-to-other-end vector. A corner beyond the contact stays beyond it. |
| Horizontal, Vertical | Sign of the nonzero U or V component respectively. Reversing the endpoints of a nondegenerate horizontal or vertical line requires collapse. |
| HorizontalPoints, VerticalPoints | Equal V or U respectively. Independent points can coincide and pass each other. |
| Parallel | Dot product of directed sides distinguishes parallel from antiparallel. |
| Perpendicular | Cross product of directed sides distinguishes the two quarter turns. |
| Tangent, TangentAt | For a line and a round, take the side of the centre on the directed line. For two rounds distinguish external contact from internal by centre separation versus the larger radius. Internally, the sign of the radius difference records the containing round. TangentAt also has its specified contact point. |
| Equal | One equality of lengths or radii, with no orientation in the relation. |
| Length, Distance | A positive length leaves a continuous circle of directions. Zero distance means coincident. |
| DistanceToLine, DiameterToLine | Cross the line vector with start-to-point. A zero gap has no side. Diameter is twice the unsigned gap. |
| DistanceToRound | From a line, side of the round centre on that line. From a point the centre locus is continuous. The rim measure and inside flag are already stored. |
| Radius, Diameter | One positive radius. |
| Angle | At a shared corner, cross the rays, using the arc tangent at an arc corner. Reversing a fixed ray convention on both readings preserves the comparison. A directed angle or a straight or zero angle has a single orientation. |
| Midpoint | One midpoint. |
| Symmetric | Reflection determines the partner uniquely. |
| TranslationX, TranslationY | Signed displacement of the named coordinate. |
| OffsetRadius | Signed radial difference. The existing solver rejects a collapsed round. |

### How the 419 cases are generated

`app/src/fields/tests/size/tools/poses.rs` reuses the editor, drawing and copy commands in `tools.rs`. It sends a text input Return through `commit_fields`, reads the panel and receipt, parses the serialized file, checks numbered partners, relations, dimensions, datums, IDs, counters and recipes, repeats twice, and checks Undo or unchanged file and revision on refusal. Hand coordinates and dimensions supply the expected figures. The projected-rim fixture builds the cylindrical stock and attaches the sketch through the model, then uses the drawing and dimension commands. The angle variant removes the selected direction labels through the editor. The axis variant uses the Dimension tool's point and guide picks and a far-side click.

| Family | Cases | Reach | Refuse |
|---|---:|---:|---:|
| Corners from seed and copy | 70 | 56 | 14 |
| U and V from seed and copy | 140 | 112 | 28 |
| Width and Height of rectangle | 70 | 56 | 14 |
| Centre U and V translations | 14 | 14 | 0 |
| Diameter driving the same straight sides through tangency | 70 | 56 | 14 |
| Concentric offset diameters alone | 10 | 8 | 2 |
| Diameter with external Tangent or TangentAt | 20 | 16 | 4 |
| Add/remove × seed/copy × four tools | 16 | 0 | 16 |
| Rounded slot and triangle | 2 | 2 | 0 |
| Fixed-axis crossing | 1 | 1 | 0 |
| Width or Height routed through Length | 2 | 2 | 0 |
| Fillet extension | 4 | 3 | 1 |

The seven straight-side variants are the H/V, Parallel and DistanceToLine pair alone, then with Perpendicular and a corner Angle, line-round Tangent, line-round TangentAt, DiameterToLine, DistanceToRound to a cylindrical support, or a linked Sketch Fillet. This includes both the fixed support and the moving guide. The five requests cover a far move, narrowing, landing on the partner's old limit, growth and collapse. A size alone cannot translate, so its far request moves the limits by more than the gap. The projected rim fixes one side, so its Corners overlap case matches the two U limits. A Centre can only translate. Straight Offset copies expose Corners instead of Width and Height. The seed collapse uses a 5 mm inward Offset. The point collapse also fixes the far corner, since otherwise the pair could translate. The circle cases use both rims. I did not form nonexistent field combinations or enumerate arbitrary angles, link depths or pattern counts.

### What main reached

[Model reversal](slot-round2/before.diff) · [Byte comparison](slot-round2/compare.out) · [Grid by case](slot-round2/grid-comparisons.csv) · [Review probes by file](slot-round2/side-comparisons.csv)

I built the merged sources with the two model files restored from main `f1a5bdd1`, then built the repaired version. Temporary test instrumentation emitted complete serialized bytes before and after the first Return. Both versions used the same test inputs. [Comparison script](slot-round2/compare.py) compares the actual bytes, including the initial files. All grid starts matched.

| 702 grid cases | Count |
|---|---:|
| Main wrote an edit, repaired build produced the same bytes | 391 |
| Main wrote a wrong shape, repaired build reached the correct partner | 52 |
| Main accepted an impossible narrowing or dropped a link, now refused | 41 |
| Both left the file unchanged | 135 |
| Newly reached | 83 |

Of 484 changes on main, 391 are byte-equal and 93 deliberately differ under laws 1 and 3. **No valid former reach was lost.** The 52 corrections are seven variants of Corners growing the seed exactly 10 mm per side, 21 each of Width and Height, and three tangent-circle Diameter edits. Main could leave the old 50 mm copy inside a seed widened from 40 to 60. For a 20 mm circle externally tangent to an R4 circle, typing Diameter 70 could put their centres 31 mm apart instead of 39. The 41 new refusals are 37 impossible narrowings and four missing recipes. The triangle and the slanted slot now give the original bytes.

The [side probes](slot-round2/allside.py) ran in 41 windows per build. Of 55 paired snapshots including repeats, dimension controls, Row Apply and two drags, 20 edited snapshots are byte-identical, 12 remain unchanged, 21 newly reach, and two formerly destructive Row edits now refuse (fifth point and replacement arc). The shared-corner probe uses the reviewer's corrected shared2 route. [Before](slot-round2/side-before.out) and [after](slot-round2/side-trial.out) include the three-instance Ring. Its seed now reaches. The 120° copy still refuses its rounded dimension tuple on both builds. This listed refusal is outside the 702 and remains open.

### Independent removals

Each run changed one condition, ran the grid, restored the file and checked for a clean tree. [Runner](slot-round2/cuts.py). Each failed on content.

| Removed | Failing cases |
|---|---|
| [Side comparison](slot-round2/cut-side.diff) | [152](slot-round2/cut-side.failed) including 56 Corners, 28 Width, 28 Height, 14 Centre, 11 U, 12 V and 3 external circle contacts |
| [Former solve](slot-round2/cut-former.diff) | [2](slot-round2/cut-former.failed), the slanted slot and equilateral triangle |
| [Recipe check](slot-round2/cut-recipe.diff) | [4](slot-round2/cut-recipe.failed), an added corner on Row, Mirror and Ring copies and a removed corner on a Ring copy |
| [Corners hold](slot-round2/cut-hold.diff) | [90](slot-round2/cut-hold.failed), the original 17 (10 copies, 5 seeds, 2 fillets), 56 further reachable Corners, 3 further fillets and 14 refusals missing Offset |

### Release windows

[Saved parts](slot-round2/parts/trial/) · [Receipts](slot-round2/twins2.out) · [Driver](slot-round2/d.py) · [Twin drawings](slot-round2/twins.py). The checked pairs have directory names ending in `-checked`. All values came from the node JSON. The driver checked the whole replacement before Return. Each pair began with byte-identical files. All three typed saves matched each other. One Undo restored every successful starting file. The first eight point IDs are the two loops. The two translation controls also materialized the origin.

| Edit and control in mm | Seed bounds | Copy bounds | Largest difference from control in mm |
|---|---|---|---:|
| Move copy +30, Length 50 and origin distance 35 | (40,10)–(80,30) | (35,5)–(85,35) | 8.06 × 10⁻¹² or less |
| Move seed +30, Length 40 and origin distance 40 | (40,10)–(80,30) | (35,5)–(85,35) | 9.34 × 10⁻¹² or less |
| Narrow copy to 38, Length 38 | (16,10)–(44,30) | (11,5)–(49,35) | 1.47 × 10⁻¹⁴ or less |
| Copy onto seed, Lengths 40 and 20 | (15,15)–(45,25) | (10,10)–(50,30) | 1.47 × 10⁻¹⁴ or less |
| Copy width 8, Length 8, both refused | (10,10)–(50,30) | (5,5)–(55,35) | 0 |

The last typed receipt starts “Corners stay at 5,5; 55,5; 55,35; 5,35.” It lists the related constraints and ends “Could not keep the Offset on its original side. Distance Point 6 to Line 2 = 5 mm would change sides.” The three refused files exactly equal the original.

### Changelog

The untagged entry now covers Offset, Sketch Mirror, Row and a two-instance Ring, gives the 30 mm move, 38 mm narrowing, 8 mm refusal and 5 mm fillet examples, and explains refusal to break a link. Still open describes six-decimal copies and the three-instance Ring. The other main entries are untouched. [Changes since the merge](slot-round2/changes.txt).

### Runs

The [runner](slot-round2/run.sh) sets `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. All cargo commands ran offline, one heavy run at a time. Seconds from [date readings](slot-round2/runs.txt) include compilation. Counts below are Rust test functions, windows for side runs, pairs for twins, bodies for the volume gate and scripts for demos. Build rows have no test counts. `$STAGE` denotes the report's `slot-round2` folder.

The early red runs include fixture development. The merged app was used throughout, with the model at the cited revision. The preliminary app module run used the first working implementation. The requested final grid, sketch tests, guards, whole crates and gates used the restored final head. I corrected a missed second Equal pick, a contact selected in place of the side, a fixed-axis example that the pointer route already refused, selection on the attached support and a check that incorrectly expected a separate fillet Length to change. Red6 and diameter-red are the completed red measurement. The first byte capture interleaved console output, so I repeated it with captured output. The byte-comparison runs for the additional 70 diameter cases were separate from those for the first 632. Between them only test code changed. The first twin script used a Python zip option unavailable here. Four comparisons errored despite the script exiting zero. I corrected the comparison, made errors fail the runner and reran all five pairs.


| Output | Command | Passed | Failed | Ignored | Seconds | Exit |
|---|---|---:|---:|---:|---:|---:|
| [red](slot-round2/red.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools::poses:: --nocapture` | 1 | 3 | 0 | 36 | 101 |
| [redmore](slot-round2/redmore.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools::poses:: --nocapture` | 1 | 3 | 0 | 24 | 101 |
| [red3](slot-round2/red3.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools::poses:: --nocapture` | 3 | 4 | 0 | 20 | 101 |
| [red4](slot-round2/red4.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools::poses:: --nocapture` | 4 | 4 | 0 | 17 | 101 |
| [build-before](slot-round2/build-before.out) | `cargo build --release --offline -p solid -p solid-remote-client` | — | — | — | 7 | 0 |
| [bytes-before](slot-round2/bytes-before.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields --nocapture` | 12 | 5 | 0 | 19 | 101 |
| [side-before](slot-round2/side-before.out) | `RUN=before python3 -u $STAGE/allside.py` | 41 | 0 | 0 | 77 | 0 |
| [first](slot-round2/first.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields --nocapture` | 17 | 0 | 0 | 33 | 0 |
| [preview-modules](slot-round2/preview-modules.out) | `cargo test --release --offline -p solid -- fields:: dimensions:: sketch_tools:: features:: dimension_edit:: sketch_ui:: sketch_copies::` | 491 | 0 | 0 | 219 | 0 |
| [preview-sketch-model](slot-round2/preview-sketch-model.out) | `cargo test --release --offline -p solid-model --test outlines --test sketch --test sketch_review --test sketch_tools --test sketch_anchors --test face_sketch --test sketch_file_roundtrip --test sketch_holes --test sketch_miss --test sketch_more --test sketch_motion_advice --test take_sketch_edit` | 180 | 0 | 0 | 214 | 0 |
| [preview-sketch-unit](slot-round2/preview-sketch-unit.out) | `cargo test --release --offline -p solid-model --lib -- document::sketch` | 4 | 0 | 0 | 9 | 0 |
| [red5](slot-round2/red5.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools::poses:: --show-output` | 4 | 4 | 0 | 46 | 101 |
| [red6](slot-round2/red6.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools::poses:: --show-output` | 4 | 4 | 0 | 25 | 101 |
| [bytes-before-all](slot-round2/bytes-before-all.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields --show-output` | 12 | 5 | 0 | 35 | 101 |
| [refined](slot-round2/refined.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields --show-output` | 17 | 0 | 0 | 45 | 0 |
| [build-trial](slot-round2/build-trial.out) | `cargo build --release --offline -p solid -p solid-remote-client` | — | — | — | 5 | 0 |
| [bytes-trial](slot-round2/bytes-trial.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields --show-output` | 17 | 0 | 0 | 32 | 0 |
| [side-trial](slot-round2/side-trial.out) | `RUN=trial python3 -u $STAGE/allside.py` | 41 | 0 | 0 | 85 | 0 |
| [twins](slot-round2/twins.out) | `python3 -u $STAGE/twins.py` | 1 | 4 | 0 | 14 | 0 |
| [diameter-red](slot-round2/diameter-red.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools::poses::a_straight_offset --show-output` | 1 | 0 | 0 | 31 | 0 |
| [bytes-before-diameter](slot-round2/bytes-before-diameter.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools::poses::a_straight_offset --show-output` | 1 | 0 | 0 | 16 | 0 |
| [bytes-trial-diameter](slot-round2/bytes-trial-diameter.out) | `cargo test --release --offline -p solid -- fields::tests::size::tools::poses::a_straight_offset --show-output` | 1 | 0 | 0 | 23 | 0 |
| [rebuild](slot-round2/rebuild.out) | `cargo build --release --offline -p solid -p solid-remote-client` | — | — | — | 0 | 0 |
| [twins2](slot-round2/twins2.out) | `SUFFIX=-checked python3 -u $STAGE/twins.py` | 5 | 0 | 0 | 23 | 0 |
| [cut-side](slot-round2/cut-side.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields --show-output` | 16 | 2 | 0 | 24 | 101 |
| [cut-former](slot-round2/cut-former.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields --show-output` | 17 | 1 | 0 | 24 | 101 |
| [cut-recipe](slot-round2/cut-recipe.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields --show-output` | 17 | 1 | 0 | 23 | 101 |
| [cut-hold](slot-round2/cut-hold.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields --show-output` | 15 | 3 | 0 | 24 | 101 |
| [build](slot-round2/build.out) | `cargo build --release --offline -p solid -p solid-remote-client` | — | — | — | 5 | 0 |
| [grid](slot-round2/grid.out) | `cargo test --release --offline -p solid -- fields::tests::size:: large_outline_and_point_fields` | 18 | 0 | 0 | 23 | 0 |
| [guards](slot-round2/guards.out) | `cargo test --release --offline -p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 34 | 0 | 0 | 92 | 0 |
| [sketch-model](slot-round2/sketch-model.out) | `cargo test --release --offline -p solid-model --test outlines --test sketch --test sketch_review --test sketch_tools --test sketch_anchors --test face_sketch --test sketch_file_roundtrip --test sketch_holes --test sketch_miss --test sketch_more --test sketch_motion_advice --test take_sketch_edit` | 180 | 0 | 0 | 190 | 0 |
| [sketch-unit](slot-round2/sketch-unit.out) | `cargo test --release --offline -p solid-model --lib -- document::sketch` | 4 | 0 | 0 | 4 | 0 |
| [model](slot-round2/model.out) | `cargo test --release --offline -p solid-model --no-fail-fast` | 892 | 0 | 4 | 5614 | 0 |
| [app](slot-round2/app.out) | `cargo test --release --offline -p solid --no-fail-fast` | 1390 | 0 | 4 | 12161 | 0 |
| [volumes](slot-round2/volumes.out) | `tools/gate/volumes.sh` | 39 | 0 | 0 | 130 | 0 |
| [demos](slot-round2/demos.out) | `tools/gate/demos.sh` | 34 | 0 | 0 | 872 | 0 |

### Scope and cleanup

All requested runs completed. The whole model and app crates ran once each, in sequence. Four model measurements and three app timing tests plus the separate app reference-solver replay were ignored by their suites. I did not enable ignored tests or run the engine suite. The branch changed no engine source. The demo gate ran all 34 scripts as distributed, and all 39 recorded bodies matched.

The 98 [private window records](slot-round2/out/processes.txt) include the superseded twin run. Each manual window acknowledged remote quit and was checked gone by pgrep, then checked again at hand-back. The gates managed their own windows. Foreground commands have ended. No process I started is left running. The worktree is clean, the diff since the merge passes the whitespace check, and all commits remain local.
