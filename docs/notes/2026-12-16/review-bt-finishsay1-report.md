# Review BT, second read of `finishsay1` (round 2 at `8facdb90`): the Codex reviewer's report, 2026-12-16, 02:22 to 03:43

The reviewer's last message, kept as it came (a fresh Codex reviewer, a session of its own, who wrote none of the code). Its table of 237 edits, its runs and its scripts are in
`review-bt-evidence/`; the windows' records stay in the session folder
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-finishsay1/`, which a reboot clears.

---

Not clean

**Classes — a typed value lost, a misleading sweep receipt, and directions that omit the next step.** Review BT, 2026-12-16, `finishsay1` at `8facdb90`. BO’s original examples now pass. I would hold the branch for findings 1–4.

[Report and evidence folder](/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-finishsay1/). I compared private release builds against `main` at `9e8a4efe`. Its advance to `60b85a42` changed no app, crate, manifest or vendor code. I read whole nodes with `solid-remote PID ui find json=1`, replaced the full field, read the replacement back before Return, checked remote frames for drawn text and compared saved JSON and bytes. I used private copies, data and locks.

## Findings

1. **Retyping the displayed value silently loses a correction.** Open `dim/param01.solid`, Edit Sketch 1, pick Length 1, Save. Value and Properties say `19.987654`. Replace Value with `11`, then replace that with `19.987654` before Return. Return, Save. The previous “Saved …” stays up. The file is byte-identical at `19.987654322`. On `main` the same edit saves `19.987654`. Typing `19.9876540` works on the branch.

   Independently, set Box 1 Position X to `0.0000009`, Return, Save. The field says `0`. Type `11`, replace with `0`, Return, Save. The branch keeps `9e-7`, main saves zero. Typing `0.0` works. Both failures also reproduce without the intermediate 11.

   See `intentValue/`, `intentX/`, their `main-` counterparts and `repair.txt`. The equality check in `app/src/fields.rs` near line 479 treats text equal to the display as untouched. Rounding Value and flooring X create new collisions. Track actual editing separately from focus and Tab.

2. **Two different circular arrangements now get the same creation receipt.** In `app/src/finish/reach_parts/box.solid`, set Box 1 X to 100, Return, Escape, press Circular Pattern, pick Box 1, give angle `359.9999996` and count `3` with Return, choose Y axis, Save.

   The field says 360 and the bar says “Circular Pattern 1: 3 of Box 1 about Y through the world origin, over 360 degrees”. The file holds `359.9999996`. Properties gives 260 × 10 × 40 mm and 48000 mm³.

   Repeat with 360. Same receipt, file 360, 212.321 × 10 × 245.167 mm and 72000 mm³. The partial sweep includes the endpoint, putting the last copy almost on the first. A full circle spaces three copies around it.

   Main says “over 359.9999996 degrees” on creation. The six-place number is correct under N-396. The new ambiguity at `app/src/patterns.rs:217` matters because the arrangements differ. Say “partial sweep” or “full circle” alongside the rounded number.

   On both builds editing the first result to `360` keeps the partial sweep, while `360.0` makes the full circle. That edit behavior predates this branch. See `newalmost/`, `boundary/` and matching main folders.

3. **A failed body loses its next step.** At 760 open `badbody`, wait for Extrude 1’s overlapping outlines failure, Escape, select Extrude 1, press Sketch on Face.

   “The selected body could not be built: Cannot build this sketch because two outlines overlap. Extrude 1 failed. Cannot build this sketch because two outlines overlap. Nothing of Part 2 is shown”.

   Main begins “Click a flat face or a plane to start a sketch on it.” The branch drops that instruction. Tool first gives the same omission on both builds. The picker is still usable. Clicking Box 1 opens a sketch. No edit is needed to produce the refusal. See `unbuiltFalse/obstacle.json` and `main-unbuiltFalse/`.

4. **A single hidden part can lose the restart instruction.** Rename Part 1 in the box to “The housing that holds the long bearing on the left side of the assembly with the lubricator and the motor mounting plate”. Hide it, Save, press Sketch on Face, click Box 1 at 483.

   The bar gives the name followed by “is hidden. Show The housing that holds the long bearing on the left side of the assembly with the…”. At 760 it ends “then press Sketch on Face and click a flat face.”

   Show says “Sketch on Face cancelled”. Widening and clicking gives only “Selected the front of Box 1”. Pressing Sketch on Face opens it. Main gives the generic “To sketch on a face, pick a flat face of a part of its own” at both widths. The new direction loses the required action at 483. This is separate from the documented two-part notice cutoff. See `long483/words.png`, `longend483/hidden.solid` and `longend760/`.

## BO replay

| Place | Window | File |
|---|---|---|
| README bracket, Sketch 2 Y | 10 | 9.999999999999972 |
| Knob, D sketch Y and rotation X | 0, 180 | −1.4210854715202004e−14, 180 |
| Box rotated X 37, Z 30, Fit, face (630,420), rectangle (600,400)–(700,480), Sketch 1 | −1.996589, 3.458193, 3.009075 | −1.9965887751182247, 3.4581932003264777, 3.0090751157602305 |
| BO turned-sketches, Sketch 1 | 10.34909, 3.458193, 3.009075 | 10.349090124881775, 3.4581932003264786, 3.009075115760232 |
| Both rotations | 37, 0, 30 | 37, −0, 29.999999999999996 |
| Sketch 2 on copy 3, position | 24.846916, −43.036121, −37.446988 | 24.84691594035835, −43.036120820093714, −37.44698827884144 |
| Copy rotation | 46.240038, −33.565165, 0 | 46.240038195891856, −33.56516544222205, 0 |
| Add Cylinder after box X 12.3456789 and same turns | “Added Cylinder 1”, 81.34118, 20, 0 | 81.34118002017188, 20, 0 |

| Typed | Properties field and bar | File |
|---|---|---|
| 0.3in | Width 7.62 mm | 7.619999999999999 |
| 0.1+0.2 | Height 0.3 mm | 0.30000000000000004 |
| 0.7 in | Depth 17.78 mm | 17.779999999999998 |
| 1in/3 | Width 8.466667 mm | 8.466666666666667 |
| 1rad | Rotation X 57.29578 degrees | 57.29577951308232 |
| 12.3456789 | Position X 12.345679 mm | 12.3456789 |
| 0.000001 | Position X 0.000001 mm | 0.000001 |
| 0.0000009 | Position X 0 mm | 9e−7 |

The caption stayed Box 1. The computed size after division began “8.467 x 0.3 x 17.78 mm”. No settled field in these checks showed excess digits, minus zero or an exponent.

Both orders on `hidden` gave “Part 1 is hidden. Show Part 1, then press Sketch on Face and click a flat face.” Show gave “Shown Part 1. Sketch on Face cancelled”. Repress, Front, Fit, (650,425) opened Sketch 1.

Both orders on `a-done` after rolling back Fillet 1 gave “Fillet 1 is rolled back. Roll forward, then press Sketch on Face and click a flat face.” Roll Forward gave “Rolled forward to the whole part. Sketch on Face cancelled”. Repress, Top, (600,360) opened Sketch 3. Both ended “Line: click the corners. Return closes the outline” with Finish Sketch available.

**H.** At 483, 600, 760, 1000 and 1320, P6U with Part 2 hidden and Linear Pattern 1 selected said “Read the notice in Properties. Show Part 2, then select Union 1 in the tree”. Properties named the off-part copies. Show and Union reached “The bodies do not touch”.

Across 27 starts and 22 further BO setups, five and four respectively produced both notices directly through the closing. In the others hiding could drop the pattern notice, also on main. I did not count a missing closing as passed. P12U at 600 also reached both after “Show Part 1 to select its rows”, selecting the pattern and following the Part 2 direction. The 72-character name worked. I did not reproduce BO’s 56-character two-hidden cutoff.

**Computed and untouched.** Eight Measure pick pairs apiece on the fresh turned box, BO’s patterned document and the imported bracket included misses. I read 29.809 mm to a face and 0 mm to its plane, a cylinder axis through (81.341, 0, 0), imported faces 22 to 4 “about 0 mm. Face angle 90°” and parallel faces 0 mm apart. No roundoff leak seen.

Width 4.12345678 showed 4.123457 with solved corner X 4.123456779974388. Return, four Tabs, Finish, Save left identical bytes. So did untouched Length, Diameter, Distance and positions 1.12345612 and 1.12345624, both shown as 1.123456. Changing X to 1.12345633 preserved Y.

## Fields and sentences beyond BO

[Whole readings for 237 edits](/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-finishsay1/readings.tsv) include comparison runs, captions, Properties, file changes and paths. The table groups repeated inputs.

A–E mean `2.123456789`, `0.0000005`, `-1.234567891`, `2+1/3`, `0.3in` (angles `1rad`). “Standard” means 2.123457, 0, −1.234568, 2.333333, 7.62 (57.29578). “Full” means 2.123456789, 5e−7, −1.234567891, 2.3333333333333335, 7.619999999999999 (57.29577951308232). Refusals kept the previous saved value.

| Place | Typed | Field and sentence | File |
|---|---|---|---|
| Point U, V | A–E | Standard, “Point 1 at (2.123457, -20)”. Properties says “Point 1 at (2.123, -20)” | Solved U 2.123456788999996 for A |
| Corners, first X | A–E | Standard in the list, “Updated outline” | Solved points |
| Rectangle and circle centres | A–E | Standard, “Updated outline” | Solved centres |
| Width, height, circle diameter | A–E | C refused, circle B also refused. “Line 1, 2.123 mm” and “Circle 1, diameter 2.123 mm” beside 2.123457 | Solved geometry |
| Centre Rectangle Size | A–E × 15 and 40.123456789 × 20.987654321 | Preview 2.123 × 15 or 40.123 × 20.988, C refused | A 2.123457, B 5e−7, D 2.333333, E 7.62, pair 40.123457 × 20.987654 |
| Circle Size | A–E, 20.123456789 | “Circle diameter 20.123 mm”, B and C refused | 20.123457, A 2.123457, D 2.333333, E 7.62 |
| Length and Diameter Value | 19.987654321 then 19.987654322, B–E | Both 19.987654 in Value and name. C refused with “Conflicts with Length 1 = -1.234568 mm”. Diameter B encloses no usable area | Both long values retained, Length B 5e−7, D and E full |
| Sketch Fillet Size | A–E, 2.512345678 | B and C refused. “Corner rounded at 2.512346 mm. Change Value to resize it” | Full accepted radii |
| Hole X, Y, diameter, depth | A–E | Standard and matching receipts. Y at E left 7.62 pending with “Centre outside the face”. Negative sizes refused | Full accepted values, pending Y unchanged |
| Cylinder Hole From end and Angle | A–E, 0.0000004 | A 2.123457. Negative distance refused, negative angle 358.765432° | Both builds round to six, B becomes 0.000001 and 0.0000004 becomes 0 |
| Section offset | A–E | Standard, “Section Offset 2.123457 mm” | View only, identical document |
| Linear X, edge, cylinder | 4.123456789, 0.000001 | 4.123457 or 0.000001 mm apart on X and edge. Cylinder ends “3 of 3 holes cut” or “1 of 3 holes cut” with omitted copies 0.000001 and 0.000002 mm away | Both spacings retained |
| Spacing | A–E | Standard except B. Creation “Enter nonzero spacing of at least 0.000001 mm”. Edit “Spacing must be at least 0.000001 mm so the copies do not lie on one another” | No B pattern or change, others full |
| Count | 3, 2.999999, 2.999999999, −3, 2+2, 3in | 3 then “Count 4”. Fractions and negative refused, inches rejected as a length | Integers 3, 4 |
| Circular sweep and Centre X | 120.123456789, A–E | “over 120.123457 degrees”. Sweep B too close, C out of range. Centre standard | Full accepted values |
| Rib thickness, extrusion depth | A–E | Standard, C refused. “Thickness 0 mm” for B | B 5e−7, extrusion signed −5e−7 |
| Plane distance, Draft | A–E | Standard, “Plane distance 2.123457 mm”, “Draft 0 degrees” with downstream plane failure | Full |
| Revolve | A–E, 359.9999996 then 360 | Standard except C refused. B “Angle 0 degrees” with failed features. Both near-full entries display 360 | B 5e−7, second 360 kept 359.9999996 |
| Density and Union | A–E, 1.123456789 and 2.123456789 | C and E refused. Union names Box 1’s 1.123457 g/cm³ and Cylinder 1’s unused 2.123457 g/cm³ | Full accepted densities |

**Shared with main.** The point discrepancy, three-place outline descriptions, initial Size rounding and cylinder storage rounding predate the branch. These limit the changelog’s “The file keeps every digit.” A computed line length can legitimately use N(b). Point Properties literally repeats the editable pair. The raw cylinder draft briefly appeared before the receipt. I checked again after the answer.

**Names and history.** In a version-10 rectangle with a diagonal of 72.11102550927978 the field, drawn label, constraint entry, status and Properties agreed on “Distance 1 = 72.111026 mm”. Main gave 72.111 in the name. The object row stayed Sketch 1. Names are generated from IDs and values, absent from saved constraints. I found no identity lookup by the rounded suffix. The named conflict passed in the model.

Undo and Redo said “Undo edit to Sketch 1” and “Redo edit to Sketch 1” and restored the corresponding values. Save named the path. No demo diff. The changed recorded savehand cell at line 206 concerns Loft’s first section.

## Directions and coverage

I tried 40 obstacle/order combinations with Save, Escape, Measure, Undo or another pick interposed. 34 opened in that pass. Both orders for the blend, Hole 1 copy 2 wall and blend rim missed the follow-up face. After waiting for the built body all six opened Sketch 3.

The triangular face led to a fixed sketch. The imported wall at (650,440) gave “The imported face 1 of replay-cone is curved” or the early “That face on replay-cone is curved”. Top opened on imported face 3. Multiple selection asked for one flat face or plane and opened after Save and a top pick. A sphere needed another flat support. A refused hidden Box 2 row left the previous Box 1 face selected on both builds.

At 483, 760 and 1320 the hidden nested Extrude 1 named Part 1. Waiting for “3 of 3 cut” after Show corrected my early misses. Both orders opened at all three starting widths. Rolled Fillet 2 failed on Roll Forward with “The edge is no longer at the stored point. Pick it again. Showing Box 2”. At 760 the top of Box 2 opened. At 483 the viewport measured one point wide and I hit edges or adjacent rows. I widened for reliable face picks.

Lost Plane 1 said “Press Escape, select Plane 1 and press Use Pick.” Picking a row cancelled Use Pick. A cylinder wall was refused as round. Reselecting, using Use Pick and picking a flat face gave “Updated Plane 1 from the side of Extrude 1 along Line 4”. I supplied Escape, reselection and Sketch on Face myself. All 12 early/settled trials and six curved refusals followed by repair opened on Plane 1. The update does not explain that last restart.

Five of six early trials kept “Plane 1 was still being built. Click its row again when it is ready” alongside the final failure. Clicking again got the repair direction. I separated this late answer under N-394.

One of three Chamfer rebuild orders asked “The displayed part changed while it was being rebuilt. Pick it again”. Repeating the click opened Sketch 5.

**What the tables prove.** All 258 edits read actual TextInput text before and after a synthetic Return. They also compare `shown_fields`, generated tree rows and any matching recorded status. They do not require the final visible sentence, rendered Properties prose, a saved file or real replacement and focus events.

Labels, units, refusals and extra Angle and Count cases are hand specified. Most numbers are formatted from the input. Placement and conversion checks use independent literals including 7.62 and 0.3. One row per discriminant and parseable numeric fields exclude alternate configurations, compound Corners and some sketch and tool controls.

The 1,209 builder texts use modified clones and eight inputs with literal expectations. They skip Count, nonparsing texts and refused shape parameters. Invalid shapes cannot be displayed in that state. Counts, lists and other omitted controls are reachable. A broken numeric text can itself fail the parse filter.

The 58 support cells give 16 immediate starts, two tool-first sketch-row cancellations stopping at the sentence, and 40 follow-ups. Show and Roll Forward condition the restart on the actual words. The helper supplies repair steps and chooses the largest flat face without checking which support opened. It adds a box for the sphere and hidden-only scene. It can pass finding 3. The held plane is released into success.

Multiple selection needs selection first. A fresh click cannot normally hit an absent mesh or start inside an existing solve. I cannot rule out deferred orders.

## Runs and take-outs

All cargo runs used release, offline and four build and test threads. Seconds came from `date`. [Exact commands, filters, dates and exits](/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-finishsay1/runs.tsv). P/F/I means passed, failed, ignored.

| Command or filters | Exit | P/F/I | Seconds |
|---|---:|---:|---:|
| cargo test -p solid --no-run | 0 | — | 3 |
| cargo build -p solid -p solid-remote-client, branch / private main | 0 / 0 | — | 1 / 203 |
| solid — bar_answers, bar_fit, bar_history, finish | 0 | 149/0/0 | 526 |
| solid — fields, measurement, mass_properties, patterns, dimensions, inspect_view | 0 | 265/0/0 | 187 |
| solid — field_numbers | 0 | 1/0/0 | 709 |
| solid — seam, clocks, temp_places, sources, new_features, window, demo_lines | 0 | 39/0/0 | 71 |
| solid-model — 31 filters in `modelnames` | 0 | 31/0/0 | 95 |
| tools/gate/demos.sh v0.1.1-checks, 1–5, 7–12, 14–16, 19–26, 28, 30–34 | 0 | 29/0/0 | 964 |

Private HEAD archive and target, one removal at a time with `git apply`, reversed and verified byte-for-byte. Each failed on content.

| Removed | Exit | P/F/I | Seconds | Failing assertions |
|---|---:|---:|---:|---|
| Receipt callers | 101 | 0/6/0 | 248 | fields/tests.rs:166 Length 19.988, dimensions/tests.rs:965 corner 2.512, mass_properties.rs:516 missing 3.123457, bar_answers/support.rs:127 all three spacings 4.123, :703 sweep 120.123, :731 thickness 7.123 |
| Six places, floor retained | 101 | 0/3/0 | 398 | fields/tests.rs:454 151/1209 wrong, bar_answers/numbers.rs:82 conversions 6/8, :48 placements 11/30 |
| Floor | 101 | 0/2/0 | 20 | fields/tests.rs:20 “-0”, numbers.rs:82 X 0.000001 instead of 0 |
| Directions | 101 | 0/3/0 | 103 | support.rs:477 ten faults across six cells, ending “Selected the top of Box 1” or “Selected the bottom of Extrude 1”, :684 “Wait for the plane”, :504 “Wait for the selected body to rebuild” |
| My Section receipt change | 101 | 9/2/0 | 10 | inspect_view.rs:477 21.881 versus 21.881217, :527 −2.346 versus −2.34567 |

Window scripts, seconds and exits in run order — replay 18/0, more 62/0, focus 4/0, matrix 113/1, corrections 24/0, cross 43/0, sides 333/0, extra 67/0, repair 69/0, lastchecks 31/0, followchecks 60/0, finalchecks 14/0, pairschecks 15/0.

Matrix used the wrong button name Y. I reran with Y axis and isolated the cylinder seed after nested insertion was refused. Script exit denotes completion, not every pick succeeding.

## Limits and changelog

The ordinary Show, Roll Forward, Use Pick, spacing and measurement descriptions held. The open items about disappearing notices and temporary curved-face names fit my observations. The entry omits findings 1–4.

I did not force “The face is no longer selected”, “The body changed”, “is not displayed separately”, “is unavailable” or “changed while solving the sketch”.

I did not test every interruption against every obstacle and width, guarantee every alternate click hit a different part, produce two independently nested hidden headings or roll a plane past its input. Roll Back refused the first extrusion.

I did not complete all face picks at 483, reproduce every BO closing or all 18 measurement documents, exhaust every control/input combination, find a separate Plane angle control, induce recovery, verify every drawn label or force the diagonal conflict in the window. I did not retest unrelated changelog items, full crates, volumes or the full demo gate.

## End state

Clean `git status --short` and `git diff --check main...HEAD`. Round 2 changed 26 paths in app, model and CHANGELOG only. The full branch includes an earlier engine face_plane.rs change. No vendor change. No commit.

All 303 directly started windows matched their recorded PIDs, received remote quit, exited zero and were seen gone by pgrep. The gate managed its own windows. No review process remains.

[Saved report.md](/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-finishsay1/report.md)