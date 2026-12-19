# Review BU, fourth read of aboutdigits1 on the trial `18ea0829` (Codex reviewer's report, 2026-12-19, ended 10:38)

Not clean — the trial still accepts Shells with missing walls and reports wrong sizes, volumes, masses, areas and centres. The wrong material is shared with main.

# Review BU, fourth read, 19 December 2026

I reviewed `18ea0829`, parents `0e6a0769` (main) and `a217722c`. **I found no loss of saved work and no case where a correct in-range result on today’s main became wrong or was refused on the trial.** All four original reproductions are repaired. The verdict is for the trial under N-101. The new failures are in the class N-495 considered repaired by `shellmesh1`. I would return them to that repair’s owner.

The documents are in `r4/parts/` beside this report. Open a copy, select **Shell 1**, and wait for the final Properties reading. The same failures occur with ordinary evaluation and with `SOLID_ENGINE=mesh`. The ordinary warning is “approximate: a dimension is outside the exact size range”. Neither route reports a failed Shell. The readings below are from whole `ui json=1` fields.

## 1. Increasing height by 1 mm loses both Z walls

Open `height120000000_13.solid`, then `height120000001_13.solid`. Both Boxes are 100000000 mm wide and 60000000 mm deep. The wall is 0.06 mm, with +X and both Y ends open. The first height works. At 120000001 mm, the trial leaves only the −X wall.

| Figure | Hand | Trial | Main |
|---|---:|---:|---:|
| X, mm | 100000000 | 0.06 | 0 |
| Y, mm | 120000001 | 120000001 | 120000000 |
| Volume, mm³ | 1872000014735999.9928 | 430000000000000 | 430000000000000 |
| Mass, kg | 1872000014.736 | 430000000 | 430000000 |
| Area, mm² | 62400000536799999.8656 | 14400000000000000 | 14400000000000000 |
| Centre X, mm | −11538461.514 | — | −50000000 |

The trial writes “about 0.06 x 120000001 x 60000000 mm”. Its volume misses by 144.2 steps and area by 4800 steps, each at 10¹³. Main already has the wrong X. The trial gives the surviving slab’s thickness to three-decimal precision and correctly withholds its X centre.

For width W, height H, depth D and wall t, subtract the missing rectangle (W−t)(D−2t) from WD to get material section S. Volume is HS, area is 2S + H(4W + 2D − 2t), and centre X is −t(W−t)(D−2t)/(2S). The 24 display triangles have X planes only at −50000000 and −49999999.94. Neither inside Z plane remains. See `r4/faces.txt` and `r4/simple-h.out`.

The original 120000000 mm height also fails at **0.05999999 mm** in `beside4_13_0.05999999.solid`. Hand volume is 1871999687136000.288 mm³. Both builds show about 430000000000000. Save and reopen reproduced both failures on both builds with the requested walls and openings intact.

## 2. All three sizes can be right while the material is wrong

Open `height100000000_13.solid`. Same openings, 100000000 × 100000000 × 60000000 mm, wall 0.05 mm. **Both builds** show those three sizes, “about 1000000000000000 mm3”, “Mass about 1000000000 kg” and “about 40000000000000000 mm2, centre (0, 50000000, 0) (approximate)”.

The same subtraction gives 1299999999500000 mm³, 1299999999.5 kg, 52000000015999999.99 mm² and X = −11538461.518 mm. The misses are 3, 3, 120 and 1.154 steps respectively. Only the two Z plates survive. The inner −X plane is absent. Save and reopen repeated this on both builds.

Two useful controls are `height120000001_12.solid`, open only at ±Y, and `height100000000_29.solid`, open at ±Y, +X and +Z. The first leaves two X plates, 860000000000000 instead of 2304000017471999.9856 mm³. The second leaves one Z plate, 500000000000000 instead of 799999999750000 mm³. Main shares both errors. On the second, trial Z is 0.05 and main Z is 0 instead of 60000000 mm.

Across 473 new documents, 24 files failed the arithmetic on both routes. The list is reproducible with `r4/combine.py`. These include different picks on the same stock. The failures cluster around the large-block transition between a build and a refusal. A closed slab has positive material and less volume than the stock, so `shell.rs::check_volume` accepts it. An outside-bounds test alone would miss finding 2. Check the kept faces and their inner partners after the block subtraction. I did not isolate the first bad operation inside the Boolean.

## What held

- **Original sizes and material.** The three `box_2K5000000T0.057`, `box_3K5000000T0.057` and `box_3K5000000T0.05` cases now fail on both routes and show Box 1. The message ends “Try a thinner wall.” Main also refuses them.
- **Original Loft failures.** `flat_3K4000T0.49` reads about 9784300000 mm³ and 39936100000 mm² against 9784273900.8 and 39936109759.0396. `flat_3K37T0.5` reads 853812 and 3418059 exactly. The 0.51 variants and the 47, 75 and 72 scale cases pass. `flat_3K500100T0.05` builds on both routes, about 15600000000000 and 624200000000000 against 15606240563988 and 624249626360279.99. Four original Save/reopen checks preserved the Shell definitions. The original window replay checked 432 written figures without a miss over one step.
- **Selection.** On `Between` and `TwoBetween` at 483, 760 and 1320 points, click Chamfer 1, wait for the failed rows and final 100 mm Chamfer message, then select Fillet 1 and return. All 12 trial pairs matched and said “Properties measures Loft 1” with 5760 mm³. Hole 1 is 5760−96π = 5458.407 mm³. Nine first clicks caught the plain label, including all six ordinary runs. Three forced runs already had the failed label. Main omitted the measured stock in all 12 first readings.
- **Independent scans.** I checked the 376 engineer, 96 reviewer and 12 named rows of the 702-row table. All 484 build/refusal outcomes agreed with the merged column. The written-step checks used independent section, surface and moment arithmetic. For example `Copies-2-100-0.05` gives 2783860 against 2783864.002 at step 10. The earlier 1098, 264 and 1000 document scans gave 37552 retained size, volume, area and centre checks within step. Of the earlier 10, 13 and 147 suspect documents, only the three named Boxes were refused.
- **Main comparison.** Of 1000 route evaluations on 500 documents, 721 built on both, 272 failed on both and seven built only on main. Three of the seven are the bad forced `BShell` and the 0.06 mm Cone on both routes. Main shows about 98 mm³ for the Cone against 91.704 by hand. The trial says “The shell walls do not close.” The other four are the two `beside4_12_100000.01` and `beside4_13_100000.01` Boxes on both routes. Main’s volumes are within step. The trial’s upper-limit refusal is intentional under N-443. Both saved features survived. This is a real loss of build coverage above the range as well as below it.
- **Two doubts.** `digits.rs` uses the exact integral and fitted strips only when `self.exact` is true. Otherwise it uses facet and finish allowances. Sketch spread is common. An exact centre gets an infinite span. I caught the triangle preview and final exact readings of `cross1`, `cross3` and `cross10`, two equal perpendicular through-bores. For `cross3`, subtract two radius-4.5 cylinders from 60 × 72 × 36 and add back 16r³/3. Hand volume is 147608.522837, area 21297.743068 and centre (0, 36, 0). The window moved from about 150000, 21300, 150 g and (0, 40, 0) to 147608.52, 21297.743, 147.609 g and (0, 36, 0). All 54 figures across the six readings were within step. I also caught both readings of the 5 mm Block.
- **Changed test and merge.** `ordinary_shell_walls` is stricter. The forced Block must build and retain all five checked figures. Through ±Y, the void is 10 × 24 × 2, leaving 5280 mm³. Area is 24(64+24) + 2(240−20) = 2552 mm². Centre is (0, 12, 0). The test uses engine steps and would miss a size-only or mass-only error. `fields.rs` keeps `refused_hidden_row` and `stock`. `sources.rs` keeps the event, editor, tap-count and locked Loft switch guards. Shell keeps main’s construction, adds the range and checks closure after dropping coincident-corner triangles just as display does. All 32 changed files other than the changelog match the branch parent.

## Changelog

Keep **main’s concrete `shellsay1` example**, qualifying the opening as “Some Shell refusals end with ‘Try a thinner wall’.” The 0.05 refusal, 0.06 success and impossible all-open case held on the stated Box. The branch’s “nothing thinner than 0.06 mm does” is false as a claim about what builds. At 0.05999999 it builds the wrong part. Add the missing-wall limitation even where all outside sizes agree.

The two historical cone lines are rightly reworded. The 0.03 mm wall is now out of range. Of the eight deleted lines, the 5738.99 example is rightly gone. I reproduced it on forced main, saw the trial refuse it and read 5012.095 on the exact route against 5012.094692. The Chamfer discrepancy remains and is carried forward under `chamfersize1`. The coarse finish allowance, gap-check limits, unrelated failure summary, short finish and round lip remain listed. The range sentence is true. Mention formerly working walls above 100000 mm too.

## Take-outs and runs

Each removal was isolated in `r4/mut` and restored byte for byte before the next. All failed on content.

- Receipt refresh removed for non-repeaters, `app/src/refresh/tests/bar_answers.rs:451:5`, “483 2” before “Showing Hole 1” versus after “Properties measures Loft 1”, both 5760.
- Reject collapsed triangles, `crates/engine/src/shell/seams.rs:215:5`, “closed with collapsed triangles at 0.01: closed false” and “T with collapsed triangles at 0.01: closed false”.
- Restore `4ae028cd`’s `shell.rs`, `walls.rs:453:5`, “Box 2 wall 0.057 forced false: built, volume 719999998495200200000000”, Loft 368640000000000 versus 9784273900.8 and area 3516006.3 versus 3418059. At `walls.rs:304:55`, “Block 2 scale 1 wall 5 forced true: The shell must leave a cavity and some material. Reduce its thickness.”

Cargo ran release, offline, with both thread limits set to four. Seconds are from `date`. The guards were seam, clocks, temp_places, sources, new_features, window and demo_lines.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Trial build, solid + remote | 0 | — | — | — | 255 |
| solid-engine --no-fail-fast | 0 | 488 | 0 | 0 | 518 |
| solid mass_properties:: measurement:: refresh:: | 0 | 283 | 0 | 0 | 5160 |
| Seven guards | 0 | 44 | 0 | 0 | 57 |
| Main build, solid + remote | 0 | — | — | — | 305 |
| Receipt take-out | 101 | 0 | 1 | 0 | 374 |
| Kept-triangle take-out | 101 | 0 | 1 | 0 | 46 |
| Shell construction take-out | 101 | 0 | 2 | 0 | 22 |

## Limits and end state

I did not rerun the 218 tracked rows, whole app or model, standalone kernel suite, volumes or demos. I used the engineer’s before column for `568c0184`. I did not rebuild that revision, independently repeat the words-only take-out, remeasure every older finish example, test every wall or observe every intermediate frame. The large scans use engine values and independently rounded steps. Only the window probes check actual strings. Two early scanner compilation attempts preceded available libraries. The first generated single-opening files used a list and were rejected by the reader. I corrected the format and reran all 324 cases. Counts above use completed runs.

All 224 hidden private windows (144 trial, 80 main) answered remote `quit`, exited zero and were confirmed gone with `pgrep`. Nothing of mine is running. `git status --short` was empty. All changed trial files matched the archived commit. No worktree edits or commits.

