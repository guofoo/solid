# sweepdoubt1 stage 2, first pass: stopped at the go-on rule (Codex engineer's report, sandbox on, 2026-12-19, 10:59 to 11:07)

**Stopped at the go-on rule.** Option ii changed the number of selectable faces in 48 later rows and the edge count in 35 of those. Three later volumes and two class areas went from within half a written step to outside it. All five stayed within a full step and their corrected values were inside the estimates. No repair committed.

Start Sat Dec 19 10:59:10 PST 2026. End Sat Dec 19 11:07:16 PST 2026. `git merge main` fast-forwarded `sweepdoubt1` to `0c895db7`. I applied `ii.diff` to the private copy only and restored it after measurement. Evidence is beside `report2.md` in `/private/tmp/claude-501/s/283008210176/scratchpad/codex/sweepdoubt1/`.

## Later rows

`stage2_later.tsv` has 577 paired rows. The 40 bent stocks cross R5 and R30 with quarter, half, line–quarter–line, opposite quarters and closed circle, each with square, circle, inward rectangle and tube of size R/2. There are 424 later rows, 104 straight controls and 9 body rows in the four tracked files. Closed paths have no end. Round and tube profiles have no sharp longitudinal edge.

- Both builds returned 569 successes and the same eight refusals, all Shell on a half circle. “The picked flat region cannot be opened on its own on this body.”
- Zero changes in stored picks, descriptions, resolved targets, stock counts or straight controls. All 572 saves matched byte for byte, including the four tracked files. Compare `main2/saved/` and `ii2/saved/`. Unnamed faces are identified by point and normal. Edge words come from the model.
- Changed face counts occurred in 24 Shells, 12 end Fillets, 6 end Chamfers, 4 wall Chamfers and 2 wall Fillets. The final DisplayWorker reproduced all 50 distinct count or volume regressions on both builds.

The first blocker is `90_R5_square_shell.json`. Open the start face of the 2.5 square with a 0.1125 wall. The pick still resolves to face 4, the stock still offers 6 faces and 12 edges and both results read “about 9”. The Shell changes from 188 faces to 141, including 51 planar faces down to 46, with 22 edges on both. In `90_R5_round_end_fillet.json`, edge 0 stays picked but the result goes from 4 faces and 3 edges to 5 faces and 5 edges.

| Later volume, mm³ | Hand | Main | ii | Step before → after |
|---|---:|---:|---:|---:|
| R5 square quarter, patterned Hole | 49.050570 | 49.1 | 49 | 0.1 → 0.1 |
| R5 square line–quarter–line, patterned Hole | 111.550570 | 111.6 | 111.5 | 0.1 → 0.1 |
| R30 tube, opposite quarters, Shell | 4554.099144 | 5000 | 4500 | 1000 → 100 |

Of 391 built rows with hand figures, ii held all 391 inside the estimate and a full step, 383 inside half. The patterns subtract two π × 0.125² × 0.375 bores. For Shell subtract the inset section swept along the centroid path, retaining the far wall. On an arc its retained length at radius ρ is ρ asin(wall/ρ). Section integration agreed within 1e−8 mm³ at 1024 and 2048 panels. Other checks use signed prism or cylinder volumes, Pappus on the removed triangle or square less quarter disc, twice the stock for Mirror and the stage 1 integral for the tracked Hole. Blank hand columns are unpriced.

## Class and demos

`stage1_class.tsv` now includes area and centre before and with ii. Wall area is perimeter times centroid travel plus caps for open paths. Each arc’s volume centroid uses mean radial direction times a + σ²/a from the bend centre, with a the centroid radius and σ² the radial variance of the section. Combine legs by volume.

Across 900 rows, outside-estimate counts fell from 606 to zero for volume, 243 to zero for area and 39 to zero for centre. No volume or centre went from right to off. Area crossed half a step on all three routes for the R5 quarter round profile (71.502505 mm², 72 → 71) and R30 30° square (1392.477796 mm², 1390 → 1393), both at size R/2. All 810 cap comparisons matched. `stage2_arms.tsv` holds 138 unchanged rows including four marked `draftdoubt1`.

`stage2_demos.tsv` records the engine comparisons. v0.10 reads 700 → 700 against 699.284 ± 2 and 826 → 830 against 824.788 ± 10. Sizes hold. Combined STL reads 13968.8 → 13968.5 against 13994.828 ± 1%. v0.6 still gets “about”, v0.14 gets a volume but field rectangles were not checked, and v0.18 still exports one STEP body and omits the Sweep and Loft for the expected reasons. No measured assertion failed.

## Runs and hand-back

Private release probes ran offline with four threads. Each completed with exit 0. Seconds from `date` on main / ii were 23 / 42 for class and arms, 88 / 103 for later rows, 4 / 3 for demo figures and 64 / 69 for worker confirmation. An initial later-probe compile failed on a missing helper, corrected before measurement.

Gate line 24 remains unchanged. The trial would replace “about 2867.609669 mm3 | 1970.0380 mm2” with “about 2866.257448 mm3 | 1969.3579 mm2” for `samples/handle-and-funnel.solid | Sweep 1 #3`. Hand volume is 2870.788033.

The stop rule left the source, tests, gate and changelog untouched. No take-out, engine or model suite, volume gate, demo scripts, window or process listing ran. Test pass, fail and ignored counts do not apply. Both `git log --oneline main..HEAD` and `git status --short` were empty.

