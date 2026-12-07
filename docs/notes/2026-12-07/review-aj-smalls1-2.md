# Review AJ, second read: `smalls1` at `0c4c694f` (N-166)

Reviewer AJ. Worktree /Users/edwardtan/git/solid-new/.worktrees/reviewA, detached at 0c4c694f
(`git status --short` empty at the end). Everything is under
/private/tmp/claude-501/s/283008210176/scratchpad/reviewAJ/r2 (paths below are relative to it).
Started 11:38 (`date`), load 53. The head was built once (11:38) and its `solid` and
`solid-remote` were copied to `bin/` before any repair was taken out. "Frozen" means
/private/tmp/claude-501/s/283008210176/scratchpad/main-bin-9e8ca03a. Every app was started in the
brief's one form, ended with `quit`, and confirmed gone with pgrep. I stopped one of my own
probe scripts (a python process, not an app) with `kill` because its row filter was waiting on
the Roll Back button; the app it drove was then quit by remote.

**Verdict: Not clean.** The ruling is met where it can be seen: the button, the advice, the
lost-pick kinds, the Chamfer/Fillet words, the demos. Nothing was lost and no number was wrong.
One sentence is false: N-166 (3) and the changelog say the field sites are held, and they are
not (F2b below).

## 1. F0: the Use Pick button

- `tools/gate/demos.sh demos/v0.1.1-checks.sh demos/v0.12.sh demos/v0.15.sh` on the head
  (`demos3.log`, 11:38:43-11:40:01): **3 passed, 0 did not**.
- The changed lines: v0.1.1-checks:324 `expect_field 1 radius 12.346` became `... 12.34567`.
  v0.12:496 `[ "$(field 1)" = 8.202 ]` became `... = 8.201903`. `git ls-files -s`: all three are
  100755, as on `main`. `demos/v0.15.sh` is byte for byte `main`'s (`git diff --quiet`; blob
  9fef21b9 on both).
- A healthy sketch on a base plane, on the hidden window (`move.py`; a Plate box and Sketch 1
  on xz beside it, `move-head/`):
  - The button is shown. The panel has no line about it.
  - Use Pick says "Click the new flat face". A click on the box top gives "Updated Sketch 1. It
    is now on the top of Plate. It now belongs to Part 1 ...".
  - Saved: version 16, `support {"body": 1, "origin": [0,10,0], "normal": [0,1,0]}`, with
    pick_names.
  - The frozen build is identical, except that its panel also said "Press Use Pick, then click
    the new flat face" (`move-frozen/`).
- Use Pick shown on each row, frozen beside head (`matrix.py`, `m/*/matrix.txt`), 79 rows of
  six documents:
  - bracket (by-hand-11): Plane 1 on a face, sketches on base planes and on faces, suppressed
    Fillet, Chamfer, Mirror and Hole;
  - holes-built: Plane 1, Circular Pattern, Mirrors, Holes;
  - C-on: sketches on faces, Shell, Fillet, Holes;
  - twofail: two failed Fillets;
  - C-m1sup: a suppressed Mirror;
  - cyl: Holes on a round face.
  
  The button is shown on exactly the same rows on both builds, on every document. What changed:
  the healthy rows' "Press Use Pick, then ..." advice is gone (15 rows), and twofail's failed
  Fillets now say "Type a smaller radius" where the frozen build added "Press Use Pick ...".
- Not covered:
  - a rolled-back row;
  - a midway plane on the window (it is in `lost_picks`);
  - a failed sketch on a base plane.

## 2. F1: a lost reference keeps the advice and the button

- My case on the head (`f1/`): C-on, Shell 1, Delete, "Delete Shell 1 only", Sketch 2 (failed).
  - Panel: "Sketch 2: the inner face of Shell 1 (removed) is gone. Pick a flat face. Press Use
    Pick, then click the new flat face". The button is shown.
  - Use Pick says "Click the new flat face. Sketch 2 and Sketch 5 failed ...".
  - I did not click a face to finish the repair.
- The sites I listed, now:
  - face_plane.rs:268 "is gone. Pick a flat face." is `stale_pick`;
  - part_reference.rs:565 "is missing from the part" is `stale_pick`, and :572 "has split" is
    `split_pick`;
  - bindings.rs "no longer at the stored point", "Pick the replacement face again", "Pick both
    edges again" and "no longer flat" are `stale_pick`;
  - exact/recipe.rs, exact/drill.rs, extrusion_end.rs, radial_hole.rs and hole_placement.rs are
    `stale_pick`;
  - `finish.rs` has two `stale_pick`. Still `General`: finish.rs:50 "The hole axis no longer
    meets the body." (also exact/drill.rs:44), finish.rs:123 "There is no flat outer face at the
    picked point";
  - also still `General`: bindings.rs:779 "no longer has a cylindrical axis", face_plane.rs:163
    "no longer parallel", face_plane.rs:298 "has more than one plane. Pick a flat face", and the
    model's `Solid::Invalid` "…: X is gone." (`model/src/document/attachment.rs:405`,
    `planes.rs:245`).

  All of these keep the advice through the "kind not known" rule.
- The table `history/lost_picks.rs` has 23 rows of five real documents (C-on, clamp, knob,
  sheave, plate), each with its first pick sent to a missing owner, plus three rows deleted
  alone. It is one row per **row kind** (chamfer, fillet, hole, hole on a round face, plane
  midway, shell, sketch on a face), not one per failure kind. A pick taken from a deleted owner
  gives "is gone" (missing or stale). No real document in it **splits** a face.
- The other side, on the window:
  - Hole Ø100: "Type a smaller diameter", no pick advice (first read).
  - Fillet r 15 and r 30 on a 40 x 20 x 30 box (`gen/`): "The face of Box 1 is 20 mm wide beside
    this edge. Two 15 mm fillets need 30 mm. Type a smaller radius", no pick advice. The button
    is still shown, as on the frozen build.
  - twofail: "Type a smaller radius".
  - Not run: a cancelled build or a refusal on the window (neither can be made on purpose there).
- A `General` failure that is not a lost reference now advises a pick that would not help. This
  is `main`'s answer, kept, and it is the same on the frozen build:
  - Fillet r 10 on the same box: "The exact kernel reports that the 10 mm fillet runs into a
    neighbouring face it cannot trim against (often too large for the material beside the edge:
    try a smaller size) (Fillet Merge Failure ...). Press Use Pick, then click the new edges.
    Shift-click to add a reference, then press Return or Use Pick".
  - Other `General` failures of a row that has a pick, read in the code but not made on the
    window:
    - draft.rs COLLAPSE "This draft closes or crosses an outline" (an Extrude has no pick
      unless it ends at a face);
    - shell.rs "The picked flat region cannot be opened on its own" and "same shell opening
      picked twice";
    - finish.rs:96 "Only the outermost face can be opened".

## 3. F2: the fields

- My `item4-sites-out.diff` no longer applies to the head (`git apply --check`: refresh.rs,
  replies.rs, dimensions.rs and inspect_view.rs do not match): the sites now call
  `fields::shown::*`.
- **F2b. I put the same sites back by hand** (`f2-sites-back.diff`), at the head's code: the
  placement, the attached placement, the radial From end and Angle, the Hole's X/Y/Edge (refresh
  and replies), the guide's From end, the sketch point U/V and the section Offset, each through
  `show_number`.
  - It **compiles**, and the 25 field tests (`fields::`, the radial-angle test, section_fields)
    **all pass** (`f2-sites-back.log`).
  - The table calls the `shown::*` functions, not the sites. A site that stops calling them goes
    unseen, as before.
  - N-166 (3): "the reviewer's twelve put back must not compile or must fail cells". Neither
    happens.
  - The changelog's "Held by ... the placement, the Hole's places, the sketch point and the
    section's Offset, each made by a function of its own that the table calls" is true of the
    functions and not of the fields.
  - No field shows a wrong number today.
- Other functions that give a field its number:
  - `show_number` for the Density field (refresh.rs:644). That is not a length or an angle.
  - `full_number` for the sketch dimension's Value (dimensions.rs:652, feature_dimensions.rs:108,
    refresh.rs:580). It is `format!("{v}")`: every digit the file holds, with no six-decimal cap.
    A typed value is stored as typed, so the field reads back exactly what was typed. The
    changelog says so ("keeps every digit, as before"). Right for a driving value; a value the
    solver wrote would show its noise. Not tried on the window.

## 4. F3: Chamfer and Fillet

Box 40 x 20 x 30 with a Hole on its top (Ø5 through) by the Hole tool. Part 1 is 23607.301
(`f3.py`, `f3/*`).

| Selection, tool, exit | Picked / prompt | Result | Hand |
| --- | --- | --- | --- |
| feature row Box 1, Chamfer, Return | "Picked: Part 1" / "Chamfer: click the edges. Return takes every edge of Part 1" | Created Chamfer 1, 23415.499; Undo "Undo creation of Chamfer 1" | 23415.499 (first read: 12 edges, two rims) |
| feature row, Chamfer, Escape | same | "Chamfer cancelled", 23607.301, saved bytes identical, Undo = Hole 1's | - |
| feature row, Fillet, Return | "Picked: Part 1" / "Fillet: ... every edge of Part 1" | Created Fillet 1, 23277.202 | 23607.301 - 309.026 + 8 x 1.339 - 2 x 15.894 = 23277.20 |
| part row, Fillet, Return | same | 23277.202 | same |
| face (top of Box 1), Fillet, Return | no Picked; "Pick edges on one body to round, or select the body ..." | Return does nothing; saved bytes identical | - |
| face, Fillet, Escape | same | "Fillet cancelled", bytes identical, Undo = Hole 1's | - |
| edge (right/top, 30 mm), Chamfer, Return | - | Created Chamfer 1, 23592.301 | 23607.301 - 0.5 x 1 x 30 = 23592.301 |

Side note, not a finding: in the face case I clicked the Part 1 row while the tool was still
open. The panel then said "Picked: Part 1" over the Box 1 shape's own properties ("40 x 20 x 30
mm, volume 24000 mm3"), not the part's 23607.301. A face before Fillet does not round its edges
(SolidWorks does). The changelog says "as before".

## 5. F5: a typed size's notice

On the window (`d1`-`d3`), head:
- lbracket-orig, Length 1 60->70: **"Length 1 = 70 mm. Sketch 1 is fully constrained"**. Nothing
  is said of the closing side's top point, which moves 10 mm. It is still not built.
- link-r8-jump, Radius 2 8->10: "... Point 5 moved 72.303294 mm to make room for Radius 2. Fix it
  to hold it."
- channel, Angle 1 100->95: "... Line 7 moved 2.452016 mm to make room for Angle 1."

The rule (sketch.rs comment and changelog): "the notice names what the size is measured from,
where that moved, and every centreline that moved ... a length has nothing it is measured from,
so it names only the centrelines it moved". It is one rule, stated for every kind. The
`model/src/document/sketch.rs` change is a comment only (7 lines). The known-problems line
says plainly that a typed length that moves drawn geometry it does not set (the L bracket's
closing side, 10 mm, Length 1 60 to 70) says nothing, and why. The listing is true. It is a
choice made by the rule's definition: a person who types a length still gets no word of a
corner that moved 10 mm.

## 6. F4: the changelog

- `git diff main 0c4c694f -- CHANGELOG.md` removes 0 lines. Against `main` at the merge
  (71637f48) it also removes 0 lines: no line of `main`'s is lost. The additions are status1's
  section (from the base) and this branch's.
- This branch's section, sentence by sentence: true as I saw it, except:
  - **F2b**: the "Held by ..." sentence of the fields;
  - "Three Undos ... did not reproduce ... (one Undo each, by the field and by the canvas
    label)": I reproduced only the field route, in my first read.
  - 3c (a click's six decimals) is now in the section's known problems ("a click stores the
    place it hit unrounded").
  - F5's line, as above.

## 7. Each repair out, alone, by me (`outs.py`, `outs.sh`, `out-*.diff`, `out-*.log`)

Tests run each time: commands::repair, picking `fillet_and_chamfer...`, visit::tests::repairs,
history::lost_picks, fields::tests, the radial-angle test, section_fields (25 tests).

| Out alone | What fails (of 25) |
| --- | --- |
| F0: the button back to "only where a repair is offered" (`repair_button` from `repair_reference`) | 3: `a_new_pick_is_offered_only_for_a_lost_reference` (286 of 624 cells), `repairs::a_repair_tells_its_order...` (repairs.rs:18, button), `repairs::the_replacement_finishes...` (5 of 13 cells, "Sketch/button=false"). `lost_picks` stays green |
| F1: `General` no longer keeps the advice | 4: the repair table (24 of 624), both `repairs` tests, `lost_picks::a_row_that_loses_its_pick...` (1 of 23 rows: C-on Sketch 5, whose "is gone" comes from the model's `Solid::Invalid`, still `General`) |
| F1, one site's kind (`face_plane.rs:268` back to `BuildError::new`) | **none** (25 passed): while `General` keeps the advice, a site's kind cannot be seen |
| F1, that site back and `General` not keeping | 5: as F1, plus `lost_picks::a_row_deleted_alone...` (C-on Sketch 2 loses its advice) and `lost_picks` 11 of 23 rows. So the site's kind is held, but only in combination with F1 |
| F2: `shown::placement`'s position and `shown::section_offset` to `show_number` | 1: the field table, 16 of 1100 fields |
| F2: the sites themselves back to `show_number` (section 3) | **none** (25 passed), and it compiles |
| F3: the sentence names the row, and the part is not taken as the pick | 1: `fillet_and_chamfer...`, 8 of 16 cells ("Return takes every edge of Hole 1") |

The two `repairs` tests now record a General failure ("The face is gone.") on a sketch and on
a plane and assert the order in the words and the panel, with the button shown. They again
hold "a failed row tells its repair" for a sketch and a plane, and both fail with F0 out and
with F1 out.

## 8. The engine

- `BuildErrorKind` gained `StalePick`.
- `may_be_lost_reference`, `is_size`, `one_of_each_kind`'s guard and `exact.rs:172` each list
  every kind with no catch-all. `feature_refusal`'s `_ => None` is an accessor, unchanged.
- Nothing under `vendor/` (0 diff lines).
- `tools/gate/volumes.sh`: 39 bodies, all as recorded.

## 9. Runs

- Three demos (item 1): 3 passed, 0 did not.
- The touched modules of the app on the head (`head-touched.log`): `commands::repair`,
  `commands::picking`, `visit::tests::repairs`, `history::` (with `lost_picks`), `fields::`,
  `refresh::tests::drafts`, `inspect_view::`: **98 passed, 0 failed** (607.66 s).
- Model (`model-files.log`): opens_as_main 3 passed, sketch_file_roundtrip 7 passed,
  sketch_motion_advice 1 passed.
- Repairs out (section 7): six builds, each of the 25 tests.
- `tools/gate/volumes.sh`: 39 bodies compared, 0 not compared, all as recorded; 300.9 s CPU; EXIT 0 (`volumes.log`).
- **Relied on, not run by me:** the engineer's 34 demos and the model's and the engine's whole
  crates (1277 passed).
- **The app's whole crate was not run on this head**, by the architect's instruction; it is to
  be run on the head that merges `status1`'s last.

## Findings, worst first

**F2b (a false sentence; a ruling not met).** The field sites outside a row kind's builder are
not held. Put them back to `show_number` at the sites themselves (`f2-sites-back.diff`: refresh.rs
placement x2, radial From end/Angle, flat Hole X/Y/Edge, the guide's From end; replies.rs Hole
X/Y; dimensions.rs U/V; inspect_view.rs Offset). It compiles and all 25 field tests pass
(`f2-sites-back.log`). N-166 (3) asked for "must not compile or must fail cells". The changelog's
"Held by ... each made by a function of its own that the table calls" holds for the `shown`
functions, not for the fields. The fix the ruling names: a field's text is a type only
`field_number` makes, or a table that reads the fields of real panels. No wrong number shows
today.

**Minor (code, no wrong result).** A lost pick that the model reports as `Solid::Invalid` ("…:
X is gone.", attachment.rs:405, planes.rs:245) and the engine's "has more than one plane", "no
longer has a cylindrical axis", "no longer parallel" and "The hole axis no longer meets the body"
stay `General`. They keep the advice only through "not known". The kind of one site
(face_plane.rs:268) is held by `lost_picks` only once `General` stops keeping the advice; on its
own its removal fails nothing.

**Minor (`main`'s answer, kept, listed as asked).** A `General` failure that is not a lost
reference still advises a pick that would not help. On a 40 x 20 x 30 box, Fillet r 10 says the
kernel's "fillet runs into a neighbouring face ... try a smaller size ... Press Use Pick, then
click the new edges". The frozen build says the same.

## Not run

- The app's whole crate (by instruction); the 31 other demos; the model's and the engine's
  whole crates (relied on).
- On the window:
  - a rolled-back row's button;
  - a midway plane;
  - a failed sketch on a base plane;
  - finishing the C-on repair with a click on a new face;
  - a face that has split;
  - a cancelled build;
  - a refusal (TimedOut);
  - the dimension Value field's digits for a value the solver wrote.
- The Undo case by a double-click on a canvas label (the changelog claims it; I did the field
  route in my first read).
- v0.15 with F0 out (the unit tests failing were taken as enough).
