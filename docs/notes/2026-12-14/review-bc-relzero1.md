# Review BC of `relzero1` (Opus 5.5), 2026-12-14 05:11 to 05:47, on the trial merge `248e122f`

Saved by the architect from the reviewer's hand-back message, unchanged. The reviewer could
not write a report file (the harness refused), so the message is the report. Its evidence
is in the session folder `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBC/`.

---

Clean by N-101

Review BC of `relzero1`, on the trial merge `248e122f` in `.worktrees/audit`. I found no loss of work and no wrong part or number in anything the branch changes. Nothing was committed, `git status` is empty, and no `solid` process is left running (pgrep exit 1). Evidence, scripts and every window's UI trees and frames are in `/private/tmp/claude-501/s/283008210176/scratchpad/reviewBC/` (`runs/`, `windows/`).

**One thing the brief did not list.** On the v0.34.4 binary, Replace Reference on `marked.solid` after the check also gives the zero: the row stays "Length 2 = 45 mm (reference)" and Extrude 3 reads "100 x 12 x 3 mm, volume 0 mm3, area 0 mm2". The branch gives 100 mm (reference) and 3600 mm3 / 3072 mm2. So the branch also repairs a second route to the zero, and the changelog piece does not mention it.

## 1. Replay (hidden windows, release build of the trial merge)
- **`marked.solid`, three starts** (replay2, 3, 4): after the line is picked, the rows read Line 5 100 mm and "Length 2 = 100 mm (reference)". After Release they read "Length 2 = 100 mm", 2 to 5 degrees of freedom, line still 100. Extrude 3 reads 100 x 12 x 3 mm, 3600 mm3, Mass 3.6 g, 3072 mm2. Undo, Redo, Save and reopen all read the same, and the reopened sketch is 1200 mm2.
  - The front line sits at y=590 if Extrude 3 is selected first and at y=615 otherwise. My first start clicked empty space.
- **From a new part by commands alone** (cmd1, the engineer's sequence): "Dimension added (reference)", 1620 mm3 at 45, then 3600 mm3 after Box 1 goes to 100. After Release it reads "Length 1 = 100 mm" and 100 x 12 x 3, 3600, 3072. Saved and reopened, it gives the same.
- **The tag on `marked.solid`** still shows the fault: Length 2 = 45, "45 x 12 x 3 mm, volume 0 mm3, area 1000 mm2", sketch 540.

## 2. Put-backs (each alone, with nothing else running; put back and `git status` empty before the next)
- **Release** (my own cut: only the copy of the pose's relation rows): 21/128 cells and the lost-rim test fail, for example "got 45, expected 100", "got 10, expected 18", "got 90, expected 200".
- **Arc diameter** (my own cut: arc returns None): 4/128 cells fail with "got 10, expected 16". The lost-rim test still passes, because that rim is a circle.
- **The bound, split in two:**
  - (a) `sketch_miss` counting part sketches again: the table passes 128/128. Only `the_released_45_by_12_by_3_body_reads_1620_not_zero` fails, with "volume 0 mm3, expected 1620". That one test holds this half.
  - (b) `projected_miss` not used: 64/128 cells fail, but only on the internal assertion "spread 0, solved miss 1.8e-15". The real solve misses are at most 7.1e-15 mm, so this half changes no digit shown in any cell.
- **Delete** (`drop-delete.diff` reversed with `git apply -R`): fails with `Distance(1, 2, 45.0)` against `100.0`.
- **Guard** (`drop-guard.diff` reversed): fails with "45 x 12 x 3 mm, volume 0 mm3" against "volume unavailable".

## 3. Hand figures for the table
I redid 12 cells by my own arithmetic; they match the table. Stock after growth: bottom edge x −20..80, right side (80,−20)–(28,20), rim and notch radius 8.

| Kind | My figure |
|---|---|
| Length | 100 |
| Distance, bottom endpoints | 100 |
| Distance, top to origin | √(28²+20²) = 34.4093 (32.0156 before growth) |
| DistanceToLine | 100 |
| DiameterToLine | 200 |
| Angle | atan2(40,52) = 37.5686° (90 before growth) |
| Radius, notch | 8 |
| Diameter, rim | 16 |
| DistanceToRound, line to rim, centre | 2160/√(40²+52²) = 32.9244 |
| DistanceToRound, line to rim, farthest | 40.9244 |
| DistanceToRound, point to rim, nearest | 26.4093 |
| Bodies | 100·12·3 = 3600 and 2(1200+300+36) = 3072; 1620 and 1422 at 45 |

The expected values are written by hand in the test and do not come from the code under test. Two checks are relative to the code: "the curve is where the solved pose had it", and the spread being equal to `held.miss()·area`.

## 4. One step to the side
- **a. Can an older pose overwrite a newer edit?** No. I ran 9 window sequences: {change Length 1 from 12 to 10, add a Fix, delete a Horizontal} × {Release, Delete, Replace}, each pressed while Properties still said "updating...". Then Undo, Redo, save and reopen.
  - Every newer edit survived: Length 1 = 10, the Fix kept, the Horizontal stayed gone.
  - Bodies read 3000 mm3 / 2660 mm2 (100 x 10 x 3) or 3600 mm3 / 3072 mm2 by hand. The saves before and after Undo/Redo are equal, and reopening gives the same.
  - No refusal appeared. The edit went on the stored document, because no displayed pose matched it.
  - What the guard in `edit_on_part` compares: point ids in order, curve ids in order, the number of relation rows, and for each row the same key and either an equal row or a model-reference dimension with the same operands and kind. It does not compare coordinates, curve parameters, pick names or `part_curves`.
  - Staleness is caught one step earlier: `display_pose` returns a pose only if its authored points, curves, relations and pick names equal the document's exactly.
  - What still passes both checks is a pose solved against an older support. That is `editwait1`'s class. The branch now carries that pose's reference values as well as its points, which keeps what was shown, so it is no worse.
- **b. What else comes with the pose?** I compared `marked.solid` with its save after one release, relation by relation. Differences:
  - Line 5's `part_curves` entry and its pick name are gone (the released link).
  - Length 2 changed from 45 to 100 (the reference's value).
  - Points 1–4, 6 and 8 moved to the solved pose, which is what was drawn; main copied points the same way.
  - Nothing else: no hold rows, no row added, the order of ids 1–7 unchanged, every other item identical.
- **c. Files of the tag.** I made a part with the tag binary by commands: stale reference Length 1 = 45 with the box at 100. It opens at 3600 mm3 on the branch and on the tag.
  - After changing Length 2 from 12 to 10 in Edit Sketch and saving, both give 100 x 10 x 3, 3000 mm3, 2660 mm2.
  - Both saves are byte-identical. The stored values that changed: Length 1 45 → 100, Length 2 12 → 10, and all 8 points moved to the solved pose (±22.5 → ±50, y −6 → −8).
- **d. The bound on every path.**
  - The solved miss reaches Mirror, Combine (Union) and Circular Pattern bodies: tracked covers and knob show a non-zero projected spread through Mirror 1/2/3, Union 1, Circular Pattern 1, Fillet, Chamfer and Rib. On `marked.solid` the solve misses by exactly 0, so Mirror, Pattern and Combine there show 0.
  - With `SOLID_ENGINE=mesh`, Extrude 3 does not build at all ("part references need an exact support body"), on the tag too, so there is no row.
  - From reading: `named_preview` (the display worker's preview answer) and the timed-out fallback that returns that preview do not copy `projected_miss`, so it stays 0 there. Measured solve misses are ≤ 7e-15 mm, so no digit can change. I did not measure a preview row.
  - Bodies with more digits than on main: among 318 bodies of 46 parts, none differ. Stored part-sketch misses are ≤ 5.7e-14.
  - I found two, not three, real cases where the branch now shows the right figure and main showed a coarsened one, both on `marked.solid` on the tag: Release (0 → 3600) and Replace Reference (0 → 3600, area 0 → 3072). Both match the hand figures. Releasing the dimension's own row gives 3600 on both builds, so it is not a case.
- **e. "volume unavailable".**
  - Across the gate parts, samples, demo fixtures and `app/tests/data` (46 files, 318 body rows), no row says it. One fixture body fails to build, as intended ("review-missing-line").
  - A real 0.05 mm cube (0.000125 mm3, exact, error 1e-18): main shows "volume 0 mm3"; the branch shows "0.05 x 0.05 x 0.05 mm, volume unavailable" and no mass.
  - A 0.08 cube (0.000512 mm3) reads 0.001 mm3 on both.
  - The sentence states no false figure, so it meets the rule. But where the volume is known and merely below half of 0.001 mm3, "unavailable" is wording rather than truth. This is a wording note, not a wrong number.
- **f. Delete.**
  - A Delete that fails as a whole (a line, a free point and the Revolve's axis line) is refused. A temporary unit probe, since removed, confirms the JSON, revision and picks are unchanged and one Undo still takes back the Revolve. The same pick without the axis deletes in one step, and Undo/Redo give exact JSON.
  - By reading, I found no user route where removing the curves succeeds and removing the points then fails (points are filtered to free ones first).
  - On a window (my tag-saved part with a stale 45): two drawn lines sharing the converted line's endpoints, a reference Distance 100, then Delete. The Distance reads "100 mm" and drives, the body is 3600, and Undo, Redo and the save keep 100. The tag also gives 100 on this route, because the Dimension edit already took the pose. The unit test covers the route where it does not (45 when the repair is out).
- **g. Before the check** (`mixed.solid`, release at once): 3 starts on the branch and 1 on the tag. All read Line 5 45 mm and 45 x 12 x 3, 1620 mm3, 1422 mm2, sketch 540. The saved files are byte-identical between branch and tag (sha 6ead48…). Unchanged from the tag, no worse.

## 5. Runs (serial, release, offline, 4 threads)
| Run | Result | Seconds |
|---|---|---:|
| Engine crate | 459 passed, 0 failed | 406 |
| Model: chamferend 2, delete_references 10, part_references 35, refgone 32, refsay 1, release_reference 4, replace_reference_parts 9 | 93 passed | 654 |
| App: part_sketch::tests 15, dimensions::tests 77, mass_properties:: 20, combine 31, refresh::tests::sketch_area 1 | 144 passed, 1 ignored (`combine::time_row_selection_and_one_box_edit`, timing) | 157 |
| `volumes.sh` | 39 compared, 0 not compared, all as recorded | 84 |
| `demos.sh` v0.21, v0.22, v0.34 | 3 passed | 185 |

About 63 hidden windows, each ended by the remote client's `quit` and confirmed gone with pgrep. One window's driver hung waiting for a body that could not build (I had deleted a rectangle line). I ended that window with `quit`, confirmed it gone, then stopped my own driver task.

## 6. The changelog
- Each sentence of "Release Reference keeps the size you see" matches what I saw, with the small-volume wording note under 4e.
- It could also say that Replace Reference no longer gives the zero.
- Of the seven lines under "Still open…", I confirmed four:
  - the reference reading 45 before the answer;
  - the Properties row and the bar keeping "Length 2 = 45 mm (reference)" after the area reads 1200;
  - the early release (45 mm, 1620 mm3).
- I did not check the selected line or Width at 45, the point at (−5, −6), the 5 mm distance to the axis, or the 20 mm diameter across a centreline.

## Not run
- The model's and app's whole crates, as the brief said.
- `health_table`.
- The other demos.
- A preview-answer row's digits.
- Mirror, Pattern and Combine on a window: they were checked at the engine level only.
- A third "more digits" body: I found two.
- A Delete whose second step fails after the first succeeds: I found no route to it.
- `main`'s own build: comparisons were against the tag binary v0.34.4.
