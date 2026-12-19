<!-- mirrorframe1 round 3: the Codex engineer's report (sandbox on), saved by the architect 2026-12-19 14:14 -->
**N-542 passed both go-on checks.** All 2,374 stored marks matched their paths. All 360 fresh captures landed at their hand figures. No body kind was cut. Final head `c585d5d5` is clean.

Started Sat Dec 19 11:37:50 PST 2026. Finished Sat Dec 19 14:12:42 PST 2026. Both times came from `date`.

## Measurements before commit

`round3_marks.tsv` has 2,374 marked names and 0 mismatches. The earlier tables supplied 781, the reviewer’s saved files 241 including 13 window saves, and the replay 1,352. Of these, 491 named two repeats and 70 retained a deleted owner. The replay included undo, redo, Duplicate, deleting a repeat alone, Suppress and Resume, moving to the original and back, and 160 insertions above or below the row. Counts include repeated saves.

`round3_kinds.tsv` covers all 31 Solid variants, with 13 leaf rows and 378 measured states for the 18 body holders and extra Hole cases. Each state compares volume and the centroid of added or removed material.

| Build | Right | Wrong place | Failed |
|---|---:|---:|---:|
| Starting main `500f7abe` | 192 | 162 | 24 |
| Merged head `17db5326` | 369 | 6 | 3 |
| Change | 369 | 6 | 3 |

All 378 results matched the merged head. The 360 fresh cases included the second drill point and offset, anchored and centred Holes. The other 18 converted unmarked Hole entries. Nine were right, three failed on untick with “The hole entry is outside its named face.” Six silently stayed at x = 20 instead of 22 after offset or pitch changed. N-510 preserves this behavior. Pick the face again to update an old row.

Before the builder resolved deferred operations, the probe found the repeat on 26 of 40 paths before the change and 38 afterward. The two remaining second-point cases get their placements when the builder places the drills. Both worked in the built part. SketchHoles becomes Holes. OnFace and OnPlane also had a route through a Boolean sibling. The initial Up to Next setup failed on solid stock with “Up to Next finds no void”. I reran all three builds with a closed shell.

## Compatibility and damage

All five N-510 tables in `r3/n510/` matched the previous tables cell for cell.

| Table | Result |
|---|---|
| Open | 1,667 equal |
| Keep | 972 legacy states matched main, including 44 silent jumps. New made and back each had 308 right and 16 failed. Toggle had 222 right, 102 failed and 0 silent. |
| Travel | 558 legacy states matched. New rows had 432 right and 126 failed, with all 369 successful edits matching fresh controls. |
| Else | 2,002 equal, including 387 parts, 3,528 history rows and 39 recorded volumes |
| File | 4,430 equal and 781 version 46 files refused by main |

The reviewer’s 672 comparisons, 40 duplicates and 1,119 extra saves were unchanged. All 240 main documents and 25 tracked parts matched main’s output byte for byte. Both builds rewrote the same two clevis inputs. The 200 legacy edits and 25 tracked edit cases agreed. Deleting the last marked row or moving it to the original restored version 16 and main’s bytes in both examples.

Of 89 damaged marks, 67 produced the unreadable-name notice and 22 Plane cases refused the file. With only `[6]` or `[7]`, the nested Extrude stayed at (25, −15, 21) with a notice. Reversing the complete mark worked without a notice. Adding the drill point produced the unreadable-name notice. Removing the entire field still selects legacy behavior.

## Changes and take-outs

- `17db5326` merged main at the start.
- `30f8ac8b` checks the whole set of positive repeat slots on the picked maker, excluding its own drill points. Order is immaterial. Duplicates fail.
- `c073444f` checks the mark before composing placements and visits every Solid kind exhaustively. Legacy lookup is unchanged.
- `d6335876` tests the notices, refusal, restored bytes and travel through later features.
- `c585d5d5` records old Hole conversions and the fused-face Mirror issue `mirrorfuse1`.

Each private take-out exited 101 with one failed test and zero passed or ignored. Line numbers refer to those copies.

| Removed | Panic | Seconds |
|---|---|---:|
| Reader equality | `copy_frames.rs:503:17` — “assertion `left == right` failed: Sketch [6]”, got no notice | 5 |
| Holes descent | `copy_frames.rs:605:9` — `SketchHoles lost the repeat path` | 6 |
| HoleToNext descent | `frames.rs:317:5` — `HoleToNext lost the stock's repeat path`, got [] instead of [2] | 18 |

## Final runs

Release, offline, four build jobs and four test threads, one run at a time. Both crates used `--no-fail-fast`. Seconds came from `date`.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| solid-engine | 0 | 481 | 0 | 0 | 495 |
| solid-model | 0 | 931 | 0 | 4 | 6,295 |
| tools/gate/volumes.sh | 0 | 39 | 0 | 0 | 109 |

No windows or demos under N-531. Zero table cells needed a window. I skipped app guards and patterns because no app file changed. I did not force the four ignored model measurements covering designer features, reversed Hole Up to Next, timing and 5,000 mapped gauges.

`git log --oneline main..HEAD`

```text
c585d5d5 Describe legacy Hole entries and fused faces across a mirror
d6335876 Check damaged copy names, version rollback and travel beneath later features
c073444f Follow every Solid input for copy frames and reject partial placements
30f8ac8b Require every repeat of the picked maker in a saved copy mark
17db5326 Merge branch 'main' into mirrorframe1
fc9d8086 Describe copy attachments and how to update an earlier pick
f8197981 Measure copy travel and keep main's legacy placements through reopen and toggle
f4de3119 Persist nonempty copy paths at version 46 and preserve unmarked files
ee11659a Carry face coordinates through resolved repeat placements for new picks
```

`git status --short` produced no output.

