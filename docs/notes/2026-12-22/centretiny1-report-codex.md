# `centretiny1` (`881d6c4a`, on stage 4 of `exactdoubt1`): the engineer's report (Codex), 2026-12-22

Saved by the architect at 04:37, verbatim (the same Codex engineer by a resume, sandbox on,
03:58 to 04:36). Its tables are in the session's folder (`codex/exactdoubt1/`).

---

# centretiny1 · 2026-12-22

**All 136 wrong centre coordinates cleared, including the 58 carried over and the 78 new in stage 4. None newly failed.** All 13,701 coordinates on 4,567 exact rows fit one unit of their last printed decimal. The repair changed 210 coordinates on 176 rows to zero. No coordinate at or above 0.0005 mm in magnitude moved. No written volume or area moved.

**I found a discrepancy in the edge example.** On `02adaa7d`, a zero-doubt coordinate of 0.0002 with a span reads “0.0002”. An actual edge passes `None` to `measure_text` and already reads “length unavailable” below 0.0005. The app pins that behavior at 0.0004 in `app/src/measurement/tests.rs:772` and `app/src/mass_properties/about/digits.rs:345`. I preserved both behaviors and used the 50,000 mm span for both app assertions. The writer needs no change for centres.

I also found that rounding 0.00049 by multiplying 49 by the double for 0.00001 moved it one bit. The final function divides by the integer scale 100,000 and gives the original double.

## Cause and repair

The cause matches N-665. At the 0.001 floor, `rounded_within` returned the raw coordinate for the writer to round to three decimals. Below 0.0005 the writer uses six. On `cube-50000-2-15`, Y was −0.0000017436642683 mm with an allowance of 0.000076918815 mm and a reference of zero. The centre changed from (−0.000001, −0.000002, 0) to (0, 0, 0).

In `crates/engine/src/digits.rs`, `rounded_within` now rounds tiny values with positive finite doubt to the larger of `doubt_step(error)` and 0.000001. It normalizes rounded zero to positive zero. Zero doubt leaves the value intact. Coarser steps and the existing three-decimal writer still apply elsewhere. `Bounded::readable` keeps the axis-span rule and rejects nonfinite errors. For a positive measure it checks the original and rounded values so that rounding 0.00049 up to 0.0005 cannot make a previously unavailable volume or area appear.

## Evidence and tests

I replayed the saved stage 4 readings through the base and repaired engines, including the identity world transform’s error and the app’s decimal and trailing-zero rules. The replay compared volume and area on all 4,614 successful records, including the gate bodies and extra controls.

| Exact group | Coordinates | Wrong before | Wrong after | Changed |
|---|---:|---:|---:|---:|
| December 19 | 11,181 | 122 | 0 | 190 |
| Round 3 | 1,263 | 7 | 0 | 10 |
| shell_flat | 1,257 | 7 | 0 | 10 |
| All | 13,701 | 136 | 0 | 210 |

The generated test in `shell_flat/places/exact_volume.rs` built **1,284 real exact bodies and checked 3,852 coordinates** in 34.51 seconds on restoration. I kept the 860 stage 4 recipes, expanded the large thin boxes to 21 opening masks at widths from 50 m and walls through 0.1 mm, and added the four one-ended six-sided stocks at scale 1,000. The table retains all families and size and place bands, including the origin, 3 km, ten lengths, 100,000 lengths and the sketch a million widths out. Each exact build uses `build_within` with 120 CPU seconds.

For boxes I subtract the cavity’s first moment from the centred stock’s zero moment and divide by the wall volume computed as disjoint slabs. Prism references use the moments of offset-edge trapezoids and remaining caps, mapped to the sketch axes and translated. Symmetry fixes the relevant six-sided and T coordinates exactly. The frame, slot, tube and plate controls are centred. Offset sketches use their specified centres. The test replays six decimals below 0.0005, three otherwise, the modelling floor and trailing-zero removal, then compares each coordinate with its reference at the last printed place.

**On the base, 129 distinct coordinates failed.** Seven occur in both sweeps. `coverage5.tsv` maps every one of the 136 archive failures to a failing test label, including all 58 retained failures. My first test draft had ten extra failures from reversing the XZ sketch’s Z sign and using floating moment residuals on symmetry planes. I corrected those references before scoring the base.

The unit tests check both signs of 0.00049 with doubts 1e−9, 3e−6 and 2e−4. The first two retain the value and the third gives positive zero. They also cover ±0.0005, intermediate decimal rounding, zero doubt, NaN, both infinities, the span boundary and the positive-measure cutoff.

**App test written, compiled and not run.** `app/src/fields/tests.rs` checks `measure_text` with a 50,000 span. −0.000002 ± 0.00009 gives “0” and 0.0002 with zero doubt gives “0.0002”.

**Take-out.** Restoring only the base production code in `digits.rs` reproduced both unit failures and the table panic at `exact_volume.rs:257`, `129 of 3852 written centre coordinates failed`. The first row was a 50 m cube, wall 0.05, mask 7, X written −0.000002 for zero. The units failed on −0.00049 ± 0.0002 and on 0.00049 remaining unrounded instead of 0.0005. All three passed after restoration. See `takeout5.patch`, `takeout5.log` and `restored5.log`.

## Figures and hits

Every numeral below became “0”. Hits are literal matching lines and can overlap.

| Old mm | Changes | Hits | Old mm | Changes | Hits |
|---|---:|---:|---|---:|---:|
| −0.000001 | 54 | 6 | 0.000001 | 19 | 60 |
| −0.000002 | 44 | 2 | 0.000002 | 18 | 6 |
| −0.000003 | 21 | 1 | 0.000003 | 3 | 5 |
| −0.000004 | 14 | 0 | 0.000004 | 6 | 2 |
| −0.000005 | 16 | 3 | 0.000005 | 3 | 8 |
| −0.000006 | 6 | 2 | | | |
| −0.000007 | 3 | 0 | | | |
| −0.000008 | 1 | 1 | | | |
| −0.00001 | 1 | 9 | | | |
| −0.000011 | 1 | 1 | | | |

All files are beside `report5.md` in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/exactdoubt1/`. `centres5.tsv` lists every coordinate, `moves5.tsv` every change with both centre triples. I searched app, demos, crates, tools, README.md and CHANGELOG.md with `git grep --threads=4 -n -F -f`. `terms5.txt` and `hit_counts5.tsv` list all 260 queries and counts. `all_hits5.txt.gz` contains every matching line including the 69,641 hits for “0”. `hits5.txt` gives all 93 lines for nonzero numerals or complete triples, including the app hits. `matches5.tsv` indexes them by term, file and line. No complete centre triple matched. No existing pin was edited.

## Runs

Starts from `date` on 2026-12-22 PST. `runs5.tsv` records exact commands. Logs use the run names below. Cargo ran one command at a time, release and offline, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Test counts are passed / failed / ignored.

| Start | Run | Exit | Seconds | Result |
|---|---|---:|---:|---|
| 04:00:13 | before5 | 0 | 3 | base replay, 4,614 readings |
| 04:01:14 | red5 | 101 | 45 | 0 / 3 / 0, 139 coordinates including ten reference errors |
| 04:02:38 | base_red5 | 101 | 42 | 0 / 3 / 0, 129 coordinates |
| 04:03:37 | unit5 | 101 | 15 | 1 / 1 / 0, one-bit difference |
| 04:03:52 | after5 | 0 | 5 | first repair replay, 4,614 readings |
| 04:04:08 | fixed5 | 0 | 48 | 3 / 0 / 0 |
| 04:04:56 | final5 | 0 | 3 | final replay, 4,614 readings |
| 04:05:02 | score5 | 0 | 1 | 13,701 coordinates, zero misses |
| 04:05:21 | takeout5 | 101 | 38 | 0 / 3 / 0 |
| 04:05:59 | restored5 | 0 | 39 | 3 / 0 / 0 |
| 04:06:38 | engine5, whole solid-engine | 0 | 1265 | 530 / 0 / 0 |
| 04:27:49 | search5 | 0 | 160 | both searches exited 0 |
| 04:30:29 | model5 | 0 | 161 | 20 / 0 / 0 |
| 04:33:10 | tools/gate/volumes.sh | 0 | 72 | 39 compared, 0 skipped, all as recorded |
| 04:34:22 | cargo test --release --offline -p solid --no-run | 0 | 10 | four executables compiled |

Model passes were shell_documents 11, sketch_miss 1 and sweep_measures 8. I did not run the app, app tests, demos, whole model or vendor suites. No sandbox refusal occurred. I did not list processes, inspect load or change priority. All foreground commands exited and nothing of mine is still running.

`git log --oneline 02adaa7d..HEAD`

`881d6c4a Round tiny centre coordinates to the precision their error permits`

`git status --short` was empty on `centretiny1`. `exactdoubt1-s4` remains at `02adaa7d`.
