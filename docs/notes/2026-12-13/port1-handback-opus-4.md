# `port1`, round 4 (N-304): the engineer's hand-back at the measurement (Opus), 2026-12-13, 20:21

Saved by the architect from the engineer's message. The round's message is
`port1-round4-message.md`. Head `3890547f`. What followed: decision N-310 and
`port1-round4-part2-message.md`. The engineer's files are in the session's scratch folder
under `port1/r4/` (the body table's log `runs/bodies.log`, the windows' logs).

---

port1, round 4 (N-304): handed back at the measurement, as the message asks. **The body table shows no difference from the tag.** All 2,064 results have the tag's state and the tag's words. Every field of every result is identical to e579e635's, so the change moves no body in the table.

Head: `3890547f` on `port1`. The commits are `a4f50732` (merge of main d19cf70b), `2a890e17` (the change) and `3890547f` (the table and the door's cells). The worktree is clean, makepad is still at 57c69fb07, and no window is left running.

## Before you rule

- **`2a890e17` alone does not build its app tests.** It declares the `door_tests` module, but that module's file only arrives in `3890547f`. Every narrow run was on `3890547f`, so this is not a failing test, but the two commits only build their app tests together.
- **The door's form differs from the tag on f1c.**
  - The tag (frozen v0.34.3 window): Edit Sketch, Finish Sketch, Extrude makes the feature, which then fails: "Extrude 1 failed. Two sides of the outline overlap. Nothing of Part 1 is shown".
  - The head refuses at the press with the hint's words, "Two sides of the outline overlap.", and adds nothing.
  - The press has to refuse: if the feature were made, it would be "in the document", and on the head it would then build. Through the model with no door (`Document::extrude`), f1c's stored pose builds 1466.67 mm3 with the tag's tests, where the tag fails. That is your "other side", but it is reachable only through a model call. No file holds it (f1c has no saved Extrude), and none of the 2,064 results reaches it.
- **On the flat sliver 2500 × 2e-7, the tag's window takes Extrude** and builds about 0.005 mm3. The head refuses at the press with "A path needs at least three different corners", as N-245 and N-280 ruled for slivers.
- **The hint says "Extrude will refuse this sketch" over a sketch whose feature exists and builds.** This is on the tab of 500, the tab of 15,000 and the notch of 6,000, and it is true of the hint as ruled (it judges at the zero, as the door does). Whether a used sketch should show it is yours to rule.

## 1. Every place a feature's build is judged at the zero, by kind of caller

**Built by the tag's tests (`Judge::AsRead`) after the change:**
- `Profile::sketch_cancellable` / `sketch()`: mesh_engine.rs:743 (the Extrude and Cut build that the display worker, history, nested worker, export and the volumes all go through), sweep.rs:176, sections.rs:239 (Loft), exact/recipe.rs:294/314/321/330/362/432, and `material_sides`.
- `simple_outlines`, through `lobes_judged`: `touching_groups` (mesh_boolean.rs:28/31), recipe.rs:292, `revolve_sketch` (revolve.rs:49), and the Loft build's `check_sections`.
- `Outline::shape`: recipe.rs:105/279/280/439 and revolve.rs:82.
- `contour`: revolve.rs:55/94.
- `anchored_contour(.., AsRead)`: in `sketch_cancellable` and at revolve.rs:90.
- `retraces(AsRead)`, inside `contour_judged`.
- `validate_built`: a new `ReferenceSketch::built_profile`, used by the features built from a sketch's projected references on a face (bindings/sketch.rs:91), and a new `validate_built_loft_sections` (exact loft, recipe.rs:424).
- The reader keeps `validate_stored` (AsRead since N-280): model sketch.rs:516 for a stored solve, and loops.rs:104.

**A command's acceptance of a new feature, at the zero:**
- `check_buildable_outlines` is now the tag's check to the letter, followed by the new `Profile::refused_at_zero_alone`. It is reached through the model's `sketch_buildable`:
  - app sketch_inputs.rs:55, any feature pressed in an open sketch;
  - revolve_axis/editor.rs:25;
  - dimensions.rs:445.
- The new `Document::sketch_door` (the zero-alone refusal) is asked by:
  - app features.rs `make_feature_at_depth`: Extrude, Extrude Cut, Revolve and Revolve Cut on a selected sketch;
  - app sections.rs `section_job`: Sweep's profile and Loft's sections.
- `validate_loft_sections` (model sections.rs:105, the Loft command) stays at the zero.
- The words: the zero refuses only where the tag's tests would build, and it refuses in the at-zero build's words, which the hint says first. Where the tag's tests refuse too, the feature is made and its build says why, as on the tag.

**Gestures, at the zero:**
- `Outline::validate`, called from:
  - model sketch.rs:516 (every edit, drag, tie and typed side) and :547 (the settle);
  - loops.rs:104;
  - app features.rs:602;
  - sketch_tools.rs:165 and :585;
  - next.rs:179 and :340;
  - tangent.rs:49.
- `ReferenceSketch::profile`: references.rs:565 (repick) and bindings/sketch.rs:50/76 (the sketch on a face while it is drawn).
- The solver's `check_endpoints` on edits.

**A hint in the sketch, at the zero:**
- `overlap_reason`: `extrude_warning`, which features.rs:304, combine.rs:18 and dimensions.rs:446 call; sketch_ui.rs:144.
- `mesh_profile`: the sketch's fill and area.

**Neither:** `unfinished_lines` uses the corners test as read (unchanged since N-280).

**No door:** Rib (an open path), Hole (points), and the model's own `extrude`, `revolve`, `sweep` and `loft` calls. The app holds the door for those.

## 2. The change

Commit `2a890e17`. `read_as_tag` now expects the slivers and the lobes to build as on the tag (0.005, 3e-5 and 500.00000005 mm3) and to be refused at the door in the hint's words. `fallback_at_open` now expects f1c to be refused at the door ("Two sides of the outline overlap.") instead of failing its build.

## 3. The table that holds the class

Commit `3890547f`. `crates/model/tests/builds_as_tag.rs` has seven tag-made documents in `crates/model/tests/builds-as-tag/`:
- review AQ's tab of 500, tab of 15,000 and notch of 6,000;
- the two slivers and the 1000 control, the flat files each opened in the tag's window, extruded and saved there;
- the lobes (the read-as-tag lobes fixture, extruded and saved in the tag's window).

Each row asserts the tag's bytes, the display worker's final answer (approximate, the tag's words, the tag's volume to six places), the hand figure for the whole-size parts, and the hint. The tag's values were recorded with the frozen v0.34.3 window (all seven saved to the same bytes on both programs) and with the tag's source on the old platform:

| Document | Tag's volume (mm3) | Approximate because | Hand figure |
| --- | --- | --- | --- |
| tab of 500 | 500.0000000625 | a sketch detail is smaller than the exact surface tolerance | 500.000000025 |
| tab of 15,000 | 15000.000003 | same | 15000.00000005 |
| notch of 6,000 | 6000.0000004 | same | 5999.99999998 |
| flat 2500 | 0.005 | same | — |
| flat 200 | 3e-5 | same | — |
| flat 1000 (control) | 0.0011 | same | — |
| lobes | 500.00000005 | an outline crosses itself | — |

The head's window shows the same lines for all seven, on the final binary.

The door's cells:
- `features::door_tests`: f1c and flat 2500, opened, then Edit Sketch, Finish Sketch and Extrude or Revolve, and Extrude pressed in the open sketch. Each is refused in the hint's words and the document is unchanged.
- `close_tests::n304_the_tab_of_eight_typed_sizes_is_refused_at_the_close`: "Outline 1: Two sides of the outline overlap.", with no outline added.

The seven parts lie outside opens_as_main's folders. With them staged, `every_tracked_part_round_trips` passes: 393 product files, 889 older files, 0 failed (4 s).

**Rule-outs:**
- Build put back at the zero: builds_as_tag fails 6 of 7 rows, each in the words of its own check (overlap on the three parts, corners on the two slivers, "the outline crosses itself" on the lobes). read_as_tag fails 3 of 5.
- Door taken out: door_tests fails on every Extrude cell (Created Extrude 1) and every Revolve cell (asked for an axis instead of refusing). fallback_at_open fails on f1c, and read_as_tag fails 3 of 5.
- Gesture check (`validate`) put back to the tag's: the typed-sizes cell fails ("Outline added: 4 horizontal, 4 vertical, 6 length dimension, 1 coincident with the origin").

## 4. The measurement

I ran review AQ's `bodies.rs`, unchanged (the same as its `volnew-used.rs`), on 3890547f as an uncommitted probe: 1,687 jobs, 6510 / 9915 / 62 s real / user / sys, on a load of 25 to 37.

| Input | Results | Exact | Approximate | Failed on both | Differ from tag in state or words | Differ from tag at six places | Differ from e579e635 in any field |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Tag saves | 521 | 438 | 12 | 71 | 0 | 0 | 0 |
| Head resaves | 521 | 438 | 12 | 71 | 0 | 0 | 0 |
| Head edits | 521 | 406 | 25 | 90 | 0 | 0 | 0 |
| Originals | 501 | 418 | 12 | 71 | 0 | 1 | 0 |

The one six-place difference is the one already known: channel-touching-slots item 5, 75788.524 on the tag against 75788.708 here. **No result differs from the tag's state or words in either direction.**

## 5. The designer probe on the tab of 500 (head's window; the tag's for comparison)

- **Extrude 1's depth typed to 20:** taken on both. The body stays, about 15 x 5 x 20 mm, about 1000 mm3.
- **Far corners dragged**, (10,5) to (10,6) and (15,2) to (17,2): on both programs "Point 7 is fully constrained" and "Point 5 is fully constrained". The sketch is fully constrained, nothing moves, and the body stays.
- **Length 1 typed from 10 to 12:**
  - the head refuses: "Line 4 needs two different endpoints. Sketch 1 is fully constrained." This is the endpoint check at the zero, on Line 4, the 5e-10 side. The body stays at about 1000.
  - the tag takes it: "Length 1 = 12 mm", about 17 x 5 x 20, about 1200 mm3.
- **Answer:** a designer can keep the part, change its feature and keep its body on the head, but cannot change the sketch's sizes. No repair was made, as asked.

## Runs (four threads)

| Run | Result | real / user / sys (s) |
| --- | --- | --- |
| Engine, whole crate | 466 passed | 360 / 646 / 37 |
| Model, 17 test files by filter (sketch, sketch_tools, sketch_more, sketch_review, sketch_file_roundtrip, sketch_miss, outlines, opens_as_main, opening_quietly, fallback_at_open, read_as_tag, builds_as_tag, sweep_loft_draft, face_sketch, exact_profiles, volumes, take_sketch_edit) | 208 passed | 396 / 460 / 7 |
| App, filtered (`features::`, `sections::`, `revolve`, `demo_tests`, `combine::`, `dimensions::`, `sketch_ui`, `close_tests::n304`) | 201 passed, 1 ignored | 164 / 225 / 7 |
| Tracked round trip | above | 4 s |
| Body table | above | above |

**Not run:** the model and app whole crates, the comparison (`SOLID_SKETCH_COMPARE`), the demos, the volume gate, the kernel and the facade (no change under `vendor/`), the old platform's suite, and the record's corrections. Also not run:
- per-check rule-outs one at a time (the combined rule-out names each row's check in its failure);
- no test or window probe of the Sweep and Loft door;
- no tag-side `every_tracked_part_round_trips` (the tag scratch tree is not a git checkout; the frozen window's byte-identical saves stand in for it).
