# `exactdoubt1`, stage 3b (the price of the triangles' route's distance on the same rows): the engineer's report (Codex), 2026-12-20

Saved by the architect at the hand-back (the task ended 17:54), verbatim. Analysis only;
`exactdoubt1` stays at `e883bdb0`. Its tables of scores and size bands are beside this note.

---

# exactdoubt1 stage 3b · 2026-12-20

**No near body up to 1 m loses a digit.** The first loss with the triangle distance is at 8 m. Both distances cover all 1,231 raw and 365 written volume misses. The triangle distance coarsens 1,100 previously right readings against 649 for B (0, 2). Its worst miss uses **7.84%** of the allowance.

**Five plates would fail the engine’s precision check, one more than in stage 3.** Three also exceed the engine’s separate two-digit limit, and one of those exceeds the app test’s limit. These are predictions from the saved measurements. No build or test ran.

## Volume score

T uses 4 × 2⁻⁵² × (reach + diagonal). B uses twice the double spacing at reach. Both multiply by total area, retain integration, fit and sketch allowances, and give the kernel sum zero weight. Reach is the largest absolute coordinate of the double box. The baseline is the pre-trial reading.

Both cover the counts below with **zero left and zero newly out**, raw and written, in every group. Losses count previously right readings by one/two/three/four/five digits. Gains count readings by one/two digits. Controls and frames are subsets of December 19. The two sweeps count separately.

| Group | Rows | Raw / written covered | T lost · gained | B lost · gained |
|---|---:|---:|---|---|
| Dec 19 | 3727 | 784 / 244 | 363/382/106/11/1 · 33/0 | 369/104/10/1/0 · 978/36 |
| Controls | 54 | 0 / 0 | 0 · 0 | 0 · 18/0 |
| Frames | 18 | 18 / 12 | 0/0/6/0/0 · 0 | 3/3/0/0/0 · 0 |
| Round 3 | 421 | 226 / 63 | 58/51/7/6/0 · 0 | 49/31/6/0/0 · 28/0 |
| shell_flat | 419 | 221 / 58 | 54/49/6/6/0 · 0 | 45/28/6/0/0 · 28/0 |
| Near | 4065 | 944 / 292 | 411/382/106/11/1 · 33/0 | 369/104/10/1/0 · 1034/36 |
| All | 4567 | 1231 / 365 | 475/482/119/23/1 · 33/0 | 463/163/22/1/0 · 1034/36 |

## Who pays

Near means reach at most the diagonal. I grouped by longest box side, counting boundary noise of up to eight double spacings with the nominal size. Strict cuts change ten memberships and no loss counts. Parentheses give losses where the printed numeral itself changes.

| Longest side | Rows | Previously right | T losses | B losses |
|---|---:|---:|---:|---:|
| Up to 1 m | 1549 | 1549 | 0 | 0 |
| Over 1 through 10 m | 476 | 476 | 157 (23) | 54 (0) |
| Over 10 through 100 m | 2040 | 1748 | 754 (233) | 430 (118) |
| Over 100 m | 0 | 0 | — | — |

- In the second band T first changes `flat-L-2-0.057-100-0`, 8 m, from 6383948.016 to 6383948.02 mm³. B first coarsens `cube-10000-0-49`, 10 m, from step 0.001 to 0.01, still 14999950.
- In the third band both first coarsen `block-10000-0-49`, 12 m, still 9599970. The old step 0.001 becomes 0.1 under T and 0.01 under B. The first changed numeral for both is `cube-15000-0-49`, 15 m, from 33749925.001 to 33749925.
- Of the 427 extra near losses under T, 358 are slabs. Location matters even at a metre. Among 286 rows up to 1 m outside the near group, T costs 46 right readings a digit and B costs 38.

On `slab-99999-0-57` the miss is 0.005331249 mm³. T allows 0.0680091432, giving 7.839% used or 12.76 times the miss. B allows 0.0058209407, giving 91.587% used. Both maxima are on that row. The higher-precision hand check agrees.

## What moves

No displayed gate volume, mass, area or centre changes under T. The 39 entries comprise 36 exact, two triangle builds and one recorded missing-edge failure. No literal display pin moves in the app tests, model tests, demos or README. The scan covered 19,982 tracked paths.

The five historical numerals are the same under T and B. Steps are in mm³.

| Record | Old | New | T step | B step |
|---|---:|---:|---:|---:|
| 20 m cube, CHANGELOG.md:164 | 119999600.003 | 119999600 | 1 | 0.1 |
| 99998 mm cube | 1499939500.797 | 1499939500 | 100 | 10 |
| 30 m cube | 2699940000.005 | 2699940000 | 1 | 0.1 |
| 30 m frame | 179999699.983 | 179999700 | 1 | 0.1 |
| Translated L | 559999600.508 | 559999600 | 100 | 100 |

All affected plates are 0.3211 mm thick. The old step was 0.001 mm³.

| Plate sides in mm | Old | T | T step | B |
|---|---:|---:|---:|---:|
| 8765.4321 × 7532.1854 | 21199940.246 | 21199940.25 | 0.01 | 21199940.246 |
| 23456.7891 × 14567.8912 | 109724992.03 | 109724992 | 0.1 | 109724992.03 |
| 34567.8987 × 30432.1689, both orientations | 337789535.907 | 337789536 | 1 | 337789535.9 |
| 35000.0003 × 30000.0007 | 337155010.757 | 337155011 | 1 | 337155010.8 |

`crates/engine/tests/crossing_bores.rs:82` requires 0.001. Its line 49 and `app/src/mass_properties.rs:748` allow at most 0.1 on these cases. The engine has all three step-1 cases and the app has one 34567.8987 plate, also recorded at CHANGELOG.md:3903. The app’s 99999.999 × 8 × 12 box moves from 9599999.904 to 9599999.9, but its test pins only the sizes. The 4 m pocket readings stay 63999999990 and 63999999940.

## Centre

The stated coordinate allowance is twice the volume allowance times diagonal divided by absolute volume. T covers all 1,132 original raw centre misses and all 1,156 using the higher-precision references. The worst uses 1.31% of its allowance. No centre misses the engine step. T costs 406 centres one digit and 11 two digits, with 11 gains. B costs 29 one digit with 232 gains. Area stays within its allowance with no step change.

The app can write six decimals for tiny nonzero coordinates. The last column checks the last decimal actually printed after trailing zeros are removed.

| Reading | Nonzero coordinates below 0.0005 mm / rows | Off by over 0.000001 mm | Off at last decimal / rows |
|---|---:|---:|---:|
| Old | 164 / 144 | 100 | 97 / 90 |
| B | 358 / 286 | 256 | 248 / 207 |
| T | 22 / 21 | 1 | 1 / 1 |

Including zeros, 5,889 coordinates on 3,521 rows are below 0.0005 mm throughout. T removes the 97 previous last-decimal misses and exposes one new one. On `cube-50000-2-15`, the centre changes from (0, 0, 0) to (−0.000001, −0.000002, 0) mm for zero. Its allowance is 0.0003433734 mm. The Y reading still needs the separate formatting repair.

## Form

No row refutes T as an allowance. The evidence does show why it overprices thin stock.

- Removing just the diagonal, keeping 4ε × reach, still covers every volume here. The worst uses 30.01%. Restoring the diagonal coarsens 1,451 steps by one digit, including 1,247 previously right near readings. Of those, 45 newly lose precision relative to the original baseline. These families cannot establish a general bound.
- On the 34567.8987 plate the large faces stand at ±0.16055 mm. T charges them for the long sides and allows 0.11836 mm³. As a diagnostic I applied 4ε × (face reach + body span) along each face’s normal, weighted by face area, on 4,197 axis-aligned study rows and seven extra boxes. That gives 0.00000270 mm³ on this plate and preserves step 0.001 on all six flat-stock cases. The largest miss uses 12.46% across the diagnostic set. Simply using two spacings along the normal fails five `slab-99998-*-15` rows. The directional result warrants checking oblique and curved faces before relying on it.

## Evidence and runs

All files are beside `report3b.md` in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/exactdoubt1/`. Full comparisons are in `scores3b.tsv`, `results3b.tsv`, `distances3b.tsv`, `bands3b.tsv`, `strict3b.tsv` and `axis3b.tsv`. R is the reach-only diagnostic. Other tables are `gate3b.tsv`, `records3b.tsv`, `boxes3b.tsv`, `centres3b.tsv`, `small3b.tsv`, `queries3b.tsv`, `pins3b.tsv` and `centrePins3b.tsv`.

Starts from `date`, December 20 PST. `runs3b.tsv` has full commands.

| Run | Start | Exit | Seconds |
|---|---|---:|---:|
| python3 score3b.py | 17:49:44 | 0 | 1 |
| python3 pins3b.py | 17:49:48 | 0 | 8 |
| python3 audit3b.py | 17:50:53 | 0 | 1 |
| python3 check3b.py | 17:51:30 | 0 | 1 |

Analysis only. No builds, tests, gate script, app, demos, process listing, tree edits or commits. No sandbox refusal. `git status --short` is empty on `exactdoubt1` at `e883bdb0742da7d23ec4c70069e41938906aa27c`. All foreground runs finished. Nothing of mine remains running.
