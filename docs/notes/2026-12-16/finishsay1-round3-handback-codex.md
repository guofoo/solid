# finishsay1, round 3: the Codex engineer's hand-back, 2026-12-16 (12:36)

The engineer's last message, kept as it came (head `2c3904e7`, nine commits on `8facdb90`). Its evidence (run ledger, take-out outputs, window scripts and readings) stays in
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/finishsay1/stage5/`, which a reboot clears.

---

# finishsay1 round 3 · N-415

**All four BT reproductions passed on `2c3904e757976c84f24fbb784644f3a86624c183`.** The saved files hold the corrections. The two sweeps still display 360, with different construction words and volumes. Both Sketch on Face directions retain the next step. All requested final runs passed, including 34 demos.

Local commits on `finishsay1`, in order, were `a42a9a1d` (red tables), `899d9b6e` (failed support and names), `f5b88022` (editable Properties numbers), `abf1d67c` (name budgets), `dcb0a0e5` (edit tracking), `d6c9a1da` (construction words and changelog), `c0f7e408` (tree height and refresh tests), `27c7e983` (repeat outline solves) and `2c3904e7` (pattern, From Pick and Save expectations).

## What failed and what changed

**1 · N(c).** `fields.rs::commit_field` inferred untouched from equality with the displayed string. Rounding and flooring let a correction satisfy that comparison. `actions.rs` and `panel_text.rs` now remember edits on the bound control. The remote input path also records a handled replacement when identical text generates no Changed action. Return, blur, Save, deferred input and worker handoffs use that fact. Rebinding, completing the edit or Escape clears it. Focus and selection alone write nothing.

A repeated solve of an already satisfied constrained outline could move coordinates in the last digits or refuse a corner. The synchronous and worker paths remember the last successfully applied outline target by document identity, revision, owner, field and parsed value. Repeating that request says “Outline unchanged”. A different numeric target still goes through. The changelog explains retyping and the six-decimal storage of From end and Angle for a cylinder Hole.

**2 · N(d).** `PatternKind::step` and the picked-axis builder divide a full circle by the count and a shorter sweep by count minus one. The receipt had only the rounded number. `fields.rs::construction` and `sweep_note` now use the stored values. The controlling receipt, caption beside the tree button and Properties heading share the words. This covers world and picked axes and repeated features. Keeping the caption beside the button preserves row height.

Three copies of the 60 × 10 × 40 box at X 100 about Y gave these results at creation and edit.

| Input | Reading and construction | Size in mm | Volume in mm³ |
|---|---|---|---|
| 359.9999996 | 360 degrees (stops short) | 260 × 10 × 40 | 48000 |
| 360 | 360 degrees (full circle) | 212.321 × 10 × 245.167 | 72000 |
| 360.0000004 | Refused, “at most 360 degrees” | No creation, edit retained 180 | — |
| 359.999999 | 359.999999 degrees | 260 × 10 × 40 | 48000 |
| 120 | 120 degrees | 212.321 × 10 × 142.583 | 72000 |

The short sweep places the last copy at the endpoint, almost on the first. A full circle distributes all three around it. Other thresholds found in the mapped builders were as follows.

- Revolve at 359.9999996 and 360 reads 360 with “partial turn” and “full turn”. Both measured 28 × 5 × 28, approximately 1508 and exactly built 1507.964 mm³ respectively.
- Draft at ±0.0000009 and zero reads 0 with “positive draft”, “negative draft” and “no draft”. The 4 × 5 × 10 builds gave about 200, about 200 and 200 mm³.
- Cone with base radius 10 and height 20 reads top radius 0 at 0.0000009 and zero, with “flat top” and “pointed”. Volumes were about 2100 and 2094.395 mm³. At 9.9999996, 10 and 10.0000004 it reads 10 with “narrows”, “cylindrical” and “widens”. Volumes were 6283.185, 6283.185 and 6283.186 mm³. All five sizes read 20 × 20 × 20.
- Count takes integers 2–200. Linear spacing under 0.000001 mm and circular steps under 0.000001 degrees are refused. These limits do not admit a second arrangement below the threshold. I did not exhaust kernel tolerances or every continuous change of size.

**N(a).** `dimensions.rs` used the computed formatter for editable point coordinates and circle diameter. Both now use `field_number`, giving “Point 1 at (2.123457, -20)” and “Circle 1, diameter 2.123457 mm”. Computed line lengths and drawing previews keep their previous precision.

**3 · F.** `finish.rs::built_input` shared a failure with tools that do not ask for another face. `finish/support.rs` now gives the armed picker its own failure with the shared prompt. At 760 both orders on the overlapping outlines gave the whole bar below. A flat pick after widening opened Sketch 7. Both saved files contained Box 1, Sketch 6, Extrude 1 and Sketch 7.

> The selected body could not be built: Cannot build this sketch because two outlines overlap. Click a flat face or a plane to start a sketch on it. Extrude 1 failed. Cannot build this sketch because two outlines overlap. Nothing of Part 2 is shown

**4 · F.** The three-line cap cut the tail after two copies of the long name. All named support directions use `refresh.rs::direction_name` beside `STATUS_CUT`. It keeps the first and last 19 + 7 characters for repeated names, 33 + 13 for curved faces and edges, and 25 + 10 otherwise, with an ellipsis in the middle. These budgets apply even on wide bars. At 483 and 760 the 118-character name gave the following.

> The housing that ho…g plate is hidden. Show The housing that ho…g plate, then press Sketch on Face and click a flat face.

Both files retained the full part name and `visible=false` when hidden. Show cancelled the tool. Following BT after widening, clicking selected the front of Box 1 and pressing Sketch on Face opened Sketch 1, present in both saves. The first-read replay also followed the stated order of re-press then click.

## Tables and take-outs

The first commit ran against unchanged `8facdb90` production code. All six tests failed on content. Counts below are cells.

| Table | Cells | Red initially | Red finally |
|---|---:|---:|---:|
| Field exits and Save | 2277 | 1518 | 0 |
| Circular creation and edit | 10 | 4 | 0 |
| Revolve, Draft and Cone edits | 10 | 10 | 0 |
| Point and circle | 18 | 8 | 0 |
| Both support routes | 58 | 2 | 0 |
| Fitted named directions | 192 | 48 | 0 |

The 128 controls of 16 row kinds yielded 253 seeds. Count and the Points summary have no fractional case, and Linear Spacing refused the subfloor seed. The other probes used 2.123456789 and 0.0000009. Direct replacement and replacement via 11 crossed Return, Tab and click-away. Initially 1320 files were wrong and another 198 exits lacked the right answer. All 759 untouched Tab, select-all Return and edited Escape cases preserved bytes. The table drives a laid-out TextInput and focus events, with direct focus transfer for click-away. It reads actual Save bytes against the old snapshot or a separate document edited through `apply_field`. This tests delivery and persistence using the model's own edit semantics.

The Properties table used the eight conversions below plus 2.123456789. The radian case supplied the converted degree value. The two smallest circles were refused with “The outline encloses no usable area”, leaving 16 text comparisons and two refusals. The fit table drew 12 directions with wide names of 20, 56, 72 and 118 characters at 483, 600, 760 and 1320. It checked the whole direction and both ends of the name for hidden, rolled, lost/building/unavailable plane, nested body, both curved descriptions, edge, heading, row and sketch.

Each removal ran alone and was restored. Failure lines were as follows.

- `field_numbers/intent.rs:207` lost 1518 receipts with the comparison alone, but Save still saw the edit flag. Discarding the skipped edit too reproduced 1320 wrong files among 1518 failures. “file correct=false, wanted Position X 2.123457 mm, got []”. Restored, 2277/2277 passed.
- `size/tools/poses.rs:78` failed in 43 cases without the repeated-solve check, including coordinate drift from -14.999999999999853 to -14.999999999999892.
- `bar_answers/support.rs:833` lost four distinctions, both builds ending “over 360 degrees”.
- `dimensions/tests.rs:1879` lost four point readings, including “1in/3 field 8.466667: Point 1 at (8.467, -20)”.
- `bar_answers/support.rs:477` lost both prompts, going straight from “two outlines overlap.” to “Extrude 1 failed.”
- `bar_answers/support.rs:772` lost nine hidden directions, including “is hidden. Show…” at 483 × 56.

## Hidden files and earlier examples

On the final build, direct replacement and replacement via 11 both saved Length 1 from 19.987654322 to 19.987654 and Position X from 9e-7 to 0. Eight further Tab and pointer clicks into Position Y saved X from 9e-7 to 0 or 2.123456789 to 2.123457. Circular saves held count 3 and angles 359.9999996 → 360 → 360 and 360 → 359.9999996 → 360, with the sizes and words above.

The turned sketches read positions (10.34909, 3.458193, 3.009075) and (24.846916, -43.036121, -37.446988), rotations (37, 0, 30) and (46.240038, -33.565165, 0). Bracket Y was 10, knob Y 0 and placed Cylinder X 81.34118. Fields and receipts agreed for 0.3in → 7.62, 0.7 in → 17.78, 0.1+0.2 → 0.3, 1in/3 → 8.466667, 1rad → 57.29578, 12.3456789 → 12.345679, 0.000001 → 0.000001 and 0.0000009 → 0. Show and Roll Forward followed by re-press and pick opened Sketch 1 and Sketch 3 on both routes. Use Pick repaired Plane 1 and a row click opened Sketch 2. Its stale building message remains for lateanswer1.

## Runs

All Cargo runs exported `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. Seconds came from `date`. Full commands and times are in `stage5/runs.tsv` beside this report. T means `cargo test --release --offline -p solid --`. The final groups were

- B — `cargo build --release --offline -p solid -p solid-remote-client`
- G — T `tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::`
- A — T `bar_answers:: bar_fit:: bar_history:: finish::`
- N — T `fields:: measurement:: mass_properties:: edit_gate:: deferred_input:: patterns:: dimensions:: dimension_edit:: inspect_view:: visit:: sketch_ui:: sketch_tools:: refresh::`
- E — T `actions:: close_prompt:: commands:: disk:: export:: extrusion_ends:: feature_dimensions:: features:: field_choices:: file_commands:: panel_text:: part_sketch:: replies:: save_hand:: sections:: working_files:: sketch_copies::` from the field-door search and related callers.

| Final command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| B | 0 | — | — | — | 4 |
| G | 0 | 39 | 0 | 0 | 149 |
| T field_numbers:: | 0 | 2 | 0 | 0 | 1077 |
| A | 0 | 152 | 0 | 0 | 463 |
| E | 0 | 255 | 0 | 0 | 128 |
| N | 0 | 825 | 0 | 0 | 8398 |
| tools/gate/demos.sh | 0 | 34 | 0 | 0 | 940 |
| python3 stage5/windows/round5.py | 0 | 10 | 0 | 0 | 14 |
| python3 stage5/windows/round4.py | 0 | 10 | 0 | 0 | 154 |
| T what_was_typed --nocapture restored | 0 | 1 | 0 | 0 | 46 |
| B restored | 0 | — | — | — | 1 |
| python3 stage5/windows/movefocus.py | 0 | 8 | 0 | 0 | 16 |

Earlier runs and removals use the command keys in the ledger. P/F/I means passed, failed and ignored. Commas separate runs in order.

| Command or ledger key | Exit | P/F/I | Seconds |
|---|---|---|---|
| intent0, intent1 | 101 each | 0/1/0 each | 22, 27 |
| red1, red2, red3, red | 101 each | 0/4/0, 0/2/0, 0/1/0, 0/6/0 | 71, 16, 19, 99 |
| words1, edit1 | 101 each | 2/1/0, 1/1/0 | 115, 60 |
| edit2, choice1 | 0 each | 5/0/0, 18/0/0 | 1502, 42 |
| B, bt, windows, G | 0 each | —, 10/0/0, 10/0/0, 39/0/0 | 7, 23, 330, 98 |
| demos, E, A | 1, 101, 101 | 33/1/0, 254/1/0, 150/2/0 | 1952, 153, 573 |
| retry, demo21, B | 0 each | 3/0/0, 1/0/0, — | 15, 90, 1 |
| N, retry2 | 101, 0 | 812/13/0, 12/0/0 | 13735, 194 |
| out-typed, out-solve, out-sweep, out-point, out-prompt, out-name, drop-typed | 101 each | 0/1/0 each | 35, 14, 19, 10, 107, 7, 39 |

Early setup failures exposed stale Save state and an invalid torus seed. Intermediate failures exposed name budgets, a synthetic edit missing its change event, old untouched versus retyped expectations, outline drift and stale construction expectations. The second tree line broke v0.21. Moving the label beside the button fixed it without changing that demo.

Only expected text changed in demos. Under N(d), `v0.7.sh:535` adds “ (full circle)” after “over 360 degrees” and `v0.11.sh:474` adds it after “5 copies of Cut 1”. Save's `cells.txt:177–178` adds “, over 360 degrees (full circle)” after “about the picked axis” in Circular axis and axis-count Escape, counts 6 and 4.

No model or model fixture changed, so I did not run the model crate. I left the whole app and volumes to the architect. No engine or vendor edits, late-answer repair, hide-notice repair or push. All 48 private replay windows used whole JSON readings and typed readback, ended by remote quit and were confirmed gone by pgrep. The demo gate passed separately. No work remains running. `git status --short` and `git diff --check 8facdb90..HEAD` were empty.