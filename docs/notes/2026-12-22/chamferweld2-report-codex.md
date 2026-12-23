# `chamferweld2` (`4e9ff9d7`, on `chamferweld1` `c607aee4`): the engineer's report (Codex)

Saved by the architect from the engineer's folder as written (`report3.md`; the Codex engineer of `chamferweld1`, a resume, sandbox on, 2026-12-22, ended 23:37). Its tables and logs are in `chamferweld2-evidence/` (files over 300 KB left out and named in `left-out.txt`, but its two main tables, `grid3.tsv` and `cost3.tsv`, are kept compressed as `.tsv.gz`; a part is kept under `.solid.unchecked`). The message it answers is `chamferweld2-message.md`.

---

**Law W on `chamferweld2` covers volume, area and centre on all 2,904 successful builds, with no route changes.** The facade checks every curve end incident to a bevel vertex, including splits along a surviving face. A weld that leaves a trim and its vertex apart must appear in that traversal, wherever the contact occurs. The stock-corner and consumed-side checks remain. I cannot prove detection if the kernel refits every trace of a contact away. The largest added volume doubt divided by measured volume loss was **4,193.87×** on the long stock after Shell, where the whole-skin bound remains. Among the new cases whose volume needed a charge, the largest was **7.21×** on the cross-bore.

## 1. Measure and charge

`vendor/csg_brep_model/src/tess.rs` retains the face matches and vertices from rail verification. In `ops/weld.rs` each incident edge contributes both its applicable interval ends, evaluated on the 3D curve against the closing vertex. This includes the old trims, either side of the bevel, a touch inside an edge and coalesced crossings that split a trim. There is no sampling pitch. The comparison allows 128 machine epsilons times the larger of 1 mm and the point’s distance from the origin.

The zone limits the transverse miss. The distance charged is the largest measured displacement. For a longer stock-corner move, the old point must lie on a side at the requested setback within the zone and its nearest replacement must be on the bevel. The picked ends are excluded. At 15° the vertex stayed at (7.464101615, 2, 0) while a trim ended at (7.463933673, 1.999955, 0). That is 0.000173867 mm, the gap divided by sin 15°. At the bore the two contacts had y = 8 and trim ends at 8.00001. See `slides3.tsv`.

The stock surfaces in these examples keep their supports. Their outlines change, and the integral over a face can change even when its supporting plane stays put. At the V the tip and trim differ by 0.000045 mm. Charging the bevel alone would miss part of the loss.

- **Volume.** For one straight supporting bevel, `ops/weld/planar.rs` clips the stock loops to the part removed by the equal-setback plane. A whole side short of Size limits the setback. A notch leaves the rest of the rail at Size. Signed tetrahedra give the cut volume and first moments. The cap contributes zero volume about an origin on its plane. Subtracting the cut from the stock gives an independent target. The absolute difference from the actual integral covers the net volume change.
- **Area.** Projected vector area of the removed faces gives the cap area by closure. Summing absolute residuals by original face and bevel bounds their net change by the triangle inequality.
- **Centre.** With target volume T, actual volume V and actual centre c, the norm of the target first moment about c divided by T is the centre error. Reserve at least that error times V divided by a span between actual vertices. The engine uses twice the box diagonal times volume doubt divided by V. The diagonal covers the span in any rigid placement. Mass inherits the volume term through density.
- **Scope.** The local calculation checks the supporting wedge, span, loop structure and radial direction. Curved trims and faces must be bounded wholly outside the cut. It allows for arithmetic and integration, then takes the larger of the local and fitted allowances. The numerical reserves have no formal interval certification. Rigid copies add where shell boxes establish separation. For a further cut, an ambiguous match, a curved cut, or where the local volume allowance exceeds the skin estimate, the earlier stock and final skin bounds remain. A later cut can remove one of two cancelling changes.

The first remaining limitation is a contact with no distinguishable stock displacement, missing rail or incident trim discrepancy. An unevaluable curve end also supplies no measurement. I have no general kernel invariant ruling these out. No kernel change was made.

## 2. Built table

`grid3.tsv` gives every hand figure, reading, doubt, step, route, sentence and comparison against `c607aee4`. The tests in `crates/model/tests/chamfer_weld/` integrate prism sections, the cut height over the clipped footprint, circular segments and crossing-cylinder chords. Both signs use the actual Size at the notches. The lists cover quarter, middle and end contacts on both sides, V angles from 30° to 150°, square notches, neighbours from 5° to 60°, and both signs of tangency on arcs, bores and the rim. The 1 km translation is saved as two reflections.

| Before reopening | Exact | About | Refused | Previously missed | Now missed |
|---|---:|---:|---:|---:|---:|
| Earlier grid and later features | 624 | 4 | 71 | 0 | 0 |
| DS item 2 | 58 | 6 | 26 | 1 | 0 |
| DS item 5 | 94 | 10 | 10 | 13 | 0 |
| Cross-bore rim | 7 | 6 | 0 | 3 | 0 |
| Other added controls | 591 | 88 | 75 | 199 | 0 |

The review’s 14 exact misses comprise 13 in item 5 and one in its separate spline probe. All 1,598 reopens agreed. Including 72 later builds, there were 2,677 exact, 227 about and 364 refused. All 836 outside-band builds matched bit for bit. At the 30° end notch a nominal +0.0001 still welds on the oblique boundary, so the controls extend to ±0.001. No previously covered row lost a written digit.

| Stock and Size | Hand mm³ | Built mm³ | Doubt mm³ | Old → new step mm³ |
|---|---:|---:|---:|---:|
| V 1.999955 | 2340.002700 | 2339.995950 | 0.006750 | 0.001 → 0.1 |
| V 2.000045 | 2339.997300 | 2340.004050 | 0.006750 | 0.001 → 0.1 |
| Square 1.999955 | 3060.002700 | 3059.995950 | 0.006750 | 0.001 → 0.1 |
| 15° 1.999955 | 1897.132335 | 1897.127264 | 0.005071 | 0.001 → 0.1 |
| Bore 1.99999 | 5181.120624 | 5181.117483 | 0.023862 | 0.01 → 0.1 |
| Long 1.4999500390625 | 3996375.014988 | 3996374.995004 | 0.019986 | 100 → 0.1 |
| 2 m 14.99995 | 3605775001.50 | 3605774981.50 | 20.000078 | 10000 → 100 |
| 10 m 50.000045 | 450487500000 | 450487500433.125 | 446.755473 | 100000 → 1000 |

`cost3.tsv` separates existing doubt, rise and total. The minimum total doubt divided by nonzero miss was 1.000000004 for volume, 1.00101 for area and 2.68330 for centre. The rise also covered every shortfall left by the existing doubt. Zero denominators are marked with a dash. Ratios to roundoff can be enormous. The largest exact total volume ratio was 270,454,605× at the 120° right-end notch in Xz at +0.000045, with a 4.55e-13 mm³ miss and zero additional volume charge. Both six-copy controls now write at 100 mm³ with about 24.003 mm³ doubt. The long Shell still pays 16.77558 mm³ for 0.00400 mm³ lost because the inner and outer changes can cancel. I retained the conservative bound there.

## 3. From triangles

At `ang150` Size 1.99995 the facade reported `tessellating face 4: 2 of 2 boundary edges did not survive triangulation`. The limiting sliver left no triangulable loop there. The neighbouring sizes produced usable meshes. The refusal precedes the engine’s triangle acceptance check.

In `mesh_engine.rs` the existing “built as before” route now allows the largest difference between Size and Size / tan(half-angle) across four longitudinal margins plus the end sections of each run. Area 4379.114981 now carries ±267.244330 mm² against 4372.768854 by hand, previously ±0.000000244. All 227 about builds held their areas.

## 4. Take-outs

Each change ran alone and was restored. `takeouts3.tsv` names the rows and `panics3.tsv` gives the full panic lines. The restored nine-slide test and both model tables passed.

- Old measure — `430 of 1942 outside, first rim -0.000045 built`.
- Transverse gap — `angle, gap, slide, measured: [(15.0, 3e-5, 0.00011591109915468821, 3.0000000219156508e-5), (15.0, 4.5e-5, 0.00017386664873203232, 4.500000021903273e-5)]`.
- Whole skin — `10 of 1942 outside, first pattern_mirror -0.00001 built volume step 10000 exceeds 100`. The long, 2 m, 10 m, circular six and pattern of a mirror failed twice each.
- Area term removed — `2 of 1942 outside, first ang150 -0.00005 built`.
- All weld charges removed — `978 of 1942 outside, first ang60 -0.00003 built`, plus 673 earlier rows.

## 5. Corpus and cost

`parts3.tsv` matches all 237 roots of 235 files, including 181 exact builds and 56 unchanged refusals. No route, raw or written volume, doubt or sentence changed. `cpu3.tsv` records 196 Chamfer steps at 18.23565 → 18.48405 CPU seconds (+1.36%). The 193 weld measurements took 0.623 → 4.198 ms total. These are paired observations on a shared machine. Uninstrumented whole rebuilds used 767.16 → 822.71 CPU seconds. The temporary timers are removed.

`runs3.tsv` records all 44 build, probe and suite commands with date starts, exits, counts and seconds, including development failures. The facade passed 91 with 10 ignored. The engine passed 553 including `shell_far`. The model passed 19 `chamfer_runs`, 2 `chamfer_weld`, 2 `chamferend`, 25 `shell_documents` and 7 `sketch_file_roundtrip` including `every_tracked_part_round_trips`. The volume gate matched 39 bodies and skipped none.

Release and offline, four build jobs and four test threads. The probes used bounded loops, CPU limits and 120 s CPU per exact build. I ran the named model suites. The unchanged kernel, app, window and demos were outside this round. App mass properties and export remain for the architect.

## 6. Changelog

Chamfer now accounts for a rail welded at a notch even when the face survives, so the V-notch at Size 1.999955 reads 2340.0 mm³ and covers 2340.002700 instead of reporting 2339.996. On the 2 m stock at Size 14.99995 the volume step falls from 10,000 to 100 mm³.

## Local commits and hand-back

`git log --oneline c607aee4..HEAD`

```
4e9ff9d7 Check Chamfer contacts, trim slides, reopen and written steps against hand integrals
7da2d32c Allow for both setbacks in the area of a Chamfer built as before
60568629 Use the local Chamfer integral where it covers the final body
9d17abcb Measure every bevel trim at its vertices and integrate the local cut on supported stock
```

Only `9d17abcb` changes `vendor/`, entirely in the facade. The other three commits cover the engine and model tests. `git status --short` was empty and `git diff --check c607aee4..HEAD` passed. Nothing of mine is still running.

