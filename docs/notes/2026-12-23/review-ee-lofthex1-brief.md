# Review EE: `lofthex1` (`8f3f5db8`), a convex flat body's Shell cut by its planes, and the test commit of `mitretopo2` under it (`e829b45f`). To a fresh reviewer of another kind than their engineer, 2026-12-23 (decisions N-760, N-758, N-750, N-749, N-706, N-701, N-101, N-103)

Two and a half hours. You wrote none of this. The engineer is a Codex agent; you are not.

## What it is

Review DF built Shells of Lofts between similar hexagons whose sections do not stand straight above each other, and the walls under an open rim came out thin: 8664.016 mm³ written for 8678.818 (`review-df-loftmatch1-report.md`, its probe `review-df-loftmatch1-evidence/probe_4.rs`, the rows `hex2_lean_*` and `hex3_*`, tables `item4_trial.tsv` and `item4_base.tsv`). `main` has the fault today. The cause, as the engineer measured it: the Shell's cutter eroded a convex stock by sweeping one polyhedron over its kept triangles, and under an open rim the sweep's facet is cut short by the other normals.

The repair (`lofthex1-report-codex.md`, tables in `lofthex1-evidence/`; the brief it answers is `lofthex1-brief.md`), five files of the engine, 84 lines:

- `crates/engine/src/shell/mitres.rs`, `cutter`: where every face of the stock is a support, the cavity is the intersection of the supports moved in by the wall, the opened ones not moved (`direct::cavity` in `shell/direct/convex.rs`, on the bevel tool's corner and closure code). It answered `Offset::Erode` there before.
- The erosion stays for an orthogonal stock whose plane solution failed.
- `crates/engine/src/shell.rs`, `convex_panels`: a Loft of straight sections whose bands are flat and convex goes to the cutter though its creases are under the display's threshold, and its stock is tagged flat (`topology::PLANAR`).
- Tests: a new binary `crates/model/tests/shell_loft/` (6,094 rows by the report, each against plane arithmetic of its own) and one moved control in `crates/model/tests/shell_documents/cover.rs`.

Your trial is the batch in front of the branch with the branch on it: over the base, the branch's nine files alone. Your base is that batch. Both hold `mitretopo2` (the Shell cutter's branch, with `scalestock1` merged into it), which `main` does not have yet.

## Asked

1. **First runs, on the trial.** The model's `shell_loft`, `shell_documents`, `shell_flush`, `shell_mitres`, `shell_corners`, `shell_walls`, `topo_sections`, `topo_far`, `planar_triangles`, `scale_stock`, `chamfer_runs`; the engine's `--lib shell::`, `shell_far`, `shell_flat`. Then the app's `mass_properties::`, which nobody has run on this head (the engineer's sandbox cannot): count the runs of the app's tests on the machine first, and with two there go on with the items below and count again later; it is run before your verdict, or the verdict says it was not. A red test is named in the first lines of your report, and the review goes on.

2. **The fault replayed.** The six rows of the table in `lofthex1-brief.md` and review DF's hexagon rows, on the base and on the trial, each against a hand figure of your own: the kept planes moved in by the wall, intersected, by a program of yours that calls nothing of the engine and nothing of the test's `planes.rs`. Wall thickness square to a leaning side a tenth of a millimetre under the rim, base and trial.

3. **The take-outs** (N-103), each alone: `cutter` answering `Some(Offset::Erode)` again where every face is a support; `convex_panels` answering false. Which tests are red, at which lines, with one message each. Restored, green.

4. **Read the change** (`git diff 76f91043 303b467f -- crates/engine/src`) with these in mind, and settle each by a row:
   - `cutter` now answers nothing where `cavity` finds no closed solution; it answered with the erosion before. A decline goes to `mitres::placed` and then to a refusal ("The shell's inner corners could not be verified…"). Which rows of the table go there (the report has four closure failures and twelve filled spans), and is any of them a part the base builds right?
   - The 24 rows the base built outside their step and the head refuses as a covered opening (`h-moves.tsv.gz`): for six of them, does the planes' cavity reach the opened face? A refusal of a part that has a right answer is a finding.
   - `convex_panels` puts the flat tag on the stock before the cutter has answered. A Loft it admits and the cutter declines: what is it told or built, and are its figures and their doubt what the base gives?
   - A band counts as flat within the engine's allowance (`EPS`, 1e-8 mm). A Loft whose upper section is turned by an angle that lifts one corner out of its band's plane by 1e-9, 1e-7 and 1e-5 mm: route and figures on both trees, against the hand figure of the body as drawn.
   - `convex_panels` reads the stock's triangles by position (two per matched edge per band, sides before caps). A Loft whose sections have different counts of corners, one with a hole, and one of three sections where the middle has an extra corner on a straight side: admitted or not, and right?

5. **One step to the side**, base and trial, each against your hand figure; a row outside its written step, or a part the base builds within its step and the trial refuses, is a finding:
   - Lofts of similar outlines the table does not have: a heptagon and an octagon, leaning two ways at once; an irregular convex pentagon; five sections.
   - A Loft between outlines that are not similar (a 20 × 10 rectangle to a 10 × 20 one; a hexagon to the same hexagon turned 10°): its bands are not flat. What takes it, and is it right?
   - Shallow creases: a square and a hexagon Loft whose side bands meet at 0.01°, 0.04° and 0.06°, walls 0.5 and 2, the top open (the report's two rows are triangular).
   - Convex flat bodies that are not Lofts and reach this arm: the 32-sided Extrude with a Draft of the report; a box with all twelve edges chamfered; a wedge cut from a box by a sloping Cut. Top, bottom and a side open.
   - A Shell of such a Shell (the code has a `nested` arm).
   - Walls just under and just over the wall at which one inner face disappears (not the whole cavity), on the three-section hexagon.

6. **The moved control** (`cover.rs`, four rectangular Lofts that the base refuses with "The shell walls do not close…" and the head builds: 2952.234, 4134.971, 23617.873, 33079.768 mm³). Your own hand figures for the four, volume and area. Is the base's refusal of them a fault the repair removes, or a refusal that was right?

7. **`mitretopo2`'s test commit** (`git show e829b45f`, two files under `crates/model/tests/shell_flush/`; decision N-758 left its read by another kind owed). Nine rows are added to the table and every row built from triangles gains an assertion: the shown volume and area within the engine's own claimed error of the planes' figure, each written figure within its step. Are the nine generated as the rows before them? Is any assertion weaker than before? The take-out the report names (`crates/engine/src/mesh_engine.rs:1060–1061`, the flat tag for an extrusion, out): red on which rows, and why not on the thirteenth; restored, green. Not asked again: the merge commit under it (`0f76018e`), whose code I compared with the cut that was measured.

8. **Nothing else moves.** `tools/gate/volumes.sh` on the trial: 39 bodies. The engineer's comparison of every tracked part's roots is taken as read (`h-parts.diff`, empty); say if a row of yours contradicts it.

## Not asked

The far rows (`mitrefar1`, after this). A Loft joined corner to corner anew (another branch, `loftmatch1`). The app's whole `finish::` and `refresh::`, the demos and the whole crates: another machine runs them on this tree.

## The verdict

First line "Clean" or "Not clean". A review is clean when it confirms no loss of work and no wrong part or number. A fault the base has too, the same, is listed apart and is not a finding against this branch. Then the items in order, each table as a file in your folder and named, every run with its start from `date`, the count before a run of the app's tests, exit, counts and seconds, and every probe you did not run.

If the time runs short, cut the allowance rows of item 4 first, then item 8, then item 5's last two lines, and say so.
