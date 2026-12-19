# aboutdigits1, stage 2, round 3: the Codex engineer's second stop (2026-12-18, 16:09)

The engineer stopped at N-441's stop rule (a wrong cell at or above the floor). Its last message, kept as it came. Its tables are in `aboutdigits1-round3-evidence/` beside this note.

---

**Stopped under N-441. The three-copy pattern gives a wrong area at 50 times the ruled floor, and refuses results that `main` measures correctly at five times the floor.** Both findings reproduce on ordinary and forced-mesh evaluation.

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

## 5. Evidence and runs

The folder is `/private/tmp/claude-501/s/283008210176/scratchpad/codex/aboutdigits1/round3/`, called `$PROBE`.

| File | Contents |
|---|---|
| `expand.py`, `floor.list` | Construction of the expanded table from BU's corrected picks and the original five stocks |
| `floor/` | All 330 generated documents |
| `expanded.rs` | Release engine probe on both routes |
| `assess.py`, `floor.tsv` | Independent decimal hand sums and comparisons |
| `pairs.list` | Six pattern documents used for the `main` comparison |
| `../expanded.out` | Unrounded values, written steps and retained figures |
| `../floor-main.out` | The reviewer's `main` engine on the six pattern documents |

The two principal reproductions are `floor/Copies-3-0.01-0.0005.solid` and `floor/Copies-3-0.01-5e-05.solid`. Replacing `3` with `2` gives the corresponding two-opening cases.

The release probe used the existing offline release libraries, with both four-thread limits exported. The `main` comparison used BU's `oldscan-base` at `43b8f981`. `git diff --stat 43b8f981 main -- crates/engine crates/model` was empty.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| `"$PROBE/expanded" < "$PROBE/floor.list"` | Interrupted at stop | 225 | 8 | — | 42 to last `date` before interruption |
| `"$BU/../oldscan-base" < "$PROBE/pairs.list"` | 0 | 12 readings | 0 execution failures | 0 | 2 |
| `python3 "$PROBE/assess.py"` | 0 | 225 | 8 | — | Not timed separately |

The expanded probe began at 16:07:08 PST. The last `date` before interrupting it was 16:07:50. The comparison against `main` ran from 16:08:01 to 16:08:03. The final check was at 16:08:13.

## 6. Decision needed and end state

**The proposed 1e−5 floor leaves a wrong written area at 5e−4.** The existing closure check also refuses two numerically correct `main` results at 5e−5. Both meet the explicit stop rule.

I have made no decision to raise the floor or change the check. The remaining 427 route readings are unrun. The four small Shells, 72 opening cells, corpus replay, remaining laws, take-outs, release suites, gates and hidden-window runs have not been undertaken in this continuation.

No worktree files or expectations changed. No commit was made. No window was started. The foreground probe has ended, and nothing of mine remains running.

`git diff --check` and `git status --short` were empty. The head remains `3c953d5ba8c4808ddbe726525c39606c6bce6d4d` on `aboutdigits1`.