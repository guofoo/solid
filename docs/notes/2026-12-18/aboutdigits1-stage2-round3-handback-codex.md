# aboutdigits1, stage 2, round 3: the Codex engineer's hand-back (head `12d24a41`)

Handed back on 2026-12-18 at 20:11; saved here at 20:15. The engineer's report, kept as it came. Its tables are in `aboutdigits1-round3-evidence/final/` where copied, and whole in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/aboutdigits1/round3/`, which a reboot clears.

---

No figure shown in the 376 in-range Shell readings missed its hand value by more than one written step, and all 39 recorded volumes and 34 demos held.

# aboutdigits1 · stage 2 · round 3 · 2026-12-18

Local head `12d24a41d8b5b87c81cf9f0e666feec362ba1c4e` on `aboutdigits1`. N-443 replaces both proposed ratio floors. The two original measurements follow the current results below.

## The decision test before editing

On `3c953d5b`, I ran `round3/expanded < round3/range.list`, then `python3 round3/range-assess.py` and `python3 round3/range-summary.py`. The inputs, raw output and comparisons are in `round3/range/`, `range.out` and `round3/range.tsv`. I used independent volumes, surfaces and first moments for all nine stocks. The round cases subtract frusta, the filleted section subtracts a square less a quarter-disc with inner radius max(2−t, 0), and the pattern sums the open and closed copies separately.

At ×1 and ×100 the walls were 0.05, 0.06, 0.1, 0.2, 0.5, 1, 2 and 5 mm. At ×0.01 the cavity and opening fit 0.05 on all stocks and 0.06 on the Revolve alone. The pattern has three opening choices. Each document ran both ways.

| Stock and openings | Built | Refused | Outside step |
|---|---:|---:|---:|
| Box, +Y, ±Y or ±Y and +X | 101 | 1 | 0 |
| Three-section Loft, last two choices | 68 | 0 | 0 |
| Revolve | 36 | 0 | 0 |
| Cone | 32 | 2 | 0 |
| Filleted Box | 34 | 0 | 0 |
| Three copies, one to three open tops | 102 | 0 | 0 |
| Total | 373 | 3 | 0 |

Ordinary evaluation gave 63 exact, 124 approximate and one refusal. Forced mesh gave 186 builds and two refusals. Of 373 builds, 335 kept all five figures, 10 kept two, 24 kept one and four kept none. Those four were the 0.05 mm Cone at ×0.01 and ×100 on both routes. They establish no numerical accuracy. The test pins which figures survive. Across 1,719 written figures the largest misses in steps were 0.704 volume, 0.497 area, 0.456 X, 0.478 Y and 0.488 Z.

I checked all three refusals against BU’s `oldscan-base` on `boxcheck.list` and `conecheck.list`.

- Box ±Y at ×1, wall 5 mm, forced mesh. Both heads refused for lack of a cavity in the result. A cavity fits by hand. `round3/range-stages.out` shows the intermediate cavity at 336.7464302644977 instead of 480 mm³ and the final result at the whole 5760 mm³. The volume check caught it. Walls 4.99 and 5.01 worked. Ordinary evaluation gave the correct 5280 mm³ and 2552 mm².
- Cone at ×1, wall 0.06 mm, both routes. `cone-diagnostic.out` shows 882,617 triangles and 25 unpaired uses remaining. The refusal says the walls do not close. The old engine gave corrected volume 98.302342 versus 91.703955 mm³, area 3277.694345 versus 3059.093661 mm² and world Y 9.803 versus 8.772 mm. No refusal displaced a correct build on `main`.

## Repairs and red tables

`2c3ccadc` and `ec93536d` contain the regression tables. `cbd29818` contains the product changes. `c70a604a` names the failing measure in diagnostics. `12d24a41` updates the older thin-wall tests and changelog. No model, tracked part, gate record, demo, vendor or platform source changed.

| Law and files | Before | At head |
|---|---|---|
| H(d) · engine `exact.rs`, `exact/recipe.rs`, `shell.rs` · app `mass_properties/about/walls.rs`, `digits.rs`, `refresh/tests/bar_answers.rs` | The exact range failure fell through to unverified triangles. The new table stopped at a built 0.049 mm Box. 24/72 opening rows and the saved-file test were red. | Both routes enter `check_cavity` and use `supported_length`, inclusive 0.05–100000 mm. 376 in-range readings as above. All 552 out-of-range checks passed, including the six low walls, 100000.01 and BU’s 45 cases on both routes. Both endpoints pass the range check. A saved refusal opens failed on its stock with unchanged bytes. |
| H(b) · engine `shell/closure.rs`, `shell/seams.rs` | A first neighbour could join two ends 1.6 reaches apart. 1,920 wrong orders per scale. | Pair exact reverses first. Sort unmatched ends by position. Each new member must be within reach of every member of one group. Protect distinct short edges and reject ambiguous equal subdivision positions. Reach stays 5e−9 times the longest side. No triangle edits. |
| D(e) · engine `digits.rs`, app `mass_properties.rs` | A turned local box overstated the extent. 90/90 oblique texts differed including the missing marker, 18 from the span alone. Six thin-slice texts differed. | `Mesh::shown_span` uses double bounds on aligned axes and projects source vertices otherwise. `Bounded::readable` compares the uncertainty step before the 0.001 display limit with that span. Zero doubt has step zero. Exact centres keep every axis when volume is available. Three axes × five turns including −45° × three X positions × two routes passed. |
| D(g) · `mass_properties.rs`, `layout.rs`, `mass_properties/about.rs`, `about/digits.rs` | Four size cells, four existing centre cells and all six drawn rows failed. | Use — inside a tuple and keep standalone “unavailable”. Removing the horizontal inset also fixed three rows where a dash alone left too little room. Drawn line widths and label bottoms fit at 483, 760 and 1320 points. |
| D(e) · `fields.rs`, `parts.rs`, `measurement.rs`, `measurement/tests.rs`, `tests/seam.rs` | Edge caption, total and first Measure prompt wrote 0. The writer guard exposed the third site. | `edge_length` sends caption and prompt through `measure_text`. `picked_note` sums before rounding through the same check. Two 0.0004 mm edges read “about 0.001 mm in all”. The guard counts these paths. |
| H(c) · `health.rs`, `refresh/tests/bar_answers.rs` | Several failures suppressed the selection’s stock name. 12/30 selections lacked Loft 1. | Removed that exclusion. The receipt says “Properties measures Loft 1” while the part summary can still say “Showing Hole 1”. All 30 selections passed against 5760 and 5760−96π = 5458.407 mm³. |

Every vertex numbering was tried with cyclic and reversed triangle orders at ×0.01, 1, 100, 1000 and 4000. The chain failed all 28,800 checks as required. The 0.99-reach slit and short edge beside a seam passed 4,800 each and the complete T passed 6,000. Total 44,400. A sub-reach notch can pass, as can opposite coincident faces or an extra reversed shell in an otherwise positive mesh.

`CHANGELOG.md` records the range, formerly correct walls now refused, platform dependence, readout changes and remaining limitations. Other costs are a retained shared mesh for cached approximate measures and a vertex scan per oblique axis. The receipt and summary can both say “Showing Hole 1”. A different selected part can still leave the failed part’s surviving body in the summary.

## Changed expectations

| Source and law | Old → new |
|---|---|
| Round 2 openings, H(d) | At ×0.01, Box and Loft, one/two/three openings, both routes. Wall 0.001 built 0.000176004 / 0.00015264 / 0.00012432 mm³ with volume unavailable. Wall 0.01 built 0.00162 / 0.00144 / 0.0012 mm³. All 24 now require the range sentence, including the four small Shells. The other 48 still build. |
| `main` engine `tests/enclosure.rs`, H(d) | 0.01 mm rounded extrusion, approximate with a range reason → refusal. |
| `main` engine `tests/common/facet_cases.rs`, `tests/facet_table.rs` and shared app table, H(d) | At 0.03 mm, ball, cylinder, open cylinder, cone, torus, rounded box previously read 0.4 / 0.55 / 0.46 / unavailable / 1 / 1 mm³. All six now refuse on both routes. The six comparisons at 0.05 read 0.6 / 0.9 / 0.75 / unavailable / 2 / 2. The cone’s retained unavailable case moves from 0.2863 ± 0.0741 to 0.4675 ± 0.0991 mm³. |
| Round 2 sizes, D(g) | Each 0.0004 side in turn changes “unavailable” to “—”. “1000 x unavailable x 10” becomes “1000 x — x 10”. |
| Round 2 centres and carried pattern, D(g) | Replace each “unavailable” slot with — in (1000, —, —), (0, 50, —), (0, —, 50) and (0, —, —). The numeric test parser preserves those slots. |
| Round 2 boundary, D(e) | Depth 10 expecting (0, 50, unavailable) → 9.9 expecting (0, 50, —) and 10.1 expecting (0, 50, 0). |

The refusal reads “A Shell wall must be 0.05 to 100000 mm. This wall is 0.00000006 mm.” The last number uses the supplied wall. No recorded figure or demo expectation changed.

## Take-outs

`python3 round3/out.py` restored the tree after each isolated run at `cbd29818`. Each exited 101 with 0 passed, 1 failed, 0 ignored. The next commits changed diagnostics, older tests and documentation only. Lines below are the panic sites. The full outputs are `r3-out-*.out`.

| Removed | Test and line | Failure | s |
|---|---|---|---:|
| Weld grouping | `closure_belongs_to_the_triangles`, seams.rs 156 | 1.6 reaches, 1920 wrong orders at each scale | 10 |
| Range | `outside_the_shell_range`, walls.rs 139 | Block 1 scale 0.01 built wall 0.049 | 12 |
| Doubt step | `slit_centres_and_doubt_below_display_precision`, about.rs 331 | 0.0004 and 0.0009 gave (—, 12, 0) | 14 |
| Projected extent | `oblique_support_planes`, about.rs 331 | 18 bad, Z 30° gave (0, 0, 10) vs (0, —, 10) | 15 |
| Exact exemption | `slit_centres_and_doubt_below_display_precision`, digits.rs 462 | area 20000.2 mm2, centre (—, 12, 0) with injected allowance | 11 |
| Size dash | `each_side_keeps_only_positive_digits`, about.rs 331 | 4 bad, unavailable x 10 x 10 | 8 |
| Centre dash | `mixed_centre_fits_slot`, about.rs 331 | 6 bad, (1000, unavailable, unavailable), height 57.4 in 42 | 10 |
| Inset | Same, about.rs 331 | 3 bad, 220 wide at x=246 in slot starting at 243 | 10 |
| Caption | `tiny_edge_and_total`, digits.rs 344 | Edge of Box 1, about 0 mm | 11 |
| Total | Same, digits.rs 344 | Selected: 1 edge, about 0 mm in all | 11 |
| Measure prompt | `first_measure_pick_does_not_report_zero_length`, measurement/tests.rs 771 | Pick the second point to measure. Edge of Box 1, about 0 mm | 10 |
| Selection name | `several_failed_rows_name_the_measured_stock`, bar_answers.rs 380 | 12 misses, 5760 with “Showing Hole 1” alone | 12 |

## Windows and runs

`python3 round3/windows.py release3` and `python3 round3/windowcheck.py release3` replayed BU’s hidden steps on private copies with whole JSON. All 38 final windows acknowledged remote `quit`, exited 0 and were absent by PID in `pgrep`. All copies were byte-identical afterwards. The earlier `release2` pass did the same, 76 direct windows total. The weld is a private mesh test.

- Both routes showed the stock for LocalNarrowWall, W-5-2-9 and Copies, respectively 5760, 720000 and 0.017 mm³, with walls 0.00000006, 0.00000045 and 0.00042 mm named.
- Oblique went from (10, 0, 10) to (—, 0, 10) at X extent 7/√2. Exact Slit and Slice4 both showed (−5, 12, 0). Forced Slit kept it. Forced Slice4 showed (—, 12, 0) because its actual doubt step exhausts X.
- LittleOrigin gave “Edge of Box 1, length unavailable” and “Selected: 1 edge, length unavailable”.
- At all three widths and on both routes, lin40 kept (1000, —, —) and ZDigits kept (—, —, 10001000), including “(approximate)”. The 483-point capture confirmed the long coordinate. Between and Three named the measured body on 60 repeated selections.

Times in seconds from `date` via `run-stage.sh` and `runtimes`. Cargo and the gates had both thread limits set to four. Test commands below use `cargo test --release --offline`. A dash means no test count.

| Command or run | Exit | Passed | Failed | Ignored | s |
|---|---:|---:|---:|---:|---:|
| Pre-edit `round3/expanded` | 0 | 376 | 0 | 0 | 768 |
| Old engine Box / Cone, then Cone diagnostic | 0 each | — | — | — | 1 / 19 / 2 |
| Engine weld red | 101 | 0 | 1 | 0 | 8 |
| App `r3red2` | 101 | 0 | 11 | 0 | 13 |
| App `r3green3` | 0 | 12 | 0 | 0 | 10 |
| First guards | 101 | 38 | 1 | 0 | 284 |
| First engine suite | 101 | 471 | 2 | 0 | 505 |
| Replacement geometry probe | 0 | 6 | 0 | 0 | 2 |
| Enclosure and six-wall refusal tests | 0 | 2 | 0 | 0 | 4 |
| Final `cargo build --release --offline -p solid -p solid-remote-client` cached | 0 | — | — | — | 0 |
| Final hidden replay | 0 | 38 | 0 | 0 | 33 |
| `-p solid-engine --no-fail-fast` | 0 | 474 | 0 | 0 | 386 |
| `-p solid -- mass_properties:: measurement:: finish:: features:: patterns:: refresh:: health:: parts:: fields:: selection::` | 0 | 548 | 0 | 1 | 7654 |
| `-p solid -- tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 39 | 0 | 0 | 266 |
| `tools/gate/volumes.sh` | 0 | 39 | 0 | 0 | 704 |
| `tools/gate/demos.sh` | 0 | 34 | 0 | 0 | 2308 |

Development failures also included an ambiguous test type, a non-cloneable document and a private re-export. The first focused repair run left the rotation boundary, forced Slice4, writer guard and drawn fit red. I corrected the expectations against measured spans and doubt, added the Measure writer and fixed the inset. The first guard rejected “column” in a diagnostic. The first engine suite found the two older tables above.

I did not run the merged whole app, the whole model crate or the ignored manual bracket timing test. The final run finished at 20:06:40 PST. `git diff --check 3c953d5b HEAD` and `git status --short` were empty. Nothing of mine remains running. No push.

# First measurement · historical

## 1. Where the extra 240 mm² comes from

I reproduced `LocalNarrowWall-1-3` with a private Rust probe using the worktree's `wall_layers` and the release platform libraries. I measured the six swept hulls, the cavity after subtracting them, and the final difference before the closure check.

The wall is 0.00000006 mm. All eight offset corners are present at the expected coordinates.

| Stage | Measured result |
|---|---:|
| Four swept hulls of the broad faces, volume each | 0.00002880000036–0.00002880000056 mm³ |
| Two swept hulls of the narrow face, volume each | 0.00001728000049 mm³ |
| Cavity, −Y end | 119.999998800 mm² |
| Cavity, +Y end | 239.999996880 mm² |
| Final Shell, volume | 0.000077279999 mm³ |
| Final Shell, area | 2735.999975827 mm² |
| Hand volume | 0.000074879999827 mm³ |
| Hand area | 2496.000003360 mm² |

The cavity should reach both Y ends with the same cross-section, `(20−t)(12−2t)`.

**The first wrong result is the platform's Boolean difference forming the cavity in `wall_layers`.** At −Y it has already lost half the opening. The final subtraction leaves approximately 120 mm² facing outwards and another 120 mm² facing inwards at that end.

The measured final triangles include these planes.

| Normal | Y position (mm) | Area (mm²) |
|---|---:|---:|
| −Y | −12 | 119.999989654 |
| +Y | −12 | 59.999998800 |
| +Y | −11.99999994 | 59.999987734 |
| +Y | 12 | 0.000003120 |

The closure check has not run at this point. The extra triangles are already in the mesh. The weld cannot be their source.

The probe is `round3/stages.rs`, and the complete output is `round3/stages.out` in my report folder.

## 2. Why the floor cannot be set as ruled

The clearest counterexample uses the reviewer's `W-1-2-16` and `W-1-3-16`.

Both have a 20 × 24 × 12 mm Box, wall 0.00000016 mm, and wall divided by longest side of 6.6666667 × 10⁻⁹.

| Openings | Hand volume mm³ | Built volume mm³ | Hand area mm² | Built area mm² |
|---|---:|---:|---:|---:|
| Both Y | 0.000245759997542 | 0.000245759999965 | 3071.999989760 | 3071.999989760 |
| Both Y and +X | 0.000199679998771 | 0.000207360000461 | 2496.000008960 | 2783.999993948 |

The two-opening result has the correct outer and inner planes, the correct rim areas at both ends, and the correct volume and area. The three-opening result has about 144 mm² of extra surface on each side of the +X wall.

A floor that refuses the second refuses the first.

The requested table independently supplies the same contradiction at ratio 10⁻⁸.

| Box at ×1 | Hand area mm² | Built area mm² | Written area | Verdict |
|---|---:|---:|---:|---|
| +Y | 3551.999938560 | 3551.999938560 | 3552 | Right |
| Both Y | 3071.999984640 | 3311.999965680 | 3312 | Wrong |
| Both Y and +X | 2496.000013440 | 2735.999994480 | 2736 | Wrong |

The +Y result also has the correct volume and centre before rounding.

## 3. The 360-cell table

I built the twelve ratios at three scales on the five requested stocks, on both routes, from the unchanged head. I used the engine's `shown_volume`, `shown_area`, `shown_centre`, `shown_step` and `Bounded::readable`, with independent decimal arithmetic for the hand figures.

Each row below is the same on ordinary and forced-mesh evaluation. The two routes differ in exact arrival on two successful cells.

`✓` means every figure retained is within one written step. `R` means the existing build refused. `V`, `A` and `X` identify wrong volume, area and centre X.

| Scale | Wall / size | Box +Y | Box ±Y | Box ±Y,+X | Loft ±Y | Loft ±Y,+X |
|---:|---:|---|---|---|---|---|
| 0.01 | 5e−10 | R | R | R | R | R |
| 0.01 | 1e−9 | R | R | R | R | R |
| 0.01 | 2e−9 | R | R | R | R | R |
| 0.01 | 5e−9 | ✓ | R | R | R | R |
| 0.01 | 1e−8 | ✓ | R | R | R | R |
| 0.01 | 2e−8 | ✓ | ✓ | ✓ | ✓ | ✓ |
| 0.01 | 5e−8 | ✓ | ✓ | ✓ | ✓ | ✓ |
| 0.01 | 1e−7 | ✓ | ✓ | ✓ | ✓ | ✓ |
| 0.01 | 1e−6 | ✓ | ✓ | ✓ | ✓ | ✓ |
| 0.01 | 1e−5 | ✓ | ✓ | ✓ | ✓ | ✓ |
| 0.01 | 1e−4 | ✓ | ✓ | ✓ | ✓ | ✓ |
| 0.01 | 1e−3 | ✓ | ✓ | ✓ | ✓ | ✓ |
| 1 | 5e−10 | A | R | A | R | R |
| 1 | 1e−9 | ✓ | ✓ | ✓ | VA | R |
| 1 | 2e−9 | ✓ | ✓ | ✓ | ✓ | A |
| 1 | 5e−9 | ✓ | R | A | ✓ | A |
| 1 | 1e−8 | ✓ | A | A | ✓ | ✓ |
| 1 | 2e−8 | ✓ | ✓ | ✓ | ✓ | ✓ |
| 1 | 5e−8 | ✓ | ✓ | ✓ | ✓ | X |
| 1 | 1e−7 | ✓ | ✓ | ✓ | ✓ | ✓ |
| 1 | 1e−6 | ✓ | ✓ | ✓ | ✓ | ✓ |
| 1 | 1e−5 | ✓ | ✓ | ✓ | ✓ | ✓ |
| 1 | 1e−4 | ✓ | ✓ | ✓ | ✓ | ✓ |
| 1 | 1e−3 | ✓ | ✓ | ✓ | ✓ | ✓ |
| 100 | 5e−10 | V | R | V | VA | R |
| 100 | 1e−9 | ✓ | ✓ | ✓ | VA | R |
| 100 | 2e−9 | ✓ | ✓ | ✓ | ✓ | ✓ |
| 100 | 5e−9 | ✓ | ✓ | ✓ | ✓ | ✓ |
| 100 | 1e−8 | ✓ | ✓ | ✓ | ✓ | ✓ |
| 100 | 2e−8 | ✓ | ✓ | ✓ | V | ✓ |
| 100 | 5e−8 | ✓ | ✓ | ✓ | VX | VX |
| 100 | 1e−7 | ✓ | ✓ | ✓ | ✓ | ✓ |
| 100 | 1e−6 | ✓ | R | R | V | ✓ |
| 100 | 1e−5 | ✓ | ✓ | ✓ | ✓ | ✓ |
| 100 | 1e−4 | ✓ | ✓ | ✓ | ✓ | ✓ |
| 100 | 1e−3 | ✓ | ✓ | ✓ | ✓ | ✓ |

| Route | Right | Wrong | Refused | Total |
|---|---:|---:|---:|---:|
| Ordinary | 130 | 17 | 33 | 180 |
| Forced mesh | 130 | 17 | 33 | 180 |
| Total | 260 | 34 | 66 | 360 |

The independent sums use the stock dimensions before scaling. With `t` the wall at unit scale and `k` the scale, volume is the outer prism less the inner prism, multiplied by k³.

| Openings | Inner prism | Surface area before multiplying by k² |
|---|---|---|
| +Y | (20−2t)(24−t)(12−2t) | 3552−256t+8t² |
| ±Y | (20−2t)24(12−2t) | 3072−64t−8t² |
| ±Y,+X | (20−t)24(12−2t) | 2496+56t−4t² |

For the centre I subtract the inner prism's first moment from the stock's. The cavity is displaced by t/2 in Y for one opening and t/2 in X for three.

## 4. A larger wrong ratio than the review found

The largest wrong ratio in this table is **10⁻⁶**, 200 times the closure reach.

On the ×100 two-opening Loft, wall 0.0024 mm, the hand volume is 36863.944704 mm³. The engine returns 36865.073640188 and writes 36865 at step 1. The miss is 1.055296 steps.

The three-opening Loft at the very same ratio and scale gives 29951.972350876 against 29951.972352 by hand, with area and centre also within step.

At ratio 5 × 10⁻⁸ the ×100 two-opening Box gives 1843.199859695 mm³ against 1843.199861760. The Loft of the same dimensions and openings gives 1845.319930166 and centre X 1.755114419 instead of 0.

These measurements also rule out treating one reach as the observed upper limit of the fault.

# Second measurement · historical, common first section above

## 2. The new wrong result above the floor

The stock is BU's `Copies-0.01` with a changed Shell thickness. It is a linear pattern of three Boxes, each 0.20 × 0.24 × 0.12 mm, spaced 0.32 mm along X. Its longest side is 0.84 mm.

The ruled least wall is 0.0000084 mm. The wrong result has a wall of **0.00042 mm**, ratio 0.0005.

| Open tops | Hand area mm² | Engine area mm² | Written area mm² | Miss in steps |
|---:|---:|---:|---:|---:|
| 1 | 1.156771478400 | 1.156771478400001 | 1.157 | 0.229 |
| 2 | 1.109575056000 | 1.086339402999889 | 1.086 | **23.575** |
| 3 | 1.062378633600 | 1.039142980599911 | 1.039 | **23.379** |

The written step is 0.001 mm². The volume is unavailable.

The error is also in the unrounded volume.

| Open tops | Hand volume mm³ | Engine volume mm³ |
|---:|---:|---:|
| 1 | 0.000242864969760 | 0.000242864969760 |
| 2 | 0.000232897569408 | 0.000227969833190 |
| 3 | 0.000222930169056 | 0.000218002432838 |

Both builds give the same wrong geometry. The reviewer's `main` engine gives those same raw volumes and areas. `main` withholds the area when the volume is unavailable.

### Independent sum

At unit scale the wall is `t = 0.042`. The inner section is `S = (20−2t)(12−2t)`.

For a Box with its top open,

- volume is `5760 − S(24−t)`;
- surface is `2016 + (64−8t)(24−t)`.

For an unopened Box,

- volume is `5760 − S(24−2t)`;
- surface is `2016 + 2S + (64−8t)(24−2t)`.

Add the three contributions, multiplying volumes by 0.01³ and areas by 0.01². The bodies are disjoint.

### The ten ratios on this stock

The three-openings example gives the following results on both routes.

| Wall / longest side | Hand area mm² | Engine area mm² | Written | Verdict |
|---:|---:|---:|---:|---|
| 1e−5 | 1.065535490 | 1.065535490 | 1.066 | Right |
| 2e−5 | 1.065470983 | 1.065470983 | 1.065 | Right |
| 5e−5 | 1.065277482 | — | Refused | `main` builds it |
| 1e−4 | 1.064955049 | 1.064955049 | 1.065 | Right |
| 2e−4 | 1.064310437 | 1.064310437 | 1.064 | Right |
| 5e−4 | 1.062378634 | 1.039142981 | 1.039 | **Wrong** |
| 1e−3 | 1.059165734 | 1.059165734 | 1.059 | Right |
| 2e−3 | 1.052765338 | 1.052765338 | 1.053 | Right |
| 5e−3 | 1.033767360 | 1.033767360 | 1.034 | Right |
| 1e−2 | 1.002781440 | 1.002781440 | 1.003 | Right |

The fault appears between two successful ratios. These measurements do not establish a safe replacement floor.

## 3. The refused results above the floor

At wall 0.000042 mm, ratio 5e−5, the same pattern with two or three top openings fails on `3c953d5b`.

> The shell walls do not close. Change the thickness or choose another opening.

The reviewer's `main` engine produces the following numbers on both routes.

| Open tops | Hand volume mm³ | `main` volume mm³ | Hand area mm² | `main` area mm² |
|---:|---:|---:|---:|---:|
| 2 | 0.000023376005025408 | 0.000023376005028750 | 1.113196870560 | 1.113196870560 |
| 3 | 0.000022369133689056 | 0.000022369133690492 | 1.065277482336 | 1.065277482336 |

The three-opening hand centre is (0.32, 0.103798646240, 0) mm. `main` builds (0.320000000013, 0.103798646240, 0.000000000004).

The two-opening hand centre is (0.333783314441, 0.109664323229, 0) mm. `main` builds (0.333783314477, 0.109664323239, 0.000000000005).

These are numerically correct results. I have not independently established whether these two meshes are topologically closed or identified which seam makes the check refuse them.

## 4. Expanded table at the stop

I generated 330 documents covering the ten ratios and three scales. The five original cases are joined by the Revolve, Cone and filleted Box with one flat opening, and the three-copy pattern with one, two and three flat openings.

I used independent hand formulas for all nine stocks, including frustum subtraction for the Cone and subtraction of a square less a quarter-circle for the filleted section.

I stopped the foreground evaluation when the first completed batch showed the violations above. There were 233 completed route readings.

| Stock | Within step where written | Wrong | Refused |
|---|---:|---:|---:|
| Box | 66 | 0 | 0 |
| Three-section Loft | 44 | 0 | 0 |
| Revolve | 22 | 0 | 0 |
| Cone | 21 | 0 | 0 |
| Filleted Box | 20 | 0 | 0 |
| Three-copy pattern | 52 | 4 | 4 |
| **Total** | **225** | **4** | **4** |

Of the 225 rows without a wrong written figure, 21 have no surviving volume, area or centre figure. They do not establish numerical accuracy. The small Cone at the floor, for example, has a negative corrected `shown_volume` value and withholds the result. That deserves separate examination if the table continues.

The reported comparison is from the engine's `Mesh::shown_*`, `Bounded::readable` and the present display rounding. I did not verify these new rows in hidden windows before the stop.
