# mirrorframe1, stage 2b (law F with N-510's rule for unmarked rows): the Codex engineer's report

Handed back on 2026-12-19 at 09:23; saved here at once. Kept as it came (`last3.txt` in its folder; `report3.md` there is the same text).

---

**All five N-510 checks passed. New rows had zero silent moves. Legacy rows retained all 44 Keep and 62 travel misplacements seen on main.** The final head is `fc9d8086` on `mirrorframe1`. The worktree is clean.

## Measurements

| Table | Result |
|---|---|
| [law2_open.tsv](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/law2_open.tsv) | 1,667 of 1,667 equal. Includes 1,608 generated states, 43 copy-pick rows in 22 tracked parts and 16 checks covering all eight frame lookups found by Git. |
| [law2_keep.tsv](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/law2_keep.tsv) | All 972 legacy states matched main. All 648 direct and reopened toggles agreed. New rows made and back each had 308 right and 16 failed. Toggled, 222 right and 102 failed with a sentence. |
| [law2_travel.tsv](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/law2_travel.tsv) | All 558 legacy states matched, including nested toggles. New rows had 63 initial successes and 369 edited results matching fresh controls. The named copy disappeared in 126 cases, with 54 suppressed, 54 removed and 18 lost to a count reduction. |
| [law2_else.tsv](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/law2_else.tsv) | 2,002 of 2,002 equal, including 3,528 history rows across 387 tracked repeat parts, original picks, Up to Face, Fillet, Chamfer, Shell and 39 recorded volumes. |
| [law2_file.tsv](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/law2_file.tsv) | 4,430 byte-identical saves. No legacy marks or version changes. All 781 marked saves round-tripped and main refused all 781 at version 46. |

Legacy Keep toggles gave 102 right, 136 failed, 42 built with warnings and 44 silently misplaced. The earlier counterexample, `Hole-false-false-false-Cut-made`, opened at (20, −15, 11) mm and 199369.68146929 mm³ in both builds. A new radial Hole kept its removed centroid at (24.489620, 0, 10) mm through both toggles.

The [first comparison](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/f3/first/law2_else.tsv) failed on three paths containing the same knob. Main returned a preview for Circular Pattern 1 and the candidate returned an exact body. I reran both builds with the full 120-second CPU allowance for all 25 distinct inputs that gave a preview on either side. Both measured 22036.2654819 mm³ for that row. All final histories agreed. No rule or tolerance changed.

## Scope

I fast-forwarded to starting main `8dc13e17` after measurement. Its code matched the private `61c62c8c` build that saved the legacy documents. No Mirror, Pattern or nested case was cut. The engine reads placements from the resolved recipe and retains the placements of flattened drill entries. A floor pick can name both a sketch point and a Mirror. Only the Mirror is marked. Instance 0 contributes no transform. All 162 Keep-off copy picks named instance 1. Untouched stock can still have an unqualified pick. No tracked part had a Keep-off Mirror.

No app change was needed. Duplicate remaps repeat IDs on the new picks. Earlier rows retain main’s behavior until their face is picked again. Automatic repair of those rows remains for `mirrorframe2`.

## Take-outs

[Actual panic lines](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/f3/panics.txt) from `crates/model/tests/copy_frames.rs:31:5`, rounded to mm below.

| Removed or changed | Panic |
|---|---|
| New capture, untick and tick separately | Both gave `material at [-20, 15, 21], expected [20, -15, 21]` |
| New capture, travel | `material at [20, -15, 21], expected [22, -15, 21]` |
| New capture, nested travel | `material at [25, -15, 21], expected [27, -15, 21]` |
| Legacy lookup removed, or Keep-off migration restored | Both gave `material at [-20, 15, 11], expected [20, -15, 11]` |
| Legacy Keep reflection removed | `material at [20, -15, 21], expected [-20, 15, 21]` |

## Runs

Release, offline, four threads, one heavy run at a time. [Run ledger from date](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/f3/elapsed) and [table verification](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/f3/final-verify.stdout).

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Staged fixtures on starting main, every_tracked_part_round_trips | 0 | 1 | 0 | 0 | 75 |
| First focused run | 101 | 4 | 1 | 0 | 27 |
| Corrected focused run with imported STEP | 0 | 22 | 0 | 1 | 8 |
| Expanded copy tests | 0 | 9 | 0 | 0 | 5 |
| Capture out | 101 | 1 | 8 | 0 | 15 |
| Legacy lookup out | 101 | 0 | 1 | 0 | 12 |
| Keep-off guess restored | 101 | 0 | 1 | 0 | 11 |
| Legacy reflection out | 101 | 0 | 1 | 0 | 13 |
| Final engine | 0 | 477 | 0 | 0 | 484 |
| Final app guards, patterns and finish | 0 | 227 | 0 | 0 | 571 |
| Final model, --no-fail-fast | 0 | 928 | 0 | 4 | 5977 |
| Final volumes | 0 | 39 | 0 | 0 | 98 |
| Final demos | 0 | 34 | 0 | 0 | 908 |

The first focused test expected a malformed mark to prevent opening. The existing reader recovers the saved plane with a notice. I corrected the test to check that notice. The app build emitted Makepad `makepad_os` configuration warnings.

I did not run the ignored measurements, the rest of the app crate, a separate manual window replay or an exhaustive matrix of picked axes and placements. I did not merge the queued repeat branches or edit vendor code.

## Git

`git log --oneline 15c51c93..HEAD`

```text
fc9d8086 Describe copy attachments and how to update an earlier pick
f8197981 Measure copy travel and keep main's legacy placements through reopen and toggle
f4de3119 Persist nonempty copy paths at version 46 and preserve unmarked files
ee11659a Carry face coordinates through resolved repeat placements for new picks
8dc13e17 Decision N-510 (mirrorframe1 stopped on its tables: my rule for old rows on open moves 15 saved results; law F (b) replaced: an unmarked row is read by main's code, only a new row on a copy is marked; mirrorframe2 queued), the engineer's stop report with its tables, and the ruling message
187137c6 Decision N-509 (chamfersize1 round 3 whole: untargeted edges refused, continued bevels exact again; the two facade commits read by the architect; the trial with today's main; review CB's second read on the trial; the node runs), the engineer's report and tables, and the second-read message
9510e756 The timeoutmask1 round 3 message: main is merged first (it now holds shellexact1, which changes the facade file the accessor goes into)
1c38a535 Decision N-508 (copysay1 back with an older main merged; the trial with today's main made by the architect, gated; review BP's sixth read on the trial with the meeting of the two repairs as an item; the whole run to a node), the engineer's merge report with its evidence, and the sixth-read message
61c62c8c The mirrorframe1 stage 2 message: the rule on kill is for what the engineer types, the demo scripts run as they are
e0467695 Decisions N-506 (shellexact1 merged on its trial's green whole run with the kernel's tests; the merge's docs slip and its repair; trimgap1 on the changelog's still-open list) and N-507 (mirrorframe1's measurement in: 106 silent wrong placements on a copy; law F, the frame of a copy, with a mark in the file; stage 2 to the same engineer, the tables first), the stage 2 message and the stage 1 evidence
b23408e3 Restore docs/ as it stood before the merge of shellexact1: the merge commit carried the trial's older docs/ with it (the architect's slip in building its tree; no note or decision is lost, every file is as in 2fac71da)
1e6b8f4f Merge shellexact1: a tapered straight-sided Loft's flat walls are exact planes, and the digits count a flat face that is not a plane (decisions N-446, N-469, N-483, N-491)
2fac71da The node's whole run of the exact-Shell trial (c3af94ff, green with the kernel's tests), and mirrorframe1's stage 1 report from its Codex engineer (106 silent wrong placements on main)
4095ad34 Decision N-505 (review CF of timeoutmask1 not clean: a late answer can leave a dead exact worker on the engine; law T (c): what a fired stop makes is a stop, the facade says when its worker was given up on; round 3 to the same engineer, the sites table first; aboutdigits1's continuation sent) and the round 3 message
b89dedbe Review CF of timeoutmask1: the Opus reviewer's report (not clean: a late answer can leave a dead exact worker on the engine), saved from its hand-back
7e4e5c26 The review-items message: where the split-edge case is in the reviewer's probe
b2b53be4 Review CG's probe with its split-edge case, as run on the head
7653ac8c The message with review CG's two items for the toggle engineer (the ends of a pick as a permanent test; the changelog's words), to be sent when its stage 1 hands back
6d65471f csg_brep_model: exercise exact closed-circle rim in query::trim_gap test
ee8c9a8c tests: add imported flat-spline STEP body with Hole regression test (shellexact1)
4340ad10 csg_brep_model: test closed-rim query::trim_gap against dense distance
7230daf1 csg_brep_model: search both ends of closed edges in query::trim_gap
7f9ee8b8 changelog: note shellexact1 Loft plane promotion and non-plane flat face hold
d4ac7a51 tests: add shellexact1 hand-figure tables, trim-gap fallback test, and switch guard
b509c165 engine: count non-plane flat faces in integrated_area and their trim gaps in fitted_trims
923d1974 csg_brep_model: report non-plane flat faces and UV trim gaps on DisplayProperties
793bde96 csg_brep_model: promote planar Loft faces onto planes on a copy
8be67f3f csg_brep: expose put_planar_face_on_its_plane for facade callers
```

`git status --short` printed nothing.
