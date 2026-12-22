# `shellcorner1` stage 1, the measurement of a Shell's inside corner (trial commits up to `cd7d0089` on the branch `shellcorner1`; nothing merges from it): the engineer's report (Codex), 2026-12-22

Saved by the architect at 05:45, verbatim from its `report.md` (a fresh Codex engineer, sandbox on,
04:32 to 05:44; its last message is the same text). Its tables and its hand-figure program are in
`shellcorner1-stage1-evidence/` beside this note. The brief is `shellcorner1-stage1-brief.md`.

---

**Sharp corners are feasible, but forcing mitres globally would lose exact work.** On the five ordinary profiles with a distant Hole, all 55 currently exact Shells stayed exact and became sharp. Across 528 inputs the trial gained 22 exact builds and lost 62, all losses on necks or rounded ends. Every one of its 436 accepted volumes matched the sharp figure to 0.001 mm³. Shell CPU fell from 76.74 to 54.99 seconds, partly because of early refusals. Start with a guarded choice in `ops::shell`. The closed neck and any mixture of corner treatments in one offset need kernel work. Nothing here is for merge.

## 1. Today

[All 528 rows](today.tsv) and [forced rows](forced.tsv) are beside [report.md](report.md) in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/shellcorner1/`. They include both hand figures, actual volume, corner observations, CPU seconds, stage, full refusal words and separate raw readings where a rejected body existed. Exact means accepted by the B-rep facade. The table below shows 2 mm, top open. Volumes are mm³.

| Stock | Route | Sharp | Rolled | Built | Corner | CPU s |
|---|---|---:|---:|---:|---|---:|
| L, far Hole | R | 5026.779 | 5019.911 | 5019.911 | r | .087 |
| U, far Hole | R | 7906.779 | 7893.044 | 7893.044 | rr | .103 |
| T, far Hole | R | 6466.779 | 6453.044 | 6453.044 | rr | .101 |
| Step, far Hole | R | 8706.779 | 8693.044 | 8693.044 | rr | .101 |
| Cross, far Hole | R | 7906.779 | 7879.310 | 7879.310 | rrrr | .147 |
| Neck, flat | M | 4104.000 | 4101.223 | refused 1001 | — | .031 |
| Neck, far Hole | R | 4298.779 | 4296.002 | 4296.002 | rrrr | .203 |
| Plate and boss | R | 2812.701 | 2793.841 | 2793.841 | T | .343 |
| Two cylinders | R | 4458.365 | 4450.062 | 4450.064 | rr | .143 |

M means extended, R rolling. In the files, `s` marks a sharp rail at the predicted intersection, `r` a cylinder of radius t on the original corner, `B` a sharp boss root, `T` a torus and `-` neither expected feature, typically where the collar cuts it away. The probe checked actual edges and analytic carriers. Match S or R means within 0.0005 of that figure, SR both. CPU is thread time inside the traced Shell call, excluding stock construction and probe readout.

Today 63/72 M and 413/456 R passed. Of 52 refusals, 33 had no manifold inset, seven failed in merge, 11 failed closure and one crossed. **Nine accepted two-cylinder rows missed the rolled figure** by +0.001608 to +0.003334 at t = 0.5, 1 and 2, all opening counts. Both radius-t cylinders were present. This is a raw mass discrepancy. I did not establish its cause or the app's displayed precision.

## 2. Forced mitres

| Stock | Rows | Exact today | Exact forced | Gained | Lost | Forced CPU s |
|---|---:|---:|---:|---:|---:|---:|
| L | 84 | 79 | 79 | 4 | 4 | 7.90 |
| U | 84 | 79 | 77 | 4 | 6 | 8.38 |
| T | 84 | 79 | 79 | 4 | 4 | 9.90 |
| Step | 84 | 79 | 77 | 4 | 6 | 9.61 |
| Cross | 84 | 79 | 79 | 4 | 4 | 10.82 |
| Neck | 84 | 58 | 21 | 1 | 38 | 6.01 |
| Plate and boss | 12 | 12 | 12 | 0 | 0 | .71 |
| Two cylinders | 12 | 11 | 12 | 1 | 0 | 1.66 |
| Total | 528 | 476 | 436 | 22 | 62 | 54.99 |

414 passed both, 30 neither. On L/U/T/step/cross the far Hole took 8.56 → 8.12 CPU seconds for 60 calls. All 45 at 0.5, 1 and 2 passed both. The 2 mm top-open L became 5026.778745 in .073 s. Near holes at 0.6t and 1.6t clearance went from 60 and 40 exact to 60 each. Outer Fillets and bosses kept 60 each. Rounded ends fell from 60 to 36.

All 436 passed `shell_check::verify`, worst sharp error 0.000130 or less. Of 92 refusals, 42 reached `shell_brep` with a nonmanifold inset (1001), 21 failed `resolve_crossing_loops` (1027), four stopped at `shell_wrong` and 25 reached and failed verification. The 29 raw candidates explain why the guards must stay. Five closed far-hole cases at 4.9 missed sharp by +0.752037. All 24 rounded ends matched sharp volume, yet four crossed, 16 lacked a verified normal offset and four reported 0.414 mm for 0.5.

### Hand figures

[hand.py](hand.py) implements the following independently of the kernel. Keys give stock, variation, t and openings. I chose 10 mm extrusions, 20 mm grid steps, t = 0.5/1/2/4.9, closed/top/top and bottom. L/U/T/S/X have area and perimeter (1200,160), (2000,240), (1600,200), (2400,240), (2000,240). N is the brief's neck, P a 20 square and C two parallel R15 cylinders 18 apart. Exact outlines are in `sc_map.rs`.

Subtract cavity area times depth 10 − (2 − openings)t from stock volume. For plain `_`, sharp area is A − Pt + 4t². N uses 2(20 − 2t)² + (10 + 2t)max(0,2 − 2t). Rolling adds ∫(t − √(t² − u²))du per reflex corner from zero to t, capped at 1 for N. Outer R6 Fillet R subtracts (1 − π/4)(6 − t)². Semicircular end E adds 2t(10 − t) + π(10 − t)²/2. Use t = 0 for stock.

F/H/J remove a radius-1 through bore. F is at (10,10), except N at t = 2 uses (7,7). H/J put the bore edge 0.6t/1.6t left of the first reflex vertex. Subtract only the radius-(1+t) disk inside each cavity section, integrating clipped vertical chords by adaptive Simpson quadrature. B adds an R5.05 post 8 high. The plate roof stays closed, the first opening is the post top. Above the inset roof subtract a bore of radius R − t, length 8 plus t if open. For rolling replace its first t by ∫₀ᵗπ(R − √(t² − u²))²du. C uses the union of disks of radii 15 and 15 − t for stock and sharp cavity respectively. For rolling replace the upper boundary near each intersection by 12 − √(t² − x²) for |x| ≤ 0.6t and reflect below. All 12 agree independently with A − perimeter × t + πt².

## 3. Per edge or per body

Per body today. `p2.rs:441` dispatches before face creation. Extended mates tangent sectors first, handles collapsed rounds, extends trims and resolves crossing loops. Rolling builds edge and vertex caps. In `p1.rs` the flag disables the copied tangent partner (1297), changes the two-open-face skip (1335), suppresses repeat intersections for presumed mated neighbours (1854) and skips lamina-face deletion (2480). `offset_geometry_creation.rs:4000` chooses extension except for a tangent opening gap. A mixed offset needs kernel policy keyed by original edge, consistent radial mates, actual mated-pair exclusions, cap construction and trimming where the two treatments meet, with face provenance carried through merge.

## 4. Neck

At t = 2 the extended neck sides swap to y = 11 and 9. At x = 18 and 32 the returns overlap. `crossing_loops.rs` handles different loops, skipping a lone self-overlapping outline. After merge and stitching **every face has the infinite region on both sides**. `make_manifold_in` has no finite region and returns an ignored error. The shell's manifold guard then refuses with status 1001 before subtraction. Forced drilling gives no exact figure. Today's flat triangle figure 4104 is from the brief.

I tried passing `ad86991e`'s selection into extended MakeManifold. It selected nothing for either neck. Both 0.5 controls had one finite region and built. The smallest change I can justify is to split the planar cap's own intersecting or coincident runs before merge, keep the two positive-area chamber loops, trim the side sheets to match and preserve bore loops. Then apply region selection if excess regions remain. I did not implement that repair. Independently subtracting two chamber tools, retaining the collar, passed closure, volume and `crossed` in 12/12 controls at 1 and 2. Top-open 2 gave 4104 and 4298.778745. Those cuts did not run full Shell verification.

## 5. What moves

[109 tracked Shells](tracked.tsv) among 1,348 tracked parts reduced to seven distinct tagged recipes. **No Shell input had both curvature and a nonsmooth reflex edge.** All 108 active Shell volumes held at six decimals. I enabled the suppressed Shell in `recheck-border.solid` in memory only. It changed from approximate 45867.097993 to exact 45828.301436.

[39 gate bodies](gate.tsv) include 29 exact finished bodies with both properties. Their before and after volumes are equal at six decimals. F below means `crates/model/tests/fixtures/`, H its `by-hand-5/`, G `tools/gate/parts/`, S `samples/`. Names omit `.solid`.

- H cap 85877.942330, cover-fresh-hole-timeout 50774.977578, cover-mirror-timeout and cover-planecut-timeout 61755.921458 each, knob-hole-timeout 21954.234546.
- F and G cover-6x4 90936.681206, cover-v1 50774.977578, knob2 22036.265482. F nested-save-window 47987.433629, pattern-checkpoint 23981.150444, recheck-border 163441.273438.
- S flange 77851.393468, plate 39001.150324.
- G bracket-session8 96115.920555, bracket 99074.203824, cover 90936.681206, enclosure 77973.774294, f1 61265.376788, flange 255840.376074, knob-revolve-approx and knob 25564.710214 each, pb2 248503.238908, pillow-160-approx and pillow 215555.397846 each, pillow-h60-approx 222167.666255, pillow-v1 191555.397846.

**Gate failed** only on enclosure area 53416.5000 → 53416.5001 mm². Its 44 reflex edges are on the finished body, zero at Shell input. Two approximate handle-and-funnel bodies and one failed Fillet had no exact final topology to classify.

Search through vendor, crates, app, demos and tools found these pins. No existing test changed.

- App `export::step::step_writes_the_drilled_neck_shell_exact` requires rolled STEP mass and exactness.
- Engine `enclosure` tests `a_drilled_block_a_boss_and_a_revolved_cup_are_exact` and `a_fillet_shell_and_a_boss_root_report_the_faces_they_can_identify` require rolled boss mass and a two-parent blend. Forced mass was 14031.788 versus 14007.804. Name resolution failed on a saved plate face.
- Engine `shelldrop::generated_bevel_shell_table_holds_hand_figures_and_wall_thickness` includes a toroidal boss term. 46 boss comparisons failed. `thin_kernel_shells_are_refused_and_never_published_as_exact` instead got an exact boss at t = 1, ratio 0.8. Recheck that wall before changing expectations.
- Other forced failures were `enclosure::shrinking_a_round_to_a_sharp_corner_cannot_create_a_negative_radius` and `shell_offset::a_blind_pocket_floor_closer_than_the_wall_cannot_be_certified`. Kernel `p2::inset_shell_keeps_surviving_bevel_instead_of_excess_pocket` explicitly selects rolling. The history plate's boss is already filleted. Its engine test passed and `demos/v0.16.sh` checks that smooth-root case.
- A neck repair also affects the flat fallback pins in `finish::a_neck_narrower_than_two_walls_splits_the_cavity_into_two_flat_bottomed_chambers`, `export::a_step_export_names_what_it_left_out_and_why_one_part_or_two`, `export::step::step_explains_an_approximate_surviving_shell_the_same_way_in_the_window_and_cli` and `demos/v0.21.sh`.

## 6. Recommendation

Replace `needs_planar_mitres` with an edge scan in the facade. Preserve the current path when no nonsmooth reflex edge exists. Intersect two inward planes even with a remote bore. Extend plane/cylinder and cylinder/cylinder pairs where the intersection trims and verifies. The plate and cylinder controls give no geometric reason to require rolling there. Keep smooth joins tangent and bridge open rims. Leave general curved pairs, collapsing necks, rounded-end verification and saved blend picks open until tested. A retry on the old route costs another offset and changes the law. Preserve existing rolled documents explicitly if compatibility is required. Do not silently publish a rolled retry as sharp.

## Runs

Tue Dec 22 2026 PST, starts from `date`, elapsed seconds. Release offline, four build jobs and four test threads. Logs use the run names below.

| Start | Run | Exit | Seconds | Result |
|---|---|---:|---:|---|
| 04:32:40 | base | 0 | 2690 | facade 61 passed, 10 ignored |
| 05:17:41 | pilot | 101 | 16 | trace compile error, 0 tests |
| 05:18:00 | pilot2 | 0 | 21 | 1 probe, 7 rows |
| 05:18:30 | today | 0 | 117 | 1 probe, 528 rows |
| 05:20:29 | forced | 0 | 79 | 1 probe, 528 rows |
| 05:21:52 | pick | 0 | 1 | 1 probe, 4 rows |
| 05:22:01 | volumes | 101 | 119 | 39 compared, 1 area difference |
| 05:24:07 | link | 1 | 1 | missing Engine import, 0 rows |
| 05:24:22 | corpusA | 1 | 1 | Document clone compile error, 0 rows |
| 05:24:32 | trackedA | 0 | 236 | 109 Shells and 39 roots |
| 05:28:39 | trackedB | 0 | 57 | 109 Shells and 5 roots including four cache repeats |
| 05:29:41 | separate | 0 | 2 | 1 probe, 12 cuts |
| 05:29:51 | pins | 101 | 471 | forced engine 14 passed, 6 failed |
| 05:37:47 | rawM | 0 | 15 | 2 probes, 29 rejected candidates and 12 controls |
| 05:38:02 | rawR | 0 | 10 | 2 probes, 12 rejected candidates and 12 controls |
| 05:38:19 | control | 0 | 178 | original choice 19 passed, generated bevel table filtered |

Skipped the app, demos, full kernel, full engine/model, a second full facade run under force and STEP readback. No process listing, priority or load commands. All foreground runs returned. Nothing of mine is still running.

`git log --oneline main..HEAD`

```
cd7d0089 Trial: read the raw candidates behind facade refusals
b8950177 Trial: measure the same neck with separate chamber cuts
3424747b Trial: measure sharp and rolling corners on 528 Shell inputs
1b934119 Trial: force Shell mitres unless SC_BASE and expose measured supports
9478d8c9 Trial: trace offset stages and test cavity selection on extended offsets
```

`git status --short` was empty. All commits are local trials.
