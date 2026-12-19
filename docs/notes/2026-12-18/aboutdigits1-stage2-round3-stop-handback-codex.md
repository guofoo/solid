# aboutdigits1, stage 2, round 3: the Codex engineer's stop (2026-12-18, 16:02)

The engineer stopped at N-440's stop rule ("if no floor separates the wrong from the right, stop and send me the measurement"). Its last message, kept as it came. Its tables are in `aboutdigits1-round3-evidence/` beside this note.

---

**Stopped under N-440. No single wall-to-size floor separates the wrong Shells from the right ones.** I found both outcomes at the same ratio, even on the same Box with only the number of openings changed.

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

## 5. Evidence and stop

The evidence is under `/private/tmp/claude-501/s/283008210176/scratchpad/codex/aboutdigits1/round3/`.

| File | Contents |
|---|---|
| `stages.rs`, `stages.out` | Swept hulls, intermediate cavity, final difference and surface planes |
| `table.rs`, `table.out` | Document construction and all 360 engine readings |
| `compare.py`, `compared.tsv` | Independent hand sums and each retained figure against its written step |
| `parts/` | Generated documents for the 180 geometries |
| `compile.py` | Private probe compiler using the local release libraries |

I exported both four-thread limits. The measurement build was `cargo build --release --offline -p solid-model --message-format=json`. The private probes were run with `python3 "$PROBE/compile.py" stages`, `"$PROBE/stages"`, `python3 "$PROBE/compile.py" table`, `"$PROBE/table"` and `python3 "$PROBE/compare.py"`, with `$PROBE` the folder above.

The first `date` was December 18 at 16:00:17 PST. The table run was 16:01:35 to 16:01:42. The final clean-tree check was at 16:01:59.

**The ruling needed is whether to accept refusing some presently correct thin walls, or to require a different verification or construction of the cavity.** A single floor with a margin above every measured wrong ratio cannot preserve every presently correct Shell.

I stopped at that decision as instructed. I made no worktree edits or commits, changed no expectations, and did not proceed to the weld, centre, dash, length or multiple-failure repairs. I did not run the final release suites, gates, take-outs or hidden windows. No window was started and nothing of mine remains running.

`git diff --check` and `git status --short` were empty. The head remains `3c953d5ba8c4808ddbe726525c39606c6bce6d4d` on `aboutdigits1`.