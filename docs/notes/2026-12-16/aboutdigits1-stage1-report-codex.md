# aboutdigits1, stage 1 (measurement, N-400): the Codex engineer's report, 2026-12-15 23:08 to 2026-12-16 01:36

The engineer's last message, kept as it came. No source was changed and nothing was committed. Its tables and scripts are in
`aboutdigits1-stage1-evidence/`; its probes, parts and windows stay in the session folder
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/aboutdigits1/`, which a reboot clears.

---

Yes, “about” overstates the accuracy of flat Fillets and Chamfers, the mesh and exact Chamfers cut different shapes, and the saved 5738.99 mm³ Shell has a missing inner floor and gaps in its walls.

# aboutdigits1 · stage 1

## 1. What the window promises

**Rule.** For mesh volume, area and mass, Solid corrects the final triangles and rounds to the smallest power of ten at least twice the estimated error, no finer than 0.001, while size gets three decimals directly from the mesh bounds.

- In `solid-engine`, `display::display_vertices` calls `mass_properties` for signed tetrahedra about the box middle and summed triangle area. `facet_shortfall` uses planarity, chords, corner normals and neighbouring triangles. `cavity_walls` uses tagged wall offsets. No general chord tolerance or maker's guarantee enters this calculation.
- In `digits.rs`, `FacetSide::shortfall` treats an estimate of 0.62–0.71 of normal standoff as even, assigning 6% of the estimate as error. Otherwise it uses half the largest of estimate, standoff and neighbour allowance as correction magnitude and error. It adds half the doubtful contribution. `Facets::shortfall` combines outward and inward sides, subtracts wall offset and adds wall spread. `Mesh::shown_volume` adds the correction to raw volume. `shown_area` adds the facet area correction with its own spread. Both add 10⁻¹² × area × box diagonal and `sketch_spread` from the larger of `solid-model`’s `Document::sketch_miss` and the projected miss. Volume gets miss × area. Area gets miss × (twice sharp edge length plus curvature allowance). `volume_error` and `area_error` themselves return None on meshes.
- `mesh_engine::lower` builds the finish. The result is estimated afresh. A perfectly flat, misplaced face can get essentially zero error. No term covers the wrong setback, incomplete edge run or missing floor. `Mesh::shown_centre` adjusts the moments and uses twice the volume error times diagonal divided by absolute volume for each coordinate.
- In `solid`, `app/src/mass_properties.rs`, `BodyMeasures::from_mesh` takes exact bounds when present, otherwise f32 min/max. `size_and_volume`, `area_and_centre`, `State::body_mass` and `mass_note` use `Bounded::shown` or `fields::show_within` through engine `rounded_within` and `shown_step`. Grams and error scale by density/1000, then both divide by 1000 above 1000 g. `has_volume` suppresses volume below 0.0005 after rounding or on nonfinite data, also dropping mass and the area/centre note. At the finest step `fields::show_number` does the rounding, trimming zeros and minus zero. This checkout still formats to three decimals there. N-387/N-396's six-place small reading is absent on this path.

## 2. Window and engine

F is the 16×8 to 30×15 rectangle, R the Ø16 to Ø30 circle, along Y from 0 to 40 mm. 1 and 2 scale all lengths. The approximate Loft adds a halfway section of exactly interpolated size. The exact twin omits it. The final worker says “approximate: an exact loft needs two sections”. B replays the five BQ documents in mesh-only mode and normally, with a separate copy stopped after the pair. No historical binary was needed to reproduce all five readings.

Fillet has radius 2 at the small end, Chamfer size 1 at the large end, Shell opens the large end with wall 2. Hole drills Ø5 through the centre. Cut removes a centred 4×4 prism through the height. Pattern makes three bodies at X pitch 40. Mirror keeps both across X=20. Pair adds a side Chamfer after the flat Fillet or the opposite rim Chamfer after the round Fillet. Trio adds Hole. B drills at (3,40,3). Bottom, side and square are extra Chamfers at the lower long edge, sloping side and a 90° prism edge.

Each row carries the whole numerical readout. Read the two window columns as “about X x Y x Z mm, about V mm3”, “Mass about M g”, “about A mm2, centre (x, y, z) (approximate)”. A dash means “volume unavailable” and blank notes. Raw → corrected is the engine volume before display rounding, a single value when equal. Δ is absolute corrected error against the exact engine, using the hand reference for F Shell. Digits count the matching leading digits after rounding truth to the same step, excluding placeholding zeros. **!** exceeds even one whole step. M, A, C, S flag additional discrepancies in mass, area, centre or size beyond a step against the twin. A matching coarse result does not validate its error estimate.

|Case|XYZ / V|M / A / centre|Mesh mm³|Exact mm³|Δ mm³|Digits|
|---|---|---|---|---|---|---|
|F1 fillet|30×40×15/10895.49|10.895/3349/(0,23.961,-0.004)|10895.43449923882→10895.493327656874|10895.396307859752|0.0970198|6/7! A|
|F1 chamfer|30×40×14.913/10891.782|10.892/3338.474/(0,23.915,-0.01)|10891.781651016388|10888.945189900332|2.83646|3/8! MACS|
|F1 shell|30×40×15/5012.095|5.012/5191.431/(0,21.864,0)|5012.09469170343|5012.094281494563|<10⁻⁸|7/7|
|F1 hole|30×40×15/10120|10.12/3950/(0,24.2,0)|10122.264981937773→10121.44106068991|10121.268503265595|0.172557|4/4|
|F1 cut|30×40×15/10266.667|10.267/3967.012/(0,24.182,0)|10266.666666666666|10266.666666666668|<10⁻⁸|8/8|
|F1 pattern|110×40×15/32720|32.72/10077.035/(40,23.936,0)|32720|32719.999999999996|<10⁻⁸|5/5|
|F1 mirror|70×40×15/21813.333|21.813/6718.023/(20,23.936,0)|21813.333333333332|21813.333333333332|<10⁻⁸|8/8|
|F1 pair|30×40×15/10876|10.876/3324/(-0.02,23.97,-0.01)|10875.444088659111→10875.508908143993|10873.375437804027|2.13347|4/5! MA|
|F1 trio|30×40×15/10090|10.09/3910/(0,24.3,0)|10091.04665271211→10090.286156597102|10087.980859598629|2.3053|4/4|
|F1 bottom|30×40×15/10898.697|10.899/3351.601/(0,23.954,-0.003)|10898.697116926698|10899.930543519395|1.23343|4/8! AC|
|F1 side|30×40×15/10886.333|10.886/3335.502/(-0.021,23.944,-0.01)|10886.333165793621|10886.893755810672|0.56059|5/8! A|
|F1 square|16×40×8/5112|5.112/2165.627/(0,19.969,-0.006)|5112|5112.000000000001|<10⁻⁸|4/4|
|F2 fillet|60×80×30/87163.9|87.164/13397/(0,47.921,-0.007)|87163.47599391056→87163.94662125499|87163.17041731313|0.776204|5/6! A|
|F2 chamfer|60×80×29.826/87134.253|87.134/13353.897/(0,47.83,-0.02)|87134.25320813111|87111.56151920265|22.6917|3/8! MACS|
|F2 shell|60×80×30/40096.758|40.097/20765.723/(0,43.729,0)|40096.75753362744|40096.7561378112|<10⁻⁸|8/8|
|F2 hole|60×80×30/81000|81/15790/(0,48.5,0)|80978.11985550217→80971.4501215036|80970.14802612476|1.3021|3/3|
|F2 cut|60×80×30/82133.333|82.133/15868.046/(0,48.364,0)|82133.33333333333|82133.33333333334|<10⁻⁸|8/8|
|F2 pattern|220×80×30/261760|261.76/40308.139/(80,47.873,0)|261760|261760.00000000006|<10⁻⁸|6/6|
|F2 mirror|140×80×30/174506.667|174.507/26872.093/(40,47.873,0)|174506.66666666666|174506.6666666667|<10⁻⁸|9/9|
|F2 pair|60×80×30/87000|87/13297/(-0.04,47.93,-0.03)|87003.55270927287→87004.0712405496|86986.99988223778|17.0714|1/4! MAC|
|F2 trio|60×80×30/80700|80.7/15650/(0,48.6,0)|80728.37322169686→80722.23015396476|80703.8432687962|18.3869|3/3 A|
|R1 fillet|30×40×30/20000|20/3800/(0,20,0)|17087.310591808997→17707.562582437735|17104.79553040007|602.767|1/1|
|R1 chamfer|29.655×40×29.655/17100|17.1/3770/(0,24,0)|17065.263643901944→17082.57095740782|17068.435912875215|14.135|3/3 S|
|R1 shell|30×40×30/6000|6/5860/(0,20,0)|5643.3811446145455→5622.270771031317|5587.621952091333|34.6488|1/1 A|
|R1 hole|30×40×30/16350|16.35/4430/(0,24.1,0)|16326.013731491388→16347.050362772363|16346.753774182684|0.296589|4/4|
|R1 cut|30×40×30/16490|16.49/4450/(0,24.1,0)|16470.415416220294→16492.22024110412|16492.151937583756|0.0683035|4/4|
|R1 pattern|110×40×30/51400|51.4/11500/(40,23.9,0)|51331.24624866082→51396.66072331231|51396.455813118766|0.20491|4/4|
|R1 mirror|70×40×30/34260|34.26/7700/(20,23.9,0)|34220.83083244046→34264.44048220811|34264.30387522604|0.136607|4/4|
|R1 pair|29.655×40×29.655/20000|20/3800/(0,20,0)|17042.15881949055→17659.302319870512|17041.07950569541|618.223|1/1 S|
|R1 trio|29.655×40×29.655/20000|20/4300/(0,20,0)|16257.757134762644→16874.22295996949|16255.681342294336|618.542|1/1 S|
|R2 fillet|59.98×80×59.99/140000|140/15300/(0,0,0)|136728.49403936203→140414.91849917345|136838.3642432006|3576.55|2/2 S|
|R2 chamfer|59.292×80×59.295/137000|137/15100/(0,48,0)|136552.03789701604→136583.88635257163|136547.48730300157|36.399|3/3 S|
|R2 shell|59.98×80×59.99/—|—/—|45346.89634286348→44918.50186213211|44700.97561673065|217.526|— S|
|R2 hole|59.98×80×59.99/131000|131/17700/(0,48,0)|130637.60247518813→130711.13814760307|130774.03019346135|62.892|3/3 S|
|R2 cut|59.98×80×59.99/132000|132/17800/(0,48,0)|131792.81595301948→131870.9881079247|131937.21550066993|66.2274|3/3 S|
|R2 pattern|219.98×80×59.99/411000|411/46100/(80,48,0)|410738.44785905787→410972.9643237735|411171.64650495024|198.682|3/3 S|
|R2 mirror|139.961×80×59.99/274000|274/30700/(40,48,0)|273825.63190603897→273981.9762158494|274114.4310018083|132.455|3/3 S|
|R2 pair|59.288×80×59.291/140000|140/15000/(0,0,0)|136363.8516849008→140004.7141442701|136328.63604556318|3676.08|2/2 S|
|R2 trio|59.288×80×59.291/130000|130/17400/(0,0,0)|130088.63820706925→133723.1927493374|130045.4507383546|3677.74|2/2 AS|
|B-top|30×40×14.913/10891.782|10.892/3338.474/(0,23.915,-0.01)|10891.781651016388|10888.945189900332|2.83646|3/8! MACS|
|B-side|30×40×15/10886.333|10.886/3335.502/(-0.021,23.944,-0.01)|10886.333165793623|10886.893755810672|0.56059|5/8! A|
|B-fillet|30×40×15/10895.49|10.895/3349/(0,23.961,-0.004)|10895.43449923882→10895.493331284835|10895.396307859752|0.0970234|6/7! A|
|B-pair|30×40×15/10876|10.876/3324/(-0.02,23.97,-0.01)|10875.444088659111→10875.508913216165|10873.375437804027|2.13348|4/5! MA|
|B-shell|30×40×15/5738.99|5.739/4878.849/(0.054,20.28,0.085)|5738.9898749091435|5012.094281494563|726.896|1/6! MAC|
|B-together|30×40×15/10130|10.13/3800/(-0.2,24.2,-0.2)|10129.326497199383→10128.551510087394|10126.348200118877|2.20331|4/4|

The BQ errors given to the writer were 0.00486349 for Fillet, 1.742×10⁻⁷ and 1.741×10⁻⁷ for top and side, 2.547×10⁻⁷ for Shell, 0.064825 for the pair and 0.837321 for the trio. See `values` for every step and `table.tsv` for full area and centre data.

### Independent sums

At unit scale F = 40(128+240+450)/3 = 10906.666667 and R = 40π(64+120+225)/3 = 17132.151938. Subtract 250π for Hole or 640 for Cut. Multiply stock by 3 for Pattern and 2 for Mirror. Double scale multiplies every hand volume by 8.

For the edge cuts I summed signed triangles in the plane across the edge, multiplying each area by 16+0.35y at its centroid for F, or 2π times centroid radius for R. The Fillet arc has 50,000 chords. F loses 11.270367 or 17.721477, R loses 27.356407 or 63.716025. R pair and trio give 17041.079506 and 16255.681342. I used the engine reference for F pair and the overlapping B trio. Subtracting 250π from the F pair integral gives 10087.977274 and 80703.814575, consistent with the twin's displayed precision.

## 3. Chamfer and Fillet geometry

The field actually says **Size**, both in the whole JSON node and in `app/src/finish.rs` and `sketch_ui.rs`. It gives no angular convention. Even the vendored comment says “on each side”. A literal distance along each face would mean the mesh rule. Choosing the exact rule preserves existing exact builds and calls for an explicit explanation of Size.

- Mesh path in `crates/engine/src` goes from `mesh_engine::lower` to `finish::blend`, `fit` and `straight_tool`. The last uses u·d and f₂·d. On curved chains, Makepad's read-only `csg_cad/src/edges.rs` uses `edge_tool` and `section` with the same d.
- Exact path goes from `exact::recipe::lower` to `vendor/csg_brep_model/src/engine.rs`’s `build`, `ops::chamfer` and `blend`, then `vendor/csg_brep`’s `FilletSession::prepare_per_edge_constant_radius` with linear section. Intersecting the offsets at t gives d=t cot(α/2) for interior angle α. The solver obtains that geometry through the radius constraint. `exact::finish_width::setback` separately assumes size for Chamfer in its diagnostic.

For the 16×8 prism at 90° both remove 16/2 from 5120. At 84.999355° the top d changes from 1 to 1.091321. The two edges in (Y,Z) move from (40,6.5) and (39.003806,7.412833) to (40,6.408679) and (38.912833,7.404873). The plane shifts 0.067329 mm. At the 80.073754° round rim d becomes 1.190197, cap radius 14 becomes 13.809803 and outside radius 14.827620 becomes 14.794833. Ideal equal-setback volume is 17086.942806 versus 17068.435913.

At the 90.860951° side d becomes 0.985085. At Y=20 the two X,Z limits change from (10.484918,5.75) and (11.5,4.746293) to (10.500057,5.75) and (11.5,4.761262). For the ideal full cut subtract ½d² sin α × 40√(1+0.175²+0.0875²), giving 10886.289750 or 10886.893047. The exact integral differs by 0.000709. The mesh leaves the low corner (8,0,4) intact.

**The ends matter.** `straight_tool` allows 0.02 mm overrun only where the entire stock ends at that plane. At the widening bottom it cuts just 16 mm. With β=π/2−atan(0.0875), the limiting Fillet volume is F−16×4(tan(β/2)−β/2)=10895.494729. The correction is close to this wrong shape. The 95.000645° lower Chamfer similarly gives F−8 sin β=10898.697117 versus the full equal-setback 10898.639227. The exact convention gives 10899.930544. On the pair, exact follows three tangent edges over 48.054 mm. Mesh finishes the selected chain and the window explicitly disclaims knowledge of that run.

**Saved dependencies.** The BQ files keep the original edge points and size. None has a later pick on the new bevel. The combined file has a Hole on the top and a fixed top sketch. In two extra copies I put a 0.2 Fillet on the old cap boundary at Z=6.5 or 5.5 (Chamfer size 1 or 2). The parent now builds exact. Both final rows fall back to “the exact kernel could not verify this shape” and show about 10891.75 or 10847.33, reproducing the old mesh. The first movement alone exceeds `display::pick_tolerance` of 0.088071. `solid-model::FinishEdges` holds local points plus optional names. `exact::recipe::lower` checks nearest-chain distance. `app/src/finish/face_sketch.rs`’s `Prepared::new` and `apply_face_sketch` save an unnamed triangle support as a fixed frame. It stays where it was until Replace Reference. A sketch's own dimensions stay there too. A live dimension to that unnamed support is unavailable, and `edge_hole.rs` requires exact reference geometry for two edge distances.

## 4. Shell

For both shapes the top opens at Y=40, the outside stays in X=±15, Y=0…40 and Z=±7.5 or ±15. The desired inner floor is Y=2. At height y use a=8+0.175y−2√(1+0.175²) and b=4+0.0875y−2√(1+0.0875²).

**Flat.** Subtract 38(54.787403+4×147.749898+284.934894)/6, the integral of 4ab, from F. That gives 5012.0946917035. The three-section mesh agrees. The BQ mesh is 726.895183 high, 14.503%. At Y=8,20,32 the +X inward normal hits the inner wall at 2,2,2 mm. On +Z it misses the near wall at 8 and hits at 2 mm at 20 and 32. At X=−4,0,4 and Z=0 upward rays see only Y=0. The good mesh also hits Y=2 at all three.

In `solid-engine`, `shell::exact_shell` is used even on this mesh. `wall_layers` subtracts a hull for each unopened triangle to make a cavity. Replaying Makepad `csg_graph::Evaluator::build`’s sequential `cad::difference` operations gives balanced oriented areas through cut 11. Cut 12, the middle floor triangle, leaves an area vector (22.352,79.203,−162.925) mm². After cut 13 there is no floor. The last subtraction gives 322 triangles. Their signed volume at zero is 5200.252103, at the stock minimum 5529.044440 and at the middle 5738.989875 = 10906.666667−5167.676792. `shell::check_volume` accepts the second because it is positive and below stock. `display::mass_properties` reports the third. There is no enclosed volume to round.

The good mesh has 970 triangles and floor area 54.787403. Twelve other intermediate plane heights also worked. A 60-case thickness sweep gave four refusals at 1.1 and 1.6 times scale, no accepted miss over 0.001. Separately the exact flat Shell's integrals miss hand by 0.000410 and 0.001396. The larger **40096.756** is outside a 0.001 step of 40096.757534. Even the exact display triangles at unit scale integrate to 5012.094692.

**Round.** Subtract π×38(a(2)²+a(2)a(40)+a(40)²)/3 from R for 5587.621952. Here `finish::open_shell` reaches Makepad `csg_graph/src/eval.rs::shell` and `topology::tag_shell`. It meshes a distance field and extrudes the section at 40−2−2/3 straight through the opening. The inner cone should keep widening. At Y=8,20,32,39.5 the +X normal thicknesses are 2.011562, 2.011368, 2.009975, **2.455536** versus 2 throughout. At 39.5 the inner radius is 12.493722 versus 12.882106. Floor rays hit 2. The mesh has balanced area but a thick lip. Its area reads 5860 versus 5776.878 at step 10. Double scale gives normal thickness 4.022005, 4.016186, 4.017156, 4.907732 versus 4. Its volume step is 100000, explaining the blank.

## 5. Tracked parts

I took “on an approximate body” to mean an immediate input, including a Cut tool, evaluated as approximate in its own right. I counted files by path, rows by item, including nested bodies. **41 files, 55 rows** for the seven requested operations. **32 files, 45 rows stayed approximate** (16 Linear Pattern, 12 Cut, 9 Hole, 8 Mirror). Nine rows became exact. One Hole failed. Circular Pattern adds nine files, two approximate and seven exact. No Fillet, Chamfer or Shell had an already approximate input. None in samples, demos or the 39 gate records. The only approximate gate entries are the bare Loft and Sweep in `samples/handle-and-funnel.solid`.

Here is the list. Day directories below mean `docs/notes/2026-12-DD/`. Unless marked exact, the volumes are “about” in mm³. Whole strings and item IDs are in `tracked-readouts.tsv`.

- `crates/model/tests/shown-as-tag/{cut,mcut,pcut,mirror2,pattern}.solid` and both `13/review-aq-4-evidence/parts/old-make-N-make-N.solid.unchecked` and `old-make-N-save-saved.solid.unchecked` for each N. Cut in the first three gives 23500. Mirror in mcut and Linear Pattern in pcut give 23000. Mirror2 gives 1000, pattern 1500. Each tool is 10×5×10 to shown precision, one or two tool widths removed from 24000, or two or three copies of 500.
- `02/by-hand-5/channel-touching-slots.solid` Cut 75780 vs 200(402+18−4.5π)−48(84+9π)=75783.399. `06/review-af-2-parts/channel-head-stair-touching.solid` Cut 196800 vs 300(688+18−4.5π)−96(83.4+9π)=196838.114. Its later Hole fails on Sketch 3's unverified Extrude side.
- `04/review-n-work/placed-step-{0,1000000}-0.0002.solid` and `05/review-r-work/parts/` with those two plus 201000 at 0.0002 and {201000,1000000} at 0.002. Hole and Linear Pattern both 47924.6 or 47924.7. The second drill is explicitly omitted. 48000+64h−24π gives 47924.614576 or 47924.729776.
- `05/review-w-work/parts/{arc-sweep-hole,circle-square-loft-hole,torus-bore}.solid` give Hole 1540, Hole 1800 and Cut 1180. The quarter tube gives 160π²−41.399947=1537.736757 by integrating X chords over the drill disc. The equal-perimeter Loft gives 20((16π+144)/3+64√2/π)−20π=1808.473806. The outer half torus gives 2π(54π+18)=1179.014611. The Sweep's corrected 1540.634814 misses by more than its 0.830634 estimate but the step is 10.
- Under `05/review-r-replay-work/parts/`, suffix `.solid-holes6`, `s2-lin-{above,into}`, `s2-mir-off-axis` and circular `s2-circ-offset-{0.001,1e-06}` give 28130. `s2-cone-lin-axis` gives 13470. One counterbore cuts in each. Integrating the surface sag across the seat gives cylinder 9000π−144.033442=28130.300440 and cone 40π×325/3−140.846604=13472.721562.
- Same suffix in `05/review-r-replay4-work/parts/` for `chain-Lin-Mir-{final,quick}-{1,2}` and `look-chain-Lin-Mir-quick-1`, plus `05/review-r-replay5-work/parts/` for `{chain,look-chain}-Lin-Mir-final-1`. All seven Mirrors return exact 62682.333. Integrating the union of drill chords outside the pocket gives 62682.333478. Replay5's `cbore-linmir` Mirror gives 62580 against 62580.685.
- In that replay5 directory and `05/review-r-work/parts/` (respectively `.solid-holes6` and `.solid`), `roundseat-cbore-liny` returns exact 27986.27 = 9000π−2×144.033442 rounded. Circular `round-face-circular4`, `roundseat-cbore-circ4`, `roundseat-csink-circ4` return exact 27564.7, 27698.2 and 27861. The ordinary `.solid` directory also has `round-face-circular4-reopen` at 27564.7.

The wider search found another 83 rows where **the operation itself** first gave triangles on exact inputs (32 Linear Patterns, 20 Chamfers, 18 Holes, 12 Cuts and one Fillet). These overlap the input list by file. The 20 Chamfers are all-edge size 1 on the rectangular pocket and bore family, with right-angle sections and an exact corner refusal. None is the tapered BQ Chamfer. All five BQ files now evaluate exact. `inventory.tsv` separates IN and OUT and also records Union, Intersect and circular repeats.

I scanned 2645 tracked `*.solid*` paths and three more whole documents found by format. 2568 opened. The other 80 were 57 logs and 23 refused documents (15 trim2, four damaged, three refused and one fillet2). Across open files 9703 item evaluations were exact, 329 approximate and 967 refused, with identical tagged recipes and sketch miss reused. These are item outcomes including deliberately broken evidence. Refusals are in `unread.txt` and `failures.txt`.

## 6. Choices in increasing scope

1. **Withhold unbounded results.** In engine `mesh_engine` and `digits`, propagate whether a finish has a defensible error through later operations. In app `BodyMeasures`, show “volume unavailable” and suppress derived readings when it does not. Do the same independently for uncertain area and size. This first option would withhold all five B rows, including the combined intermediates. No finer mesh, no vendor work. Check actual properties and receipts for every finish, nested and copied, including a case where only area or extent fails.
2. **Recover digits where bounded.** Carry parent error plus cutter error and a bound on the volume between intended and actual cuts. For a supported straight edge integrate the omitted end strips and the section difference over the run, including setback and arc chord error. Charge any facet correction already applied when bounding from raw triangles. Keep at least the current final estimate. Sum disjoint copy errors, account for clipping, and withhold where tangent reach or topology is unknown. Bound area by changed surface patches and extent by support-plane displacement. This is engine work, no vendor change or refinement. An illustrative replay adding measured misses to current errors gives Fillet **10895**, top **10890**, side **10890**, invalid Shell **unavailable**, combined **10895 / 10880 / 10130**. These illustrate the one-step criterion. Production needs geometric bounds. In particular 10880 and the twin round differently. For guaranteed identical rounding, require both interval ends to round alike or coarsen again. Test both interval containment and formatted outputs against hand values, including the Sweep.
3. **Reject open Shells before publication.** In engine `shell::exact_shell` and `check_volume`, validate cavity and result with welded, split-edge-aware oriented closure and positive material. Area-vector balance is a cheap rejection test, insufficient for acceptance. Linear edge bookkeeping adds no facets. Keep the 16- and 26-triangle stocks as paired tests with floor rays, wall normals and origin-independent volume. Repairing the failing Boolean itself would involve read-only Makepad. A local convex alternative is intersecting offset half-spaces and clipping to the opening. For round tapers extend the offset to the actual rim. Check 39.5 as well as mid-wall, and area. Investigate the exact flat integral separately under architect review if it reaches vendor code.
4. **Make Chamfer consistent.** For constant bends estimate 10–20 lines in engine `finish::blend` and `fit` to compute d once from the exterior bend, pass d to both tools and validate that same width. Audit `check_blend_bounds` and `exact::finish_width::setback`. No added samples or vendor edit for this path. Varying bends need per-station normals and a local swept section or platform support. Test both signs of taper, right angles, concave edges, rim coordinates, saved point picks and fixed supports. Resizing the mesh input alone moves B top by −2.836461 to 10888.945190, side by +0.601383 to 10886.934549 and the pair's raw volume by +0.593511 to 10876.037600. The current exact B files stay unchanged. A mesh rebuild can lose the downstream edge. Require explicit repair where a stored point no longer matches.
5. **Resolve ends and tangent runs.** In engine `straight_tool`, clip against adjoining supporting faces and check for local bosses before extending. Match exact tangent runs or refuse ambiguous ones. Test the intact low corner, end cross-sections, area, the three-edge run and both sizes. Setback alone leaves the side and pair wrong. No general vendor change implied.

**Cost.** For the F1 straight Fillet, 17/34/68/121 arc segments produced 174/306/578/1006 result triangles. Median tool plus difference CPU over 20 measured calls was 2355/3747/5261/8810 µs. Raw volumes 10895.434499/10895.479668/10895.490964/10895.493540 approach the short cut. R1 Shell at cell 2/3 and 1/3 mm took median 533993 and 1827584 µs over three evaluations, 34372 and 127372 triangles, raw 5643.381145 and 5623.303459. Neither refinement fixes the geometry. These are component costs on this machine. No repair was built or timed.

## Reproduction and limits

All evidence is in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/aboutdigits1/` (P below). From trialB at `217cb0f3`, identical product sources to `091c1645`, use the following commands. The path lists preserve the measured case sets. The scripts use only local files and release libraries.

```sh
export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
export REPORT=/private/tmp/claude-501/s/283008210176/scratchpad/codex/aboutdigits1
P="$REPORT"
cargo build --release --offline -p solid -p solid-remote-client
cargo build --release --offline -p solid-model --message-format=json > "$P/libs.json"
python3 "$P/compile.py"
python3 "$P/make.py"
python3 "$P/cuts.py"
DUMP=1 "$P/probe" < "$P/cases"
SOLID_ENGINE=mesh DUMP=1 REPORT="$P/mesh" "$P/probe" < <(rg '/B' "$P/cases")
python3 "$P/extra.py"
DUMP=1 "$P/probe" < "$P/extra"
python3 "$P/wallscan.py"
DUMP=1 "$P/probe" < "$P/scan"
python3 "$P/window.py" F1afillet F1efillet mesh-Bshell Bshell
python3 "$P/tab.py"
python3 "$P/hand.py"
python3 "$P/otherhand.py"
python3 "$P/trackhand.py"
python3 "$P/choices.py"
python3 "$P/walls.py"
python3 "$P/geometry.py"
python3 "$P/layers.py"
"$P/layers" "$P/mesh/tri/Bshell.solid.4" "$P/tri/F1ashell.solid.4"
python3 "$P/cost.py"
"$P/cost" "$P/tri/F1afillet.solid.4" "$P/mesh/tri/Bfillet-small.solid.4"
python3 "$P/grid.py"
"$P/grid" "$P/tri/R1ashell.solid.4"
git ls-files '*.solid*'
git grep -Il '"solid-document"' -- ':!*.solid*'
"$P/probe" < "$P/paths"
"$P/probe" < "$P/additional"
python3 "$P/analyze.py"
python3 "$P/summary.py"
python3 "$P/index.py"
```

`table.tsv`, `cuts.tsv` (centred Cut rerun), `mesh.tsv`, `extra.tsv`, `scan.tsv`, `corpus.tsv` and `add.tsv` hold the engine outputs. `windows.txt`, `cutui.txt`, `deps.txt` and `windows/*/last.json` hold whole reads. The four window arguments above are examples. All tags are the first column of those text files. `stockui.py`, `outui.py` and `retryui.py` produced `stock.txt` and `retry.txt`. Seven early nested reads matched mm3 in a status message while still building. I repeated them against the measure node. `verified.txt` and `tracked-readouts.tsv` contain the final 146 successful tracked readings, including the wider search. The failed Hole has no figure.

I did not rebuild 351ff4d4, drive a new sketch or dimension onto a bevel, isolate the lower-level Boolean predicate, derive independent integrals for every fallback or test every saved edge after a hypothetical repair. The scan excludes hypothetical edits, in-memory test generators and old undo states. No demo, suite, gate rerun or repair take-out was run. No source change or commit. The paired Shell and short-end Fillet probes merit regression tests in stage 2.

`date` recorded Dec 15 23:08 PST through Dec 16 01:36 PST. All 266 hidden launches received remote quit, exited zero and were confirmed gone with pgrep. No probe remains running. `git status --short --branch` shows only `## aboutdigits1`.