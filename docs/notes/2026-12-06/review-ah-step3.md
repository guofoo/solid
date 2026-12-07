# Review AH: `step3` at `594bfe5a`, every fitted edge lies on both its faces

Reviewer AH (fresh, wrote none of it). Started 16:34, last run ended 17:54 (`date`).
Read-only: nothing changed or committed in any checkout; `git status --short` in
`.worktrees/reviewA` is empty. Every change (probes, a repair taken out) was made in a private
archive of HEAD, /private/tmp/claude-501/s/283008210176/scratchpad/reviewAH/copy (a git repo of
its own, its own target `reviewAH/target`). All logs below are in
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAH/ , each with its commit on line 1.
"Frozen" = /private/tmp/claude-501/s/283008210176/scratchpad/main-bin-5309ecaf/solid (5309ecaf is
an ancestor of the head; `main`'s code under crates/app/vendor/tools has not moved since the
merge base e9653cb4). "Head" = `.worktrees/reviewA/target/release/solid`, built at 16:35 from
594bfe5a (`build-head.log`).

## Verdict: **Clean** (no loss of work, no wrong part or number found); two record findings

The repair does what it says on every real part I made or exported. What is left is in the
record (the changelog's known problems), not in a number.

## 1. The designer's two parts by the command line (`item1-export.log`)

| part | frozen | head |
| --- | --- | --- |
| link | exit 1, no file: "No exact bodies to export. Left out Part 1: it would not read back from STEP (Solid 1 'link' was left out: face #1346: a boundary edge lies off its surface). Nothing of it was written" | exit 0, "Exported 1 body", 184632 bytes |
| lever-changed | exit 1, no file: "... (Solid 1 'lever-changed' was left out: face #831: a boundary edge lies off its surface). Nothing of it was written" | exit 0, "Exported 1 body", 77008 bytes |

Read back by the head's importer (`run-readback-linklever.log`): link 1 body 58163.491327216,
lever 1 body 31751.726389431 (the changelog's figures). The model's own read-back test
`designer_steps` passes on the head (`run-model-worktree.log`, section 8) and holds both to 1e-8.
My own measure of the written files (below): link 4.266e-6 mm, lever 4.515e-6 mm.
Export CPU: link 5.32 s frozen (fails at its read-back) against 12.08 s head; lever 2.17 s
against 3.75 s (user time, `/usr/bin/time`).

## 2. The table's measure

Read: `vendor/csg_brep_model/tests/kernel_fitted_edges.rs`.
- **Independent of the fit, yes.** Points are the edge's own 3D curve (`curve.evaluate_point`,
  what the STEP writer writes) on the edge's interval; distances are the test's own closed forms
  (plane, cylinder/cone, sphere, torus). Nothing of `flush_curve`/`fit_within_tolerance`/`span_gap`
  is used. The step measures a Hermite span against surface points at the UV Hermite span (12
  even parameters); the table measures the B-spline at 12 Gauss-Legendre points per knot span
  plus every knot: other points, another method.
- **What it borrows from the kernel:** which analytic surface a face is
  (`Cone/Sphere/Torus::is_nurb_surface_*`, tolerance argument 1.0, and the plane from the
  kernel's derivatives at the face's middle). That is the surface the STEP writer writes, so it
  is the right target for a STEP file; a face that is not recognised is a failure of the cell
  (conservative).
- **Could it pass with an edge off its face?** Not by the ends only (every knot and 12 interior
  points per span). Between the 12 points: my denser samples find 0.3% to 3% more (below). One
  latent gap: in the 12 slanted/round-wall cells **every** fitted edge touching a torus is
  allowed 4e-5 (not only the corner cut), and those edges are left out of the printed "largest
  distance" figure. My per-edge dump (`run-detail-head.log`) shows each of those cells has
  exactly 2 fitted edges, both the corner cut (torus/plane or torus/cylinder): so today nothing
  else hides under the 4e-5, but a future rail on a torus in those cells would.
- **Per-edge figures (`run-detail-head.log`, my probe `ah_detail`, every cell):** 664 cells, 661
  built, 3 refused (slanted boss 15 R1–R3, "Fillet Merge Failure"). 18 edges over 1e-5, all the
  corner cuts of the 9 cells (boss 10 slanted R1–R3, boss 10 and 15 on the round wall R1–R3),
  from 1.3665e-5 to 2.5250e-5. The worst other edge: 4.5111e-6, in "boss 18 small 12 distance
  140 step 7 R3 underneath".
- **My own measure, two ways.**
  (a) STEP files read as text by my own Python (`stepdist.py`: its own parser, de Boor with
  weights, 200 points per knot span, closed forms from the file's TOROIDAL/CYLINDRICAL/PLANE
  entities): link 4.2661e-6 mm (changelog 4.255e-6), lever 4.5149e-6 (4.510e-6)
  (`stepdist-head-link.txt`, `stepdist-head-lever-changed.txt`).
  (b) In the facade, 200 points per span and the distance to the face's **own NURBS surface**
  by a Gauss-Newton foot point (`run-own-head2.log`): worst cell's edge 4.5200e-6 (table
  4.5111e-6); slanted R1 second edge 2.2404e-5 (2.1709e-5); round wall boss 15 R2 1.4103e-5
  (1.3665e-5); the plane/cylinder sides agree to the digit. On three of the six edges my
  foot-point solver did not converge at some points (figures of 1e-3, which are my solver's,
  not the edge's: the same edges' other face and the table agree): recorded as not measured.
  So the table's figures are right and slightly low (0.2% to 3%), the worst non-corner edge
  is 4.52e-6, under the 5e-6 approximation tolerance and the file's 1e-5.

## 3. Each repair put back out (private copy)

- **The measuring step out** (`fit_within_tolerance` returns its points unchanged):
  the table (`run-table-stepout.log`): "664 cells, 661 built, the largest volume moved +0.00e0
  relative; 4535 fitted edges of 46506 spans; ... 4.351e-5 mm ...; 1206 edges over 1e-5 mm",
  **595 of 664 cells** fail. These are `main`'s figures exactly (the engineer's
  `r3-table-main-timed.log`: 595, 1206, 4.351e-5, 46506 spans). The model's STEP test
  (`run-designer-stepout.log`) **fails on both parts**: link "not written: ... face #1346 ...",
  lever "not written: ... face #831 ...".
- **The switch out** (`fit_to_trace_tolerance: false` at `fillet_geom/p5.rs`)
  (`run-switchout.log`): `ball_fit_tests::a_ball_that_does_not_fit_is_no_room_before_the_corners`
  **fails**: "r3.1: NoRoom, left: 3, right: 8" (VertexProblem instead of NoRoom); the other 3
  ball-fit tests pass. Kept fault 7 (ignored) then **passes**: the seam lies 3.331e-6 mm off its
  rounds. On the head it fails as recorded: 1.975e-5 (`run-fault7-head.log`).
- Not run with a repair out: the app's export test (its lever cells), the whole kernel library.

## 4. The architect's probe: the switch covers one of three ways

Way counters added to `srf_srf_intersection` in the private copy only (`ah_probe`), counted per
part, sequentially (`run-corners-head.log`, `run-corners2-head.log`):
- The table's 12 side cells: the switched call goes **way 2** every time (2 calls, 2 curves),
  so the 18 corner cuts are the switched ones.
- A 60 x 40 x 20 box, its two top edges at the corner rounded or chamfered (R5+R3, C5+R3,
  R5+C3, C5+C3), then the vertical edge at the corner rounded 2, 3.1 and 7, alone, with the
  edges that meet its top end, and with the ball-fit test's own three picks: 36 parts. Where the
  switched call is reached by these, it goes **way 1** (a plane's own intersection: the chamfer's
  plane or the temporary end plane), never way 2 or 3. Way 3 was reached once per part in
  C5+C3 by an unswitched caller only. I could not make the switched call take way 3.
- **Refusals beside `main`'s kernel**: the same 53 rows (36 corner parts, 12 side cells, 5
  boss-on-a-ball-wall parts) run on `main`'s `vendor/csg_brep/src` (`run-corners-main.log`):
  every refusal is **word for word the same** on both (diff in `cmp-main.txt`/`cmp-head.txt`):
  "the 3.1 mm fillet does not fit: a face it runs onto is narrower than that ..." (the
  ball-fit NoRoom) at r3.1 and r7 on R5+R3 with the test's picks; "runs into a neighbouring face
  ... (Fillet Merge Failure ...)", "cannot be built along a selected edge (Fillet Surface
  Computation Failure)", and raw "blend::fillet_executive::p2: upstream status 1007" (the last
  on both, already listed under N-117). Eight built bodies moved in volume by 1.6e-10 to 7.1e-10
  relative (head nearer is not known; no hand figure), none refused on one side only.
- **The table's refused cells**: slanted boss 15 R1, R2, R3 refused on head and on `main` with
  the same words ("the N mm fillet runs into a neighbouring face it cannot trim against ...
  (Fillet Merge Failure: Result Is Not A Closed Manifold Solid)").
- **By the command line, word for word, frozen against head** (`item4-export.log`): the
  documents' corner rounds (`reviewAH/docs/corner-*.solid`): C5R3 with its chain r3.1 and r7:
  both "without Fillet 2 (failed: The exact kernel reports that the 3.1 [7] mm fillet does not
  fit: a face it runs onto is narrower than that ...)", same file sizes, same read-back volume
  47181.106171913; C5R3 chain r2: both left out, "face #256: a boundary edge lies off its
  surface" (see finding 2). The other document variants did not reach the corner round: the
  app picks only sharp edges, and my picks of the ball-fit chain (two of them smooth) were
  refused "The edge is no longer at the stored point" on both builds alike. So the app-level
  word-for-word comparison covers the C5R3 parts and the walls; the rest was compared at the
  facade (above).

## 5. What a designer meets for what is left (`item45-export.log`)

Documents made by the document's commands (my `ah_parts.rs` in the copy), in
`reviewAH/docs/`, exported by `--export-step` on both builds:
- **Boss on the round wall** (disc r50, boss on its rim, cut by the disc's wall, foot rounded):
  boss 10 R1, boss 10 R2, boss 15 R1, boss 15 R3: on frozen and head alike, **left out with
  words, no file**: "No exact bodies to export. Left out Part 1: it would not read back from
  STEP (Solid 1 'roundwall-boss10-R1' was left out: face #213: a boundary edge lies off its
  surface). Nothing of it was written" (faces #213, #225, #213, #231). As the changelog says.
- **The fillet along a cylinder cut by a 30 degree plane**, R1 and R2: on frozen and head
  alike, **left out with words**: "... (Solid 1 'slantcyl-R1' was left out: face #285: a
  boundary edge lies off its surface). Nothing of it was written". The changelog says "Whether
  such a part is left out of a STEP file was not tried by hand": finding 1.
- **The boss against the slanted wall, my own way** (boss 10 at R1, R2, R3 with a 10 degree
  wall; R1 with a 15 degree wall; boss 15 R1): all **left out with words** on both builds,
  faces #424, #442, #426, #424, #424. Boss 10 R1 and R2 at 10 degrees and R1 at 15 also print a
  first line "[brep] the faces' names: topology::face::p2: upstream status 1001; the entities
  are listed without them" on both builds (to stderr; same on frozen).
- **Boss 15 at R1 against the 10 degree wall as a document builds** (it is not refused) and is
  then left out of STEP; the changelog's third known problem says it "is refused at every
  fillet radius from 1 to 3 mm": true of the facade's table cell, not of the document a
  designer makes (finding 1, second half). Same on frozen.
- None of these is written wrong: nothing that is written reads back as another body.

## 6. One step to the side (`item6-export.log`, `run-readback-*.log`, `stepdist-*.txt`)

| part | frozen: bytes, CPU | head: bytes, CPU | read back (frozen / head) |
| --- | --- | --- | --- |
| knob2 | 243927, 30.66 s | 245112, 30.55 s | 22036.265612524 / 22036.265606858 |
| knob-hole-timeout | 276029, 42.43 s | 277823, 42.21 s | 21954.234675605 / 21954.234669936 |
| enclosure | 93670, 5.02 s | 93670, 4.98 s | 77973.774293283 / same |
| pillow | 98483, 4.74 s | 98483, 4.85 s | 215555.397867100 / same |
| pb2 | 97117, 4.99 s | 97117, 5.14 s | 248503.238909648 / same |
| round on a cone R1, R2 (document) | 10309 / 10284, 2.28 / 2.38 s | same, 2.27 / 2.38 s | 28412.888459699, 28431.318389870 / same |
| chamfer beside a round (document) | 12754, 0.09 s | same | 47768.784625426 / same |
| sphere cut by a cylinder (document) | left out: "approximate: a ball inside a combination is built from triangles" | same | — |

Every part written on frozen is written on head, one body each, same volumes but the two knobs
(5.7e-6 mm3 apart, 2.6e-10 relative; the knobs' curves got 4 more spans, 659 to 663). Largest
edge distance by my STEP measure: knob2 4.3302e-6 both, pillow 3.7572e-6 both. Export CPU is the
same within 3% everywhere except the link (5.32 to 12.08 s, the part that was not written
before). The sphere cut by a cylinder never reaches the exact kernel (same on both).

## 7. The volumes (`run-volumes-head.log`)

`tools/gate/volumes.sh` on the head (worktree): "volumes: 39 bodies compared, 0 not compared, all as recorded"; 314.5 s of CPU; exit 0.

The diff of `tools/gate/volumes.txt` against `main` is three lines (knob-hole-timeout
21954.234547 to 21954.234546; knob2 twice, 22036.265483 to 22036.265482); in each the area,
faces and edges columns are unchanged (5722.1272 mm2, 33, 71; 5639.1908 mm2, 32, 69).

## 8. Runs

- Kernel library, private archive of HEAD (`run-kernel-lib-head.log`): **2589 passed, 0 failed**;
  the sorted list of names and results is identical to the engineer's `kernel-lib-before.names`
  (taken on `main`): `diff` exit 0 (I did not take `main`'s list myself).
- Facade crate, private archive of HEAD plus my ignored probes and counters
  (`run-facade-head.log`): **35 passed, 0 failed, 12 ignored** (9 + my 3 ignored probes);
  1564 s wall, 2281 s user CPU.
- Model, in the worktree (`run-model-worktree.log`): designer_steps 1 passed (link 58163.491290413 written, 58163.491327216 read, +6.33e-10; lever 31751.726372945 written, 31751.726389431 read, +5.19e-10); imported_step 15 passed, 1 ignored; opens_as_main 3 passed; sketch_file_roundtrip 6 passed; step_parts 1, step_round 1, step_seams 2 passed: **29 passed, 0 failed, 1 ignored**.
- Volumes: above.

## Findings, worst first

1. **(record) The changelog's known problems do not say what a designer meets for two of
   them.** (a) "A fillet along a cylinder cut by a slanted plane ... Whether such a part is
   left out of a STEP file was not tried by hand": tried: it is left out, in words, on both
   builds. Steps: `reviewAH/docs/slantcyl-R1.solid` (and R2): `solid --export-step out.step
   slantcyl-R1.solid` -> exit 1, "No exact bodies to export. Left out Part 1: it would not read
   back from STEP (Solid 1 'slantcyl-R1' was left out: face #285: a boundary edge lies off its
   surface). Nothing of it was written". (b) "A boss of radius 15 against the 10 degree slanted
   wall is refused at every fillet radius from 1 to 3 mm": the table's cell is; the same part
   made as a document (`reviewAH/docs/slanted-boss15-R1-lean10.solid`) builds its R1 and is then
   left out of STEP with "face #424: a boundary edge lies off its surface", on both builds. No
   number is wrong; the sentences should say what happens.
2. **(not this branch's; unlisted) A corner round over a chamfer and a round is left out of
   STEP on both builds.** `reviewAH/docs/corner-C5R3-chain-r2.solid` (a 60 x 20 x 40 box, a
   5 mm chamfer and a 3 mm round on two top edges at one corner, then the vertical edge there
   with the two edges at its top rounded 2): frozen and head alike "Left out Part 1: it would not
   read back from STEP (Solid 1 'corner-C5R3-chain-r2' was left out: face #256: a boundary edge
   lies off its surface). Nothing of it was written". Which edge it is was not traced. It is a
   kind the changelog's known list does not name (it names slanted and round walls); same on
   `main`, so not a regression of `step3`.
3. **(test gap, latent) The table allows 4e-5 to every torus edge of the 12 side cells**, not
   only to the corner cut the switch holds, and leaves them out of its printed largest
   distance. Today each of those cells has only the two corner cuts as fitted edges
   (`run-detail-head.log`), so nothing is hidden; a test that keys the allowance to the corner
   cut (e.g. the edge's end on the wall's face) would hold the rails too.

## Not run, and why

- The app's whole crate and `demos.sh` (the engineer's runs; no finding needed them).
- The app's export test with the measuring step out (only the model's STEP test was run out).
- `main`'s kernel library names taken by me (compared against the engineer's list).
- The table's CPU on `main`'s kernel against the head under the same conditions: my step-out
  run's user time (729.75 s) includes a kernel rebuild, so no CPU comparison of the table is
  claimed; export CPU times are in item 6.
- A part whose switched corner cut goes way 3: none of my 53 parts reached it.
- Boss-on-a-ball wall (5 parts): my geometry left the face beside the boss too narrow (every
  radius refused "does not fit", same on `main`); not a useful probe.
- My foot-point measure did not converge on 3 of 6 torus edges (recorded above).
- A window: never opened. No app was started with `--remote`; only `--export-step`.
