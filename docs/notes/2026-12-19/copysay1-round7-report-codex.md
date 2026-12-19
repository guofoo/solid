# copysay1 round 7: the Codex engineer's report

Handed back on 2026-12-19; saved here at once. Kept as it came.

---

# copysay1 round 7 · N-512 · 2026-12-19

**Ready for review at `399e1b38`.** Removal now records the missing rows and leaves the pick’s own description intact. All 259 final tests passed. The worktree is clean.

## Decision to proceed

[round7_stored.tsv](round7_stored.tsv) contains the five fields at each step before the merge, with the change uncommitted. [The repeat measurement](r7/final.tsv) used the merged production code at `54158c7a`. The last commit changed tests only.

| Field | Reference | Differences before merge | Differences after merge |
|---|---|---:|---:|
| Stored description | main `f9e13511` | 0/162 | 0/162 |
| File description | main | 0/162 | 0/162 |
| Heading | copysay1 `7f138edf` | 0/162 | 0/162 |
| Bar | copysay1 | 0/162 | 0/162 |
| Failure detail | copysay1 | 0/162 | 0/162 |

Both description comparisons passed byte for byte. The old head differed from main in 107 stored and 107 file readings. No live reading needed an exception.

The [18 inputs](r7/cases.tsv) cover the five round 6 cases, turns before and after picking, both two-turn directions at Extrude and after each turn, Linear and Circular copies, Plane, double Mirror and successive losses. Sixteen inputs had nine steps each, from opening through Save, removal, Save, Undo, Redo, Save, cold reopen and Save. The original had four steps and the two-loss case had fourteen. A model probe read memory alongside the hidden windows. Each disk reading agreed with the window’s file. Each reopened Save reproduced the previous bytes.

At Y = 50 the file keeps “the top of Box 1, the copy of Mirror 1” and at Y = −50 it keeps “the bottom of Box 1, the copy of Mirror 1”. The live heading adds “(removed)”. The opposite side in the failure detail, the heading switching on cold reopen and a pick-time side going stale after one turn remain outside this repair.

## Merge and commits

[Full output of `git log --oneline 7f138edf..HEAD`, 54 lines](r7/commits.txt). The first-parent entries are

```text
399e1b38 Check the original description in the direct removal and finish tests (N-512)
54158c7a Keep the pick's own description when recording removed rows (N-512)
7c078a05 Check the original pick sentence through turns, losses and older Saves (N-512)
3b673aef Merge main into copysay1 and keep original and removed-copy controls together (N-512)
```

- `3b673aef` merged `f9e13511`. The only conflict was `CHANGELOG.md`. I kept both entries and the earlier deletions, and removed the warning about losing an original, fixed by removealone1. I left the automatic merges in `bindings.rs`, `lib.rs`, `names.rs` and `delete_plan.rs` intact.
- In `absent_original_instance.rs` the two Repeat literals now carry Mirror 1 / Mirror and Linear Pattern 1 / LinearRow. In `removealone1.rs` I wrote the seven live sentences by hand under M (a). Each adds the following words after the named owner. The failure and recovery instructions stay unchanged.
- `7c078a05` changed the independent ledger in `copy_sequences.rs` and the model tables in `copykept.rs` and `copykept/records.rs`. It added the two-turn regression.
- `54158c7a` removed `support_face_up`, `words_from_rows` and the simulation of departing rows in `document.rs`. `remember_removed_names` only updates `removed_owners` and `removed_repeats`. I removed the unused argument in `document/finish_edges.rs`. The changelog explains the pick-time sentence, live record, loss on an older Save and mirrored-side limits.
- `399e1b38` updated five older stored expectations in the direct removal test in `document.rs` and in `tests/copysay.rs`. I found these outside the requested filters and ran them separately.

| removealone1.rs | Owner | Words inserted under M (a) |
|---|---|---|
| 1106 Chamfer 1 | Extrude 2 | , copy 2 of Linear Pattern 1 (removed) |
| 1107 Hole 1 | Extrude 2 | , the copy in row 2, column 2 of Linear Pattern 1 (removed) |
| 1108 Up to Face | Extrude 2 | , the copy of Mirror 1 (removed) |
| 1109 Fillet 1 | Extrude 2 | , copy 2 of Circular Pattern 1 (removed) |
| 1110 Sketch 2 | Hole 1 | , copy 2 of Linear Pattern 1 (removed) |
| 1111 Shell 1 | Extrude 1 | , the copy of Mirror 1 (removed) |
| 1112 Plane 1 | Extrude 1 | , copy 2 of Circular Pattern 1 (removed) |

[N-069 test names](r7/names.out) numbered 3,045 on main, 3,058 on the old head and 3,073 on the final head. None missing from either side.

## Changed expectations

Stored checks use hand-written pick phrases or the original fixture text. The app ledger builds those phrases from its own initial names. No expected sentence comes from the production maker. Live checks still use the names at removal.

| Model table | Existing stored readings changed |
|---|---:|
| All holders and removal routes | 174 |
| Grouped edits | 174 |
| Earlier reviewer sequences | 2 |
| Missing kind | 3 |
| Two losses | 3 |
| Bordering piece | 2 |
| Rename and return | 18 |
| Mirrored Plane | 4 |
| Direct removal | 1 |
| Linear and Mirror finishes | 4 |
| **Total** | **385** |

The new two-turn test checks 24 stored and file readings, including Undo and Redo. The bordering piece also gained a live check. The 261 bad-record drawings and two untouched-file fixtures now substitute stale text into the original description. Their live expectations stayed unchanged. All 261 passed.

| App table | Old code against new expectations | Final |
|---|---:|---:|
| Rename and loss walk | 242,388/2,276,928 wrong | 0/2,276,928 |
| Distinct files at Save | 20,468/174,448 | 0/140,212 |
| Older Save and return | 39,952/147,708 | 0/105,129 |
| Nested repeats, walk / Save / return | 36/260, 10/76, 20/75 | 0/260, 0/76, 0/75 |
| Older Save, rename and later loss | 162/729 | 0/729 |
| Mirrored sketch | 12/30 | 0/30 |

The old code disagreed on 303,048 app readings, affecting 64,422 of 88,002 prefixes and 19,484 of 33,378 distinct files in the main walk. The final walk passed all 88,002 prefixes. Edit orders that used to leave different removal sentences can now produce identical bytes. Of 27,771 distinct files, 13,877 went through simulated older Saves and 13,894 had no record. The walk checked 14,564 recorded picks.

## Take-out

Reversing only the production change failed 8 of 24 cells at `crates/model/tests/copykept.rs:132:9`. [Panic output](r7/takeout.out) lines 10, 12, 14 and 16 show both directions. I restored the change before running the suites.

```text
Y=50 removed, file: Some("the bottom of Box 1, the copy of Mirror 1 (removed)"), typed "the top of Box 1, the copy of Mirror 1"
Y=50 redo, file: Some("the bottom of Box 1, the copy of Mirror 1 (removed)"), typed "the top of Box 1, the copy of Mirror 1"
Y=-50 removed, file: Some("the top of Box 1, the copy of Mirror 1 (removed)"), typed "the bottom of Box 1, the copy of Mirror 1"
Y=-50 redo, file: Some("the top of Box 1, the copy of Mirror 1 (removed)"), typed "the bottom of Box 1, the copy of Mirror 1"
```

## Runs

[Commands, exits, counts and timestamps from `date`](r7/runs.jsonl). Cargo ran offline in release mode with four build jobs and four test threads, one run at a time.

| Final head `399e1b38` | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Engine · absent_original_instance, exact, copy_names | 0 | 42 | 0 | 0 | 21 |
| Model · copykept, removealone1 | 0 | 22 | 0 | 0 | 23 |
| Model · every_tracked_part_round_trips, round_trip, roundtrip, file:: | 0 | 31 | 0 | 0 | 96 |
| App · seam, clocks, temp_places, sources, new_features, window, demo_lines | 0 | 44 | 0 | 0 | 90 |
| App · patterns::, history::, combine::tests:: | 0 | 118 | 0 | 0 | 844 |
| Extra model · direct removal and copysay | 0 | 2 | 0 | 0 | 8 |

| Earlier checks | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Merge · missing Repeat names, E0063 | 101 | — | — | — | 31 |
| Merge · first stale Chamfer control | 101 | 0 | 1 | 0 | 11 |
| New app ledger against old removal | 101 | 1 | 4 | 0 | 1,174 |
| New copykept against old removal | 101 | 6 | 11 | 0 | 20 |
| Repaired copykept | 0 | 17 | 0 | 0 | 27 |
| Two-turn take-out | 101 | 0 | 1 | 0 | 7 |
| Older expectations before correction | 101 | 0 | 2 | 0 | 4 |

The five requested groups also passed on `54158c7a` in 29, 37, 136, 194 and 847 seconds respectively. Builds, model probes and window runs all exited 0. Their times in seconds were main 249/2/69, old head 1/2/67, uncommitted change 10/2/69 and merged build 1/2/66. The app build warned about `makepad_os` at `app/src/main.rs:121`.

I did not run whole crates, demos, volumes or real older builds this round. All 144 private hidden windows ended with remote `quit` and were confirmed gone by `pgrep`. Nothing of mine remains running. [`git status --short`](r7/status.txt) was empty. All commits are local.
