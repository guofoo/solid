# aboutdigits1, stage 2: the Codex engineer's hand-back, 2026-12-16 (08:55)

The engineer's last message, kept as it came (head `ee7e753b`; five commits on `217cb0f3`). Its tables of allowances and changed sizes are in
`aboutdigits1-stage2-evidence/`; the rest stays in the session folder
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/aboutdigits1/`, which a reboot clears.

---

No approximate figure shown in the tables missed by more than one display step after the repair, and the open 16-triangle Shell is refused.

## aboutdigits1, stage 2

I worked on `aboutdigits1` in trialB. The two test commits are `a51c712f` and `32c68e85`. The repair and changelog are in `120222c6`. The baseline was `217cb0f3`. At the start, `git diff HEAD main -- ':!docs'` was empty against `5b7d798c`. I kept that baseline. All evidence below is in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/aboutdigits1/`, called `$REPORT` below.

### What the window knows

- **Volume.** In `solid-engine`, `mesh_engine::lower` has the stock and result triangles together. `FinishSpread::blend` adds the absolute change in their volumes. This allows for the whole net cut being misplaced, including its ends. The displayed estimate still uses the existing facet correction. `Facets::shortfall` adds the allowance to the facet and cavity errors. `Mesh::shown_volume` adds rounding and sketch error.
- **Area.** I grouped triangles by oriented supporting plane in the stock frame, rounding the plane coefficients to 10⁻⁸. For each plane I compared the areas before and after subdivision. The allowance is the larger of total area lost and total area gained. This counts both old strips on a bevel even when the new face gives almost all their area back. `Mesh::shown_area` adds this to its own error.
- **Tighter box case.** A native rounded box is sampled directly. For parallel Fillets on a plain box with square ends the section lost is r²(1−π/4) along the entire length. There is no uncertain end or setback there. I kept the facet estimate for these cases. Applying the full allowance there first broke both existing `facet_table` tests, including a rounded box shelled 0.3 at ×0.1 that lost its volume. Both tests passed with the tighter case. No old tolerance or expected value was loosened.
- **Size.** `display::facet_shortfall` projects each facet's sag onto the axes and deducts the distance to each supporting plane. For slivers, neighbouring tangent planes limit excessive inferred radii. At a cut I retain the normal estimate up to the sag of a five-degree chord at body scale. `Mesh::shown_size` uses double bounds and allows twice the maximum remaining sag per axis plus twice the sketch miss and the movement of both extrema at each finish. It leaves exact sizes alone.
- **Mass and centre.** Mass uses the volume error times density divided by 1000 in grams, divided by 1000 again in kilograms. The centre keeps the first-moment correction and uses twice the volume error times the body diagonal divided by corrected volume. In `app/src/mass_properties.rs`, `BodyMeasures` and `State` keep size and usable area when volume, mass and centre cannot be given. R2 Shell is the one accepted row without a significant volume. Its area remains visible.
- **Inheritance.** `BuildPicks.spread` follows recursive lowering through stock and tools, holes, booleans and subsequent finishes. A repeat adds its own branch's allowance for every extra copy. A kept mirror doubles it. Rigid rotations project the span allowance onto the new axes. The cache key includes all five allowances. The final mesh stores them in `Facets`. There is no new file data or finer tessellation.
- **Shell.** Before caching, `shell::check_volume` requires `closed` to weld in the local frame at 10⁻⁸ mm, reject collapsed edges and find exactly one use each way per connected sheet. Two posts touching along a line are distinct sheets. My first global duplicate check rejected them. The final check connects across ordinary edges first and pairs the contact uses within each sheet. Signed material volume must still be positive and below stock volume. The grid cavity keeps its wall correction. For area I add the absolute wall correction plus its spread divided together by the smallest wall. A sampled opening adds a rim band of twice the stock diagonal times the wall, and a wedge of half that band times the wall to volume.

These are engineering bounds checked on the tables. They are not a proof for arbitrary intersecting cuts, mixed fills and cuts that cancel in net volume, or an arbitrary opening perimeter. The closure check tests edge incidence and signed material, not general triangle self-intersection. The changelog retains the two Chamfer rules (`chamfersize1`), short ends and the thick round lip. I changed no finish geometry, exact recipe, kernel or platform code.

### What failed before the repair

`bash "$REPORT/run-stage.sh" red2 cargo test --release --offline -p solid -- mass_properties::about:: --nocapture` ran on the last red commit. `python3 "$REPORT/cells.py"` groups its failures. X Y Z are size, V volume, M mass, A area, and Cx Cy Cz centre. A dash means no bad cell. The 92 numerical failures comprise X 14, Y 0, Z 18, V 18, M 8, A 21, Cx 1, Cy 7 and Cz 5. There were 18 additional failed inheritance checks, one missing area, one bare-size string check and one open Shell acceptance. The three failing tests reported 59, 20 and 34 failures respectively. The other two tests passed.

The stage 1 printed table has 39 operations before B. I included all four bare stocks, giving 43 rows plus six B evaluations. F is the 16 × 8 to 30 × 15 Loft over 40 mm, R the Ø16 to Ø30 Loft. Scale 2 doubles lengths. An interpolated third section gives the mesh, two sections the exact twin. Pair is Fillet then Chamfer. Trio adds Hole. The extra three Chamfers only apply to F1.

| Case | F1 | F2 | R1 | R2 |
|---|---|---|---|---|
| Stock | – | – | – | X Z and bare text |
| Fillet | V A | V A | – | X Z |
| Chamfer | Z V M A Cy Cz | Z V M A Cy Cz | X Z | X Z |
| Shell | – | – | A | X Z, missing A |
| Hole | – | – | – | X Z |
| Cut | – | – | – | X Z |
| Pattern | – | – | – | X Z |
| Mirror | – | – | – | X Z |
| Pair | V M A | V M A Cy | X Z | X Z |
| Trio | – | A | – | X Z A |
| Side | V A | | | |
| Bottom | V A Cy | | | |
| Square | – | | | |

The B documents are read from the review evidence. B Pair is item 6 of Together. B Trio is item 7, drilled off centre.

| B row | Red on baseline |
|---|---|
| Fillet | V A |
| Top Chamfer | Z V M A Cy Cz |
| Side Chamfer | V A |
| Pair | V M A |
| Trio | – |
| Shell | Accepted open, V M A Cx Cy Cz |

On a Fillet followed by each operation, every flat row also missed the inherited volume and area floors. Every round row missed the area floor. The table shows the independent numerical misses.

| After Fillet | Flat | Round |
|---|---|---|
| Pattern | V A | – |
| Mirror | V A | – |
| Cut | V A | – |
| Hole | – | – |
| Union | V A | – |
| Top Chamfer | Z V M A Cy Cz | X Z |

The tests parse the three Properties strings. A step is the smallest power of ten at least twice the figure's error, with a minimum of 0.001. `show_number` formats to three decimals and trims trailing zeros and the decimal point. For example, 87000 was written to tens for 86986.999882. Its error exceeded ten. This is the Properties path only. No field formatting changed.

Volume and mass use the independent sums in `app/src/mass_properties/about.rs`. The stocks are 40(128+240+450)/3 and 40π(64+120+225)/3. Hole subtracts 250π, Cut 640, Pattern triples and Mirror doubles. At scale 2 multiply volumes by eight. Edge losses use the stage 1 weighted cross-section sums. The other figures and interacting cuts use the exact twin. The wall sweep integrates the inner and outer quadratic sections and cubic first moments by Simpson's rule and sums the side trapezoids, floors and rim.

| Shell stock or control | Baseline | Repaired |
|---|---|---|
| 16 triangles, wall 2 | Open, 5738.99 | Refused with a change of thickness or opening |
| 26 triangles, wall 2 | Closed, 5012.095 | Closed, 5012.095 |
| 26 triangles, 0.2–3.1 by 0.1, ×1 | 28 closed, 2 refused | Same |
| Same sweep, ×2 | 28 closed, 2 refused | Same |
| Bare, Hole, Cut, Pattern, Mirror on each of round Loft and Sweep | 10 reference strings for V M A C | 10 identical |

At both scales the refusals are 1.1 and 1.6 times scale. They say “The shell must leave a cavity and some material. Reduce its thickness.” Each acceptance is independently checked for opposed welded edges and all nine figures. The additional size test covers a bored ball, sliced torus and thin Loft. All final table checks passed.

### Take-outs

`python3 "$REPORT/takeouts.py"` removed one term at a time with no other build running, restored the original bytes and checked clean status in between. Each command used `cargo test --release --offline -p solid --bin solid -- --exact mass_properties::about::<test> --nocapture`. Each failed on content, exit 101, 0 passed, 1 failed, 0 ignored.

| Removed | Test | Failure | Seconds |
|---|---|---|---:|
| Finish volume | review_bq_saved_files | BFillet V 10895.49 vs 10895.39629957801 step 0.01 | 21 |
| Finish area | review_bq_saved_files | BFillet A 3349 vs 3346.518633627282 step 1 | 18 |
| Size rounding allowance | interpolated_lofts_and_exact_twins | R2Stock X 59.98 vs 60 step 0.001 | 41 |
| Repeat volume multiplier | carried_by_each_operation | carryFPattern carry V 11.246562506568276 < 33.6965022835393 | 26 |
| Closure | review_bq_saved_files | BShell accepted open result, V 5738.99 vs 5012.0946917035 step 0.001 | 16 |

### Exact double-size Shell

This is a separate kernel finding. `python3 "$REPORT/integrals.py" && "$REPORT/integrals" > "$REPORT/integrals.txt"` re-integrated the accepted exact body. `python3 "$REPORT/measure-kernel.py"` compared it with the hand result and the triangles of those same planar faces.

| Scale | Hand mm³ | Signed triangles mm³ | Kernel at 10⁻⁹ mm³ | Kernel at 10⁻¹¹ mm³ |
|---|---:|---:|---:|---:|
| 1 | 5012.0946917035 | 5012.09469170348 | 5012.094281494563 | 5012.094281494026 |
| 2 | 40096.757533628 | 40096.757533628566 | 40096.7561378112 | 40096.75613780624 |

At ×2 the raw error is −0.001395817 mm³ and the written 40096.756 misses by −0.001533628. The engine allows only 1.3441×10⁻⁹ mm³. The four inner wall faces 6, 7, 8 and 10 account for 0.000367178 mm² of excess kernel area. The outer faces, floor and rim agree to rounding. Tightening integration did not recover the volume. A first probe including 10⁻¹³ returned upstream status 1001. The discrepancy is already in the accepted body's mass properties before display. I localized it to the inner wall integration or trims, without isolating a particular vendor routine. The kernel and the exact error assumption deserve review together.

### Changed text

`bash "$REPORT/sizes.sh"` replayed the 329 approximate item readouts from the stage 1 tracked corpus, using normal builds so named supports could resolve. It compared the old display bounds and formatter with `shown_size`. The earlier mesh-only scan could not resolve 97 inputs. The final scan had 314 identical and 15 changed, no build errors. `sizes.tsv` has the full paths and item ids. In the table, dated paths are relative to `docs/notes/`. P denotes `2026-12-05/exact1-probes/tight-out/private__tmp__claude-501__s__283008210176__scratchpad__exact1__copy__`. Braces list both files.

| Old → new size in mm | Item and files |
|---|---|
| 17.647 × 17.647 × 10 → 17.6 × 17.6 × 10 | #2 in `crates/model/tests/shown-as-tag/arc7.solid` and `2026-12-13/review-aq-4-evidence/parts/old-make-arc7-{make-arc7,save-saved}.solid.unchecked` |
| 50.133 × 64.47 × 6 → 50.1 × 64.5 × 6 | #3 in `samples/handle-and-funnel.solid`, `2026-12-04/by-hand-9/parts/hf.solid`, `2026-12-05/review-aa-work/parts/{h1,hf}.solid-delete4`, P + `docs__notes__2026-12-04__by-hand-9__parts__hf.solid.{before,after}`, P + `samples__handle-and-funnel.solid.{before,after}` |
| 24 × 22.618 × 24 → 24 × 22.6 × 24 | #3 in `2026-12-05/review-w-work/parts/ball-bore.solid` |
| 3 × 6 × 17.956 → 3 × 6 × 18 | #4 in `2026-12-05/review-w-work/parts/torus-plane-x-12.solid` |
| 85 × 10 × 263.947 → 85 × 10 × 263.9 | #4 in `2026-12-06/review-af-2-parts/channel-head-stair-touching.solid` |
| 39.991 × 20 × 20 → 40 × 20 × 20 | #5 in `2026-12-14/review-aq-5-evidence/reproduce/arc-before.solid.unchecked` |

No demo or test size expectation changed. The only existing expected text changed by hand was `app/src/refresh/tests/approx1/cells.txt`, lines 73–76. Shaft pattern at 5, Open, TypedNear, UndoBack and Redo each changed “about 28300 mm3” to “about 28000 mm3” under D(a,c). Size stayed 60 × 28 × 28. This edited shaft falls back to triangles and carries its earlier Chamfer. `python3 "$REPORT/shaft.py"` gives π(14²·35 + 10²·25) − π(10 − 1/3) − 2·547.578490118 = 28279.781528 mm³. Each Ø5 bore is integrated through the Ø28 shaft. At 5 mm pitch the bores touch without overlap. Both 256 and 512 midpoint sums agree. The miss is 279.782 against a 1000 step.

### Hidden release windows

`bash "$REPORT/finalwin.sh"` ran the five B files in mesh-only mode and normally, six table rows, the exact double-size Shell and the shaft at pitch 5. The probe read each complete `ui json=1` tree. `finalwin.out` contains the strings and reasons. A means the size, volume, mass and area say “about”, with “(approximate)” on the area line. E means exact. Sizes and centres are in mm, V in mm³, M in g and area in mm².

| Row | Size | V | M | Area | Centre |
|---|---|---:|---:|---:|---|
| A B Fillet | 30 × 40 × 15 | 10900 | 10.9 | 3000 | 0, 24, 0 |
| A B top Chamfer | 30 × 40 × 15 | 10900 | 10.9 | 3000 | 0, 24, 0 |
| A B side Chamfer | 30 × 40 × 15 | 10900 | 10.9 | 3000 | 0, 24, 0 |
| A B Shell refused, Loft stock | 30 × 40 × 15 | 10906.667 | 10.907 | 3359.012 | 0, 23.936, 0 |
| A B Together | 30 × 40 × 15 | 10100 | 10.1 | 4000 | 0, 24, 0 |
| E B Fillet | 30 × 40 × 15 | 10895.396 | 10.895 | 3346.519 | 0, 23.961, −0.004 |
| E B top Chamfer | 30 × 40 × 14.905 | 10888.945 | 10.889 | 3336.492 | 0, 23.911, −0.012 |
| E B side Chamfer | 30 × 40 × 15 | 10886.894 | 10.887 | 3334.929 | −0.02, 23.944, −0.01 |
| E B Shell | 30 × 40 × 15 | 5012.094 | 5.012 | 5191.431 | 0, 21.864, 0 |
| E B Together | 30 × 40 × 15 | 10126.3 | 10.126 | 3793.59 | −0.245, 24.208, −0.229 |
| A F1 Chamfer | 30 × 40 × 15 | 10900 | 10.9 | 3000 | 0, 24, 0 |
| A F2 Pair | 60 × 80 × 30 | 87000 | 87 | 10000 | 0, 50, 0 |
| A R2 Stock | 60 × 80 × 60 | 137000 | 137 | 15400 | 0, 48, 0 |
| A R2 Trio | 60 × 80 × 60 | 130000 | 130 | 20000 | 0, 0, 0 |
| A F1 Fillet then Pattern | 110 × 40 × 15 | 32700 | 32.7 | 10000 | 40, 24, 0 |
| A R2 Shell | 60 × 80 × 60 | unavailable | — | 30000 | — |
| E F2 Shell | 60 × 80 × 30 | 40096.756 | 40.097 | 20765.723 | 0, 43.729, 0 |
| A Shaft | 60 × 28 × 28 | 28000 | 28 | 7000 | 26, 0, 0 |

`bash "$REPORT/probe-final.sh"` recorded the allowances in `bounds.tsv`. F1 Fillet is 10895.493328 ± 11.236966, top Chamfer 10891.781651 ± 14.885016. F2 Pair still prints 87000, now to 1000 from 87004.071241 ± 250.299157. The text alone does not distinguish this from the previous step of ten. R2 Shell gives 44918.501862 ± 13866.308445, a step of 100000 that leaves no significant volume. Its area 26275.580394 ± 4019.816798 permits 30000. The very coarse centre steps can round all coordinates to zero.

The refusal says “The shell walls do not close. Change the thickness or choose another opening.” The failed row shows the intact Loft's measures. The old open Shell's 5738.99 is gone. I saw “Showing Loft 1” on one run and the Use Pick instructions on another. The latter does not explicitly name the stock. The first probe incorrectly waited for no volume and the second for that specific status wording. Both timed out. The final probe checked the refusal and the stock value directly.

### Runs and hand-back

Final head `ee7e753b` includes the diagnostic label fix `e27894ce` and the four shaft expectations. I exported `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4` before all cargo and gate commands. `$REPORT/run-stage.sh` used `date` and recorded whole seconds in `runtimes`. The run scripts were `final-checks.sh` and `finish-stage2.sh`. In the table T means `cargo test --release --offline`, S means `-p solid`. Counts for the gates are bodies and demos.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| T S -- mass_properties::about:: --nocapture, red2 | 101 | 2 | 3 | 0 | 38 |
| cargo build --release --offline -p solid -p solid-remote-client | 0 | — | — | — | 0 |
| T -p solid-engine --no-fail-fast | 0 | 467 | 0 | 0 | 350 |
| T S -- guards below | 0 | 38 | 0 | 0 | 66 |
| T S -- modules below | 0 | 1078 | 0 | 2 | 11949 |
| T S --bin solid -- --exact refresh::tests::approx1::table_shaft_pattern_at_5 | 0 | 1 | 0 | 0 | 20 |
| T S --bin solid -- mass_properties::about:: --nocapture | 0 | 6 | 0 | 0 | 28 |
| tools/gate/volumes.sh | 0 | 39 | 0 | 0 | 148 |
| tools/gate/demos.sh | 0 | 34 | 0 | 0 | 1108 |
| bash "$REPORT/sizes.sh" | 0 | 329 | 0 | 0 | 12 |
| bash "$REPORT/probe-final.sh" | 0 | — | — | — | 5 |
| bash "$REPORT/finalwin.sh" | 0 | 18 | 0 | 0 | 20 |

Guard filters were `tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`.

Module filters were `mass_properties:: measurement:: finish:: features:: patterns:: refresh:: combine:: dimensions:: edge_edit:: export:: fields:: history:: part_sketch:: parts:: sections:: sketch_tools:: state:: layout::`. I used `git grep` for the requested names and readout callers. The ignored tests were the manual timings in combine and parts replacements. The cached build recorded zero whole seconds. The first release build took 14 seconds.

Earlier failures are retained. The first guard run was 37/1 in 109 seconds because the diagnostic “ROW {name}” triggered the numbered-row guard. I changed it to “CASE {name}”. The first module run was 1077/1 with 2 ignored in 8218 seconds, entirely the shaft record. The first window wrapper returned 0 in 920 seconds despite one caught timeout. The second returned 1 in 901 seconds. I counted neither as passing. The final wrapper propagates errors. The first precision and contact failures are described above. No demo changed. All 39 volumes matched, including the handle and funnel, with none skipped.

I did not run the whole app crate, the whole model crate, the manual timing probes or a kernel suite. I changed no model code or model fixture. I did not attempt the queued shape repairs. The size inventory used engine builds and the formatter, with hidden windows for the listed cases only.

On December 16 the first `date` was 01:43:44 PST. The last window pass ended at 08:51:05 PST. All 39 of my direct launches across the three attempts acknowledged remote `quit`, exited 0 and were absent by `pgrep`. The unmodified demo gate managed its own windows. No job of mine remains. `git diff --check 217cb0f3 HEAD` passed and `git status --short` was empty. All commits are local.