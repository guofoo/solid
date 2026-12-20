# sweepdoubt1 stage 2, second pass: hand counts and three placings (Codex engineer's report, sandbox on, 2026-12-19, 11:11 to 11:22)

## Face and edge counts

| Placement | Changed rows | Right → wrong | Wrong → right | Wrong → wrong |
|---|---:|---:|---:|---:|
| ii | 48 | 12 | 8 | 28 |
| ii-a | 29 | 0 | 2 | 27 |
| ii-b | 60 | 22 | 8 | 30 |
| ii-c | 68 | 27 | 8 | 33 |

**Stopped without a commit.** ii-a missed one volume estimate. ii-b broke 22 correct counts and one demo comparison. ii-c broke 27 correct counts.

Start Sat Dec 19 11:11:14 PST 2026. End Sat Dec 19 11:21:56 PST 2026. `git merge main` fast-forwarded to `1e969ec2`. Only docs changed. I reused the previous main and ii tables and remeasured the finishes on both. All evidence is beside `report3.md` in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/sweepdoubt1/`.

`stage2_counts.tsv` gives the 48 hand counts, arithmetic and all 12 extra faces with points, areas and angles. `stage3_changed.tsv` covers all four comparisons. I counted distinct planar patches, connected curved walls and continuous edge chains. A finished round bar has a wall, two ends and a finish, with three circles. A tube adds one wall and two circles. A line–arc–line rectangular wall Chamfer has two horizontal faces, six side patches, two ends and three bevel patches, with 15 edge chains.

For ii, six R5 end Fillets and six R30 end Chamfers broke. Six R30 end Fillets and two wall Chamfers became right. All 24 changed Shells stayed wrong.

**The extra face is a strip where the finish meets the wall on the inside of the bend.** The first leg makes 90° with the end plane on main. On ii the R5 quarter round measures 88.75°. Face 3 at (0.033572, 1.248355, 0.043760) has area 0.001706 mm². The R30 quarter round measures 88.977273°. Face 3 at (0.608481, 7.492868, 0.383032) has area 0.011502 mm².

The circular finishing tool revolves one section around the rim (`finish.rs:361–369`, Makepad `csg_cad/src/edges.rs:367–395`). The inclined wall varies relative to that tool around the rim. Restoring the tangent crossings removed all 12 strips. A nearly square first leg alone was insufficient. At 89.95° the R5 Fillet still had a 0.003200 mm² strip. `stage3_faces.tsv` records 96 finishes per build.

## Placement checks

- **ii-a** retained both end crossings and projected the remaining stations. The 30° R30 bend with a 15 mm round profile gave 2776.358567 against 2775.826238 mm³. The miss was 0.532329 against an estimate of 0.359147. The written 2776 was within one step. This failed on all three routes.
- **ii-b** kept the station count and divided each arc into equal chords including both ends. It lost 12 end Chamfers, six end Fillets and four wall Chamfers.
- **ii-c** used on-circle stations with each end interval 2% of the original angular step and equal intervening intervals. It lost 12 end Chamfers, six end Fillets, eight wall Fillets and one wall Chamfer.

Each comparison in `stage3_later.tsv` has 577 rows, including 424 later features, 40 bent stocks, 104 straight controls and nine rows from four tracked parts. All returned 569 builds and the same eight half-circle Shell refusals. Zero changes in state, failure sentence, stored pick, description, resolved target or stock counts. All 572 saves and 810 cap comparisons matched per placement. Straight controls were unchanged. All 391 priced results in each trial were within one step and inside the estimate. Half-step losses were 2, 2 and 4 for ii-a, ii-b and ii-c.

| Outside estimate / half step / full step per 270 bent cases | Volume | Area | Centre |
|---|---:|---:|---:|
| main | 202 / 137 / 74 | 81 / 29 / 0 | 13 / 10 / 0 |
| ii | 0 / 2 / 0 | 0 / 5 / 0 | 0 / 0 / 0 |
| ii-a | 1 / 3 / 0 | 0 / 6 / 0 | 0 / 1 / 0 |
| ii-b | 0 / 4 / 0 | 0 / 3 / 0 | 0 / 0 / 0 |
| ii-c | 0 / 0 / 0 | 0 / 4 / 0 | 0 / 2 / 0 |

The three routes agreed. No written figure lost a full step. Area and centre stayed inside both limits for all trials. Absolute written misses grew in some cells even within those limits. For area / centre the counts were 1 / 31, 2 / 42 and 10 / 15 respectively. See `stage3_class.tsv`, `stage3_digits.tsv`, `stage3_ends.tsv` and `stage3_summary.tsv`. All 138 arms stayed unchanged, including the four `draftdoubt1` readings.

## Demo figures and recorded volume

| Reading in mm³ | main | ii-a | ii-b | ii-c |
|---|---:|---:|---:|---:|
| v0.10 short handle | 700 | 700 | 700 | 700 |
| v0.10 long handle | 826 | 826 | 800 | 826 |
| v0.10 combined STL | 13968.8 | 13968.5 | 13968.5 | 13968.4 |
| v0.6 and v0.14 Sweep | 2870 | 2870 | 2900 | 2870 |

ii-b rounded 825.671 to 800, outside 824.788 ± 10 at `v0.10.sh:676,693,748`. All other measured checks held, including sizes, funnel 7900, boss 5247.895, undrafted 6283.185 and v0.18’s one STEP body and two omissions. `stage3_demos.tsv` gives all 20 checks per comparison. Field rectangles were untested.

Gate line 24 for `samples/handle-and-funnel.solid | Sweep 1 #3` remains “about 2867.609669 mm3 | 1970.0380 mm2”. Hand volume is 2870.788033. Trial raw volumes were 2866.373332, 2866.313797 and 2866.113538. The tracked Hole corrected to 1538.070, 1537.667 and 1537.654 against 1537.737. See `stage3_gate.tsv`.

## Runs and branch

Private release probes ran offline with four threads, one at a time. All exited 0. Seconds for class and arms / later rows / demo figures / finishes were 45 / 97 / 3 / 5 for ii-a, 37 / 103 / 2 / 5 for ii-b and 46 / 110 / 2 / 5 for ii-c. Finish probes took 6 seconds on main and 8 on ii. See `stage3_runs.tsv`.

I restored the private source and kept `ii-a.diff`, `ii-b.diff` and `ii-c.diff`. The stop left the worktree, tests, gate and changelog untouched. No take-out, crate suites, volume gate, demo scripts, app window or process listing ran. Test pass, fail and ignored counts do not apply.

`git log --oneline main..HEAD` and `git status --short` both returned empty.

