# `exactdoubt1`, stage 3 (a measurement of the place-rounding law): the engineer's report (Codex), 2026-12-20

Saved by the architect at the hand-back (the task ended 17:46), verbatim. Nothing in the tree
changed; `exactdoubt1` stays at `e883bdb0`. Its tables of scores, least factors, records and
runs are beside this note (`exactdoubt1-stage3-*.tsv`).

---

# exactdoubt1 stage 3 · 2026-12-20

**The kernel sum is optional for coverage on these rows.** Keep the engine’s existing integration, fit and sketch allowances. Adding twice the body place term alone covers all 4,567 exact rows. Keeping the sum at f = 2 and using one body spacing also covers them and costs 196 fewer previously correct volume readings a digit. I would measure that pair on fresh cases before adopting it. The worst miss uses 99.21% of its allowance. These are empirical minima.

**The literal two-term formula needs k just over 577.17 at f = 0.** That price comes from circular cuts already covered by the integration allowance. Dropping that allowance would give false confidence on unmeasured curves. Neither practical choice preserves the flat-plate precision test. There is also a separate centre formatting problem.

## Measurement and minima

I used the largest absolute coordinate of the double box, with spacing to the next larger positive double at that magnitude. B uses total area times body spacing. F sums face area times each face’s spacing. The exact mesh carries double body bounds, total area and face areas. It carries straight trim endpoints but lacks general tight curved face boxes and complete face perimeters. I queried tight boxes and edge lengths on the kernel’s isolated copy in face order. Each shared edge counts once per incident face, excluding same-face seams. Double triangle vertices gave the same spacing on all 47,686 study faces, with no guarantee for curved extrema.

For each row I divided the positive remainder of the absolute volume miss after f × 2⁻⁵² × the span sum by its place term. The retained columns also subtract the existing nonrounding allowance, nonzero here on 18 pierced plates and 18 tubes. B and F agree to the digits below.

| f | Literal B and F minimum k | Retained B and F minimum k |
|---:|---:|---:|
| 0 | 577.17030721 | 1.83174826 |
| 1 | 577.17012284 | 1.06885458 |
| 2 | 577.16993848 | 0.99205885 |
| 4 | 577.16956974 | 0.99205580 |

The 18 plates lead the literal ranking. All have a circular hole of radius 0.4 times width. The six 1 mm plates at widths 30000, 50000, 15000, 20000, 70000 and 99998 mm need k from 577 down to 160. `plate-30000-1` misses by 0.940068 mm³ on a place term of 0.00162875 mm³. Its existing integration allowance is 379.84 mm³. At f = 0 seven tubes also exceed two spacings. With integration retained, the limiting rows are `slab-99999-0-57` for f = 0 and 1 and `slab-99999-2-60` for 2 and 4. The latter misses by 0.002887514 mm³ with only 4.44 × 10⁻⁹ mm³ per unit of f. With integration retained, one spacing alone leaves 41 rows out.

## Score against the pre-trial readings

All three retained pairs below cover the raw and written volume misses shown, with **zero left and zero newly out in every group**. Losses count previously right rows by one/two/three/four digits. Gains count rows by one/two digits. A step can change while the numeral stays the same. Controls and frames are subsets of December 19. Near means reach at most the box diagonal. The two translated sweeps are counted separately.

| Group | Rows | Raw / written covered | B (0, 2) loss · gain | B (2, 1) loss · gain | B (1, 1.07) loss · gain |
|---|---:|---:|---|---|---|
| Dec 19 | 3727 | 784 / 244 | 369/104/10/1 · 978/36 | 238/68/6/0 · 984/30 | 238/58/6/0 · 942/75 |
| Controls | 54 | 0 / 0 | 0 · 18/0 | 0 · 18/0 | 0 · 18/0 |
| Frames | 18 | 18 / 12 | 3/3/0/0 · 0 | 3/3/0/0 · 0 | 3/3/0/0 · 0 |
| Round 3 | 421 | 226 / 63 | 49/31/6/0 · 28/0 | 61/7/6/0 · 28/0 | 61/7/6/0 · 28/0 |
| shell_flat | 419 | 221 / 58 | 45/28/6/0 · 28/0 | 55/6/6/0 · 28/0 | 55/6/6/0 · 28/0 |
| Near | 4065 | 944 / 292 | 369/104/10/1 · 1034/36 | 238/68/6/0 · 1040/30 | 238/58/6/0 · 998/75 |
| All | 4567 | 1231 / 365 | 463/163/22/1 · 1034/36 | 354/81/18/0 · 1040/30 | 354/71/18/0 · 998/75 |

At B (2, 1), 312 previously right near rows lose precision, starting at 10000 mm width. The 18 slots gain a digit. F (2, 1) has the same score but gives step 10 instead of 100 on six previously wrong `flat` rows at scale 1000, place 2, walls 0.5 and 5, for six with two openings and T with two or three. Only two numerals differ between forms. At the literal minima all eight combinations cover everything but coarsen 2,374 right volumes, up to six digits.

I preserved the original sweep and test comparisons. Independent 60-digit section areas and first moments, including the 49 missing chamfer centres per sweep, give 244/59/54 old written volume misses and zero after. All 4,603 archived exact comparisons including the gate preserved volume bits, area and centre.

## Area and centre

Area was inside its stated error and written step throughout. Adding k times the sum of face perimeters weighted by the same spacings moves no area step for the three pairs. Alone that term needs k = 8318.62 on `tube-15000-0.05`, or 1.03287 on the straight rows.

Centre uses twice volume doubt times diagonal divided by absolute volume. At the engine step all centres were right. Against stated error, 707 December centres were out, six with volume inside, giving 790 rows out on either figure. Round 3 and flat had 215 and 210 centre misses, or 224 and 225 using exact binary coordinates against the higher-precision hand figures. All are covered after. B (2, 1) costs 11 round 3 centres one digit and none near, with 232 gains. B (0, 2) costs 20 and 9 in the two sweeps.

**The app can still print a wrong last digit.** Below 0.0005 mm, `app/src/fields.rs` can write six decimals despite the engine’s 0.001 mm floor. Comparing with the last decimal actually printed after trimming zeros, 97 coordinates on 90 rows miss before and 248 on 207 rows after, for each pair. All 117 additional rows are near. On `cube-100000-0-15`, Y changes from 0 to −0.000015 mm for zero. This is a source-based replay. I would check that formatting separately and measure spacing along the face normal on thin plates before widening their readings.

## What moves

No gate volume, mass, area or centre reading changes with any retained pair. The 39 entries include 36 exact, two triangle builds and one recorded missing-edge failure. The gate compares raw figures. For comparison, stripping all other volume allowances at B (0, 578) changes eight displayed volumes. `gate3.tsv` lists those under L. In mm³, knob-hole-timeout goes 21954 → 21954.235, both knob2 copies 22036 → 22036.265, flange 77851.4 → 77851.393, pb2 248503.24 → 248503.239, pillow-160-approx and pillow 215555.4 → 215555.398, and pillow-v1 191555.4 → 191555.398.

No live displayed numeral pin changes in the app tests, model tests, demos or README. The flange demo checks STEP and the pillow model checks raw volume. The app’s plate at `mass_properties.rs:736` permits step 0.1. The stricter `crates/engine/tests/crossing_bores.rs:82` requires 0.001 and would fail four cases.

| Plate dimensions in mm, thickness 0.3211 | Old mm³ | New mm³ | New step |
|---|---:|---:|---:|
| 23456.7891 × 14567.8912 | 109724992.03 | 109724992.03 | 0.01 |
| 34567.8987 × 30432.1689, both orientations, also CHANGELOG.md:3903 | 337789535.907 | 337789535.9 | 0.1 |
| 35000.0003 × 30000.0007 | 337155010.757 | 337155010.8 | 0.1 |

The five historical readings agree across the three retained pairs.

| Record | Old mm³ | New mm³ | New step |
|---|---:|---:|---:|
| 20 m cube, CHANGELOG.md:164 and decisions | 119999600.003 | 119999600 | 0.1 |
| 99998 mm cube | 1499939500.797 | 1499939500 | 10 |
| 30 m cube | 2699940000.005 | 2699940000 | 0.1 |
| 30 m frame | 179999699.983 | 179999700 | 0.1 |
| Translated L | 559999600.508 | 559999600 | 100 |

## Evidence and runs

All files are beside `report3.md` in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/exactdoubt1/`. Full rows are in `places3.tsv`, `faces3.tsv`, `min3.tsv`, `top3.tsv`, `literal3.tsv`, `scores3.tsv`, `results3.tsv` and `check3.tsv`. `exceptions3.tsv` ranks literal shortfalls largest first. `small3.tsv` uses a fixed millionth, `tiny3.tsv` the actual last decimal. `records3.tsv`, `boxes3.tsv`, `gate3.tsv`, `queries3.tsv`, `pins3.tsv` and `centrePins3.tsv` cover readings and the scan of 19,982 tracked paths.

`runs3.tsv` records full commands. Starts are PST on December 20 from `date`. Both Cargo probes used `cargo run --release --offline --manifest-path "$D/probe3/Cargo.toml"`, with `--bin boxes3` for the extra boxes, both thread settings at four and `build_within` at 120 CPU seconds. D is the folder above. Analysis ran with Python 3.

| Run | Start | Exit | Seconds |
|---|---|---:|---:|
| place3 | 17:28:38 | 101 | 0 |
| place3b | 17:28:48 | 0 | 493 |
| calc3 | 17:37:06 | 0 | 2 |
| boxes3 | 17:37:13 | 0 | 3 |
| score3 | 17:37:25 | 1 | 0 |
| score3b | 17:37:32 | 0 | 2 |
| pins3 | 17:38:07 | 0 | 34 |
| score3c | 17:39:23 | 0 | 2 |
| pins3b | 17:39:52 | 0 | 8 |
| verify3 | 17:40:27 | 1 | 1 |
| verify3b | 17:40:36 | 0 | 1 |
| audit3 | 17:41:33 | 0 | 2 |
| export3 | 17:42:13 | 0 | 1 |

The first scratch manifest resolved a symlink into the wrong workspace for `relax-attr`. The first scorer passed pair arguments to the archived log reader. Both were corrected. The first verification assumed identical body and face steps and failed on the six differences above. The final scorer and scan include tiny centre formatting.

No law implementation, tree edits, commits, app, demos, whole crates, gate script or process listing. No sandbox refusal. `git status --short` is empty on `exactdoubt1` at `e883bdb0742da7d23ec4c70069e41938906aa27c`. All foreground runs finished. Nothing of mine remains running.
