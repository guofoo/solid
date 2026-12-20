Clean

Review CN of `mirrorframe1` (round 3, `c585d5d5`), on its trial merge with `main` (`trial/mirrorframe1-main2` = `603e71c7`; parents `main` `ced83b46` and `mirrorframe1` `c585d5d5`). Independent second read.

- Started: `Sat Dec 19 15:58:29 PST 2026` (`date`)
- Finished: `Sat Dec 19 19:05:44 PST 2026` (`date`)
- Folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-cn/`
- Worktrees at close: `reviewN` at `603e71c7` (`git status --short` empty), `reviewNm` at `ced83b46` (`git status --short` empty); no `solid` process left.

No finding under the brief's criteria: no row opened or rebuilt in another place with no word, no build-written file refused or opened with an unreadable-name notice, no `main`-saved document opened or edited differently than on `main`, and no untrue "is gone" sentence that `main` does not also produce. Two non-finding notes are recorded honestly below: (1) taking out `Solid::SketchHoles` alone in `frames.rs` stays green because `build_history` lowers `SketchHoles` to `Solid::Holes` before `item_frames()` runs (taking out `Solid::Holes` turns the test red, as in the engineer's report); (2) `solid-model`'s `exact_profiles::the_testers_resized_pillow_blocks_are_exact_with_every_feature_after_them` timed out under shared-machine load on both the trial (5.34 s) and `main` (5.27 s) with the same panic.

## 1. The replay (F1, in the model and in hidden windows)

### Model (`out-f1.tsv`, trial `603e71c7`)

Case C (boss under Pattern X 15 ×2, id 6, inside Mirror YZ offset 10 Keep on, id 7; row on copy at `(25, −15, 20)`):
- **Extrude** (made: `vol=104002`, `dv=2`, `at=(25.0000, -15.0000, 21.0000)`, mark `[6, 7]`):
  - Cut mark `[6]`: opened at `(25.0000, -15.0000, 21.0000)`, notice `Sketch 3 uses its saved plane because its face name could not be read`, mark dropped on resave.
  - Cut mark `[7]`: opened at `(25.0000, -15.0000, 21.0000)`, same notice, mark dropped on resave.
  - Reversed `[7, 6]`: opened at `(25.0000, -15.0000, 21.0000)`, `notes=[]`, mark `[7, 6]` preserved.
  - Field removed whole: opened with `notes=[]` as legacy row (`at=(-20.0000, 15.0000, 21.0000)`, after untick `(40.0000, -15.0000, 21.0000)` — decided, N-542 (d)).
  - All 12 other damages (`[]`, `[1]`, `[999]`, `[6, 6]`, `[6, 7, 7]`, `[1, 6, 7]`, `["6"]`, `[-1]`, `[6.5]`, `{}`, `null`, `v45` with mark): each opened at `(25.0000, -15.0000, 21.0000)` with `Sketch 3 uses its saved plane because its face name could not be read`.
- **Hole** (made: `vol=103993.716815`, `dv=-6.283185`, `at=(25.0000, -15.0000, 19.0000)`, mark `[6, 7]`):
  - Cut marks `[6]` and `[7]` and all 12 other damages: each opened at `(25.0000, -15.0000, 19.0000)` with `Hole 1 uses its stored point for a pick whose name could not be read`.
  - Reversed `[7, 6]`: opened at `(25.0000, -15.0000, 19.0000)`, `notes=[]`.
  - Field removed whole: opened with `notes=[]` as legacy row (fails with `The hole entry is outside its named face.`).
- **Plane** (made: `vol=2`, `at=(25.0000, -15.0000, 24.0000)`, mark `[6, 7]`):
  - Cut marks `[6]` and `[7]` and all 12 other damages: every one refused with `This Solid document is damaged: item 8 needs a name for each of its plane faces.`
  - Reversed `[7, 6]`: opened at `(25.0000, -15.0000, 24.0000)`, `notes=[]`.
  - Field removed whole: opened with `notes=[]` as legacy row (`at=(-20.0000, 15.0000, 24.0000)`).

Case G (Hole at sketch point `(-20, -15)`, id 4, under Mirror YZ, id 5, under Pattern Y 25 ×2, id 6; Extrude on floor copy at `(20, 10, 12)`):
- As saved: `vol=197488.725877`, `dv=2`, `at=(20.0000, 10.0000, 13.0000)`, mark `[5, 6]`.
- With drill point id `[4, 5, 6]`: opened at `(20.0000, 10.0000, 13.0000)` with `Sketch 3 uses its saved plane because its face name could not be read` (not "is gone").
- Cut `[5]` and `[6]`: same unreadable-name notice, stays at `(20.0000, 10.0000, 13.0000)`.
- Reversed `[6, 5]`: opened at `(20.0000, 10.0000, 13.0000)`, `notes=[]`.

### Hidden windows (`out-win-f1.tsv`, 7 hidden windows on trial, all exited 0 via `quit`)

| File | Status bar on open | Settled volume & centre (root selected) |
| --- | --- | --- |
| `C-Extrude--cut-inner-6` (`[6]`) | `… Sketch 3 uses its saved plane because its face name could not be read` | `104002 mm3`, `centre (0.385, -0.577, 5.385)` (in place) |
| `C-Extrude--cut-outer-7` (`[7]`) | `… Sketch 3 uses its saved plane because its face name could not be read` | `104002 mm3`, `centre (0.385, -0.577, 5.385)` (in place) |
| `C-Hole--cut-inner-6` (`[6]`) | `… Hole 1 uses its stored point for a pick whose name could not be read` | `103993.717 mm3`, `centre (0.383, -0.576, 5.384)` (in place) |
| `G-Extrude--with-drill-point-4-5-6` (`[4, 5, 6]`) | `… Sketch 3 uses its saved plane because its face name could not be read` | `197488.726 mm3`, `centre (0.000203, 0.032, 9.924)` (not "is gone") |
| `C-Plane--cut-inner-6` (`[6]`) | `Could not open … This Solid document is damaged: item 8 needs a name for each of its plane faces.` | refused |
| `C-Extrude--reversed-7-6` (`[7, 6]`) | `Opened C-Extrude--reversed-7-6.solid.unchecked` (no notice) | `104002 mm3`, `centre (0.385, -0.577, 5.385)` |
| `C-Extrude--field-removed` | `Opened C-Extrude--field-removed.solid.unchecked. Union 2: The bodies do not touch` | `104002 mm3`, `centre (0.384, -0.577, 5.385)` (legacy row) |

## 2. The seven body kinds in hidden windows (trial vs `main`)

Fourteen `main`-saved stock documents (`kinds-stocks/<Kind>-<Repeat>.solid`, version 16–38): for each of the seven kinds (`ExtrudeUntil` Cut Up to Face, `OnFace` boss on plate, `OnPlane` boss on offset reference plane, `DeferredRepeat` Mirror across face / Linear Pattern along straight edge, `SketchHoles` 2-point sketch holes, `RadialHole` on cylindrical post, `HoleToNext` through closed hollow shell) under a feature Mirror (`Mirror 1`, copy top at `(20, −15)`) and under a feature Linear Pattern (`Linear Pattern 1`, spacing 20 ×3, copy 3 top at `(20, −15)`).

In hidden windows (49 windows on trial, 49 windows on `main`; all ended with `solid-remote quit`, exit 0; fields edited using `json=1` full-text readback before Return per N-364): Front → Fit → viewport click on copy top at `(20, −15)` → Hole (Ø 5 through) → Save; then for Mirror: untick Keep Original → Save, then Offset +1 (`0→1`, or `15→16` for Across) → Save, then reopen check; for Pattern: Spacing `20→21` → Save, then reopen check. Saved files measured by exact volume, `dv`, and centroid `(x, y, z)` (`out-win-kinds-trial.tsv`, `out-win-kinds-main.tsv`).

Hand figures: for the first 6 kinds (`z = 0..20`), `dv = -π·2.5²·20 = -392.699082 mm³`, made & unticked at `(20.0000, -15.0000, 10.0000)`, after offset +1 or pitch 20→21 at `(22.0000, -15.0000, 10.0000)`. For `HoleToNext` (closed hollow shell, wall 2 mm, `z = 0..30`), through the two 2 mm walls gives `dv = -π·2.5²·4 = -78.539816 mm³`, made & unticked at `(20.0000, -15.0000, 15.0000)`, after offset +1 or pitch 20→21 at `(22.0000, -15.0000, 15.0000)`.

| Kind | Repeat | Trial: made (`v46`, `[6]`) | Trial: untick | Trial: offset+1 / pitch+1 & reopen | `main`: untick / offset+1 or pitch+1 |
| --- | --- | --- | --- | --- | --- |
| `ExtrudeUntil` (Up to Face) | Mirror | `(20, -15, 10)`, `101447.301` | `(20, -15, 10)`, `100447.301` | `(22, -15, 10)`, `100447.301`, clean reopen | Both fail: `The hole entry is outside its named face.` |
| `ExtrudeUntil` (Up to Face) | Pattern | `(20, -15, 10)`, `102447.301` | — | `(22, -15, 10)`, `102447.301`, clean reopen | Left behind at `(20, -15, 10)`, no word |
| `OnFace` | Mirror | `(20, -15, 10)`, `101751.301` | `(20, -15, 10)`, `100751.301` | `(22, -15, 10)`, `100751.301`, clean reopen | Both fail: `The hole entry is outside its named face.` |
| `OnFace` | Pattern | `(20, -15, 10)`, `102751.301` | — | `(22, -15, 10)`, `102751.301`, clean reopen | Left behind at `(20, -15, 10)`, no word |
| `OnPlane` | Mirror | `(20, -15, 10)`, `101679.301` | `(20, -15, 10)`, `100679.301` | `(22, -15, 10)`, `100679.301`, clean reopen | Both fail: `The hole entry is outside its named face.` |
| `OnPlane` | Pattern | `(20, -15, 10)`, `102679.301` | — | `(22, -15, 10)`, `102679.301`, clean reopen | Left behind at `(20, -15, 10)`, no word |
| `DeferredRepeat` (Across) | Mirror | `(20, -15, 10)`, `101607.301` | `(20, -15, 10)`, `100607.301` | `(22, -15, 10)`, `100607.301` (`15→16`), clean reopen | Both fail: `The hole entry is outside its named face.` |
| `DeferredRepeat` (AlongEdge) | Pattern | `(20, -15, 10)`, `102607.301` | — | `(22, -15, 10)`, `102607.301`, clean reopen | Left behind at `(20, -15, 10)`, no word |
| `SketchHoles` (2 points) | Mirror | `(20, -15, 10)`, `101506.770` | `(20, -15, 10)`, `100506.770` | `(22, -15, 10)`, `100506.770`, clean reopen | Both fail: `The hole entry is outside its named face.` |
| `SketchHoles` (2 points) | Pattern | `(20, -15, 10)`, `102506.770` | — | `(22, -15, 10)`, `102506.770`, clean reopen | Left behind at `(20, -15, 10)`, no word |
| `RadialHole` | Mirror | `(20, -15, 10)`, `104796.267` | `(20, -15, 10)`, `103796.267` | `(22, -15, 10)`, `103796.267`, clean reopen | Both fail: `The hole entry is outside its named face.` |
| `RadialHole` | Pattern | `(20, -15, 10)`, `105796.267` | — | `(22, -15, 10)`, `105796.267`, clean reopen | Left behind at `(20, -15, 10)`, no word |
| `HoleToNext` (closed shell) | Mirror | `(20, -15, 15)`, `53720.327` | `(20, -15, 15)`, `53080.327` | `(22, -15, 15)`, `53080.327`, clean reopen | Both fail: `The hole entry is outside its named face.` |
| `HoleToNext` (closed shell) | Pattern | `(20, -15, 15)`, `54360.327` | — | `(22, -15, 15)`, `54360.327`, clean reopen | Left at x=20; cuts shell wall: `dv=-128.082`, `at=(19.3739, -15, 18.0944)` |

Every trial file wrote `"version": 46` and `"fixed_to":[6]`, opened with `notes=[]`, and matched its hand volume and centroid to 4 decimal places.

## 3. Take-outs (each alone in `reviewN`, restored with `git checkout --`, `git status --short` verified empty after each)

| Take-out | Named test | Exit | Result / Panic line |
| --- | --- | ---: | --- |
| Reader equality out (`crates/model/src/file/names.rs` reverted to subset check) | `solid-model --test copy_frames damaged_copy_marks_report_an_unreadable_name` | 101 | `crates/model/tests/copy_frames.rs:506:17`: `assertion 'left == right' failed: Sketch [6]` (`left: []`, `right: ["Sketch 3 uses its saved plane because its face name could not be read"]`) |
| `Self::SketchHoles` descent out alone (`crates/engine/src/names/frames.rs:233`) | `solid-model --test copy_frames the_copy_grid_reaches_through_later_features` and `solid-engine --lib names::frames` | 0 / 0 | **Stayed green** (1 passed each). In `build_history`, `SketchHoles` is lowered to `Solid::Holes` before `Solid::item_frames()` runs, and no test inspects an unlowered `Solid::SketchHoles` with `item_frames()` (unlike `HoleToNext`). |
| `Self::Holes` descent out alone (`crates/engine/src/names/frames.rs:226`, matching the engineer's take-out) | `solid-model --test copy_frames the_copy_grid_reaches_through_later_features` | 101 | `crates/model/tests/copy_frames.rs:608:9`: `SketchHoles lost the repeat path` |
| `Self::HoleToNext` descent out alone (`crates/engine/src/names/frames.rs:229`) | `solid-engine --lib copy_path_before_hole_to_next_resolves_its_depth` | 101 | `crates/engine/src/names/frames.rs:317:5`: `assertion 'left == right' failed: HoleToNext lost the stock's repeat path` (`left: []`, `right: [2]`) |

Restored tree re-verified: `copy_frames` 12 passed, `names::frames` 1 passed, `git status --short` empty.

## 4. One step to the side

### Search for a build-written mark refused on open (`out-side.tsv`, `out-side2.tsv`)

**90 save/reopen/resave round-trip checks** across adversarial constructions: **0 refused, 0 opened with `open_notes()`, 0 byte mismatches on reopen/resave, 0 silent moves**:
- **3-deep copies** (`marks=["[6, 7, 8]"]` or `["[5, 6, 7]"]`): Pattern X → Mirror YZ → Pattern Y (feature mode and whole-body mode; Extrude, Hole, Plane), edited inner/middle/outer (`(28, 10)` → `(27, 10)` → `(29, 10)` → `(29, 12)`) and duplicated; Mirror YZ → Mirror XZ → Mirror XY (`(20, 15, -21)` → `(22, 19, -23)`); 2-point Hole → Mirror → Pattern → Mirror (`(40, 28, 15)` → `(42, 29, 15)`). All landed at hand figures.
- **Repeat inserted between two repeats in a mark** (`wrap_body` with outer whole-body Mirror): Pattern Y and Mirror XZ inserted between `inner=6` and `outer=7` fail cleanly with `… is gone` (no unreadable-name notice, no silent move), recover to `(25, -15, 21)` when the inserted repeat is suppressed or undone; inserting a Chamfer between them stays at `(25, -15, 21)`. A new row made on the 3-deep stack with non-monotonic IDs `(inner=6, mid=8, outer=7)` writes `marks=["[6, 8, 7]"]`, opens cleanly, and moves from `(28, 10, 21)` to `(29, 12, 21)`.
- **Pattern count lowered under the copy and raised again**: single (`count=2` gives true `copy 3 … is gone`, mark `[6]` intact; raised to `count=3, pitch=21` recovers at `(22, -15, 21)`); nested (`inner count=2` fails cleanly; `count=3, pitch=14` recovers at `(32, -15, 21)`).
- **Repeat mode, plane swap, Duplicate, Suppress & Resume (`repeattoggle1` overlap)**: toggling `whole_body` on outer Mirror keeps `(25, -15, 21)`; swapping Mirror plane `YZ→XZ` moves to `(-5, 35, 21)` and back; suppressing and resuming `inner`, `outer`, and `maker` each fail while suppressed and recover at `(25, -15, 21)` on Resume; Duplicate of 3-deep Extrude/Hole/Plane remaps marks and builds exact volumes.
- **Extra adversarial shapes**: feature-on-copy repeated by a second Pattern (`marks=["[6]", "[10]"]`, Extrude `(20,10,25)→(22,12,25)` and Hole `(26,13,23)`); Hole `centred`, `from_edges`, and `on_piece` on a mirrored copy (`(22,-15,19)` / `(23,-14,19)`); nested `RadialHole` on mirrored+patterned cylinder (`marks=["[3, 4]"]`, `(26.4896, 22, 10)`); 45° chamfered-face `Across` Mirror (Extrude, Hole, Plane all move `(105,110)→(107,112)` on untick + offset `√2`); feature-patterned `Rib` over a mirrored wall (`marks=["[9]", "[6]"]`, both Rib copy `(-35, 25, 15)` and wall copy `(47, 0, 41)` travel cleanly).

### Law F (`out-lawf-main.tsv` vs `out-lawf-trial.tsv`)

**24 `main`-saved documents** with rows on copies (Mirror keep true/false, Linear Pattern, Nested, Mirror-of-Mirror, Hole-by-feature under Mirror+Pattern, Whole-body Mirror, Grid Pattern, plus Mirror beneath Chamfer, Fillet, Shell, and ExtrudeUntil; Extrude, Cut, Hole, and Plane rows) opened and run through **50 edits** (74 states total) on both `main` and the trial: **`diff -u` exit 0 (0 differences in 74/74 rows)** — identical FNV-1a JSON hashes, versions, `marks=0`, volumes, centroids, and fault sentences.

### The six old Hole entries (`out-oldholes-main.tsv`, `out-oldholes-trial.tsv`)

All 6 legacy Hole entries (`offset`, `anchor`, `centred` × `Mirror`, `Pattern`) converted through `anchored_hole_entry` produce `conv_marks=0` and stay at `(20.0000, -15.0000, 19.0000)` (for `22.0000`) after offset +1 / pitch +1 on **both `main` and the trial**, identically (`vol=101993.716815` / `102993.716815`, `dv=-6.283185`). Re-picking the copy face in the trial marks all 6 with `[6]` and moves all 6 to `(22.0000, -15.0000, 19.0000)`.

## 5. Changelog against the build (`CHANGELOG.md:656–673`, `out-changelog-*.tsv`)

- *"Put a sketch, Hole or Plane on a mirrored copy and it stays there when you tick or untick Keep original. Move the mirror plane or edit a pattern and the new row travels with the copy you picked."* — Verified in model and hidden windows across all 7 body kinds and 3-deep stacks.
- *"A file with one of these new references needs a version of Solid that reads file version 46."* — Verified: `main` refuses a trial-saved v46 file with `This document was saved by a newer version of Solid (file version 46; this version of Solid reads up to version 45). Update Solid to open it.`
- *Still open #1 (older files & converted old Hole entries; pick face again before changing repeat)* — Verified by Law F (24 documents / 74 states) and the 6 old Hole entries + repick recovery.
- *Still open #2 (`mirrorfuse1`, fused Across mirror faces)* — Verified on both builds: Across mirror on boss side face at `x = -15` leaves the pick unmarked (`marks=[]`), builds at `(-10, -15, 21)` with Keep on, and fails on untick with `Sketch 3: the end of Extrude 2 is gone. Pick a flat face.`

## 6. `main` has it too (kept apart)

1. **`exact_profiles::the_testers_resized_pillow_blocks_are_exact_with_every_feature_after_them` timeout under shared-machine load:** Failed in the `solid-model` whole-crate run and on rerun on the trial (`crates/model/tests/exact_profiles.rs:24:5`: `v1: about 191560.57837421552 (Some("the exact build timed out"))`, 5.34 s) and failed identically on `main` (`ced83b46`, exit 101, same panic, 5.27 s).
2. **Fused Across mirror (`mirrorfuse1`):** Unmarked pick on merged coplanar top face fails on untick with `the end of Extrude 2 is gone` on both `main` and trial.
3. **Overlapping circular-pattern copies (`circslot1`/`mirrorfuse1`):** Circular Pattern of 10×10 bosses with `count=4`, `angle=90°→60°` (bosses overlap at 20° step) fails with `copy 4 of Circular Pattern 1 is gone`.
4. **Deleting outer repeat alone:** Leaves dependent body unbuildable (`No body to build at item 10`), same structural consequence as on `main`.

## 7. Runs (release, offline, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, foreground)

| Run | Start–End (PST) | Exit | Passed | Failed | Ignored | Seconds |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Build trial (`solid`, `solid-remote-client`) | 16:01:35–16:06:43 | 0 | — | — | — | 308 |
| Build `main` (`solid`, `solid-remote-client`) | 16:07:09–16:12:26 | 0 | — | — | — | 317 |
| Seven source guards (`-p solid`) | 16:54:01–16:56:14 | 0 | 43 | 0 | 0 | 133 |
| `patterns::` (`-p solid`) | 16:56:39–17:00:36 | 0 | 68 | 0 | 0 | 237 |
| `tools/gate/demos.sh demos/v0.20.sh demos/v0.34.sh` | 17:01:01–17:03:39 | 0 | 2 (`v0.20`, `v0.34`) | 0 | 0 | 158 |
| `solid-engine` whole crate (`--no-fail-fast`) | 17:04:09–17:11:29 | 0 | 481 | 0 | 0 | 440 |
| `solid-model` whole crate (`--no-fail-fast`) | 17:12:01–19:03:39 | 101 | 930 | 1* | 4 | 6,698 |
| Rerun `exact_profiles` test on trial | 19:04:20–19:04:26 | 101 | 0 | 1* | 0 | 6 |
| Same `exact_profiles` test on `main` (`ced83b46`) | 19:05:08–19:05:17 | 101 | 0 | 1* | 0 | 9 |

\* All three `1*` failures are the same busy-machine timeout in `exact_profiles::the_testers_resized_pillow_blocks_are_exact_with_every_feature_after_them` (`Some("the exact build timed out")`), reproduced identically on `main`.

Hidden windows run: 109 total (7 F1 on trial, 4 field-inspection on trial, 49 seven-kinds on trial, 49 seven-kinds on `main`), all hidden with private `SOLID_DATA_DIR`/`SOLID_LOCK_DIR`, all exited 0 via `solid-remote quit`, confirmed with `pgrep`.

## 8. Probes not run

- Drawing an Extrude sketch or creating a Plane interactively inside a hidden window for the seven kinds (the 98 seven-kinds windows created Hole rows via viewport picks; Extrude and Plane rows on copies were verified in the model across F1, Law F, 3-deep, tilted Across, and `copy_frames`, and Plane damage refusal was verified in a hidden window).
- Opening the 24 `main`-saved Law F documents interactively in hidden windows (checked in the model on both builds; the 14 seven-kinds `main`-saved stocks were opened in hidden windows on both builds).
- Compiling a three-way merge with `repeattoggle1` (brief states nothing to merge here; Suppress/Resume overlap was tested on the trial).
- The 4 ignored tests in `solid-model` (left ignored, as in the standard `--no-fail-fast` run).
- Not owed by this read: the app's whole crate, `tools/gate/volumes.sh`, and demos other than `v0.20.sh` and `v0.34.sh`.
