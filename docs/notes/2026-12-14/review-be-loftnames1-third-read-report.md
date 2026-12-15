# Review BE of `loftnames1`, the third read: the reviewer's report (Codex, gpt-6.3-astra, session 01a274d3), 2026-12-14, ended 17:29, trial `2350ad46`

Saved by the architect from the reviewer's last message and the third-read part of its report file, unchanged. Its scripts, outputs and the grid part are copied to `review-be-evidence/third/`.

## Last message

Not clean — a 2×2 Linear Pattern calls its newly named Loft sides and edges “copy 201” and “copy 202”.

**Different fault class from the first two reads.** The correct face, curve and instance survive. The displayed number is wrong. Main and v0.34.4 already show 202 on the cap, but neither names the side or edge. This branch introduces the wrong number on those picks, including Chamfer Properties. Six of twelve descriptions failed my regression.

**The original repair holds.** All six hidden-window replays retained the correct finish, opened silently and resaved byte for byte. Fillet centre Y stayed 9.980 and Chamfer 9.988.

- All 315 names and 88 reference cells passed. The table independently targets the initial geometry but compares reopened geometry against the same engine’s saved result.
- Restoring `old_loft` failed all six regressions and 33/88 cells. Its 284 reported faults comprise 270 lost names, seven byte mismatches and seven warnings. Both unproved-side guesses failed their respective tests.
- Ten additional bodies preserved 480 names. Joined cutters retained the expected 11.5 mm piece or reported uncertainty. Eight distinct-boundary cases reported changed ends.
- Actual tag files reopened identically. Six constructed legacy forms matched the tag’s warnings and output bytes. The changelog omits the grid-number fault.

**Passed / seconds:** app 1355/11473, engine 463/427, loftcopies 3/85, loftsides 4/6, loftnames 4/2, refsay 1/37, refgone 32/398, finish_ties 6/7, tracked 1271 files/18, volumes 39/243, demos 34/1083.

No authentic pre-December binary found. Whole model, facade, four ignored app tests and exhaustive nesting were omitted.

All 42 directly driven windows quit and were confirmed gone. Clean tree, no commits, nothing running.

[Third read report](file:///private/tmp/claude-501/s/283008210176/scratchpad/codex/review-loftnames1/report.md)

## Third read

Not clean — a two-by-two Linear Pattern calls its newly named Loft sides and edges “copy 201” and “copy 202”. This is a wrong number under N-101.

Trial `2350ad46` joins `f2ff06f1` and `a1ba5a51`. Evidence below is in `third/`.

### Finding and attribution

Open `grid.solid`, four 10×10×20 Lofts spaced 30 in X and 24 in Y. Select the +X side at (35,24,10). The trial says “Selected the side of Loft 1, copy 202 of Linear Pattern 1 along Line 2”. At (35,24,20) the edge also says “copy 202”, including in Chamfer Properties after saving. See `gridsides.out`, `grid2.out`, `gridSidesTrial/side.png`, `grid2Trial/edge.png` and `gridReopen/reopen.png` (`recheck.out`). In `gridFailure.out` six of twelve descriptions give impossible numbers, covering a face, a cap/side edge and a side/side edge in each second-row column. The failing test is `grid_words.rs`, with helpers from loftcopies.

`crates/engine/src/lib.rs:152–156` uses a fixed stride of 200 so the slot survives a change in column count. `names.rs:55–56` adds one, and `pick_words.rs:114–124` prints that as an ordinal. Keep the saved slot. Row 2, column 2 describes its location, as in `app/src/patterns.rs:869`.

**Main separately.** v0.34.4 and retained main `97d76b93` already say 202 for the cap. Only tests differ from the trial's first parent under app/src and crates. Both controls say “The feature could not be identified” on the side and edge. The trial newly gives the wrong number on those very picks and saves it in the description. That route counts under N-322/N-343. **Different class under N-103.** The right face, line and instance survive. No name loss, substitution of another face or wrong cut found.

### The five checks

1. **Windows.** Selected the 20 mm outer edge on copy 2 and applied Fillet 2 or Chamfer 1. Moved the repeat +10 Y, saved, reopened and saved again. Separate linear, joined linear and mirror each retained the finish at Y 15. All six opened with only “Opened part.solid” and resaved identically. Body centre Y before and after reopen was 9.980 for Fillet (3982.832 mm³) and 9.988 for Chamfer (3990). See `replay.out`. My regression's assertions are unchanged. The import moved and TempPlace replaces my evidence destination (`regression.diff`).

2. **Reader both ways.** `dccba2b2^` gave a side its curve and caps their ordinary roles, without sections. `dccba2b2` introduced section parents for caps and withheld sides, then `eb8a3a15` added instances. “No old form” holds for obsolete names. Valid older caps do carry sections. The real tag wrote a point-only Fillet and two copied cap Holes (linear and mirror). The trial reopened all three unchanged. The tag itself warned and dropped both copied cap names on reread. Six constructed sectionless cases (side, instance side, top, end, cap, edge end) all gave the stored-point warning, matching geometry and identical tag/trial output bytes after removal of the old pick. See `lineage.txt`, `tag.out`, `legacy.out`.

3. **Tests and removals.** The law checks serialization of the names furnished by the mesh. It does not check whether a name is missing or points to the right place. The 88 cells use independent dimensions, transforms and normals to target the outward picks. The projected-line cases use engine names to select a projection. The expected post-move geometry is the same engine's pre-save volume and sorted face points rounded to .001 mm (`loftcopies.rs:102–110,225–228,272–282`). An error common to both builds can pass. The regression independently checks which half lost material. Neither table checks the displayed copy number.

   With only the old reader restored, all six regression cases failed. The property printed **284 faults**, comprising **270/315 names** (187 edges and 83 faces), seven byte mismatches and seven warnings. 33/88 cells failed, seven each for Fillet, Chamfer, Shell and one-face Hole plus five stored ends. loftsides and named_files stayed green. Each guess separately failed its unit test on content, curve 7 instead of none and four zeros instead of four absent entries. Clean restoration after each (`mutations.txt`, `totals.txt`).

   My ten bodies round-tripped 324 edge and 156 face names including four edges between copies. All ten selected midpoints matched after translation. Routes included the missing two-direction grid, Pattern of Pattern, Mirror of the second patterned copy, whole-body pattern of a union with a block, joined linear, mirror and circular copies, mirror alone, and patterns after a Fillet or Hole. Two inside Chamfers built approximately on exact named stock (`probes.out`).

4. **Joined cutters.** Both instances contribute the same physical Line 3 surface (`exact/names.rs:277–309`). With copy 2 fixed in X and the seed moved into the block, both the linear and mirror cuts kept the upper piece at X 15 and 19 respectively. At Z 15 the line is at Y 5.5, then 8.5 after moving +3. The piece to Y 20 measures 11.5 with midpoint 14.25. Both reopened there and removed 5.73333 mm³, agreeing with 11.5/2 − 0.1/6. Of twelve positions, seven held the intended piece, three said “could not verify”, two followed the whole 40 mm edge with a notice. Eight further moves putting the boundaries at different Y positions all said “has changed its ends” on exact cuts. No wrong landing (`probes.out`, `spread.out`).

5. **Changelog.** The copy reopening examples and body's centre correction hold. The four listed limits agree with the replays and previous reads. The grid number is missing. “Before” in the opposite-edge example describes the earlier trial. The released tag stores side finishes by point and can jump during the move itself.

### Runs, omissions and cleanup

All requested trial runs passed, release, offline, serial, four threads. Counts and wall seconds from `times.txt`, `app.out`, `suite.txt` and individual outputs.

| Run | Passed | Seconds |
|---|---:|---:|
| Whole app including source guards | 1,355 (4 ignored) | 11,473 |
| loftcopies | 3 (315 names, 88 cells, six corners) | 85 |
| loftsides | 4 | 6 |
| loftnames | 4 | 2 |
| refsay | 1 | 37 |
| refgone | 32 | 398 |
| finish_ties | 6 | 7 |
| every_tracked_part_round_trips | 1 (382 product and 889 old files) | 18 |
| Whole engine | 463 | 427 |
| Volumes | 39 | 243 |
| All demos, unchanged | 34 | 1,083 |

No pre-December binary or authentic sectionless pick found in the history sampled. Used constructed legacy forms and the actual v0.34.4 binary. No separate main build was needed for an app failure. No whole model or facade rerun, ignored timings or ignored solver demo test. Extra routes and cutter moves used model APIs. No exhaustive nesting or grid sizes. The first grid fixture had the wrong file version and was rejected. Two preliminary probes compared a local midpoint to world coordinates and a trimmed midpoint to an untrimmed one. Corrected all three setups before counting results.

All 42 directly driven windows ended by remote quit and were confirmed absent by pgrep (`quits.txt`). Demo gate finished. Empty git status, no commits and nothing of mine running.
