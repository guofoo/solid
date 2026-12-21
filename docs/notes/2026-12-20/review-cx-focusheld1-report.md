# Review CX of `focusheld1` (the focus-keys repair, on the batch `ready10` `8ed0cde8`): the reviewer's report (agy, Gemini Neon), 2026-12-20

Saved by the architect at the hand-back (the task ended 17:41), verbatim. Its table of
windows is beside this note: `review-cx-focusheld1-windows.md`.

---

Not clean

# Review CX: `focusheld1` on `ready10` (`8ed0cde8`, diff `7f21590e..8ed0cde8`)

Worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ` (detached at `8ed0cde8`, `ready9` `7f21590e` + `focusheld1` `d7f0fcaa`).
Review folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-cx/`.
Loss of work: on every route tested (including all findings below and the toolbar Tab stops), every document deletion or edit was restored by `Cmd+Z` (Undo); no permanent loss of work was found. However, four normal-command routes still let stray keys delete bodies, features, or sketches while a field or popup list is open, one changelog sentence is false on this build, and one of the 25 required source-guard tests (`visit::tests::savehand::save_with_work_in_hand`) fails due to this branch.

---

## Findings (most serious first)

### 1. Required guard test `visit::tests::savehand::save_with_work_in_hand` fails (hangs to timeout) due to `focusheld1`

- **Steps / test:** Run the 25 filters of `notes/app-source-guards.txt` (specifically `visit::tests::savehand::save_with_work_in_hand`). The engineer did not run this filter.
- **What happened:** The test runs through `Pick(Copy(Offset), "size")`, then on `Pick(Copy(Offset), "one")` hangs for `GATE_WAIT` (1200 s) and panics at `app/src/visit/tests/savehand.rs:81:9`:
  `waiting for edit and file answers: Selected Circle 1. Enter the signed distance in Size and press Return to offset the chain.`
  Result of the 25-filter run: `136 passed; 1 failed; 0 ignored` (exit `101`, `1228.18s`).
- **Cause:** `focusheld1` changed `app/src/sketch_ui/picking.rs:277` to call `self.give_field_keys(cx, live_id!(sketch_size), Caret::Keep)`. Because `savehand.rs` uses `widget_tree_without_a_window()` and never draws a frame, `sketch_size` is never drawn (`area().is_valid(cx)` is false), so `app.field_keys` stays `Some(...)`. When the test sends `Cmd+S`, `hold_for_field_keys` queues it into `deferred_input.queue`, causing `app.input_is_held()` to remain `true`. `savehand.rs::settle()` loops on `app.input_is_held()` without drawing a frame, so `field_keys_frame` never runs and the test times out.
- **What it should show:** `savehand.rs` (or the harness) should draw the requested frame when `field_keys_waiting()` is true, as the engineer already did in `refresh/tests/field_numbers/intent/operations/visits.rs` and `dimensions/ask_table.rs`, and all 137 tests in the 25-filter guard list should pass.

### 2. Circular Pattern's `"Axis ▾"` button (`choose_circular_axis`) is not guarded: Backspace deletes the selected body (same class as Mirror's `"Plane ▾"`, N-643)

- **Steps a person takes:**
  1. Open `cd2-box.solid`, select `Box 1` (e.g. set Width to 70).
  2. Click `Circular Pattern` on the toolbar. The prompt opens with `"Axis ▾"` (`choose_circular_axis`, `app/src/layout.rs:347`).
  3. Click `"Axis ▾"` (opening the popup list `['X', 'Y', 'Z']`; focus moves to `button Choose pattern axis choose_circular_axis`), **or** reach `"Axis ▾"` by Shift+Tab from `Name`.
  4. Press `Backspace` (or `Delete`).
- **What the window showed:**
  - By mouse press (`px1_circ_axis_btn_pressed`): bar showed `Deleted Part 1 (Box 1). Circular Pattern cancelled`; tree rows dropped from `['Roll Back', 'Part 1', 'Box 1']` to `['Roll Back']`; popup list `['X', 'Y', 'Z']` remained open on screen. `Cmd+Z` brought `Box 1` back (`Undo deletion of Box 1. Selected Box 1`), while Circular Pattern stayed cancelled.
  - By Shift+Tab (`px1_circ_axis_btn_tab`): bar showed `Deleted Part 1 (Box 1). Circular Pattern cancelled`; `Box 1` deleted (`rows: ['Roll Back']`); `Cmd+Z` brought `Box 1` back.
- **What it should show:** Same as Mirror's `"Plane ▾"` (`choose_mirror_plane`): while focus is on `choose_circular_axis` or its list is open, stray keys do nothing to the part and Circular Pattern stays waiting for its axis.
- **Cause:** `app/src/field_choices.rs:318` hardcodes `LIST_BUTTONS: [LiveId; 1] = [live_id!(choose_mirror_plane)]` and omits `choose_circular_axis`, and `tests/focus_held.rs` does not generate `LIST_BUTTONS` from `layout.rs`'s `ButtonOutline` buttons with `"▾"`.

### 3. Leaving a choice field by Return or Tab does not close its open popup list, and while the list is open Backspace deletes the feature or body (falsifies changelog claim)

- **Steps a person takes:**
  - **Circular Pattern Axis (`px3a_circ_param0_ret_bs`, `angle.solid`):** Select `Circular Pattern 1`, click `param0` (Axis) — list `['X', 'Y', 'Z', 'Use Pick']` opens and `param0` has focus. Press `Return`. Focus moves to `canvas 3D view viewport`, **while the list `['X', 'Y', 'Z', 'Use Pick']` stays open**. Press `Backspace`.
  - **Section Plane (`px3b_section_ret_bs`, `px3c_section_click_tab_bs`, `cd2-box.solid`):** Select `Box 1`, click `Section`, click `section_plane` — list `['Front', 'Top', 'Right']` opens. Press `Return` (focus moves to `viewport`) **or** press `Tab` three times (focus moves past `choose_section_plane` and `section_offset` to `check_box Flip section_flip`). The list `['Front', 'Top', 'Right']` remains open. Press `Backspace`.
  - **New Sketch Row Direction (`R06_row_dir_click_o_ret`, `cd2-AtOnce.solid`):** In `Sketch 1` with `Circle 1` outline picked, click `Sketch Row`, click `copy_direction` — list `['X', 'Y', 'Line']` opens. Press `Return`. The Row applies (`Created 1 linked sketch curve`), focus moves to `viewport`, and the list `['X', 'Y', 'Line']` stays open.
- **What the window showed:**
  - On `angle.solid`: `Removed Circular Pattern 1. Shift+Delete removes the whole part` (`rows: ['Roll Back', 'Part 1', 'Box 1']`) while `menus: ['X', 'Y', 'Z', 'Use Pick']` stayed open (`Cmd+Z` brought it back).
  - On `cd2-box.solid` (both after `Return` and after `Tab` to `section_flip`): `Deleted Part 1 (Box 1)` (`rows: ['Roll Back']`) while `menus: ['Front', 'Top', 'Right']` stayed open (`Cmd+Z` brought it back).
- **What it should show:** Committing or tabbing out of a choice field should close its popup list, and while any choice list is open, no stray key should reach the part. This directly falsifies the changelog's sentence: *"While its list is open no key reaches the part, and Escape closes the list."*
- **Cause:** Submitting or leaving a choice field never calls `close_tree_menu`, and commit `e19dd6ae` removed the open-list key hold (`C2`).

### 4. Revolve's axis popup list (`open_revolve_choices`) leaves focus on the viewport: Backspace deletes the sketch while the list is open

- **Steps a person takes:**
  1. Open `cd2-AtOnce.solid`, select `Sketch 1` (which has 3 centrelines; same for any sketch with 0 or >= 2 centrelines).
  2. Click `Revolve` on the toolbar. The popup list `['Line 1', 'Line 2', 'Line 3', 'Vertical axis', 'Horizontal axis']` opens automatically and the bar says `Revolve needs an axis: Sketch 1 has 3 centrelines. Choose one from the list, or Vertical axis or Horizontal axis`.
  3. Press `Backspace` (or `Delete`).
- **What the window showed (`px2_revolve_list`):**
  - Focus remained on `canvas 3D view viewport`.
  - After `Backspace`: bar showed `Deleted Sketch 1. Revolve cancelled`; `Sketch 1` disappeared (`rows: ['Roll Back']`) while the axis popup list remained open on screen. `Cmd+Z` brought `Sketch 1` back.
- **What it should show:** While Revolve's axis choice list is open, stray keys must not delete the sketch or act on the document (only choosing an item or Escape to close/cancel).

### 5. Empty `conflict_name` refused on Return drops key focus to `none`: Backspace deletes the selected body

- **Steps a person takes:**
  1. Open `cd2-box.solid`, select `Box 1`, set Width to 70, replace the file on disk externally, press `Cmd+S`, click `Save Under Another Name`.
  2. `conflict_name` is shown empty with focus. Press `Return` without typing a name.
  3. Bar stays `Enter a new filename or a full path` and `conflict_name` remains shown for typing, **but focus drops to `none`**.
  4. Press `Backspace`.
- **What the window showed (`px6_conflict_empty_return_bs`):**
  - After `Return`: `focus: none`, bar `Enter a new filename or a full path`, `conflict_name` still visible.
  - After `Backspace`: `Deleted Part 1 (Box 1)` (`rows` dropped `Part 1` and `Box 1`). `Cmd+Z` brought `Box 1` back.
- **What it should show:** When `disk/recovery.rs:158-163` refuses an empty name and keeps `conflict_name` open asking `"Enter a new filename or a full path"`, it should give `conflict_name` the keys back via `self.give_field_keys(cx, live_id!(conflict_name), Caret::Keep)`, as `dimensions/ask.rs` and `edit_gate.rs` do on refusal.

*(No findings on inputs unreachable by app commands.)*

---

## Replay of the twelve known fault rows (hidden windows on `8ed0cde8`)

Each row was replayed in hidden windows on the release build of `reviewQ` (`8ed0cde8`) with all nine stray keys (`Backspace`, `Delete`, `F`, `W`, `Q`, `E`, `Cmd+Z`, `Escape`, `Return`, plus `A` on sketch rows). Non-ending strays ran in sequence on one window; `Escape` and `Return` each ran on a clean window of the same setup.

| # | Row (field & route) | Focus before strays | Field after `BS, Del, F, W, Q, E, Cmd+Z` (+`A` in sketch) | `Escape` | `Return` | Document (rows, sizes, selection) |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `conflict_name` — first showing (Box 1 Width 70, save conflict -> Save Under Another Name) | `text_field conflict_name` | `"" -> "" -> "f" -> "fw" -> "fwq" -> "fwqe" -> ""` (Cmd+Z undid field only) | Focus stays `conflict_name`, `""`, doc unchanged | Refused empty (`Enter a new filename or a full path`), focus drops to `none` (see Finding 5) | Box 1 and Width 70 unchanged |
| 2 | `conflict_name` — later showing (Cancel, Cmd+S, Save Under Another Name again) | `text_field conflict_name` | `"" -> "" -> "f" -> "fw" -> "fwq" -> "fwqe" -> ""` | Focus stays `conflict_name`, `""`, doc unchanged | Refused empty, focus drops to `none` (see Finding 5) | Box 1 and Width 70 unchanged |
| 3 | `conflict_name` — click on later showing | `text_field conflict_name` | `"" -> "" -> "f" -> "fw" -> "fwq" -> "fwqe" -> ""` | Focus stays `conflict_name`, `""`, doc unchanged | Refused empty, focus drops to `none` | Box 1 and Width 70 unchanged |
| 4 | `driving_value` — first showing (Box 1 Width 70, dblclick Box 1, click Width label) | `text_field driving_value` (`"70"` selected) | `"70" -> "" -> "" -> "f" -> "fw" -> "fwq" -> "fwqe" -> ""` | Closes inspector, focus -> `viewport` | Commits `"70"`, focus -> `viewport` | Box 1 and Width 70 unchanged |
| 5 | `driving_value` — later showing (Escape, dblclick Box 1, click Width label again) | `text_field driving_value` (`"70"` selected) | `"70" -> "" -> "" -> "f" -> "fw" -> "fwq" -> "fwqe" -> ""` | Closes inspector, focus -> `viewport` | Commits `"70"`, focus -> `viewport` | Box 1 and Width 70 unchanged |
| 6 | `copy_direction` on new Row — click (`cd2-AtOnce`, Circle 1 outline picked) | `text_field copy_direction` (`"X"`, list `['X','Y','Line']` open) | `"X" -> "X" -> "" -> "f" -> "fw" -> "fwq" -> "fwqe" -> "" -> "a"` | Closes list (`menus=[]`), focus stays `copy_direction`, `"X"` | Applies Row (`Created 1 linked sketch curve`), focus -> `viewport`, **list stays open** (Finding 3) | Unchanged by strays & Escape; Return applies Row as expected (except menu stays open) |
| 7 | `copy_direction` on new Row — click twice | `text_field copy_direction` (`"X"`, list closed) | `"X" -> "X" -> "" -> "f" -> "fw" -> "fwq" -> "fwqe" -> "" -> "a"` | Cancels Sketch Row, focus -> `viewport` | Applies Row (`Created 1 linked sketch curve`), focus -> `viewport`, list closed | Unchanged by strays; Escape cancels Row; Return applies Row |
| 8 | `copy_direction` on new Row — Tab from Spacing (`choose_copy_direction` ▾) | `button Choose direction choose_copy_direction` | Field stays `"X"`; all 8 strays do nothing | Focus stays on button, `"X"`, nothing changed | Presses button, opens list `['X','Y','Line']`, focus stays on button | Sketch 1 and Row form unchanged |
| 9 | `section_plane` — click (Box 1 Width 70, Section on) | `text_field section_plane` (`"Front"`, list `['Front','Top','Right']` open) | `"Front" -> "Front" -> "ront" -> "front" -> "fwront" -> "fwqront" -> "fwqeront" -> "ront"` | Closes list (`menus=[]`), focus stays `section_plane`, `"Front"` | Commits `"Front"`, focus -> `viewport`, **list stays open** (Finding 3) | Box 1 and Width 70 unchanged |
| 10 | `section_plane` — Shift+Tab from Offset (`choose_section_plane` ▾) | `button Choose section plane choose_section_plane` | Field stays `"Front"`; all 7 strays do nothing | Focus stays on button, `"Front"`, nothing changed | Presses button, opens list `['Front','Top','Right']`, focus stays on button | Box 1 and Width 70 unchanged |
| 11 | `param0` Circular Pattern Axis — click (`angle.solid`, Count 4) | `text_field param0` (`"Y"`, list `['X','Y','Z','Use Pick']` open) | `"Y" -> "Y" -> "" -> "f" -> "fw" -> "fwq" -> "fwqe" -> ""` | Closes list (`menus=[]`), focus stays `param0`, `"Y"` | Commits `"Y"`, focus -> `viewport`, **list stays open** (Finding 3) | Circular Pattern 1 and Count 4 unchanged |
| 12 | `param0` Circular Pattern Axis — Tab from Name (`choice0` ▾) | `button Choose axis choice0` | Field stays `"Y"`; all 7 strays do nothing | Focus stays on button, `"Y"`, nothing changed | Presses button, opens list `['X','Y','Z','Use Pick']`, focus stays on button | Circular Pattern 1 and Count 4 unchanged |

Also verified in hidden windows: Extrude's End (`param2` by click and `choice2` by mouse press on `tab-500.solid`), Mirror's `"Plane ▾"` (`choose_mirror_plane` pressed on `cd2-box.solid`), and Hole's Depth (`param1`), Kind (`param4`), and Size (`param5`) by click on `hole.solid`: all held strays cleanly.

---

## Put-backs (the eight take-outs)

Each take-out was applied alone, run under the `ps <= 1` guard with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, confirmed red on the named test, and restored with `git checkout -- app/src` with `git status --short` confirmed empty after each.

| Take-out | Repair taken out | Test run | Start | `ps` | Exit | Seconds | Panic location & summary |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A | `field_keys.rs`: `if self.field_drawn(...)` -> `if true` | `tests::focus_held::bar_and_dimension_fields_hold_the_keys` | 2026-12-20 16:49:49 PST | 1 | 101 | 14.83 | `app/src/tests/focus_held.rs:843:5`: `20 rows red: driving_value by Request(DrivingLabel), Driving form, First showing, Body ...` |
| C | `field_choices.rs`: `if self.tree_menu_open(cx)` -> `if false && ...` | `tests::focus_held::choice_fields_of_features_hold_the_keys` | 2026-12-20 16:50:41 PST | 1 | 101 | 35.46 | `app/src/tests/focus_held.rs:843:5`: `12 rows red: param2 by Click, Extrude form, First showing, Body ...` |
| D | `field_choices.rs`: `!focus.is_empty() && CHOICE_BUTTONS` -> `false && ...` | `tests::focus_held::choice_fields_of_features_hold_the_keys` | 2026-12-20 16:51:24 PST | 1 | 101 | 33.55 | `app/src/tests/focus_held.rs:843:5`: `24 rows red: param2 by Button, Extrude form, First showing, Body ...` |
| E | `field_choices.rs`: drop `!focus.is_empty()` guard | `tests::focus_held::with_no_field_for_typing_the_keys_reach_the_part` | 2026-12-20 16:52:08 PST | 1 | 101 | 0.10 | `app/src/tests/focus_held.rs:1014:5`: `assertion left == right failed: Delete with the focus on nothing: Selected Box 1 (left: 1, right: 0)` |
| G | `disk/recovery.rs`: `give_field_keys` -> `field.set_key_focus(cx)` | `tests::sources::a_field_takes_the_keys_in_one_place` | 2026-12-20 16:52:18 PST | 1 | 101 | 0.06 | `app/src/tests/sources.rs:436:5`: `disk/recovery.rs: set_key_focus( (give_field_keys gives a field the keys)` |
| M | `field_choices.rs`: drop `.chain(&LIST_BUTTONS)` | `tests::focus_held::the_mirror_plane_button_holds_the_keys` | 2026-12-20 16:52:26 PST | 1 | 101 | 0.22 | `app/src/tests/focus_held.rs:996:5`: `6 red: Pressed: Backspace changed the document ... Tab: Backspace changed the document ...` |
| F | `tests/focus_held.rs`: remove `Form::Grid` from `FORMS` | `tests::focus_held::every_field_button_and_site_is_held_by_a_shown_row` | 2026-12-20 16:53:07 PST | 1 | 101 | 64.76 | `app/src/tests/focus_held.rs:928:5`: `3 held by no row that was shown and held: choice button choice3 by Button, choice button choice3 by Pressed, choice field param3 by Click` |
| X | `tests/focus_held.rs`: remove `Form::Extrude` from `FORMS` | `tests::focus_held::every_field_button_and_site_is_held_by_a_shown_row` | 2026-12-20 16:54:21 PST | 1 | 101 | 66.60 | `app/src/tests/focus_held.rs:928:5`: `3 held by no row that was shown and held: choice button choice2 by Button, choice button choice2 by Pressed, choice field param2 by Click` |

---

## One step to the side (by name)

1. **Field reached by Shift+Tab, and Tab through a whole panel and round again (`p31_tab_panel`) — RUN, PASS:**
   - Forward Tab from `name` on `Box 1` walked all 80 stops (`name -> param0..2 -> pos_x..z -> rot_x..z -> density -> color0..7 -> toolbar New..Plane -> Roll Back -> shown checkbox -> Part 1 -> Box 1`) and wrapped back to `text_field name` on stop 81.
   - Shift+Tab from `param2` walked `param1 -> param0 -> name`; at each stop `F` typed into the field (`f10`, `70f`, `Box 1f`) and `Backspace` erased in the field with `Box 1` and bar untouched.

2. **Field shown while another prompt is up (`p32_close_prompt_click_field`, `p32_recovery_click_param0`, `p32_close_during_conflict`) — RUN, PASS:**
   - With `close_prompt` up (`rc close`), clicking `param0` gave focus to `param0` and all 7 strays acted only inside `param0` (`70 -> "" -> "fwqe" -> ""`), doc unchanged.
   - With `save_conflict` + `conflict_name` up, clicking `param0` gave focus to `param0` and all 7 strays acted only inside `param0`, doc unchanged.
   - Triggering `rc close` while `conflict_name` was up put `close_prompt` up (`focus: none`); `main.rs`'s close-prompt guard absorbed all 7 strays, doc and fields unchanged.
   - *(Note: open-elsewhere prompt was verified in `tests::focus_held::bar_and_dimension_fields_hold_the_keys`, not in a separate hidden window; listed in "Probes not run".)*

3. **Field after Undo/Redo, after window resize, and after panel hidden and shown again (`p33_undo_redo`, `p33_resize`, `p33_panel_hide_show`) — RUN, PASS:**
   - **Undo & Redo:** After Width `60 -> 70 -> Undo (60) -> Redo (70)`, double-clicking `Box 1` and clicking a dimension label gave `driving_value` focus and held all 7 strays.
   - **Window resize:** Resizing `1280x800 -> 950x700` while `param0` was focused kept focus and held all 7 strays; opening `conflict_name` *after* resize gave it focus and held all 7 strays; resizing back `950x700 -> 1280x800` while `conflict_name` was focused kept focus and held all 7 strays.
   - **Panel hidden & shown again:** Deselecting `Box 1` (properties hidden) and reselecting `Box 1` + clicking `param0`, and toggling `Section` off and on + clicking `section_plane`, both held all 7 strays cleanly.

4. **Twenty of the 330 rows "not shown" in `tests::focus_held` (`p34_hole`, `p34_rowedit`, `p34_linpat_form`, `p34_fillet_form`) — RUN, PASS (4 showable in other forms/configs, all 4 held; 16 genuinely not showable on those forms):**
   Sampled 20 distinct rows across all groups of the 330 "not shown" rows from our `focus_held` run:
   1. `Hole / Body / param2 by Click` — **Showable** on a sketch-point Hole (`hole.solid` shows `param2="2"`). Tested in window `p34_hole`: **held** all 7 strays.
   2. `Hole / Body / param2 by Tab` — Showable on `hole.solid` (same field; not separately tabbed in window).
   3. `Hole / Body / param3 by Click` — **Showable** on `hole.solid` (`param3="Sketch 3"`). Tested in window `p34_hole`: **held** all 7 strays (row caption asynchronously updated `Hole 1` -> `Hole 1 (2 of 2 cut)` as expected).
   4. `Hole / Body / param3 by Tab` — Showable on `hole.solid`.
   5. `Hole / Body / param0 by Button` — **Not showable**: Hole Diameter (`param0`) has no choice button (`choice0` hidden).
   6. `Hole / Body / param0 by Pressed` — **Not showable**: same.
   7. `RowEdit / Sketch / copy_second_count by Click` — **Showable** by ticking `Second direction` on an edited Row (`p34_rowedit` on `cd2-three.solid`): **held** all 7 strays.
   8. `RowEdit / Sketch / copy_second_spacing by Click` — **Showable** by ticking `Second direction` on an edited Row (`p34_rowedit`): **held** all 7 strays.
   9. `RowEdit / Sketch / copy_direction by Button` — **Not showable**: `sketch_copies/panel.rs:65` hides `choose_copy_direction` when editing an existing Row.
   10. `RowEdit / Sketch / copy_direction by Pressed` — **Not showable**: same.
   11. `Row / Sketch / copy_second_count by Click` — Not shown on 1D Row unless `Second direction` is ticked (which is `RowGrid`, where it is shown and held).
   12. `Row / Sketch / copy_second_spacing by Tab` — Same (covered by `RowGrid`).
   13. `Fillet / Body / feature_pick_count by Click` — **Not showable** on Fillet (`p34_fillet_form` confirmed only `feature_pick_value` is shown). On Linear Pattern (`p34_linpat_form`), `feature_pick_count` IS shown and **held** all 7 strays.
   14. `Fillet / Nothing / feature_pick_count by Tab` — **Not showable** on Fillet.
   15. `Extrude / Body / param0 by Button` — **Not showable**: Extrude Depth (`param0`) is numeric, no `choice0`.
   16. `Extrude / Body / param1 by Pressed` — **Not showable**: Extrude Draft (`param1`) is numeric, no `choice1`.
   17. `Linear / Body / param1 by Button` — **Not showable**: Linear Pattern Spacing (`param1`) is numeric, no `choice1`.
   18. `Grid / Body / param4 by Pressed` — **Not showable**: Grid Pattern Second Spacing (`param4`) is numeric, no `choice4`.
   19. `Circular / Body / param6 by Click` — **Not showable** on Circular Pattern (only 6 params; `param6`/`param7` only appear on counterbored/countersunk Holes, covered by `Form::Hole`).
   20. `Panel / Sketch / pos_x by Click` — **Not showable**: sketch curves have no 3D part position (`pos_x/y/z`, `rot_x/y/z`).

5. **The toolbar's Tab stops (left as on `main`) (`p35_toolbar_real`, `p35_toolbar_plane`, `p35_toolbar_return`) — RUN, NO LOSS OF WORK:**
   - Reached `button New new_doc` (by forward Tab), `button Plane add_plane` (by Shift+Tab from `name`), and `button Box add_box` (by forward Tab) with `Box 1` selected (Width 70).
   - Stray keys act on the document as on `main`: `F` fits (`Fit to view`), `W` switches to Move, `Cmd+Z` undoes Width `70 -> 60` (`Cmd+Shift+Z` redoes to 70), `Backspace`/`Delete` deletes `Box 1` (`Deleted Part 1 (Box 1)`), and `Return` on `add_box` adds `Box 2`.
   - **Loss of work check:** `Cmd+Z` immediately restored `Box 1` after `Backspace`/`Delete` (`Undo deletion of Box 1. Selected Box 1`) and undid `Box 2` after `Return` (`Undo creation of Box 2. Selected Box 1`). No loss of work.

6. **A sketch tool's own fields (`p36_line_size`, `p36b_dim_tool`, `p36b_offset_tool`) — RUN, PASS:**
   - **Line tool + digit `7` (`sketch_size`):** Focus on `sketch_size`; `Backspace`, `Delete`, `F`, `W`, `Q`, `E`, `A`, `Cmd+Z` all acted only inside `sketch_size` (`"7" -> "" -> "fwqea" -> ""`), Line tool stayed active, Sketch 1 unchanged.
   - **Dimension tool placing Length on a line (`param0` Value while Dimension tool in hand):** Focus on `param0` (`"21"`, bar `Length 1 = 21 mm. Type its value and press Return, or Escape to keep 21...`); all 8 strays (`BS, Del, F, W, Q, E, A, Cmd+Z`) acted only inside `param0` (mirrored to `sketch_size`), Sketch 1 unchanged.
   - **Offset tool picking Circle 1 with Size empty (`sketch_size`):** Focus on `sketch_size`; all 8 strays acted only inside `sketch_size`, Sketch 1 unchanged.

7. **Extra side probes (code-reading driven):**
   - `choose_circular_axis` (`px1_circ_axis_btn_pressed`, `px1_circ_axis_btn_tab`) — **FAIL (Finding 2)**.
   - `open_revolve_choices` (`px2_revolve_list`) — **FAIL (Finding 4)**.
   - Choice menu left open after `Return` / `Tab` (`px3a_circ_param0_ret_bs`, `px3b_section_ret_bs`, `px3c_section_click_tab_bs`) — **FAIL (Finding 3)**.
   - Empty `conflict_name` refused on `Return` (`px6_conflict_empty_return_bs`) — **FAIL (Finding 5)**.

---

## The other direction: nothing swallowed (`p4_shortcuts_v2`, `p4_sketch_esc`)

- **No field shown (focus on `viewport`):**
  - `F` -> `Fit to view`.
  - `W` -> `Move: drag an arrow, or drag the body over the ground. Alt turns snapping off`.
  - `Escape` -> leaves Move / clears selection (`Nothing selected`); in sketch, leaves Line tool (`Pick: click an outline to edit it`).
  - `Delete` (with Box 1 selected) -> `Deleted Part 1 (Box 1)` (`rows: ['Roll Back']`).
  - `Cmd+Z` -> `Undo deletion of Box 1. Selected Box 1` (`rows: ['Roll Back', 'Part 1', 'Box 1']`).
- **Typed value applies on Return and Tab:**
  - `param0`: `70` -> `85` + `Return` -> `Width 85 mm`, `param0="85"`, focus -> `viewport`.
  - `param0`: `85` -> `90` + `Tab` -> `Width 90 mm`, `param0="90"`, focus -> `text_field param1`.
- **After leaving a field by Return, Escape, and click elsewhere:**
  - After `Return` in `param0`: `W` -> Move tool.
  - After `Escape` in `param0`: focus -> `viewport`, `W` -> Move tool.
  - After clicking `Box 1` face in `viewport` from `param0`: focus -> `viewport`, `F` -> `Fit to view`, `W` -> Move tool, `Delete` -> `Deleted Part 1 (Box 1)`, `Cmd+Z` -> `Undo deletion of Box 1. Selected Box 1`.
- No shortcut stopped working.

---

## Changelog verification (`CHANGELOG.md:321-351`)

| Paragraph & sentence | Verdict on build `8ed0cde8` | Evidence |
| --- | --- | --- |
| P1 S1: *"Double-click Box 1 and click its 'Width 60 mm' label in the view."* | **True** | `cl_width_75` |
| P1 S2: *"The bar shows the width for you to type over."* | **True** | `cl_width_75` (`driving_value="60"`) |
| P1 S3: *"The field used to come up without the keys: typing 7 and 5 changed nothing, and Backspace deleted the box."* | **Untested** (describes `main` before branch; consistent with take-out A) | — |
| P1 S4: *"Now the 60 is selected and takes what you type: 7, 5, Return makes the width 75, and the saved file holds 75."* | **True** | `cl_width_75` (`param0="75"`, saved JSON `"width": 75.0`) |
| P2 S1: *"The name asked for a copy when the file changed on disk did the same, the first time it came up and every time after."* | **Untested** (describes `main` before branch) | — |
| P2 S2: *"Clicking into that name let letters in, but Backspace still deleted the body."* | **Untested** (describes `main` before branch) | — |
| P2 S3: *"Now a field that comes up for you to type in has the keys before anything you type can reach the part."* | **Partially false** | True on initial/later showing (R01–R05), but **false** after pressing Return on empty `conflict_name` (Finding 5: field remains open asking for a filename while focus drops to `none` and Backspace deletes Box 1). |
| P2 S4: *"Keys typed before it is drawn wait and then go into it."* | **True** | Verified by `tests::focus_held::` (`keys before the frame` check) and take-out A. |
| P3 S1: *"Clicking a choice field opened its list but left the keys with the part."* | **Untested** (describes `main` before branch; consistent with take-out C) | — |
| P3 S2: *"Among them are a Sketch Row's Direction, the section's Plane, an Extrude's End, a pattern's Axis and a Hole's Depth, Kind and Size."* | **True** | All 7 verified in windows (`R06`, `R09`, `px5_extrude_end`, `R11`, `cl_hole_choices`) and `tests::focus_held::`. |
| P3 S3: *"A letter could switch the tool, and Backspace or Cmd+Z could change the part."* | **Untested** (describes `main` before branch) | — |
| P3 S4: *"Now the click gives the field the keys."* | **True** | `R06`, `R09`, `R11`, `px5_extrude_end`, `cl_hole_choices`. |
| P3 S5: *"While its list is open no key reaches the part, and Escape closes the list."* | **False** | **Finding 3:** After clicking a choice field, pressing `Return` (or `Tab` to `section_flip`) leaves the list open while focus leaves the field, and `Backspace` deletes `Circular Pattern 1` / `Box 1` while the list is still open. Also **Findings 2 & 4** for `choose_circular_axis` and Revolve's axis list. |
| P4 S1: *"The Mirror's 'Plane ▾' was the same: with its list open, Backspace deleted the body."* | **Untested** (describes `main` before branch; consistent with take-out M) | — |
| P4 S2: *"Now a key on it does nothing to the part; Escape closes the list and cancels the Mirror, as before."* | **True** | `px4_mirror_plane` and `the_mirror_plane_button_holds_the_keys`. *(Note: Circular Pattern's `"Axis ▾"` is still broken — Finding 2.)* |
| Still open bullet S1: *"Tab stops on a choice field's ▾ button as well as on the field (in a feature's panel the button comes first)."* | **True** | `R08`, `R10`, `R12`. |
| Still open bullet S2: *"A key there no longer reaches the part: a letter, Backspace or Cmd+Z does nothing."* | **True** (for `CHOICE_BUTTONS` and `choose_mirror_plane`; **false** for `choose_circular_axis`, Finding 2) | `R08`, `R10`, `R12`, `px4_mirror_plane`, `px1_circ_axis_btn_tab`. |

---

## Every run (build and test runs, `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline)

| # | Command | Started (`date`) | `ps` | Exit | Passed / Failed / Ignored | Seconds |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo build --release --offline -p solid -p solid-remote-client` | 2026-12-20 16:33:09 PST | n/a | 0 | build | 54.65 |
| 2 | `cargo test --release --offline -p solid --bin solid -- tests::focus_held::bar_and_dimension_fields_hold_the_keys` (take-out A) | 2026-12-20 16:49:49 PST | 1 | 101 | 0 / 1 / 0 | 14.83 |
| 3 | `cargo test --release --offline -p solid --bin solid -- tests::focus_held::choice_fields_of_features_hold_the_keys` (take-out C) | 2026-12-20 16:50:41 PST | 1 | 101 | 0 / 1 / 0 | 35.46 |
| 4 | `cargo test --release --offline -p solid --bin solid -- tests::focus_held::choice_fields_of_features_hold_the_keys` (take-out D) | 2026-12-20 16:51:24 PST | 1 | 101 | 0 / 1 / 0 | 33.55 |
| 5 | `cargo test --release --offline -p solid --bin solid -- tests::focus_held::with_no_field_for_typing_the_keys_reach_the_part` (take-out E) | 2026-12-20 16:52:08 PST | 1 | 101 | 0 / 1 / 0 | 0.10 |
| 6 | `cargo test --release --offline -p solid --bin solid -- tests::sources::a_field_takes_the_keys_in_one_place` (take-out G) | 2026-12-20 16:52:18 PST | 1 | 101 | 0 / 1 / 0 | 0.06 |
| 7 | `cargo test --release --offline -p solid --bin solid -- tests::focus_held::the_mirror_plane_button_holds_the_keys` (take-out M) | 2026-12-20 16:52:26 PST | 1 | 101 | 0 / 1 / 0 | 0.22 |
| 8 | `cargo test --release --offline -p solid --bin solid -- tests::focus_held::every_field_button_and_site_is_held_by_a_shown_row` (take-out F) | 2026-12-20 16:53:07 PST | 1 | 101 | 0 / 1 / 0 | 64.76 |
| 9 | `cargo test --release --offline -p solid --bin solid -- tests::focus_held::every_field_button_and_site_is_held_by_a_shown_row` (take-out X) | 2026-12-20 16:54:21 PST | 1 | 101 | 0 / 1 / 0 | 66.60 |
| 10 | `cargo test --release --offline -p solid --bin solid -- tests::focus_held:: --nocapture` | 2026-12-20 16:56:28 PST | 1 | 0 | 11 / 0 / 0 | 357.86 |
| 11 | `cargo test --release --offline -p solid --bin solid -- tests::sources::` | 2026-12-20 17:02:33 PST | 0 | 0 | 28 / 0 / 0 | 1.37 |
| 12 | `cargo test --release --offline -p solid --bin solid -- field_choices::` | 2026-12-20 17:02:34 PST | 0 | 0 | 7 / 0 / 0 | 0.17 |
| 13 | `cargo test --release --offline -p solid --bin solid -- refresh::tests::field_numbers::` | 2026-12-20 17:03:20 PST | 0 | 0 | 45 / 0 / 0 | 704.62 |
| 14 | `cargo test --release --offline -p solid --bin solid -- <25 filters from notes/app-source-guards.txt>` | 2026-12-20 17:15:34 PST | 0 | 101 | 136 / 1 / 0 | 1228.18 |

Run 10 (`tests::focus_held:: --nocapture`) independently confirmed the table counts: `48 + 8 + 63 + 108 + 129 + 286 = 642` held, `0` red, `0 + 0 + 12 + 42 + 30 + 246 = 330` not shown (`972` rows total).

---

## Every window (100 hidden windows, all ended by `solid-remote <pid> quit` and confirmed gone)

*(Window #1 `smoke` ran inside the sandbox where HAL refused to open a session and exited before serving remote commands; windows #2–#100 all ran hidden with `MAKEPAD_HIDE_WINDOWS=1 --remote`, private `SOLID_DATA_DIR`/`SOLID_LOCK_DIR`, and returned `{"ok":1}` on `quit`.)*

| # | Window | PID | Opened | Ended (`quit`) |
| --- | --- | --- | --- | --- |
| 1 | `smoke` | 88868 | 2026-12-20 16:35:37 PST | 2026-12-20 16:35:39 PST |
| 2 | `smoke2` | 89124 | 2026-12-20 16:36:21 PST | 2026-12-20 16:36:21 PST |
| 3 | `R01_conflict_first_strays` | 89553 | 2026-12-20 16:37:28 PST | 2026-12-20 16:37:29 PST |
| 4 | `R01_conflict_first_esc` | 89590 | 2026-12-20 16:37:29 PST | 2026-12-20 16:37:30 PST |
| 5 | `R01_conflict_first_ret` | 89613 | 2026-12-20 16:37:30 PST | 2026-12-20 16:37:30 PST |
| 6 | `R02_conflict_later_strays` | 89634 | 2026-12-20 16:37:30 PST | 2026-12-20 16:37:31 PST |
| 7 | `R02_conflict_later_esc` | 89677 | 2026-12-20 16:37:31 PST | 2026-12-20 16:37:32 PST |
| 8 | `R02_conflict_later_ret` | 89712 | 2026-12-20 16:37:32 PST | 2026-12-20 16:37:33 PST |
| 9 | `R03_conflict_later_click_strays` | 89743 | 2026-12-20 16:37:33 PST | 2026-12-20 16:37:34 PST |
| 10 | `R03_conflict_later_click_esc` | 89788 | 2026-12-20 16:37:34 PST | 2026-12-20 16:37:35 PST |
| 11 | `R03_conflict_later_click_ret` | 89819 | 2026-12-20 16:37:35 PST | 2026-12-20 16:37:36 PST |
| 12 | `R04_driving_first_strays` | 89850 | 2026-12-20 16:37:36 PST | 2026-12-20 16:37:36 PST |
| 13 | `R04_driving_first_esc` | 89890 | 2026-12-20 16:37:36 PST | 2026-12-20 16:37:37 PST |
| 14 | `R04_driving_first_ret` | 89915 | 2026-12-20 16:37:37 PST | 2026-12-20 16:37:38 PST |
| 15 | `R05_driving_later_strays` | 89938 | 2026-12-20 16:37:38 PST | 2026-12-20 16:37:39 PST |
| 16 | `R05_driving_later_esc` | 89999 | 2026-12-20 16:37:39 PST | 2026-12-20 16:37:39 PST |
| 17 | `R05_driving_later_ret` | 90027 | 2026-12-20 16:37:39 PST | 2026-12-20 16:37:40 PST |
| 18 | `R06_row_dir_click_strays` | 90051 | 2026-12-20 16:37:40 PST | 2026-12-20 16:37:41 PST |
| 19 | `R06_row_dir_click_esc` | 90086 | 2026-12-20 16:37:41 PST | 2026-12-20 16:37:41 PST |
| 20 | `R06_row_dir_click_ret` | 90113 | 2026-12-20 16:37:41 PST | 2026-12-20 16:37:42 PST |
| 21 | `R07_row_dir_click2_strays` | 90133 | 2026-12-20 16:37:42 PST | 2026-12-20 16:37:43 PST |
| 22 | `R07_row_dir_click2_esc` | 90170 | 2026-12-20 16:37:43 PST | 2026-12-20 16:37:43 PST |
| 23 | `R07_row_dir_click2_ret` | 90194 | 2026-12-20 16:37:43 PST | 2026-12-20 16:37:44 PST |
| 24 | `R08_row_dir_tab_btn_strays` | 90216 | 2026-12-20 16:37:44 PST | 2026-12-20 16:37:45 PST |
| 25 | `R08_row_dir_tab_btn_esc` | 90252 | 2026-12-20 16:37:45 PST | 2026-12-20 16:37:46 PST |
| 26 | `R08_row_dir_tab_btn_ret` | 90274 | 2026-12-20 16:37:46 PST | 2026-12-20 16:37:46 PST |
| 27 | `R09_section_plane_click_strays` | 90294 | 2026-12-20 16:37:46 PST | 2026-12-20 16:37:47 PST |
| 28 | `R09_section_plane_click_esc` | 90329 | 2026-12-20 16:37:47 PST | 2026-12-20 16:37:48 PST |
| 29 | `R09_section_plane_click_ret` | 90352 | 2026-12-20 16:37:48 PST | 2026-12-20 16:37:48 PST |
| 30 | `R10_section_plane_tab_btn_strays` | 90380 | 2026-12-20 16:37:48 PST | 2026-12-20 16:37:49 PST |
| 31 | `R10_section_plane_tab_btn_esc` | 90426 | 2026-12-20 16:37:49 PST | 2026-12-20 16:37:50 PST |
| 32 | `R10_section_plane_tab_btn_ret` | 90460 | 2026-12-20 16:37:50 PST | 2026-12-20 16:37:50 PST |
| 33 | `R11_circ_axis_click_strays` | 90489 | 2026-12-20 16:37:50 PST | 2026-12-20 16:37:51 PST |
| 34 | `R11_circ_axis_click_esc` | 90522 | 2026-12-20 16:37:51 PST | 2026-12-20 16:37:52 PST |
| 35 | `R11_circ_axis_click_ret` | 90543 | 2026-12-20 16:37:52 PST | 2026-12-20 16:37:52 PST |
| 36 | `R12_circ_axis_tab_btn_strays` | 90571 | 2026-12-20 16:37:52 PST | 2026-12-20 16:37:53 PST |
| 37 | `R12_circ_axis_tab_btn_esc` | 90619 | 2026-12-20 16:37:53 PST | 2026-12-20 16:37:54 PST |
| 38 | `R12_circ_axis_tab_btn_ret` | 90642 | 2026-12-20 16:37:54 PST | 2026-12-20 16:37:54 PST |
| 39 | `diag_r05` | 91479 | 2026-12-20 16:39:23 PST | 2026-12-20 16:39:24 PST |
| 40 | `diag_circle` | 91543 | 2026-12-20 16:39:24 PST | 2026-12-20 16:39:25 PST |
| 41 | `R05_driving_later_strays` | 92118 | 2026-12-20 16:40:01 PST | 2026-12-20 16:40:02 PST |
| 42 | `R05_driving_later_esc` | 92160 | 2026-12-20 16:40:02 PST | 2026-12-20 16:40:03 PST |
| 43 | `R05_driving_later_strays` | 92508 | 2026-12-20 16:40:33 PST | 2026-12-20 16:40:34 PST |
| 44 | `R05_driving_later_esc` | 92577 | 2026-12-20 16:40:34 PST | 2026-12-20 16:40:35 PST |
| 45 | `R05_driving_later_ret` | 92616 | 2026-12-20 16:40:35 PST | 2026-12-20 16:40:35 PST |
| 46 | `R06_row_dir_click_o_strays` | 92647 | 2026-12-20 16:40:35 PST | 2026-12-20 16:40:36 PST |
| 47 | `R06_row_dir_click_o_esc` | 92681 | 2026-12-20 16:40:36 PST | 2026-12-20 16:40:37 PST |
| 48 | `R06_row_dir_click_o_ret` | 92701 | 2026-12-20 16:40:37 PST | 2026-12-20 16:40:37 PST |
| 49 | `R07_row_dir_click2_o_strays` | 92721 | 2026-12-20 16:40:37 PST | 2026-12-20 16:40:38 PST |
| 50 | `R07_row_dir_click2_o_esc` | 92777 | 2026-12-20 16:40:38 PST | 2026-12-20 16:40:38 PST |
| 51 | `R07_row_dir_click2_o_ret` | 92825 | 2026-12-20 16:40:39 PST | 2026-12-20 16:40:39 PST |
| 52 | `R08_row_dir_tab_btn_o_strays` | 92851 | 2026-12-20 16:40:39 PST | 2026-12-20 16:40:40 PST |
| 53 | `R08_row_dir_tab_btn_o_esc` | 92887 | 2026-12-20 16:40:40 PST | 2026-12-20 16:40:40 PST |
| 54 | `R08_row_dir_tab_btn_o_ret` | 92910 | 2026-12-20 16:40:40 PST | 2026-12-20 16:40:41 PST |
| 55 | `help_full` | 93257 | 2026-12-20 16:41:20 PST | 2026-12-20 16:41:20 PST |
| 56 | `p31_tab_panel` | 93931 | 2026-12-20 16:42:44 PST | 2026-12-20 16:42:47 PST |
| 57 | `p32_close_prompt_click_field` | 94120 | 2026-12-20 16:42:47 PST | 2026-12-20 16:42:48 PST |
| 58 | `p32_recovery_click_param0` | 94157 | 2026-12-20 16:42:48 PST | 2026-12-20 16:42:49 PST |
| 59 | `p32_close_during_conflict` | 94196 | 2026-12-20 16:42:49 PST | 2026-12-20 16:42:50 PST |
| 60 | `p33_undo_redo` | 94236 | 2026-12-20 16:42:50 PST | 2026-12-20 16:42:51 PST |
| 61 | `p33_resize` | 94306 | 2026-12-20 16:42:51 PST | 2026-12-20 16:42:52 PST |
| 62 | `p33_panel_hide_show` | 94413 | 2026-12-20 16:42:52 PST | 2026-12-20 16:42:54 PST |
| 63 | `p31_tab_panel` | 94712 | 2026-12-20 16:43:25 PST | 2026-12-20 16:43:30 PST |
| 64 | `p32_close_prompt_click_field` | 94929 | 2026-12-20 16:43:30 PST | 2026-12-20 16:43:31 PST |
| 65 | `p32_recovery_click_param0` | 94965 | 2026-12-20 16:43:31 PST | 2026-12-20 16:43:32 PST |
| 66 | `p32_close_during_conflict` | 95004 | 2026-12-20 16:43:32 PST | 2026-12-20 16:43:33 PST |
| 67 | `p33_undo_redo` | 95040 | 2026-12-20 16:43:33 PST | 2026-12-20 16:43:34 PST |
| 68 | `p33_resize` | 95104 | 2026-12-20 16:43:34 PST | 2026-12-20 16:43:36 PST |
| 69 | `p33_panel_hide_show` | 95192 | 2026-12-20 16:43:36 PST | 2026-12-20 16:43:37 PST |
| 70 | `p35_toolbar_tab` | 95259 | 2026-12-20 16:43:37 PST | 2026-12-20 16:43:38 PST |
| 71 | `p35_toolbar_tab_keys` | 95288 | 2026-12-20 16:43:38 PST | 2026-12-20 16:43:39 PST |
| 72 | `p36_line_size` | 95324 | 2026-12-20 16:43:39 PST | 2026-12-20 16:43:40 PST |
| 73 | `p36_dim_value` | 95360 | 2026-12-20 16:43:40 PST | 2026-12-20 16:43:41 PST |
| 74 | `p4_shortcuts` | 95394 | 2026-12-20 16:43:41 PST | 2026-12-20 16:43:41 PST |
| 75 | `px1_circ_axis_btn_pressed` | 95421 | 2026-12-20 16:43:41 PST | 2026-12-20 16:44:12 PST |
| 76 | `p4_shortcuts_v2` | 96244 | 2026-12-20 16:45:10 PST | 2026-12-20 16:45:11 PST |
| 77 | `p4_shortcuts_v2` | 96529 | 2026-12-20 16:45:40 PST | 2026-12-20 16:45:42 PST |
| 78 | `p4_sketch_esc` | 96609 | 2026-12-20 16:45:42 PST | 2026-12-20 16:45:43 PST |
| 79 | `px1_circ_axis_btn_pressed` | 96625 | 2026-12-20 16:45:43 PST | 2026-12-20 16:45:44 PST |
| 80 | `px1_circ_axis_btn_focused` | 96660 | 2026-12-20 16:45:44 PST | 2026-12-20 16:45:44 PST |
| 81 | `px1_circ_axis_btn_tab` | 96691 | 2026-12-20 16:45:45 PST | 2026-12-20 16:45:46 PST |
| 82 | `px2_revolve_list` | 96748 | 2026-12-20 16:45:46 PST | 2026-12-20 16:45:46 PST |
| 83 | `px3a_circ_param0_ret_bs` | 96763 | 2026-12-20 16:45:46 PST | 2026-12-20 16:45:46 PST |
| 84 | `px3b_section_ret_bs` | 96811 | 2026-12-20 16:45:46 PST | 2026-12-20 16:45:47 PST |
| 85 | `px3c_section_click_tab_bs` | 97140 | 2026-12-20 16:45:47 PST | 2026-12-20 16:45:48 PST |
| 86 | `px4_mirror_plane` | 97193 | 2026-12-20 16:45:48 PST | 2026-12-20 16:45:49 PST |
| 87 | `px5_extrude_end` | 97236 | 2026-12-20 16:45:49 PST | 2026-12-20 16:45:50 PST |
| 88 | `px6_conflict_empty_return_bs` | 97283 | 2026-12-20 16:45:50 PST | 2026-12-20 16:45:51 PST |
| 89 | `p35_toolbar_real` | 98572 | 2026-12-20 16:47:45 PST | 2026-12-20 16:47:46 PST |
| 90 | `p35_toolbar_real` | 98936 | 2026-12-20 16:48:11 PST | 2026-12-20 16:48:13 PST |
| 91 | `p35_toolbar_plane` | 99009 | 2026-12-20 16:48:13 PST | 2026-12-20 16:48:14 PST |
| 92 | `p35_toolbar_return` | 99049 | 2026-12-20 16:48:14 PST | 2026-12-20 16:48:17 PST |
| 93 | `p36b_dim_tool` | 99174 | 2026-12-20 16:48:17 PST | 2026-12-20 16:48:18 PST |
| 94 | `p36b_offset_tool` | 99215 | 2026-12-20 16:48:18 PST | 2026-12-20 16:48:18 PST |
| 95 | `p34_hole` | 99248 | 2026-12-20 16:48:18 PST | 2026-12-20 16:48:19 PST |
| 96 | `p34_rowedit` | 99293 | 2026-12-20 16:48:19 PST | 2026-12-20 16:48:21 PST |
| 97 | `p34_linpat_form` | 99409 | 2026-12-20 16:48:21 PST | 2026-12-20 16:48:21 PST |
| 98 | `p34_fillet_form` | 99452 | 2026-12-20 16:48:21 PST | 2026-12-20 16:48:22 PST |
| 99 | `cl_width_75` | 30580 | 2026-12-20 17:37:24 PST | 2026-12-20 17:37:25 PST |
| 100 | `cl_hole_choices` | 30610 | 2026-12-20 17:37:25 PST | 2026-12-20 17:37:26 PST |

---

## Probes not run

- Whole app test crate, `solid-model`, `solid-engine`, and `demos/*.sh` (out of scope per brief; running on another machine).
- A visible GPU window with real hardware keyboard/mouse, held-key repeat, and macOS IME composition.
- The open-elsewhere bar (`open_conflict`) in a hidden window (covered in `tests::focus_held::bar_and_dimension_fields_hold_the_keys`).
- `Revolve Cut` axis popup list in a hidden window (shares `open_revolve_choices` with `Revolve`, Finding 4).
- Clicking `Save Copy` button on an empty `conflict_name` or submitting a name that fails on disk (shares refusal path with Finding 5).
- Checking `main` before the branch in hidden windows for the changelog's historical sentences ("used to come up without the keys...").

---

## Cleanliness

- `git status --short`: empty.
- Running processes of ours: none (no `solid`, `solid-remote`, or `cargo` process left running; verified via `ps`).
