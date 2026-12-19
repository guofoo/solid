# Review CI of mirrorframe1 (`fc9d8086`) on its trial `50dc3c9c`: the report (Opus reviewer, 2026-12-19, 10:20 to 11:29)

Saved by the architect from the reviewer's hand-back, which is its only copy.

Not clean — a damaged mark that names only some of a copy's repeats is accepted on open, and the row opens moved with no notice. The brief requires "never opened moved". It can only be reached by a file edited or damaged by hand. Everything else I measured is right: new rows land where they should, all 240 main-saved documents and all 25 tracked parts open as on main, and no work is lost.

Review CI of mirrorframe1 (fc9d8086), on its trial merge 50dc3c9c (main a02923a5 + fc9d8086). Reviewed 2026-12-19, 10:20 to 11:29 PST. The harness refused the write of `report.md`; this message is the only copy. My folder is `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ci/`.

## Finding (the only one)

**F1. A mark naming a subset of the repeats is accepted and moves the row.**
- What I did: in a copy of a marked document, I cut the nested mark down to one of its repeats.
- What the reader checks: version 46 or higher, arity, kind, u64, no duplicate, every id in the face's slots, not empty. Nothing checks that the mark holds *every* repeat on the path. `datum_frame` then composes only the listed steps.
- What happened (ci_damage, trial; made position in brackets):
  - C, Mirror in a Pattern, Extrude [(25,−15,21)]: mark `[6]` opens at (−5, 15, 21), mark `[7]` at (40, −15, 21). No notice.
  - C, Plane: (−5, 15, 24) and (40, −15, 24). No notice.
  - G, Hole by feature under a Mirror under a Pattern, Extrude [(20, 10, ·)]: `[5]` opens at (20, −15, 13); `[6]` at (−20, −10.25, 13), with dv 0.98, so partly off the face.
  - C, Hole: fails with "The hole entry is outside its named face." That sentence is not about the damage.
- Same class: the mark `[4, 5, 6]` (with the drill point's id, which is in the slots) fails with "… the floor of Hole 1 at Point 1, the copy of Mirror 1, copy 2 of Linear Pattern 1 is gone. Pick a flat face." The face is not gone, so the sentence is untrue.
- Suggested repair: when a marked name is resolved, require the mark to equal, as a set, the path owners found in the face's slots (what `datum_name` would capture now). If it does not, treat the name as unreadable, which the branch already handles with "Sketch N uses its saved plane because its face name could not be read" and "Hole N uses its stored point …".
- Every other damage opened with a true notice or was refused:
  - emptied, a non-repeat id (1), absent (999), duplicate, string, negative, fraction, object and null marks, and version 45 with a mark;
  - Sketch and Hole open in place with the notices quoted above;
  - a Plane refuses the whole document with "This Solid document is damaged: item 7 needs a name for each of its plane faces." That is a refusal, which the brief allows; it is not a move.
  - An instance out of range fails with a true "… copy 10 … is gone".
- Observation, not a finding: if the `fixed_to` field is deleted while the version stays 46, the row reads as legacy and moves (A at (−20, 15); a Hole gives "entry is outside"). No code could detect that.

## The replay

**In the model** (ci_sweep, both builds; place measured as (V₁c₁ − V₀c₀)/dV and checked against hand figures):
- The boss document with Keep original ticked and unticked, and also H (maker on a face) and I (whole-body mirror). Rows: Extrude, Cut, Hole and Plane (a Plane measured by an extrusion on it).
- Every edit was also checked through save and reopen, undo and redo, and Duplicate.
- Trial: every new row is at its hand figure.
  - A (mirror): Keep toggled, the row stays at (20, −15). Mirror offset 1 gives (22, −15).
  - B (pattern): pitch 21 gives (22, −15); axis Y gives (−20, 25).
  - C (nested): inner pitch 13 gives (27, −15); outer offset 11 gives (27, −15); toggles stay.
  - E (mirror of a mirror): inner offset gives (22, 15); outer offset gives (20, 17).
  - G: mirror offset gives (22, 10); pitch 26 gives (20, 11); toggle stays.
  - I: offset 61 gives (142, −15).
  - Suppress and Resume of the repeat and of the maker: the row fails while the repeat or maker is suppressed and comes back at its place on Resume.
  - Whole-body mode stays.
  - Undo gives back the exact bytes.
- 186 of 672 cells differ from main. Each is main's old fault: (−20, 15), no material, or "The hole entry is outside its named face."
- Other kinds of copy (ci_kinds):
  - grid: pitch X 21 gives (22, 10); pitch Y 26 gives (20, 11).
  - pattern along an edge: spacing 21 gives (22, −15).
  - Main leaves these rows behind at (20, 10) and (20, −15).

**In hidden windows** (13 per build, real viewport picks; 11:14:02 to 11:14:28):
- Steps: open main's stock document → Front, Fit, click the copy's top at (20, −15) → Hole or Plane → Save. Then, each in a new window: untick Keep Original → Save; tick → Save; Offset 1 → Save; untick → Save. A Pattern: Hole on copy 2 → Save → Spacing 21 → Save.
- Saved files measured with ci_open on both builds (Hole centre x in mm):

  | State | Trial | Hand figure | Main |
  | --- | --- | --- | --- |
  | Hole made | −0.0773 | | same |
  | Keep unticked | 0.1207, volume 100607.30 | 0.1207 | "The hole entry is outside its named face." |
  | Ticked again | −0.0773 | | |
  | Offset 1 | −0.0653 | −0.0653 | −0.0576 (hole left at 20) |
  | Offset 1, unticked | 0.1328 | 0.1328 | |
  | Pattern spacing 21 | 0.0254 | 0.0254 | 0.0292 (hole left at 0) |

- Trial files carry `"fixed_to":[6]` at version 46 and reopen byte for byte. Main refuses them with "This document was saved by a newer version of Solid (file version 46; this version of Solid reads up to version 45). Update Solid to open it."
- Main's window files (versions 16 and 19) open identically on the trial, byte for byte.

## The take-outs

Each was made alone in the private copy `takeout`, then restored and confirmed with `cmp` against the trial ("RESTORED" at 11:04:07 and 11:08:05).

- **T1, new capture at a pick** (`datum_name` never lists): copy_frames 1 passed, 8 failed. Examples:
  - `ticking_keep…` and `unticking_keep…`, copy_frames.rs:31:5: "material at [-19.99…, 14.99…, 20.99…], expected [20.0, -15.0, 21.0]"
  - `a_nested_copy_moves_in_recipe_order`: "material at [25.0…, -14.99…, 20.99…], expected [27.0, -15.0, 21.0]"
  - `the_angular_zero_of_a_radial_hole_stays_on_the_copy`: "material at [15.5103…, 1.0e-9, 9.99…], expected [24.48962, 0.0, 10.0]"
  - `the_hole_anchor_uses_the_resolved_face_mirror`, line 12:9: "row 7 failed: Some(\"The hole entry is outside its named face.\")"
  - Sweep: 89 cells moved.
- **T2, the travel** (the Mirror's offset ignored): `the_new_extrusion_follows_the_repeat`, line 31:5: "material at [20.00…, -14.99…, 20.99…], expected [22.0, -15.0, 21.0]". Sweep: 40 cells moved.
- **T3, the nested travel** (only the first matched step carried): `a_nested_copy_moves_in_recipe_order`, line 31:5: "material at [23.00…, -14.99…, 20.99…], expected [27.0, -15.0, 21.0]". Sweep: 20 cells moved.
- **T4, the legacy lookup** (an unmarked name read through the new frames): `legacy_main_documents_keep_their_open_and_toggle_results`, line 31:5: "material at [-20.0, 15.0, 10.99…], expected [20.0, -15.0, 11.0]". Also 131 of 240 main documents open differently and 99 of 200 edited legacy states differ. Sweep: 0 cells moved.
- **T5, the legacy Keep reflection** (`keep: false` arm off): the same test, line 31:5: "material at [20.00…, -14.99…, 20.99…], expected [-20.0, 15.0, 21.0]". Also 57 of 240 main documents and 49 of 200 legacy states. Sweep: 0 cells moved.

## What I added

All in my folder; nothing committed. The probe is `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ci/work/ci_probe.rs` (903 lines, 10 ignored tests), copied into private trees only:
- **ci_sweep:** 9 cases × 4 rows, about 35 edits each, with undo, redo, duplicate and reopen; 672 compared cells; 240 documents saved per build.
- **ci_open:** 240 main documents on both builds; 25 tracked parts on both builds.
- **ci_legacy_edits:** 200 states. **ci_tracked_edits:** 25 parts.
- **ci_remove_alone:** 52 lines. **ci_more:** 35 (stacked row, radial Hole, imported plate). **ci_touch:** 49. **ci_damage:** 114. **ci_kinds:** 27 per build. **ci_stock:** 3 documents.
- **Window driver:** `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ci/scripts/win_driver.py` and `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-ci/scripts/win_replay.sh`.

## Nothing moves on open

- All 240 main-saved documents (every case, row and edited state) give identical volumes, centres and faults on both builds, and save byte for byte.
- The 25 tracked parts (including the branch's three fixtures, all version 16) are identical on both builds.
- The Keep toggle of each Mirror and the suppress of each Pattern on the tracked parts give identical results; marks 0.
- 200 legacy states edited on the trial match main, versions included; marks 0. So (d') holds.

## The file

- The writer marks only documents holding a marked row, at version 46. Main refuses them with the sentence above.
- When the last marked row is deleted, or moved to the original, the document goes back to version 16 and is byte-equal to main's.
- Deleting a repeat alone leaves the version at 46 with a mark naming the deleted repeat. The row fails with main's sentence (see below), reopens to the same bytes, and Undo gives back the bytes. Deleting an inner repeat alone is refused ("Mirror 1 repeats it").
- Duplicate remaps the mark (Document::remap_pick).
- Damaged marks: see F1.
- Rows touched by both builds:
  - A new row beside an old one stays and travels; the old one behaves as on main.
  - An old row whose face is picked again stays where it is seen and then stays put on toggle. In the moved state it lands on the copy face as seen, as main does.

## The cut

The engineer's report says no kind of copy was cut. The code disagrees:
- `ItemFrames` is built by `Solid::item_frames` (crates/engine/src/names/frames.rs:163). It descends only through Placed, Tagged, Mirror, Pattern, Rib, Fillet, Chamfer, Shell, Holes, Hole and Boolean. Its last arm is `_ => {}`.
- A copy whose repeat sits under any other node (ExtrudeUntil, OnFace, OnPlane, DeferredRepeat, SketchHoles, RadialHole, HoleToNext) gets no path. A new row on it is captured with no mark and is read as on main, with no word.
- Drill instances of one Hole at several sketch points are not marked.
- `anchored_hole_entry` captures only a name without offset, anchor or centring.
- So these rows keep main's behaviour silently, and the changelog does not say so. I read this in the code only; I did not build such a document.

## Main has it too (kept apart)

1. A circular Pattern about a picked axis, angle 80 or count 2: "copy 4 … is gone". This comes from the slot naming.
2. A repeat deleted alone: "Sketch 3: the end of Extrude 2 is gone. Pick a flat face." The original's face still exists.
3. Count reduced so the picked copy goes: "copy 3 of Linear Pattern 1 is gone". This one is true.
4. Two by-hand-6 clevis files do not save byte for byte, on either build.
5. A copy fused to its original (an Across mirror on the boss's side face, coplanar top faces merged): the row is named by the original's merged face and is unmarked. Keep unticked fails with "the end of Extrude 2 is gone", though the copy's face is there.

## Where it meets repeattoggle1

- Function by function, repeattoggle1 changes the SurfaceName functions `resolve_for_makers` and `qualify_for_inserted_repeat`, `PickName::for_makers` and `for_body`, and adds `PickName::qualify_for_inserted_repeat`. It adds only `instance 0`, which `slots()` excludes.
- mirrorframe1 changes the `PickName` struct and `new`, the `NodeTag` struct and `new`, and renames `item_frames` to `legacy_frames`. No shared function.
- `git merge-file` of names.rs (base e787d107, the trial, repeattoggle1) gives 0 conflicts; so do patterns.rs, exact.rs and CHANGELOG.md. This is textual only; I did not compile the merge.
- Neither repeattoggle1, copysay1 nor aboutdigits1 changes the file version (all 45).

## The changelog

- The entry is true for new rows of the kinds I measured: mirror, linear, grid, edge, nested, mirror of a mirror, Hole-by-feature chains, and the imported plate.
- It says nothing about the cut above, or about Across copies fused to the original.
- Its still-open line about old files is true by ci_touch: picking the face again in this version makes the row follow.
- A person with an old file is told nothing on open; the changelog is the only word.
- A person on main who opens a marked file gets the clear version sentence.
- The branch's tests do not cover the reader's rejections, the version going back to 16, or main's refusal. I checked all three by hand.

## The runs (trial copy, CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4, release, offline)

| Run | Exit | Passed | Failed | Ignored | Time (seconds) |
| --- | --- | --- | --- | --- | --- |
| Build trial app | 0 | | | | 10:23:56–10:29:17 |
| Build main app | 0 | | | | 10:29:27–10:34:44 |
| copy_frames + imported_step | 0 | 9 + 15 | 0 | 1 | 10:34:57–10:35:04 (7) |
| Engine whole crate, `--no-fail-fast` | 0 | 480 | 0 | 0 | 11:14:57–11:22:28 (451) |
| `-p solid -- patterns::` | 0 | 68 | 0 | 0 | 11:22:42–11:25:48 (186) |
| The seven guards | 0 | 43 | 0 | 0 | 11:25:55–11:26:52 (57) |
| `tools/gate/demos.sh demos/v0.20.sh demos/v0.34.sh` | 0 | PASS v0.20, PASS v0.34 | 0 | | 11:27:12–11:28:49 (97) |
| Take-outs, run.sh | 0 | | | | 10:55:18–11:04:07 |
| Take-outs, run2.sh | 0 | | | | 11:06:41–11:08:05 |

- The take-out runs' copy_frames exited 101 under each take-out, as intended.
- The harness moves a command past 180 s to the background. I started the engine run in the background myself. Both waits were bounded loops that ended.

## The windows

32 in all, every one hidden, with `--remote`, a file path, and private SOLID_DATA_DIR and SOLID_LOCK_DIR under my folder:
- **6 exploratory on the trial** (pids 88055, 90837, 93599, 93819, 93952, 94166). Two of them (88055, 90837) hit my driver's wait bound, one on a click that missed in Top view and one waiting for a volume line. Both were then ended by `quit`.
- **13 replay windows on the trial and 13 on main.**
- Every window ended with the remote client's `quit` and exit status 0, and pgrep found no `solid` left after each batch.
- I pressed only Front, Fit, Hole, Plane, Mirror 1, Linear Pattern 1, Keep Original, the Offset and Spacing fields, and Save, on documents with a path. Nothing was killed.
- The demos started their own hidden windows and passed.

## Probes I did not run

- An Extrude made through a window (drawing a sketch in the viewport). Extrude and Cut rows were checked in the model only.
- A Plane's place in a window. A Plane adds no material, so I checked only its mark and version there; its place was measured in the model.
- Main-saved documents opened in a trial window. I opened them in the model on both builds only.
- Circular, nested and mirror-of-mirror cases in windows.
- A Pattern along a cylinder's axis: my set-up found no face.
- An Across mirror whose copy stands apart from the original: my case fused with it.
- A real document for each cut kind (ExtrudeUntil, OnFace, OnPlane, DeferredRepeat, SketchHoles, RadialHole, HoleToNext) and for drill instances at several points. These were read in the code only.
- A Hole placed with an offset, anchor or centring on a copy.
- A midway Plane between two copies, and an angled Plane on a copy's side face.
- A Loft section or a Rib, Shell or Fillet as the maker on a copy.
- Compiling the merge with repeattoggle1.
- Demos other than v0.20 and v0.34.
- Not mine: the model's and the app's whole crates, the volumes, and all demos.

## Parts kept

Only in my folder. Trial-written documents were renamed `.solid.unchecked` (1458 files). The main-written, stock and tracked copies were opened on main and keep `.solid`. Nothing was added to the shared checkout.

## git status --short of /Users/edwardtan/git/solid-new/.worktrees/new/frameM

(empty; HEAD fc9d8086)
