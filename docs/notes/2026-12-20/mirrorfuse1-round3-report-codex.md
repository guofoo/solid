**Both CS findings are repaired on `mirrorfuse1` at `6b342a9a`.** The 892-state sweep went from 126 silent misses to zero. All 553 previously right states stayed right. All 201 remaining failures say exactly what `main` says. The final model run passed 969 tests with 4 ignored.

Started Sun Dec 20 00:59:49 PST 2026. Finished Sun Dec 20 05:41:53 PST 2026. Both times from `date`. Evidence paths below are relative to `report9.md`.

## Merge and first measurement

`63cc068d` merged `fe5a3058` into `81a1dbb8`. One walk records both the original’s merged repeat and the contributing copies, following nested reductions to the common name. The batch’s engine tests are unchanged. The four conflict resolutions are below in abbreviated form against the batch. [Full combined diff](r9/merge.diff)

```diff
@@ crates/engine/src/exact.rs
- origins.record_face_origins(&faces)
+ origins.record_face_origins(&faces, |id, copy, common| {
+     joined.entry(id).or_insert_with(Vec::new).push((copy, common.clone()));
+ })
@@ crates/engine/src/exact/names.rs — common_surface
- names, merged
+ names, reduced, merged
@@ face_origins / record_face_origins
- self.collect_face_origins(entities, None)
+ self.collect_face_origins(entities, None, |_, _, _| {})
- self.collect_face_origins(entities, Some(&mut merged))
+ self.collect_face_origins(entities, Some(&mut merged), record)
@@ collect_face_origins
- self.common_surface(&mut names, merged.as_deref_mut());
+ self.common_surface(&mut names, &mut reduced, merged.as_deref_mut());
+ // Follow each copy through reduced, then record its final common name.
```

[Before repair](r9/both-head9.tsv) and [after](r9/both-after.tsv) cover Linear, Circular and Mirror, flat anchors, Centre, hand-written offsets and both cylinder ends. Counts are **at hand / failed / silently elsewhere**. Every built comparison used exact bodies.

| Pick | Batch | Merge | Repaired |
|---|---:|---:|---:|
| Explicit original, slot 0 | 5/1/7 | 5/1/7 | 13/0/0 |
| Marked copy | 0/13/0 | 5/2/6 | 13/0/0 |
| Copy slot, mark cleared | 0/13/0 | 0/13/0 | 0/13/0 |
| Extra control with slot 0 stripped | 5/1/7 | 5/1/7 | 5/1/7 |

Only the 13 marked cases changed on merging. Three anchors, Linear upper and Mirror lower became right. Linear and Mirror Centre and offset, Linear lower and Mirror upper landed elsewhere. Circular Centre and offset failed outside the face. The repair fixes all 13 and the original’s eight misses. **Seven stripped controls still miss the former original.** Without any instance identity the name can also mean the whole joined face. I preserved the batch’s interpretation. No new choice of copy was introduced.

## Readers and results

[Reader inventory](r9/readers.md) and [call sites](r9/readers) use the merged source. [Sweep](r9/sweep-after.tsv) covers edit, reopen, Undo and Redo for 23 flat configurations × 9 placements and 16 axial configurations. It includes Keep, fuse, overlap, one- and two-direction Linear, second and third copies, picked and origin circular axes and nested repeats. The probe checks exact material centroids within 0.0001 mm and [checks volume changes](r9/volcheck.py) within 0.00001 mm³.

| Reader | Merge | Repaired |
|---|---:|---:|
| Radial lower | 14/0/18 | 32/0/0 |
| Radial upper | 20/0/12 | 32/0/0 |
| Centre, offset, each | 29/15/48 | 83/9/0 |
| Anchor, Sketch, Plane, Extrude, Cut, each | 83/9/0 | 83/9/0 |
| Two edges, Up to Face, each | 23/69/0 | 23/69/0 |
| Total | 553/213/126 | 691/201/0 |

The `main` comparison at `cb91d740` was 217/669/6 against the copy-frame figures. The six were Undo of hand-written offsets. That writer uses the maker’s axes, giving 223/669/0 by its own convention. Of 213 merged failures, 141 matched the baseline wording, 60 named missing edges instead and 12 reported entry outside the face. Those 12 now build. Partial X-only joins in a two-direction grid account for the nine failures per flat placement.

CS’s seven radial cases reproduced at 1/0/6 and the four centred cases at 0/1/3. All eleven now build at hand. The model also checks 5.02 mm from the second cylinder’s end at z = 15.02, and the third boss at (0, −15, 19) instead of (−10, −15, 19).

- `bindings.rs:342–372,498–581` and `hole_placement.rs:47–206` resolve the named face, project the point and validate containment. Centre and offset used the combined rim or grid. They now use the seed midpoint in the instance frame projected to the supporting plane. The merged triangles no longer suggest automatic row spacing. Anchors use the carried point, and point-only entries retain their stored coordinates.
- `radial_hole.rs:116–170,214–320` now orients the cylinder first, then uses the individual limits for both datums, the guide and axial room. An internal end loses the joined cap’s label. The ray still checks the wall.
- `bindings.rs:1076` and `part_reference.rs:581–652` intersect the two named offset lines. A lost pair on a joined copy gives the baseline face failure. No outside edge substitutes for either line.
- `face_plane.rs:219–329` carries the saved sketch or Plane frame. The face supplies plane height, as it does for Up to Face in `extrusion_end.rs:172–195`. Sketch Extrude and Cut need no trim. Pattern direction, Across and picked axes read a direction, plane or axis line. Shell uses an interior point for the opening. Finishes use edge names. Selection in `mesh_pick.rs` and the app’s Hole points command identifies the face for a new pick.
- `names/frames/extent.rs` measures tagged or placed boxes, straight cylinders and single-outline extrusions before repetition. It supports cap bounds, rectangular sides and round axial spans. It declines unsupported geometry. A 10 mm square with a corner bore and a 10 mm tube both failed at pitch 10 in `main`’s words. A round cap at pitch 8 centred at (8, 0, 9). The chamfered cylinder stayed distinct at z = 14.

## Earlier tables and files

[Counts by state](r9/breakdown.tsv) and the [main](r9/states-main.tsv) and [branch](r9/states-head.tsv) comparisons show zero lost right states, body differences or sentence differences from round 1. In right / true failure / wrong / untrue failure order, the 34,760 historical main snapshots gave 14,565 / 9,520 / 7,879 / 2,796. The 34,760 branch snapshots gave 18,030 / 9,520 / 5,974 / 1,236. All 2,520 marked removal sentences retained the label. The old class’s unresolved states remain open.

Both sets saved back byte for byte. Fresh branch writes matched too. All 240 review documents and 25 tracked inputs matched earlier builds and main’s writer. Both writers normalize `clevis.solid` and `clevis-changed.solid`. No format change.

I searched all tracked text including app and demos for the changed raw volumes, rounded through six decimals and with digit separators. The six-decimal hit was 104736.735431 in the earlier report. The wider search including fallback bodies found an unrelated full-turn test at 1507.964 in `app/src/refresh/tests/bar_answers/support.rs:883` and no demo hit. [Search results](r9/raw-all)

## Commits and tests

- `8bf930d0` changed engine `bindings.rs`, `hole_placement.rs`, `names/frames.rs`, `names/frames/extent.rs` and `radial_hole.rs`.
- `5dbd4a86` added document, save, history, material, guide and refusal checks in model `tests/copy_frames.rs` and `tests/copy_frames/extents.rs`.
- `9adfc4dc` updated `CHANGELOG.md` with successful and unavailable measurements.
- `6b342a9a` extended model `tests/copykept.rs` after two failures in the first full run. The existing expectations omitted the retained label for newly marked Sketch and Plane picks. The tables retain all unmarked checks and independently require the label for marked picks, including grouped renames. No production change.

[`git diff --stat 81a1dbb8 HEAD`](r9/stat) includes the batch, 725 files, 111,184 insertions and 628 deletions. [After the merge](r9/repair.stat) there are 9 files, 563 insertions and 33 deletions.

## Take-outs

Each private take-out exited 101 with zero passed or ignored and one failure, except the flat take-out with two. [Script](r9/take.sh)

- Radial, 7 s, `copy_frames.rs:31:5` — `material at [9.266672100510728e-8, 8.601110168218353e-9, 5.0000000374241065], expected [0.0, 0.0, 15.0]`
- Flat, 9 s, same line — `material at [-9.999999998910896, -14.999999990452253, 18.999999996806224], expected [0.0, -15.0, 19.0]`. Line 12 also reported `row 10 failed: Some("The hole entry is outside its named face.")`
- Edge failure, 8 s, `extents.rs:239:5` before the extra 5.02 case — `left: Some("Hole 1: Extrude 2, copy 3 of Linear Pattern 1 edge (Line 2 / end) is gone. Pick two edges again.")`
- Lookup, 7 s, `joined.rs:79:9` — `Sketch at [-10.0, -15.0, 20.0]: [Some("Sketch 3: the end of Extrude 2, the copy of Mirror 1 is gone. Pick a flat face.")]`
- Removed label, 8 s, `joined.rs:306:13` — `left: Some("Sketch 3: the end of Extrude 2 is gone. Pick a flat face.")`
- SketchHoles, 27 s, `frames.rs:338:5` — `assertion left == right failed: SketchHoles lost the stock's repeat path`, got `[]`, expected `[2]`.

Restored engine and model filters exited 0 with 1 and 8 passed respectively, zero failed or ignored, in 5 and 56 s.

## Runs

Release, offline, four jobs and four test threads, one foreground run at a time. [Final logs](r9/verified/) on `6b342a9a`.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| Engine | 0 | 504 | 0 | 0 | 396 |
| copy_frames, removealone1, copykept | 0 | 38 | 0 | 0 | 61 |
| Volume gate | 0 | 39 | 0 | 0 | 192 |
| Seven guards | 0 | 49 | 0 | 0 | 71 |
| Full model, no fail fast | 0 | 969 | 0 | 4 | 6958 |

[First run](r9/final/) on `9adfc4dc`, in exit / passed / failed / ignored / seconds order, gave engine 0/504/0/0/571, first two controls 0/25/0/0/72, volumes 0/39/0/0/86, guards 0/49/0/0/101 and model 101/967/2/4/6111. The expanded copykept file alone gave 0/13/0/0/26. The resized pillow blocks passed both full runs.

No windows, demos, process listing, node trial, full app suite or separate patterns run. No separate pillow rerun was needed. I did not run the four ignored model measurements, replay all unrelated CS probes, or exercise automatic spacing in a window. The tables cover the listed recipes. They do not establish arbitrary trimmed seed geometry.

`git status --short` was empty. Nothing was pushed.
