# `exactdoubt1`, stage 4 (the build, on round 4 of `shellwalls1`; `exactdoubt1-s4` at `02adaa7d`): the engineer's report (Codex), 2026-12-22

Saved by the architect at 03:35, verbatim (the same Codex engineer by a resume, sandbox on,
02:55 to 03:33). Its tables are in the session's folder (`codex/exactdoubt1/`); the scores and
the table of what moved are beside this note.

---

# exactdoubt1 stage 4 · 2026-12-22

**All 4,567 exact volumes fit both their stated error and their written step.** Round 4 alone covered 287 raw and 73 written misses. The reach term covered the remaining 944 raw and 292 written misses. Neither change introduced a volume miss. No near-origin body up to 1 m lost a digit. The worst miss used **30.01%** of its allowance.

## Coverage and cost

Each miss column gives raw / written counts. The first column of misses uses the stage 3b references and scoring. The next two use fresh builds before and after the change. Losses count previously correct readings whose step grew, gains count readings whose step shrank, both relative to `fc361e7e`. Controls and frames are separate subsets of December 19. The sweeps count separately.

| Group | Rows | Original misses | On fc361e7e | After | Lost | Gained |
|---|---:|---:|---:|---:|---:|---:|
| December 19 | 3,727 | 784 / 244 | 784 / 244 | 0 / 0 | 818 | 795 |
| Controls | 54 | 0 / 0 | 0 / 0 | 0 / 0 | 0 | 9 |
| Frames | 18 | 18 / 12 | 18 / 12 | 0 / 0 | 6 | 0 |
| Round 3 | 421 | 226 / 63 | 80 / 24 | 0 / 0 | 87 | 4 |
| shell_flat | 419 | 221 / 58 | 80 / 24 | 0 / 0 | 87 | 4 |
| All | 4,567 | 1,231 / 365 | 944 / 292 | 0 / 0 | 992 | 803 |

Of the 992, **809 / 167 / 13 / 3** lost one / two / three / four digits. Only 253 changed numeral. Of the 803 gains, 800 gained one digit and three gained two. Against the original archive, both changes together cost 1,055 previously correct readings a digit or more and improved 803.

Near means reach at most the box diagonal. Size bands use the longest side. Counts below are losses / gains from `fc361e7e`.

| Size | Near rows | Near lost / gained | Far rows | Far lost / gained |
|---|---:|---:|---:|---:|
| ≤1 m | 1,549 | 0 / 0 | 286 | 46 / 0 |
| >1–10 m | 476 | 157 / 112 | 120 | 40 / 0 |
| >10–100 m | 2,040 | 709 / 691 | 96 | 40 / 0 |
| >100 m | 0 | 0 / 0 | 0 | 0 / 0 |

The first near loss was at 8 m, `flat-L-2-0.057-100-0`, 6383948.016 → 6383948.02 mm³. The worst raw share was `slab-99999-0-57`, 0.005331249 of 0.01776392365 mm³, a margin of 3.33×. Independent higher-precision references also give zero final misses. They count 288 written misses on the base versus 292 under the original sweep comparisons.

**Round 4 alone** covered only translated rows. At 3 km it covered 60 / 19 in round 3 and 60 / 20 in shell_flat. At ten lengths it covered 86 / 20 and 77 / 14 respectively. At 100,000 lengths it covered another 4 / 0 in shell_flat. All remaining misses were near the origin.

All evidence is beside `report4.md` in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/exactdoubt1/`. The full comparisons are `round44.tsv` (round 4 alone), `change4.tsv` (this commit) and `total4.tsv` (both). Each has corresponding `score.tsv`, `covered.tsv` and `left.tsv` suffixes, including the individual IDs in `round44covered.tsv` and `round44left.tsv`.

## Law and centre

`Mesh::volume_error` now charges `(4ε × reach + fitted.standing) × |area|` alongside the existing integration and fit allowances. Reach comes from the double box. The old `summed()` estimate and its weight are gone. The shared `finish_spread::rounding` takes zero span for exact volume and the stock diagonal for Shell refusal. Area and its allowance are unchanged. No kernel change.

All 853 remaining raw centre misses cleared. Every centre fits its engine step. **The separate tiny-coordinate display issue remains.** Replaying the app formatter at identity, 136 coordinates on 118 rows miss their last printed decimal, up from 97 on 90 rows. Of the old misses 39 cleared, 58 remain and 78 are new. On `cube-50000-2-15`, (0, 0, 0) becomes (−0.000001, −0.000002, 0) mm for zero. No test failed on this. I left it to `centretiny1`. See `tiny_before4.tsv` and `tiny_after4.tsv`.

## Tests and figures

The new `shell_flat/places/exact_volume.rs` table built **860 exact bodies in 18.75 s** on restoration. It varies cube, block and slab widths from 10 to 100,000 mm, seven opening masks and thin walls, adds triangle, hexagon and L prisms, all 18 frames, slot, pierced plate, tube and plain plate, and samples Block, six, L, T and bevelled stock at scales 1, 10, 100 and 1,000. I concentrated the cross product at the two large scales, using both sweeps’ lengths, origin, 3 km, ten and 100,000 lengths, plus sketches at −20 m and a million widths out. Shared recipes run once. `coverage4.tsv` and `coverage_bands4.log` account for all 292 base and all 365 original written misses.

References use disjoint wall slabs, offset-edge trapezoids plus remaining caps, the frame product 4t(w−t)w, stock less slot, circle and annulus areas times height, or side products. Each row checks raw error, written volume against its step and the independently calculated step. Straight faces also check the allowance at the 0.001 floor. Exact requests use `build_within` with 120 CPU seconds.

`crossing_bores.rs` changed `flat_stock_keeps_its_three_decimals` to `flat_stock_is_written_to_the_step_at_its_reach`. The fixed 0.001 assertion now uses the step from half the longest side and analytical box area. The product check and both two-digit guards stand. The app guard was inspected and compiled only.

| Plate longest side, mm | Old mm³ | New mm³ | New step |
|---|---:|---:|---:|
| 39.1234 | 1142.043 | 1142.043 | 0.001 |
| 8765.4321 | 21199940.246 | 21199940.25 | 0.01 |
| 23456.7891 | 109724992.03 | 109724992 | 0.1 |
| 34567.8987, both orientations | 337789535.907 | 337789535.9 | 0.1 |
| 35000.0003 | 337155010.757 | 337155010.8 | 0.1 |

The five records now read 119999600.003 → 119999600 (20 m cube), 1499939500.797 → 1499939500 (99998 mm cube), 2699940000.005 → 2699940000 (30 m cube), 179999699.983 → 179999700 (30 m frame) and 559999600.508 → 559999600 (translated L, already corrected by round 4).

**No raw volume, area or centre moved.** No gate reading moved. The probe checked 36 exact gate bodies, two triangle bodies and the recorded missing-edge failure. `moves4.tsv` lists readings. I also searched the old and new written figures with `git grep --threads=4 -n -F -f` over app, demos, crates, tools, README.md and CHANGELOG.md. `terms4.txt` and `queries4.tsv` list all 1,471 search strings and their sources. `hits4.txt` lists all 346 matching lines and `hits4.tsv` the 93 whole numeral matches. The relevant hits were CHANGELOG.md lines 164–165 (119999600.003 and 119999600) and 3864 (337789535.907). These are historical. No literal pin needed editing.

**Take-out.** Removing only the reach addend left the movement charge in place. The table panicked at `exact_volume.rs:215` with `858 of 860 exact volumes failed`. Of those, 584 had the wrong step and 309 missed the written reference. The plate panic at `crossing_bores.rs:87` was ``assertion `left == right` failed: [8765.4321, 0.3211, 7532.1854]``, left 0.001, right 0.01. Both passed after restoration. See `takeout4.patch`, `red4.log` and `green4.log`.

## Runs

Starts from `date`, 2026-12-22 PST. `runs4.tsv` gives exact commands and each run has a matching log. Cargo ran serially, release and offline, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Test counts are passed / failed / ignored.

| Start | Run | Exit | Seconds | Result |
|---|---|---:|---:|---|
| 02:56:12 | baseline4, probe on fc361e7e | 0 | 327 | 4,567 exact rows |
| 03:01:43 | score_before4 | 0 | 0 | base scored |
| 03:01:43 | coverage4 | 0 | 1 | initial selection 292/292 base, 301/365 archive |
| 03:02:07 | law4, repaired probe | 0 | 224 | 4,567 exact rows |
| 03:07:00 | score_after4 | 0 | 1 | all covered |
| 03:07:04 | hits4 | 0 | 18 | 346 lines |
| 03:07:22 | focus4 | 0 | 61 | 2 / 0 / 0, initial 802 rows |
| 03:08:28 | coverage_final4 | 0 | 1 | 365/365 |
| 03:09:12 | coverage_bands4 | 0 | 1 | 365/365 after expanding small scales |
| 03:09:13 | red4, reach removed | 101 | 24 | 0 / 2 / 0 |
| 03:09:41 | green4, restored | 0 | 22 | 2 / 0 / 0, 860 rows |
| 03:10:03 | engine4, whole solid-engine | 0 | 1053 | 528 / 0 / 0 |
| 03:27:41 | audit4 | 0 | 0 | raw fields, references, sizes and take-out checked |
| 03:27:41 | model4 | 0 | 97 | 19 / 0 / 0 |
| 03:29:18 | tools/gate/volumes.sh | 0 | 96 | 39 compared, 0 skipped, all as recorded |
| 03:30:54 | cargo test --release --offline -p solid --no-run | 0 | 31 | four executables compiled |
| 03:31:29 | details4 | 0 | 1 | centre formatting and records checked |

Model passes were shell_documents 11, shell_walls 3, sketch_miss 1, digits 2, bracket_digits 1 and clamp_digits 1. I did not run the app, app tests, demos, whole model, kernel or facade suites. No sandbox refusal occurred. I did not list processes, read load or set background priority. All my foreground commands exited. Nothing of mine is still running.

`git log --oneline fc361e7e..HEAD`

`02adaa7d Count rounding at the exact body's reach in volume and centre readings`

`git status --short` was empty on `exactdoubt1-s4`.
