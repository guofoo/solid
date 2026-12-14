# port2: hand-back of the engineer (Codex, gpt-6.3-astra, session 01a2748c), 2026-12-14, second run ended 08:28, head `a8ed0fd7`

Saved by the architect from the engineer's last message and its report file, unchanged.

## Last message

**Both stages passed under N-327.** `port2` is ready for review at `a8ed0fd7d4c8e78db8ddb2f47b8a69c4b872381e`.

[Full report and architecture paragraph](</private/tmp/claude-501/s/283008210176/scratchpad/codex/port2/report.md>)

### Final verification

All runs were serial, release, offline, with four threads.

| Check | Passed | Ignored | Seconds |
|---|---:|---:|---:|
| Engine | 460 | 0 | 366 |
| Model | 880 | 4 | 4,091 |
| Model with solver comparison | 880 | 4 | 4,527 |
| Facade | 44 | 10 | 1,269 |
| Copied solver | 35 | 0 | 6 |
| Volumes | 39 | 0 | 188 |
| Demos | 34 | 0 | 928 |

**Zero failures and zero mismatches across 106,114 solver comparisons.** No records changed.

### Stage 1

- Both solver files copied verbatim, 4,247 lines unchanged. The wrapper imports the platform’s unchanged `region::P2`.
- All 20 coordinate checks passed. Switching back to the updated solver failed four typed-angle coordinates.
- Both AQ parts matched the tag’s rows, volumes and released files byte for byte.
- Both `link.solid` cells matched. Refusal wording, settle counts, Trim refusal and first saves remained unchanged.
- Took the complete facade adaptation and lockfile, and only the exact geometry adaptation from `2528fb2a`. The two cone exceptions are the only changes taken from `5282a742`.

### Stage 2

All eight build rows, nine follow rows and five read rows passed. All seven releases matched exactly. The word table retains 61 of 62 rows. `gap.solid` was omitted because `smalls2` changed its status presentation.

The facade’s direct Cargo invocation encountered the outer workspace. Its suite passed from byte-verified final-head sources in the report folder with the repository’s offline dependency paths and timeout file.

The changelog is committed. The full app and kernel suites were skipped as directed, along with already-ignored tests. All 73 directly launched windows quit remotely. The demo gate finished cleanly, and no windows remain.

Both worktrees are clean. Nothing merged or pushed.

## Report

# port2 · Stage 1

**Stage 1 failed in facet_table.** Head `1d5f100ef215d6fad3f25df2c1944515ba6bc816` contains the non-vendor adaptation and bit test. N-325 and the brief require two changes under `vendor/` that the final rules prohibit. I requested clarification. I left that directory untouched and tested with private dependencies in this folder. I restored the test paths. Both worktrees are clean. The branch alone lacks the facade and solver changes.

## Probe

- Makepad `57c69fb07`, Relax `044548143`. No change to csg_math or region. All 49 additions to sketch.rs implement Cubic, including scaling and sampling. The platform diff otherwise touches only constrain.rs (+1122/−51), drag.rs (+47), profile.rs (+325) and sparse.rs (+403).
- `5b024229` takes `3b678ffe` whole and only exact/names and exact/recipe from `2528fb2a`. No conflicts. The private facade is `9e9883ea` whole, with local dependency paths. Only the deliberate reversal used the new Report adaptation. No sketch criteria changed.
- Zero changed lines in both files (2,565 + 1,682). A new lib.rs names the source and imports Makepad's region, preserving both crate::region::P2 paths. Both sketch/solver.rs and solver_work.rs import the copy. System calls including cartesian tests, offset, round_sizes and settle use it. The app's trade_tests helper calls Document::sketch_constrain. refgone contains a source-check string.
- Release offline app and remote built in 16 s with three cfg warnings. Old bits captured in 14 s and verified in 1 s in v015. Pinned 20/20 in 15 s. First reversal setup hit duplicate Cargo paths. Reusing the checkout paths fixed that. Reversal failed in 18 s on four typed-angle coordinates, largest change 2.931e−11 mm. Follow and drag matched.
- AQ Box and arc matched v0.34.4 before and after release, 5 and 6 rows, about 18,500 and 9,824 mm³. Saves matched all 2,626 and 5,333 bytes. Tag 4 s, probe 3 s. Initial 2 s probe stopped on changed pick text (915c19c4). Reran checking the selected geometry. Remote quit and pgrep confirmed all five exits.
- **Engine failed** after 239 s, 248 passed, 1 failed, none ignored. In pinned-engine.out, facet_table.rs:55 rejected 2/66 hollow bodies. Both mesh-only volumes meet their bounds but display three places coarser where two are allowed. At 1× the 1 mm cone gives 860.9722 ± 33.0214 against 861.0168, shown about 900 (step 100, miss 0.0446). The 2 mm cone gives 1445.9808 ± 159.8869 against 1446.2738, shown about 1000 (step 1000, miss 0.2929). Same figures as port1 on December 11.
- No records changed. Skipped remaining engine binaries, sketch_file_roundtrip including every_tracked_part_round_trips, opens_as_main, refgone (both link cells unverified), refsay, Stage 2 tables, changelog, full runs, gates and app suite.

facade.diff, copy.diff and engine.diff jointly pass git apply --check.

## Continuation under N-327

Head `a8ed0fd7d4c8e78db8ddb2f47b8a69c4b872381e` supersedes the temporary probe above. The branch contains the verbatim solver (`09eb1bc9`), the whole facade adaptation (`12f85e02`), both engine imports and dependency (`a902bbab`), and the two cone cells (`72ef873d`). From 5282a742 only facet_cases.rs 17–27, facet_table.rs 52–56 and app/src/mass_properties.rs 732–733 and 751–755. Both tests require the named steps and continued breach of the precision rule. No record was regenerated.

**Amended probe passed.** Engine 460/356 s. Model 43/424 s (opens_as_main 3, refgone 32 including both link cells, refsay 1, sketch_file_roundtrip 7 including 382 product and 889 older files). Focused model 6/112 s, compare 15/262 s (35,851 solved, 2,341 refused, zero mismatches), app 2/149 s. No changed relations named, pose counts, first saves or settle counts. Channel close remains 3 versus 2 settles and Trim line 1 remains refused. App and remote 9 s. Both AQ replays passed again in 3 s.

**Tables** (`0f680589`). Builds 8 (both tabs, notch, three flats, lobes, f1c). Reads 5 (three flats, lobes, ends). Follows 9 (ref, refmove, ref2, tied, right-edge distance, ledge, plane, Box, arc). All adapted. All seven releases byte-exact. Omitted port1-only zero refusals and sketch_door. Kept read fixtures outside the frozen fixtures corpus. A draft assertion compared 18500.0000006125 directly to formatted 18500. The model checks the tag's mesh, the app checks Properties. Final staged 13/17 s (449 product, 889 older), app 3/8 s.

Words 61/62 retained. Window checks 31+1+1 s. pr615_395 matched after updating. Omitted gap, whose long failure is shortened with “There is more” and a note (smalls2, 37b2bb4b). Changelog `a8ed0fd7`.

**Architecture paragraph**

Solid builds against Makepad `57c69fb07` and Relax `044548143` from the December 10 update. The engine uses `solid-sketch-solver` in `vendor/csg_constrain`, a verbatim copy of Makepad `15cf31c3a`’s `libs/csg/csg_cad/src/constrain.rs` and `constrain/drag.rs`. The wrapper imports the current platform’s unchanged `region::P2`. This preserves the coordinates earlier versions used when resolving part references and saving sketches (N-325, N-327).

**Final head, serial release offline, four threads.** Engine 460/366 s. Model 880/4,091 s and compare 880/4,527 s, four ignored each. 106,114 comparisons, zero mismatches. Facade 44/1,269 s, ten ignored. Direct Cargo invocation found the outer workspace. Archive retries lacked the offline paths, then hang-seconds. Passed on byte-verified HEAD sources with both supplied. Solver 35/6 s. Volumes 39/188 s, all recorded. App and remote built in 3 s. Demos 34/928 s. No final failures or record changes. Skipped ignored tests, full app and kernel suites. All 73 direct windows quit remotely and were confirmed gone. The gate also exercises Close. No remaining processes. Both worktrees clean.
