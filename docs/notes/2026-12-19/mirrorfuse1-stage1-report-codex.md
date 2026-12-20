**Silent bad results in `stage1_other.tsv` — 7,179 on main and 5,274 on the head.** Every head case started on a merged face with no copy mark. Make a six-position 30° circular pattern of the boss, add an Extrude on the last copy, then change the span to 90°. Both builds added 2 mm³ at (−9.820508, −22.990381, 21) instead of (15, −20, 21), with no model failure.

Started Sat Dec 19 14:17:42 PST 2026. Finished Sat Dec 19 15:01:33 PST 2026. Times from `date`. Main was `3248f748` at the start. Head stayed at `c585d5d5`.

## Owed runs

Release, offline, four build jobs and four test threads. No guard repair was needed.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Seven app guards | 0 | 43 | 0 | 0 | 75 |
| patterns:: | 0 | 68 | 0 | 0 | 156 |

## Silent results and replay

Of the head’s 5,274 silent results, 1,748 had an off-centre material change, 2,640 built material or a witness without a supporting face, and 886 Cuts removed nothing. Main had 3,374, 2,640 and 1,165 respectively. Counting each edit once per stock, slot and row gives 1,586 on the head and 2,221 on main. The larger counts include repeat visits through undo, redo and reopen.

Both builds gave the following results. In each failure the later Extrude added nothing.

- **Picked circular axis.** The 90° pattern with four positions puts copy 4 at (15, −20, 20). Both edits said “Sketch 4: the end of Extrude 3, copy 4 of Circular Pattern 1 is gone. Pick a flat face.” At 80° the same slot survives at (11.299153, −22.300877, 20) on a merged top. Stock volume was 104736.735431 mm³. At count two the endpoint stays put but becomes copy 2. Stock volume was 102785.398163 mm³.
- **Across the boss side.** Unticking Keep left the copy top at (−10, −15, 20) and 101000 mm³. “Sketch 3: the end of Extrude 2 is gone. Pick a flat face.” Deleting this fused Mirror instead silently left 2 mm³ at (−10, −15, 21) without support.
- **Separate Mirror deleted alone.** Same Sketch 3 sentence and 101000 mm³. The original top at (−20, −15, 20) remains. The picked copy at (20, −15, 20) really is gone.

## Class

`stage1_gone.tsv` has 34,760 states per build. Each column below gives **right / wrong / failed with face absent / failed with face present**. Each grouping counts the same states. The presence test uses the carried point, or the old point if the slot vanished. Independent footprint calculations agreed with the mesh throughout.

| Group | Main | Head |
|---|---:|---:|
| All | 15265 / 7179 / 8230 / 4086 | 17530 / 5274 / 8230 / 3726 |
| Across face | 735 / 259 / 378 / 168 | 870 / 142 / 378 / 150 |
| Mirror plane | 735 / 259 / 378 / 168 | 870 / 142 / 378 / 150 |
| Linear | 840 / 452 / 408 / 60 | 960 / 332 / 408 / 60 |
| Circular picked | 6425 / 3085 / 3498 / 1842 | 7340 / 2329 / 3498 / 1683 |
| Circular origin | 6425 / 3085 / 3498 / 1842 | 7340 / 2329 / 3498 / 1683 |
| Nested | 105 / 39 / 70 / 6 | 150 / 0 / 70 / 0 |
| Apart | 7050 / 1797 / 6155 / 1938 | 9195 / 0 / 6155 / 1590 |
| Touching | 315 / 108 / 225 / 12 | 435 / 0 / 225 / 0 |
| Fused | 630 / 248 / 202 / 240 | 630 / 248 / 202 / 240 |
| Overlap | 7270 / 5026 / 1648 / 1896 | 7270 / 5026 / 1648 / 1896 |
| Made | 1580 / 0 / 0 / 0 | 1580 / 0 / 0 / 0 |
| Keep | 0 / 56 / 0 / 94 | 70 / 0 / 0 / 80 |
| Count | 40 / 224 / 494 / 672 | 300 / 16 / 494 / 620 |
| Angle | 0 / 794 / 0 / 556 | 350 / 498 / 0 / 502 |
| Spacing | 0 / 60 / 0 / 20 | 40 / 20 / 0 / 20 |
| Offset | 75 / 55 / 0 / 20 | 110 / 20 / 0 / 20 |
| Delete | 100 / 516 / 964 / 0 | 100 / 516 / 964 / 0 |
| Suppress | 100 / 516 / 964 / 0 | 100 / 516 / 964 / 0 |
| Resume | 1580 / 0 / 0 / 0 | 1580 / 0 / 0 / 0 |
| Undo | 6420 / 516 / 964 / 0 | 6420 / 516 / 964 / 0 |
| Redo | 1895 / 2221 / 2422 / 1362 | 2650 / 1586 / 2422 / 1242 |
| Reopen | 3475 / 2221 / 2422 / 1362 | 4230 / 1586 / 2422 / 1242 |

All 316 stock and slot cases took all five rows. Both circular axes covered every nonzero slot at every requested angle and count. Sketch and Plane used separate witness extrusions. Undo, redo and reopen reproduced their corresponding states. Twelve main Hole results used triangles. All head results with geometry were exact.

## Causes and reach

Of the head’s 3,726 failures with a face present, 2,430 said “is gone” despite a surviving slot, 1,290 said it after a count change removed the slot, and six reported a Hole outside its face. The table also grades by slot identity. That moves 700 physically right states to wrong and the 1,290 to true failures.

- Circular slots count from zero. Partial sweeps include both endpoints. The numbering was correct on both axes (`engine/src/lib.rs:165`, `bindings.rs:902`, `pick_words.rs:172` under `crates/`).
- `engine/src/exact/names.rs:283–312` removes repeat parents when all copies contribute the same surface. Merging or separating changes the name. A still-merged face can accept the old grid beyond its boundary (`face_plane.rs:281–319`).
- Deletion keeps the positive slot and removed label. The description looks up only live repeats, losing the copy’s words (`model/src/document.rs:778–803`, `engine/src/pick_words.rs:134–146`). Details are in `cause_gone.txt`.

Of 1,348 tracked parts, 24 had 41 repeat-copy rows, 21 Sketch and 20 Fillet. Main alone had 21 parts and 38 rows. The earlier 25-file set also included a drill-point-only file. No demo fixture had a repeat-copy row. No merged match was found on built supports. Two copy rows in `bracket-draft80.solid` waited for Extrude 1 with “This draft closes or crosses an outline before the full height. Use a smaller angle or height.” Their supports could not be checked. `stage1_reach.tsv` records all 30 unavailable inputs, including 25 references to missing body 10.

## Private options

`stage1_options.tsv` records changes by snapshot. The prices are incremental. Changed saves count byte-different snapshots.

| Option | Present failure → right | Present failure → absent failure | Right changed | Changed saves |
|---|---:|---:|---:|---:|
| Unique contributor lookup for marked picks | 1200 | 0 | 0 | 0 |
| Explicit contributor at capture | 1236 | 0 | 700 | 16280 |
| Reassign a retained partial-sweep endpoint | 960 | 0 | 0 | 960 |
| Name the removed repeat | 0 | 0 | 0 | 0 |

**Recommend the marked lookup first.** For a new merged pick, offer an explicit contributor choice. The probe supplied the intended slot. It cleared every silent result but failed 700 previously right states after slot loss. For count reduction, offer endpoint reassignment only by explicit choice. The 960 cases cover last positions reduced to two, leaving 330 other physical coincidences. Preserve the missing-slot failure elsewhere.

For deletion, name the removed repeat and keep the failed row. Broad relabelling changed 2,520 legacy sentences. Restricting it to marked picks preserved geometry, sentences and bytes for all 34,760 main saves. The reviewer’s 240 documents and 25 tracked inputs matched baseline results.

Private name suites passed twice. Engine passed 31 in 13 and 8 seconds, model 78 in 229 and 250 seconds. All four runs exited 0 with zero failed or ignored.

## Not run and hand-back

No windows, demos, node trial, full crate suites or volume gate this round. No automatic contributor inference or UI prototype. Zero cells needed a window. The conditional guard-repair reruns were unnecessary. All option changes stayed in the private copy.

`git log --oneline c585d5d5..HEAD` and `git status --short` both produced no output.
