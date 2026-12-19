# mirrorframe1 stage 2, stopped on its tables (nothing committed): the Codex engineer's report

Handed back on 2026-12-19 at 05:55; saved here at once. Kept as it came.

---

**Stopped before merge or commit. Law F(b) moved 15 legacy results silently on open.** Ten more changed with a sentence. The 25 observations cover 10 byte-distinct saves, all on the mirrored floor of a Hole repeated by feature with Keep original off.

## The counterexample

[Legacy Cut saved by main](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/baseline/Hole-false-false-false-Cut-made.solid.unchecked) · [Probe save](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/opened/Hole-false-false-false-Cut-made.solid.unchecked) · [Verification counts](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/verified.txt)

Mirror a blind Hole by feature across X = 0, Keep original off. Sketch a 1 mm square on the copy’s floor and cut 2 mm. Save and reopen.

| Build | Removed centroid, mm | Volume, mm³ | Warning |
|---|---|---:|---|
| main | (20, −15, 11) | 199369.68146929 | None |
| F(b) on open | (−20, 15, 11) | 199369.68146929 | None |

The pick is `3:floor[4:instance 1]`. The file stores U = +X. The prescribed migration adds `fixed_to: [4]`. That reflects U and reverses V when the sketch rebuilds. The cut moves 50 mm.

**The premise that every copy-only Mirror already reflected the maker frame is false.** In `crates/engine/src/repeat.rs:325–369`, a feature Hole repeats drill entries. The reflection is applied to their points and normals. The Hole maker retains its axes. A whole-body Mirror carries the maker through a reflected recipe. The same Keep setting therefore describes two different legacy conventions. I left the rule unchanged.

## Five tables

| Table | Result | Measurement |
|---|---|---|
| [law_open.tsv](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/law_open.tsv) | Fail | 1,642 equal of 1,667 comparisons. 15 silent moves, 5 ineffective Extrudes and 5 newly failed face Holes. |
| [law_keep.tsv](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/law_keep.tsv) | Fail for legacy | 324 cases per origin, three states each. New cases had zero silent moves. Legacy had three after toggling. All 648 direct and reopened toggle checks agreed. |
| [law_travel.tsv](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/law_travel.tsv) | Fail for legacy nested Mirrors | New rows matched all 369 fresh controls. Legacy matched 552 of 558 states. |
| [law_else.tsv](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/law_else.tsv) | Pass | All 2,002 comparisons equal, including 3,528 history rows across 387 files and all 39 recorded bodies. |
| [law_file.tsv](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/law_file.tsv) | Pass in probe | 2,207 byte-identical saves, 281 explicit empty marks and 1,094 version-46 refusals by main. No generated round-trip discrepancy. |

Opening covered 1,608 generated states, all 43 copy-pick rows in 22 tracked files and 16 overlapping reader checks from the eight direct lookups found by `git grep`. All tracked comparisons agreed. One Chamfer names a Hole instance in a file without a Mirror or Pattern. [Reader rows](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/reader_rows.tsv) · [Hole fields](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/field_values.tsv)

| Keep sequence | Right | Failed with sentence | Silent wrong | Built with warning |
|---|---:|---:|---:|---:|
| Legacy made | 298 | 18 | 6 | 2 |
| Legacy toggled | 217 | 103 | 3 | 1 |
| Legacy back | 298 | 18 | 6 | 2 |
| New made | 308 | 16 | 0 | 0 |
| New toggled | 222 | 102 | 0 | 0 |
| New back | 308 | 16 | 0 | 0 |

The three silent legacy results after toggling were Cut, sketch-point Hole and Plane. They were already displaced on open. The legacy nested differences were outer Keep off for Extrude, Cut, face Hole, sketch-point Hole and Plane, and inner Keep off for face Hole. Holding the saved frame steady changes those six outcomes relative to main. All six small-shift legacy anchored Holes retained main’s coordinates.

New travel comprised 63 initial successes, 369 successful edited states and 126 failures where suppression, removal or count reduction took away the named copy. No silent displacement. The radial control held the removed centroid at (24.489620, 0, 10) in both directions. Its hand volume was 9.359099 mm³ removed.

All 162 picks made on the mirrored feature or body with Keep off carried instance 1. A pick on the untouched plate under a feature Mirror can be unmarked. Zero tracked parts contain a Keep-off Mirror. Original controls stayed unchanged. I did not merge the queued repeat branches.

Main refused every non-empty mark with “This document was saved by a newer version of Solid (file version 46; this version of Solid reads up to version 45). Update Solid to open it.”

## Scope and runs

I used private copies of starting main `61c62c8c` and an uncommitted measurement probe. No Pattern or nested cut in the measured matrix. The probe supplies the current document’s transforms to the frame readers for these axis-aligned stocks, world-axis Patterns and ordered nested case. The radial probe covers vertical cylinders. It is not a general implementation for picked axes, arbitrary placements or concurrent documents.

Release, offline, four-thread environment. Times from `date`. [Run ledger](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/elapsed) · [Volume output](/private/tmp/claude-501/s/283008210176/scratchpad/codex/mirrorframe1/gate-volumes.stdout)

| Run | Exit | Seconds | Result |
|---|---:|---:|---|
| Initial checks, archive and private main build | 0 | 202 | Built |
| Main corpus including example build | 0 | 411 | 257 distinct inputs covering 387 files |
| Main probe build / generated runs | 0 | 2 / 40 | 1,608 states |
| Law probe build | 0 | 245 | Built, one unused-variable warning |
| Open / legacy edits / new edits | 0 | 44 / 64 / 77 | 1,608 states each, discrepancies above |
| Main file checks | 0 | 4 | 3,216 reads |
| Law corpus | 0 | 347 | 257 distinct inputs |
| Volume gate | 0 | 365 | 39 passed, 0 failed, 0 skipped |
| Additional controls and extra tracked file | 0 | 38 | Fresh controls, radial moments and Chamfer compared |

Probe exits indicate completion. They have no test-harness ignored count. The failed go-on conditions stopped production work. No commits, take-outs or panic lines. I did not run the final-head engine, model or app suites, guards, demos or a window replay.

`git log --oneline 15c51c93..HEAD` and `git status --short` both printed nothing. The worktree remains at `15c51c93`.
