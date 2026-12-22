# shellnet1: the engineer's report (Codex, a fresh engineer, sandbox on; 2026-12-22 12:13 to 13:49; branch `shellnet1`, head `02d16f37` on `3f06e538`)

Saved by the architect from the engineer's folder as written. Its tables and probes are in `shellnet1-evidence/` (files over 61 KB left out: copies of a source file with edits and the long logs).

A revolution stores a rational B-spline net separately from its generator. The bounded Shell check now proves the stored net’s distance and oriented normal over every clipped patch. The parent and result share 1e−6 mm and 1e−10 rad, with one coordinate spacing divided by each net’s own meridian width added for that net alone. A hand-edited seam 2% over the remaining limit now fails at both tested places. All four of CQ’s Y posts stay exact.

## 1. What is evaluated

`construction.tsv` gives kernel files and lines. `make_nurb_with_sweep_params_using` turns the generator to the start angle, trims it and sweeps its controls about the stored axis. The circle and generator weights multiply. Offset construction can reuse a sweep circle. `Surface::evaluate` differentiates the stored base net. Ordinary construction rounds coordinates, weights and transforms. There is no general one-rounding guarantee. The kernel database reads the two representations separately, Boolean face creation can copy a revolution or recognise a spline, and a blend can replace a control row. The database case concerns kernel storage. Solid’s ordinary sketches rebuild from recipes.

`angles.tsv` covers both nets on 27 builds. I converted the stored binary64 values exactly to decimal and used 60-digit rational de Casteljau evaluation and derivative cross products at 17 × 17 stations on each of four quarter turns. I also turned the actual generator at matching rational circle parameters. These are independent measurements. The proof covers the intervals between them.

| Y mm | Chamfer mm | Max sampled gap to turned generator, mm | Max sampled sine to support | Certified angle, rad | Available after parent, rad |
|---:|---:|---:|---:|---:|---:|
| 262144 | 1.5 | 3.40e−11 | 1.4371e−10 | 1.4374e−10 | 2.7473e−10 |
| 262160 | 1.5 | 2.80e−11 | 1.4341e−10 | 1.4344e−10 | 2.7707e−10 |
| 500000 | 1.5 | 7.21e−11 | 2.0424e−10 | 2.0630e−10 | 2.7294e−10 |
| 3500000 | 1.5 | 1.96e−10 | 7.0987e−10 | 7.1570e−10 | 1.4839e−9 |

The three other posts have chamfers of 2, 2.5 and 3 mm at Y = 0, 1000 and 10000 mm. Their largest sampled inner gaps were 2.32e−15, 3.66e−14 and 5.02e−13 mm. The table compares each net to its common support. CQ compared normals at corresponding feet on the two nets.

## 2. Bound

`cone_net.rs` translates homogeneous controls with fused multiply-add before dividing by weight. Outward-rounded de Boor blossoms clip each nonempty knot span. For radial numerator R and required radius numerator L > 0, the Bernstein coefficients of |R|² − L² bound radial error. The normal numerator is W³ times the cross product of the two derivatives. I compare it to 2LR − slope·(|R|² + L²)·axis and charge the quadratic difference from the exact scaled cone normal. Positive dot coefficients prove the side. The ratios of cross norms to matching dot coefficients bound the tangent of the angle by convexity.

I used the larger axial or radial leg of the cone over the full height hull as width and the largest absolute coordinate established at clipped patch corners for spacing. The larger of generator error and net error after its spacing allowance spends the angle budget. The midpoint check remains strict. `distance.tsv` records the generator charges. With the same tilt, translated bevels at (4e7,0), (0,4e7) and (3e7,3e7) fail at 1e−6 mm and pass at 2e−6 mm.

## 3. Other supports

`supports.tsv` lists each route with lines. True planes have constant normals. The spline proofs against planes and cylinders already check both tangents and orientation. Cone primitives keep net derivatives even when correcting the point analytically, so bounded parents now take the cylinder or cone net proof too. Quick cone, sphere and torus comparisons, rolling transitions and swept rims remain carrier or topology tests outside this change. The certificate concerns mathematical nets stored in doubles. Individual derivative evaluations can be noisier.

## 4. Tests and take-out

`tilts.tsv`, `walls.tsv` and `red.tsv` give the seam measurements, 22 engine rows and failures. I moved the cubic seam handles only. Both 0.98× cases passed and both 1.02× cases failed. Removing the new checks let both over-limit tilts and the edited cylinder parent through. One panic line was

```
net tilt (Y, factor, rad, refusal): [(0.0, 1.02, 9.997919829137947e-11, None), (262160.0, 1.02, 2.7706697909250976e-10, None)]
```

The engine take-out failed at (0,4000000). There the measured sine 1.48534e−9 exceeds the remaining 1.48137e−9. The refusal moves from triangle check to unproved offset. The Chamfer chain still reports `AtSize` with identical figures.

## 5. Before and after

`tracked.tsv` and `far.tsv` compare 3f06e538 with 02d16f37. All 109 tracked documents with a Shell stayed exact. All 54 original far rows matched, including reasons and raw figures to 12 decimal places. There were 35 exact, 11 plain triangle, two `AtSize` at 1e6 mm and six refusals. All ten third-read rows and seven newly exact posts stayed exact.

`posts.tsv` adds 28 comparisons. No route or figure changed. Only the Y = 4000000 reason above changed. CQ’s four posts all give 3314.983 mm³ and 3462.309 mm², with the measured bevel wall within 1e−9 mm of 2 mm. The three plain triangle rows at 1e7 still give about 3942.54 mm³ against 3314.98. That existing covered-opening fault is outside this repair. The 2e7 diagonal failed to offset before there was a net to measure. No probe was cut for CPU. I used `MeshEngine::build_within` with 120 s of CPU.

## Verification

`runs.tsv` lists every run’s start from `date`, command, exit, seconds, counts and CPU. Runs were serial, release and offline with both thread limits set to four. The probe and development runs through the final comparison consumed about 2129 CPU seconds including builds.

| Final run on Dec 22, PST | Start | Exit | Passed / failed / ignored | Seconds |
|---|---|---:|---:|---:|
| Facade | 12:33:31 | 0 | 94 / 0 / 10 | 2272.91 |
| Model shell_documents and shell_walls | 13:11:24 | 0 | 27 / 0 / 0 | 260.71 |
| tools/gate/volumes.sh | 13:15:45 | 0 | 39 matched, none skipped | 66.12 |
| Whole engine | 13:16:51 | 0 | 551 / 0 / 0 | 1626.13 |
| Kernel in private workspace | 13:44:10 | 0 | 2590 / 0 / 0 | 281.95 |

The requested kernel manifest command exited 101 in the worktree because Cargo found the outer workspace. A separate archive of HEAD’s kernel matched by recursive diff. Its first run lacked the offline smallvec mapping and exited 101. I added the repository’s three local dependency mappings to a temporary workspace around that copy and reran the requested command successfully. Earlier development failures included two compile errors in trial code, distance controls that failed at the midpoint, and the original Y = 4000000 reason. The take-out failures were intentional.

I did not run the app, its tests, window demos or the rest of the model suite, per scope. `app.tsv` lists the source reads I found, including finish volume checks, enclosure route tests, refusal messages and downstream housing measurements. I did not run ignored tests or the kernel on main.

## Local commits

`git log --oneline 3f06e538..HEAD` in order

- Engine — `02d16f37 Hold the far bevel posts to their routes, hand figures and walls`
- Vendor only — `0d08f735 Bound the stored Shell net and its oriented normal against the common cone`

`git status --short` was empty. `git diff --check 3f06e538..HEAD` passed. All foreground commands ended. Nothing of mine is still running.
