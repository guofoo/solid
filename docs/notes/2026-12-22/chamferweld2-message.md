# `chamferweld2`: the weld is found by what stands near a rail and not by a list of cases, and the charge is what moved (round 2 of law W). The message to the same Codex engineer, 2026-12-22 (decisions N-694, N-705, N-713, N-101, N-103, N-109)

Review DS is in (`notes-round2/review-ds-chamferweld1-report.md`, with its probes and tables in `notes-round2/review-ds-chamferweld1-evidence/`). What you built holds everywhere it reaches: on ten stocks that are not yours `main` misses the hand figure on 38 of 90 rows and your head on none of the exact route; with eleven later features, a reopen and an undo, `main` misses 190 of 270 and your head none; a placed copy scales the charge as it should; 46 ordinary Chamfers, 85 of your own failure probes and 30 tracked parts are bit for bit `main`'s; both take-outs are red. Your branch merges as it is, with tonight's batch (decision N-713). Do not change it: this round is a new branch on its head.

The review also says "Not clean", on 14 rows that `main` writes the same and your measurement does not see. They are this round.

## What the review found

1. **A rail welded along its length, beside a face that survives** (11 rows; `weld.rs` returns no weld). The measurement asks `width_on` only of a side face that did not survive, and compares only the stock's own vertices.
   - `mid_vnotch`: an Extrude of (0,0), (30,0), (30,6), (15,2), (0,6) by 20, the bottom edge chamfered. The notch's tip is 2 mm from the edge. At Size 1.999955 the body reads 2339.996 for 2340.002700 by hand, with a doubt of 4.4e-11 (6 rows, three on each side of 2).
   - `mid_rect_notch`: the same with a square notch 6 mm wide; 3059.996 for 3060.002700 (4 rows).
   - *A correction to the review's hand figures, by my own arithmetic.* On the rows of these two families with a Size over 2 the review compares with "the limit", the figure at 2. The Chamfer is not oversize there (the face is 6 mm wide at its ends): by hand the V-notch is 2400 − 15 × Size² and the square notch 3120 − 15 × Size², less a term of the gap squared. At 2.000045 that is 2339.997300 where the body reads 2340.004: a miss of 0.006750 and not 0.004050. The built volume rises by 90 for each millimetre of Size across the band where the true one falls by 60. Compute the hand figure in the test.
   - `cross_cyl`: a cylinder of radius 10 and height 20 with a cross-bore of radius 4 whose top is 2.0 mm below the rim, the rim chamfered at 1.99999: 5181.117483 ± 0.001220 for 5181.120624. A tangent contact: no vertex of the stock is near (1 row).
2. **A corner that slides further than the zone** (3 rows, `slanted15`). The neighbour meets the rail at 15°, so a shortfall of 0.000045 mm moves the corner 0.000174 mm along it, and the filter of the vertex loop in `weld.rs` (`gap <= rail_zone + old.tolerance + rounding`) drops it as no weld. At Size 1.999955: 1897.127 for 1897.132335.
3. **The price is larger than the law said** (its item 7). The charge is the weld's distance times the whole skin. On your own row `90 0 200 2000 1.5 1.4999500390625` 0.019984 mm³ moved and 42.134303 is charged (2,108 times), and the figure is written at a step of 100 mm³; on a part of 2 m, 20.00 moved, 748.11 charged, a step of 10,000.
4. **One row of the from-triangles route**, listed apart: `ang150` at Size 1.99995 takes `chamfer_as_before` on both trees and its area reads 4379.115 ± 0.000000244 for 4372.769 by hand, 6.35 mm² off. Its volume's doubt (± 65.70) holds; its area's does not.

## Ruled: law W, second part

Law W stands as it was given to you: where a Chamfer's blend moves a corner of its stock, the exact body stands and every figure written from it carries what the move can have changed. Three things are added.

1. **Found by cause, not by case.** The blend welds only where something of the stock stands within its zone of a rail without lying on it. So that is what is asked, and of everything: a vertex, an edge that comes near without crossing, an edge that crosses twice a hair apart, on either side face, at an end or along the length, beside a face that survives or one that does not. Three patterns were missed because the measurement looks for patterns. Whether you ask the stock (what stands within the zone of the rail as asked) or the result (the rail as built against the rail as asked, along its whole length, and the stock's edges against the result's) is yours to choose and to show. A measure that adds the review's three cases to the two it has is not accepted: say why yours cannot miss a fourth.
2. **The distance is the move, not the gap that caused it.** A corner that slid along an oblique neighbour by the gap over the sine of the angle is the weld's, however far that is. What bounds it is the geometry (the zone and the angle), and a vertex the Chamfer cut away is still no weld. Say what the bound is.
3. **The charge is on what moved.** As far as I can see a weld moves the blend's own faces and the outlines that end at the welded place, and the stock's surfaces stay where they are: show whether that is so. The whole skin at the distance is safe and is 37 to 2,108 times too much. Derive the local bound for the volume, the area and the centre, say why each is an upper bound, and show charged over moved on every row: never under 1, and the largest named with its part. Mind the V-notch: there 150 mm³ move for each millimetre of gap, more than the gap times the blend's own face (85 mm²), so the distance or the surface charged is larger than the first guess. If a bound you can prove is still more than about ten times what moved on an ordinary part, say on which and why, and stop there: a safe coarse step is better than a fine one that is not proved.

Nothing else changes. Outside the band, and on every row your head already holds, a figure may only gain digits; none may leave its hand figure. No route changes; one that does is listed with why.

## Asked

1. **The measure and the charge, by the law.** The change under `vendor/` in commits of its own.
2. **The table grows from lists**, in `crates/model/tests/chamfer_weld/`, hand figures computed in the test, each row on the body as built and after a save and reopen: volume, area and centre within what is written.
   - the review's 114 rows of its item 5 (its probes are in the evidence folder; they stay as tests, decision N-029), the 14 that miss among them;
   - one step to the side of each, from lists: a notch's tip at a quarter, a half and at each end of the rail, on either side face, with V angles from 30° to 150° and a square one; a neighbour at 5°, 10°, 15°, 30° and 60°, both signs of the gap, at 0.00001, 0.00003 and 0.000045; a tangent contact on both sides of tangency (a near miss, and two crossings a hair apart) with a bore and with an arc in the outline; the same on a rim; the scale controls (2 mm and 2 m) and the copy 1 km out;
   - beside each family, the rows outside the band on both sides: bit for bit what your head writes today.
3. **The row of item 4 above.** Say why that one row leaves the exact route when its neighbours stay. Give the from-triangles route's area a doubt that holds, on that row and on the from-triangles Chamfers of your own tables. If that is more than a term in one place, describe it and leave it; it is then a piece of work of its own.
4. **Take-outs**, each alone: red, one panic line, restored, green. The old measure put back (which rows); the gap taken for the distance (which rows); the whole skin put back for the charge (an assertion on the written step of the three rows of item 3 above is red).
5. **Nothing else moves.** Your 235 tracked files and 237 body roots, route, raw and written volume, doubt and sentence: unchanged, or finer on a welded row and listed. `tools/gate/volumes.sh`. `shell_far`, `chamfer_runs`, `chamferend`. What the new measure costs: the CPU time of the Chamfers of your tracked list before and after.
6. **For the changelog**, two sentences a person can check: what is now seen that was not (the V-notch in figures), and what the step is now on the 2 m part.

## Where you work

Your worktree is the same folder, on a new branch, `chamferweld2`, cut at your own head `c607aee4`, clean. That head is in tonight's batch and becomes part of `main` when its run is green; what you add is then this round alone.

The time box is three hours. At its end hand back what is built and proved, with what is left listed: a measure that sees every weld with the old charge is a round; a tight charge on a measure that still misses is not.

## Runs

As before: release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, in the foreground. The facade's whole crate, the engine's whole crate, the model's `chamfer_weld`, `chamfer_runs`, `chamferend`, `shell_documents` and `every_tracked_part_round_trips`, `tools/gate/volumes.sh`. The kernel is not changed; if you find that it must be, describe it and stop there. An exact build is asked with `MeshEngine::build_within` and 120 s of CPU. Every loop in a probe has a bound, and a probe has a CPU limit.

No app, no window, no demo: your sandbox cannot count the runs of the app's tests on the machine. The app's `mass_properties::` and `export::` are run on your head when you hand back, before a review is spent on it.

`patch` is an alias that fetches from the network in this shell: use `git apply`.

## The report

`report3.md` in your folder, and your last message the same text. First, in a paragraph: the measure as built, why it cannot miss, and the largest charged over moved. Then items 1 to 6 with their tables beside the report, each take-out with its panic line, every run with its start from `date`, exit, counts and seconds, what you did not run and why, `git log --oneline c607aee4..HEAD` with the commits under `vendor/` named apart, `git status --short`, and that nothing of yours is still running.
