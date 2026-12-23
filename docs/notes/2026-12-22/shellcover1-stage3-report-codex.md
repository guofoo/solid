# `shellcover1` stage 2, the go-on: the batch merged in and the far-Shell table moved by the rule. The engineer's report (a Codex engineer on `gpt-6.3-astra`, sandbox on, resumed 2026-12-22 14:10 to 15:43; head `2a7ca175`)

Saved by the architect from the engineer's report file, as written. Its tables, sources and logs of 300 KB or less are in `shellcover1-stage3-evidence/`; its probe binaries and the two largest tables (`shell_flat.tsv`, 10 MB; `shell_documents.tsv`, 3 MB) are left in its folder.

---

Merged `ready22f` at `f2009a8f` and kept one rounding formula. The planar fallback limit is now about 2.25 billion mm. All ten remaining red post rows now hold the Chamfer chain’s route and both hand figures. Stage 4 changed 31 previously recorded volume steps. The incoming exact-volume table also needed the Shell landing charge. All 555 engine tests, 51 selected model tests, the tracked-part round trip and 39 gate volumes passed. No known red remains on this branch. The separate `shellnet1` test needs its branch’s proof for one reason at Y = 4e6. None of its 22 routes needs moving for these laws.

## 1. Merge and measurements

`shell/direct/mod.rs` computes the largest absolute box coordinate R and calls `finish_spread::rounding(R, diagonal)` for d = 4ε(R + diagonal). `shell.rs:313` checks the original stock before translation through `mesh_engine.rs:1173`. A known planar wall must exceed 100d. If the direct builders cannot handle it, `shell.rs:349` refuses fallback when d > 0.000002 mm. Thus R + diagonal may reach 2,251,799,813.685 mm, formerly about 9,007,199,255 mm on the origin coordinate alone. This is a fallback limit. Direct construction can still succeed. `shell/aperture.rs:101–102` also uses the shared distance for stock and result.

Against `2135230e`, all 50 far failures stayed open, 25 recoverable refusals built and 404 clear controls stayed clear. The 620 rows gave 210 exact, 269 triangle and 141 refusals, including 126 covered and 15 unsupported curved multi-opening cases. All 220 bracket samples opened, 12 exact and 208 triangle. Both hand figures held on every build. The six Lofts, three move cases, ten other-feature readings and twelve independent posts matched stage 2.

No raw volume, area, route or refusal changed in 32,090 paired records. Of these, 21,953 shell_flat, 257 shell_walls, 2,199 chamfer_runs and 109 tracked Shells had no step change. All tracked Shells stayed exact. Eight of 7,572 shell_documents records changed volume step. No area step moved.

Stage 4 replaces the old sum-rounding term with 4εR × area, retaining integration, fitting and move charges. The step is the smallest power of ten at least twice the error, floored at 0.001. I checked the changed steps against the old bounds with the old term removed and the new term added. The 31 changes are in `s3/steps.tsv`. Full grids are `s3/gridMain.tsv` and `s3/gridEdges.tsv`. Steps below are mm³.

| Rows | Count | Before → after |
|---|---:|---|
| Large fillet, X = 1e7, all three picks × all three walls | 9 | 0.001 → 0.01 |
| Same, +X open, wall 8, X = −1e7, ±1.7e7, ±2e7, ±5e7 or Y = 1e7 | 8 | 0.001 → 0.01 |
| Same pick and wall, X = ±1e8 | 2 | 0.01 → 0.1 |
| Same pick and wall, Y = −13500000, −15906250, −15989135, −15989829 | 4 | 0.001 → 0.01 |
| 4 m Box moved 100 mm | 1 | 0.01 → 0.001 |
| 2 m Box moved 100 m and 32 Boxes 3 m apart | 2 | 0.001 → 0.01 |
| Moved L, 0.057 wall | 1 | 0.01 → 0.1 |
| Box at 1e7, scale 10, Pattern and kept Mirror respectively | 2 | 0.001 → 0.01 and 0.01 → 0.1 |
| Same, scale 1000 | 2 | 10 → 100 and 100 → 1000 |

Only the moved L changed its readable volume, 8207857.04 → 8207857.0 against 8207857.044741 by hand. Its area is twice the footprint plus 28000 × 4000 + (28000 − 8t)(4000 − t). Place and Shell each charge half ε times the far corner distance. Including the integral gives ε × (4 × 16345.678 + 17420.454814) × 287996580.025992 = 0.0052951041 mm³. The model test derives both allowance and step from the geometry.

Separately, the incoming exact-volume test omitted the Shell landing on 1,260 of 1,284 rows. I added that term to the independent calculation. All 3,852 centre coordinates passed. Against the incoming formula, 54 expected steps coarsen. `s3/landing.tsv` lists each. At walls 0.05, 0.1 and 1, masks 51, 53, 54 and 57 give 12 rows each on 15000 × 18000 × 9000 (0.01 → 0.1) and 70000 × 84000 × 42000 (1 → 10). Adding mask 60 gives 15 each on the 30000 cube (0.1 → 1) and 30000 × 30000 × 300 (0.001 → 0.01).

## 2. Far posts

All ten changes come from law 1. The local opening Boolean lets link 2 keep the cut at Size on the exact stock’s triangles. T means plain triangles, A means `AtSize`, R means `Refused(NOT_CLOSED)`. X is Chamfer2 and Y is Chamfer2V.

| Place | X before → after | Y before → after |
|---|---|---|
| 1e7 | T(UNPROVED) → A(UNPROVED) | T(TRIANGLE_CHECK) → A(TRIANGLE_CHECK) |
| 3.5e7 | T(NO_OFFSET) → A(NO_OFFSET) | T(NOT_VERIFIED) → A(NOT_VERIFIED) |
| 5e7 | R → A(UNVERIFIED_SHAPE) | R → A(NO_OFFSET) |
| 1e8 | R → A(UNVERIFIED_SHAPE) | R → A(UNVERIFIED_SHAPE) |
| −1e8 | R → A(NO_OFFSET) | R → A(UNVERIFIED_SHAPE) |

Round 11 already held X and Y at 1e6. All 54 rows remain, 35 exact, 7 plain triangles and 12 AtSize. Every triangle row checks both shown figures at zero sketch miss against their errors. The post hand figures are 3314.982918 mm³ and 3462.309258 mm². The refusal comparison keeps the full sentence.

With only the stock frame removed, these same ten rows failed. Both axes gave covered at 1e7 and ±1e8, plain triangles at 3.5e7 and closure refusal at 5e7. Law 2 stayed active. One panic line from `s3/out.log` follows.

```text
Chamfer2 at 1e7: refused, "A picked face is still covered. Try a thinner wall or choose another opening."
```

## 3. Convex reference and shellnet1

The old `allow_shut` was false for construction. If a picked plane had fewer than three face vertices, construction returned None. The true setting let V5 use a closed reference volume. Now `convex.rs:84` marks a missing picked inset face through `covered`. `direct::build` stops with the covered sentence before cells or erosion. `direct::reference` discards the flag.

No current caller needs that difference. V5 asks for the reference only on known planar, unsampled fallback. The same stock, thickness and picks have already gone through convex construction. A body bypasses V5 and covered stops the build. Only unsupported construction can reach that retry, and cancellation stops work. Making reference reject covered too failed none of the six selected flat-table tests. I restored it. The filter selected zero shell_openings tests in that experiment. The whole engine run included them.

I read and ran the uncommitted test from `02d16f37` without merging it. It stopped at (0,4000000), expecting A(UNPROVED) and getting A(TRIANGLE_CHECK). A second copy recorded every route and retained the wall and hand checks. All 22 passed those checks with and without the stock frame. Both runs gave 8 Exact, 8 A(NOT_VERIFIED), 4 A(UNPROVED), 1 A(TRIANGLE_CHECK) and 1 A(NO_OFFSET). The only mismatch is the reason that the stored-net proof changes on its own branch. Keep its 22 expectations when integrating. See `s3/net.tsv`.

## Runs

Starts from `date`, 2026-12-22 PST. Columns give start, run, exit, elapsed seconds and counts. Commands and logs are in `s3/`. Cargo ran serially in the foreground, release and offline, with both job and test caps at four. Probes used a one-hour CPU limit and requested exact builds with 120 CPU seconds. No probe reached the limit.

```text
14:11:08 red             101   55  1 failed, 10/54 rows
14:12:03 paths             0    2  1 model build
14:12:05 cNet              0    0  1 binary
14:12:05 net             101   44  1 failed at Y = 4e6
14:14:07 cAll              0    1  1 binary
14:14:08 netall            0   58  22 posts
14:15:06 green             0   46  54 rows
14:16:14 out            101  180  10/54 red, 22 posts passed, 1 duplicate ignored
14:17:31 netdiff           0    1  22 pairs
14:19:15 ref               0   11  6 passed
14:19:27 exactBase       101   26  1260/1284 allowance failures
14:19:59 exactFixed        0   23  1284 volumes, 3852 coordinates
14:20:26 engine            0 1484  555 passed
14:45:10 model           101  502  50 passed, 1 failed
14:53:32 round             0   77  every_tracked_part_round_trips passed
14:54:49 volumes           0  201  39 compared, 0 skipped
14:58:17 lFixed            0    1  1 passed
14:58:18 modelFixed        0  515  29 shell_documents, 3 shell_walls, 19 chamfer_runs
15:06:54 rlibs             0    0  1 model build
15:06:54 cfees             0    1  1 binary
15:06:55 fees              0    0  3 cases
15:06:55 cother            0    1  1 binary
15:06:56 other             0    1  10 readings
15:06:57 cloftprobe        0    0  1 binary
15:06:57 loftprobe         0    1  6 Lofts
15:06:58 cindependent      0    1  1 binary
15:06:59 independent       0   46  12 posts
15:07:45 clegacy           0    1  1 binary
15:07:46 grid              0  626  620 + 220 documents
15:18:12 hand              0    0  2 grids
15:18:12 cMeter            1    3  4/5 binaries compiled
15:18:21 auditGrid         0    0  2 grids and 4 control sets
15:18:26 cMeterFixed       0    4  5 binaries
15:18:30 scan              0   38  1348 parts, 109 Shells
15:19:08 shell_flat        0  888  15 tests
15:33:56 shell_documents   0  363  25 comparison tests
15:39:59 shell_walls       0    1  3 tests
15:40:00 chamfer_runs      0   47  19 tests
15:40:47 comparison        0    0  5 tables
15:40:47 audit             0    1  32090 pairs, 2 grids and landing table
```

The private meter copy initially lacked `tools/gate/hang-seconds`, included by chamfer_runs. Copying that input fixed compilation. The last commit changed only the model test. I reran all three selected model suites after it. I did not rerun engine, round trip or volumes after that test-only commit. No app build, app tests, window, demos, full model suite or separate kernel suites. No vendor edits, sandbox refusals or history rewrites this round.

`git log --oneline --first-parent 2135230e..HEAD`

```text
2a7ca175 Derive the moved L's step from the two landings and the final integral
8a4c115c Count the Shell landing separately from final reach in the exact-volume table
deb42252 Hold both far Shell figures and the ten recovered Chamfer chain routes
2a7eb2c3 Merge branch 'ready22f' into shellcover1
```

`git status --short` was empty. `git diff --check ready22f..HEAD` passed. Checking from `2135230e` also flags inherited blank lines in the batch’s archived notes. All my commands have returned and nothing of mine is running.
