# Review BT, second read of `finishsay1` (round 3 at `2c3904e7`): the Codex reviewer's report, 2026-12-16, 12:37 to 14:08

The reviewer's last message, kept as it came (the Codex reviewer of the first read, who wrote none of the code). The windows of its three findings (readings, saved files as `.solid.unchecked`), its scripts and its run ledger are in
`review-bt-evidence-second/`; the other 109 windows' folders, the frames and its private build stay in the session folder
`/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-finishsay1/round3/`, which a reboot clears.

---

Not clean

**Loss of a stored value and a wrong part, an ambiguous number in a receipt, and an ambiguous Sketch on Face direction.** Review BT, round 3, `finishsay1` at `2c3904e7`. The first finding alone blocks N-101.

## Findings

1. **A delete that removes nothing changes the part.** Start with a 60 × 10 × 40 mm box at X = 100. Make a Circular Pattern of 3 about world Y through the origin over 359.9999996°. Select the pattern, wait for 48,000 mm³ and Save. Angle reads `360` and Properties says “Circular Pattern (stops short)”. Click Angle, press Cmd+A, Left, Backspace. The caret is at the start, and the field still reads `360`. Return, Save. The bar says “Angle 360 degrees (full circle)”. The file now holds 360 and Properties reports **72,000 mm³**. Right and Delete at the other end does the same. Both also reproduce with Tab, a click into Count or direct Save. On `main` both Return cases preserved 359.9999996, 48,000 mm³ and identical bytes.

   I expected no write. Left or Right alone preserved the file. Backspace at the start also changed Length 1 from 19.987654322 to 19.987654, X from 9e-7 to 0 and Diameter 1 on a 64-circle sketch from 2.123456789 to 2.123457. Main preserved Length and X. An empty remote insertion at 0..0 changed the angle only on the branch. See `round3/doorangleleftBackReturnKey/` and its `main-` counterpart, especially `pending.json`, `pre.solid` and `post.solid`.

   Makepad can emit `Changed` for an empty deletion. `app/src/panel_text.rs:235–245` accepts any handled replacement or Changed event as an edit. Track whether the operation inserted text or replaced a nonempty range. A genuine replacement with identical characters must still count.

2. **The bar loses the distinction between the two sweeps.** Repeat the pattern twice, once at 359.9999996 and once at 360. Name the source “Front axle mounting plate on the right hand side of the bracket supporting the upper bearings and the cover of the main housing under the outer casing”. After creation, resize to 483 points. Both receipts end “about Y through the world origin, over 360 degrees…”. The files hold the two different angles. Top view shows two distinct footprints versus three, at 48,000 versus 72,000 mm³. Main ends “over 359.9999996…” versus “over 360 degrees”. Appending “ of the truck” reproduces at 517 points. See `round3/closebarTrue0/`, `closebarFalse0/` and `verifybars.txt`.

   The caption and Properties stay correct. The receipt itself must distinguish the constructions under N (d). `app/src/patterns.rs:219–222` puts the qualifying words last. Give them room by shortening the source first. The changelog overstates both this guarantee and preservation of untouched values.

3. **Two hidden parts get the same instruction.** In `round3/collisionnew.solid`, Box 1 and Box 2 belong to “The housing that holds the motor mounting plate” and “The housing that holds the long bearing plate”. Both are hidden. Press Sketch on Face and click either row. At 483, 760 and 1320 points, in either order, both answer “The housing that ho…g plate is hidden. Show The housing that ho…g plate, then press Sketch on Face and click a flat face.”

   At 483 both headings read “The housing that holds t…” and Properties says nothing is selected. After asking for Box 2, I dismissed the picker, showed the first matching heading, pressed Sketch on Face again, widened, used Front and Fit, clicked the face and saved. `collisionnew483True/after.solid` has Box 2 hidden and Sketch 1 attached to “the front of Box 1”, item 1. I made that choice manually. The new direction gives no way to distinguish the two headings. Keep a unique cue such as the child row when `refresh.rs:31` produces a collision. Main also has indistinguishable headings and permits the same manual pick. Its generic prompts give no Show instruction. I count only the new ambiguous instruction against the branch.

## What held

- The four original cases passed on replay. Typing 11 then the displayed value before Return saved Length 19.987654 and X 0. With Box 1 as source the creation and edit receipts, captions and headings distinguished “stops short” and “full circle”. The files kept 359.9999996 and 360. At 483, 600, 760 and 1320, both routes on failed Extrude 1 said “The selected body could not be built: Cannot build this sketch because two outlines overlap. Click a flat face or a plane to start a sketch on it.” The step survived before the remaining notices. All eight follow-ups saved Sketch 7 after widening as needed. The original 121-character heading shortened to “The housing that ho…g plate”. Both routes at 483 and 760 saved Sketch 1 with the full part name intact.
- Focus, selection, mouse selection drag, arrows and Escape preserved bytes. Actual replacement, one character replaced with itself, and remote replacement counted. Editing to 11 then using in-field Undo back to the displayed digits counted as touched. Escape cancelled. A private widget test passed paste, cut and paste, identical paste and typing, composition updates, composition then Escape, and range replacement. Two edits before one Save kept X 2.123457 and Y 3.987654. Rebinding left Box 2 at 2.123456711. Undo of an added row and confirmed New showed no stale edit. Immediate Save, a second diameter of 2.876543211 and Escape worked on the large sketch.
- Repeating 20 as 20, 20.0 or 2e1 said “Outline unchanged”. 0.7874in said “Updated outline” and saved 19.999959999999998. The file distinguished 20.0000004 from 20. Reapplying 20 worked after Undo, changing a point, dragging it and changing Length to 32. Changing height to 30 left width 20. Moving the supporting box to X = 25 and reapplying 4.12345678 updated the outline, with a solved corner at 4.123456779987194.
- Properties showed “Point 1 at (2.123457, -20)” and “Circle 1, diameter 2.123457 mm” for 2.123456789. Revolve distinguished partial and full turns and refused 360.0000004. Draft distinguished ±0.0000009 and zero. Cone distinguished a flat top, point, narrowing, cylinder and widening across 0 and 10. At 1320, 760 and 483 a long pattern row kept the construction on the same line beside the shortened button. Hover and Undo/Redo gave no competing angle. Both changed Save cells and the two changed demo lines gained “(full circle)”. The suggested export name comes from the document path. Measure gave distances of 140 and 101.244 mm for my two pairs of picks and left both files byte-identical. Wide glyphs, emoji, existing ellipses and names at and around the shortening limits kept the next step.
- Bracket Y read 10, knob Y 0, turned sketch Z rotation 30 and automatically placed cylinder X 81.34118. The eight inputs 0.3in, 0.7 in, 0.1+0.2, 1in/3, 1rad, 12.3456789, 0.000001 and 0.0000009 read 7.62, 17.78, 0.3, 8.466667, 57.29578, 12.345679, 0.000001 and 0. The file retained precision including 7.619999999999999 and 9e-7. Show and Roll Forward reached Finish Sketch in both orders. Untouched outline, dimension and position checks were byte-equal, including 1.12345612 beside 1.12345624.

## Shared with main

I used the private release build of `9e8a4efe`. Its app, crates, vendor, Cargo manifest and lockfile had no diff from main `e8a43d99`.

- On `v034-shaft.solid`, edit Sketch 2, Revolve Cut, Horizontal axis. Both builds say “Cut 1 cuts 360 degrees about Horizontal axis. Change Angle or Axis on the right”. Parent Properties says “Cut of 2 bodies”. The branch qualifies the child and edited receipt. Both builds also omit the construction when a cone top radius of 10.0000004 is followed by a refused −1 and the bar says “it stays 10”.
- An additional threshold is cylinder bore separation. Spacings 0.0001496 and 0.0001504 mm both show 0.00015 and save distinctly. The count and notice distinguish 2 of 3 holes cut from 3 of 3 on both builds. The branch at exactly 0.00015 left out copy 3. Main retained the preceding 0.0001504 on retyping its display. I found no further split around a 60 mm box spacing or 40 mm drill depth at ±0.0000004.

## What the tables prove

The 2,277 exits use laid-out TextInputs in a windowless tree. The test selects programmatically, sends text and key events and simulates focus transfer. Click goes to the viewport and Tab to Name. It checks initial widget text, recorded receipt prefixes for edits, then Save and actual disk bytes against a serialized seed or a second document edited by the same `apply_field`. It covers 128 controls, 253 seeds and nine exits each. Count and Points use current text only. Subfloor linear spacing is refused and skipped. The seed check searches the whole JSON. Shared edit errors, empty deletes, owner changes and final bar clipping can escape.

The 192 directions draw 12 constructed obstacles at four name lengths and four widths. They compare fitted text with the same generated answer and check both name ends and the expected ending. They do not pick, follow, check uniqueness or include the failed body with its notices. That failure has separate coverage in the 58 support cells.

## Runs and take-outs

All Cargo and gate runs used four build jobs and four test threads, offline and release. Times are whole seconds from `date`. T means `cargo test --release --offline -p solid --`. Counts are passed/failed/ignored. The private test and removals also used `--nocapture`. The private archive had its own target. I applied and reversed each removal alone and verified restoration. All expected failures were content assertions.

| Command or T filter | Exit | P/F/I | Seconds | Evidence |
|---|---:|---:|---:|---|
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | — | 0 | Cached |
| T `field_numbers::` | 0 | 2/0/0 | 1315 | |
| T `bar_answers:: bar_fit:: bar_history:: finish::` | 0 | 152/0/0 | 630 | |
| T `fields:: panel_text:: patterns:: dimensions:: dimension_edit:: deferred_input:: edit_gate::` | 0 | 247/0/0 | 988 | |
| T `tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines::` | 0 | 39/0/0 | 95 | |
| `tools/gate/demos.sh` | 0 | 29/0/— | 1044 | First read’s set including v0.7, v0.11 and v0.21 |
| T `review_bt_clipboard_and_composition` | 0 | 1/0/0 | 12 | Private test |
| T `what_was_typed` | 101 | 0/1/0 | 405 | intent.rs:207, 1,518 missing receipts, zero wrong files because Save still saw the edit |
| T `what_was_typed` with edit flag also cleared | 101 | 0/1/0 | 126 | intent.rs:207, 1,320 wrong files |
| T `a_straight_offset_follows` | 101 | 0/1/0 | 18 | poses.rs:78,111, 43/70 drifted, including −14.999999999999853 to −14.999999999999892 |
| T `sweep_words_identify` | 101 | 0/1/0 | 24 | support.rs:833, 4/10 lost the sweep words |
| T `picked_point_and_circle` | 101 | 0/1/0 | 10 | dimensions/tests.rs:1879, 4/18 including 8.467 beside 8.466667 |
| T `supports_on_both_routes` | 101 | 0/1/0 | 126 | support.rs:477, 2/58 jumped from overlap to “Extrude 1 failed” |
| T `every_named_direction` | 101 | 0/1/0 | 22 | support.rs:772, 9/192 including “is hidden. Show…” |

## Limits and end state

[Run ledger](/private/tmp/claude-501/s/283008210176/scratchpad/codex/review-finishsay1/round3/runs.tsv) includes the full commands, demo list and private scripts. I read complete `json=1` nodes, checked replacements before Return, compared saved files and inspected hidden-window frames. Two initial 760-point follow-ups missed the face, one changing Blind to Mid Plane on a disposable copy. I reran on fresh copies. The first name and threshold scripts exited 1 over old-format headings, multibyte ranges and a missing fixture. I reran with version 27, UTF-8 byte ranges and the generated fixture.

I did not use physical keys, the system clipboard, a native IME, selected-text drag-and-drop or export panels. I did not force a revision-free support callback or prove exact worker timing, exhaust all thresholds or glyphs, or repeat the first read’s entire field, notice and obstacle matrices. I inspected the Save cells without running the full Save table. I did not run whole crates, volumes, the full demo set or the merged head.

All 172 private windows, including 32 main comparisons, received remote `quit`, exited 0 and were confirmed gone with `pgrep`. Gate windows were managed separately by the unchanged scripts. The nine commits touched only the app, changelog and two demos. No worktree edits or commits. `git diff --check` passed, `git status --short` was empty and no review job remained.