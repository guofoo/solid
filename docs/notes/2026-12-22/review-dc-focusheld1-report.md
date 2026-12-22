# Review DC of `focusheld1` round 2 (`5af3020c`, trial `7378f9ab`): the report (agy, Gemini Neon), 2026-12-22

Saved by the architect at 04:31, verbatim (a fresh agy reviewer, 03:27 to 04:29, hidden windows).
Its "`main`" is `a74094ab`, the `main` the trial was cut on. Its windows' logs are in the session's
folder (`agy/review-dc/`).

---

Not clean

# Review DC: `focusheld1` round 2 on trial `7378f9ab` (`main` `a74094ab` + `focusheld1` `5af3020c`)

Worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/trialC` (HEAD `7378f9ab`; round 2 diff `d7f0fcaa..5af3020c`, 26 files).
Review folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dc/`.
Loss of work: none permanent; every document deletion observed below came back immediately with `Cmd+Z`. All five findings from Review CX are gone on this trial, every take-out went red on its named test and green when restored, and all 158 tests across `tests::focus_held::` (13), `field_choices::` (7), and the 25 filters of `app-source-guards.txt` (138) passed. However, one existing app test that round 1 broke (`visit::tests::menus::every_row_and_face_menu_command_runs_on_its_menu_target_after_leaving_each_tool`) is still red with 78 failures in 2,997 cells, and property-panel / section-bar number field refusals (`"abc"`, `"-5"`, `"1"`) send focus to `viewport` so `Backspace` / `Delete` deletes the body or feature—falsifying the changelog's unqualified opening claim `"A field that refuses what you typed keeps the keys"` and missing the property-panel half of Law D.

---

## Findings (most serious first)

### 1. Existing test `visit::tests::menus::every_row_and_face_menu_command_runs_on_its_menu_target_after_leaving_each_tool` fails (`78 failures in 2997 cells`, `482.70s`) due to `focusheld1`

- **Steps / test:** Run `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test --release --offline -p solid --bin solid -- visit::tests::menus::every_row_and_face_menu_command_runs_on_its_menu_target_after_leaving_each_tool`.
- **What happened:** Panics at `app/src/visit/tests/menus.rs:54:5` with `78 failures in 2997 cells` in two distinct groups:
  1. **60 failures (`*/{row,heading,body}/Rename/Delete` across all 20 `from` states):**
     `Tool(Fillet)/row/Rename/Delete: tree [(4, false)], Properties Some(""), expected Some("Fillet 1")` (and `Part 2` for `heading`, `Hole 1` for `body`).
     - **Cause:** `Rename` calls `give_field_keys(cx, live_id!(name), Caret::All)`. Round 2 added `frame_for_asked_field` inside `visit::tests::key()`, so `name` now receives key focus with its whole text selected; the following `KeyCode::Delete` edits `name` to `""` (the intended product behaviour of `focusheld1`), and `agree(&cx, &app)` then fails because it compares the Properties `name` widget text (`Some("")`) against the model item name (`Some("Fillet 1")`) without accounting for an unsubmitted `name` draft.
  2. **18 failures (`Tool(Revolve)/space/{Fit,Front,Back,Top,Bottom,Right,Left,Iso,Perspective}/Delete` and `Tool(RevolveCut)/space/{Fit..Perspective}/Delete`):**
     `Tool(Revolve)/space/Fit/Delete: before "Fit to view"/"Fit to view", after "Select something to delete. Revolve cancelled"/"Fit to view", saved matches true/true`.
     - **Cause:** `Tool(Revolve)` / `Tool(RevolveCut)` has `Target::RevolveAxis` open. In `actual`, choosing a view command from the right-click space menu opens `Target::Space` (overwriting `menu.target`) and picking `Fit`/`Front`/… consumes `menu.target.take()`, leaving `menu.target == None` while Revolve remains open; the following `Delete` then runs `Command::Delete` (`"Select something to delete. Revolve cancelled"`). In `expected`, `app.command(cx, cmd)` runs the view command without touching `TreeMenu`, so `Target::RevolveAxis` stays open and Law A swallows `Delete` (`"Fit to view"`).

### 2. Property-panel and section-bar number field refusals move focus to `viewport`, so `Backspace` / `Delete` deletes the selected body or feature (violates Law D / falsifies changelog sentence)

- **Steps a person takes (reproduced in 4 hidden windows):**
  1. **`p3d_prop_abc` (`cd2-box.solid`, Box 1 Width 70):** Click `param0` (Width), type `"abc"`, press `Return`. Bar shows `"\"abc\" is not a number"`, `param0` reverts to `"70"`, and focus moves to `canvas 3D view viewport`. Press `Backspace`. Same for `"-5"` + `Return` (`Width cannot be "-5"; it stays 70`) followed by `Delete`.
  2. **`p3d_driving_abc` (`cd2-box.solid`, Box 1 Width 70):** Double-click `Box 1`, click `"Width 70 mm"` label (`driving_value` opens with focus). Type `"abc"`, press `Return`. Bar shows `"\"abc\" is not a number"`, `driving_row` stays visible (`driving_value="70"`), and focus moves to `canvas 3D view viewport`. Press `Backspace`.
  3. **`p3g_circ_param5_count` (`angle.solid`, Circular Pattern 1):** Click `param5` (Count), type `"1"`, press `Return`. Bar shows `"Count must be a whole number from 2 to 200"`, `param5` reverts to `"3"`, and focus moves to `canvas 3D view viewport`. Press `Backspace`.
  4. **`p3d_extra_sec_circ` (`angle.solid`, Box 1, Section on):** Click `section_offset`, type `"abc"`, press `Return`. Bar shows `"Section Offset must be a number"`, `section_offset` reverts to `"0"`, and focus moves to `canvas 3D view viewport`. Press `Backspace`.
- **What the windows showed:**
  - `p3d_prop_abc`: `Deleted Part 1 (Box 1)` (`rows: ['Roll Back']`) on both `"abc"` + `Backspace` and `"-5"` + `Delete`. `Cmd+Z` restored `Box 1`.
  - `p3d_driving_abc`: `Deleted Part 1 (Box 1)` (`rows: ['Roll Back']`) while `driving_row` was still open on screen. `Cmd+Z` restored `Box 1`.
  - `p3g_circ_param5_count`: `Removed Circular Pattern 1. Shift+Delete removes the whole part` (`rows: ['Roll Back', 'Part 1', 'Box 1']`). `Cmd+Z` restored `Circular Pattern 1`.
  - `p3d_extra_sec_circ`: `Deleted Part 1 (Box 1)` (`rows: ['Roll Back']`). `Cmd+Z` restored `Box 1`.
- **Cause:** `app/src/commands.rs:116` (`commit_fields`) and `app/src/inspect_view.rs:362` (`section_actions`) unconditionally call `self.ui.widget(cx, ids!(viewport)).set_key_focus(cx)` on `Return` before `finish_displayed` / `apply_section_field` parses and refuses the text, and neither goes through `answer_fields(..., Answer::Refused)`. Law D was implemented only for `UNHELD` form fields and `edit_gate::refuse_field`.
- **Changelog mismatch (`CHANGELOG.md:331`):** The opening sentence *"A field that refuses what you typed keeps the keys."* is unqualified and false on this build for every property-panel field (`param0..param7`, `driving_value`) and `section_offset`. *(In addition, `CHANGELOG.md:338-341` `**Still open** (focusheld1)` omits the toolbar's Tab stops despite `focusheld1-round2-message.md` and the engineer's hand-back stating they stay in the still-open list.)*

---

## Item 1: The five findings from Review CX, replayed on trial `7378f9ab`

All five findings are gone on this trial:

1. **Finding 1 (`visit::tests::savehand::save_with_work_in_hand`):** Passed on HEAD (`finding1_savehand`: `1 passed; 0 failed` in `72.34s`, exit `0`; also passed inside `guards_25`).
2. **Finding 2 (`choose_circular_axis`, `cd2-box.solid`):**
   - `f2a_circ_axis_pressed`: focus on `button Choose pattern axis choose_circular_axis`, list `['X', 'Y', 'Z']` open. `Backspace`, `Delete`, `F`, `W`, `Cmd+Z` changed nothing (`rows: ['Roll Back', 'Part 1', 'Box 1']`, list stayed open). `Escape` closed list and showed `Circular Pattern cancelled`.
   - `f2b_circ_axis_tab`: Shift+Tab from `name` walked `cancel_circular -> axis_z -> axis_y -> axis_x -> choose_circular_axis`. `Backspace` and `Delete` changed nothing (`Box 1` kept); `Escape` showed `Circular Pattern cancelled`.
3. **Finding 3 (list outliving its field on Return / Tab):**
   - `f3a_circ_param0_ret` (`angle.solid`): click `param0` opens `['X', 'Y', 'Z', 'Use Pick']`; `Return` closes list (`menus: []`), focus moves to `viewport`.
   - `f3b_section_ret` (`cd2-box.solid`): click `section_plane` opens `['Front', 'Top', 'Right']`; `Return` closes list (`menus: []`), focus moves to `viewport`.
   - `f3c_section_tab` (`cd2-box.solid`): click `section_plane` opens `['Front', 'Top', 'Right']`; first `Tab` closes list (`menus: []`, focus on `choose_section_plane`); after 3 Tabs focus is on `check_box Flip section_flip` with `menus: []`.
   - `f3d_row_dir_circle_ret` (`cd2-AtOnce.solid`, **with Circle 1 outline picked** at `(554, 620)`): pick bar showed `Selected Circle 1. Press Delete to remove it`; `Sketch Row` + click `copy_direction` opened `['X', 'Y', 'Line']`; `Return` applied the Row (`Created 1 linked sketch curve`), moved focus to `viewport`, and closed the list (`menus: []`).
4. **Finding 4 (Revolve / Revolve Cut axis list, `cd2-AtOnce.solid`):**
   - `f4a_revolve_list`: `Revolve` opened `['Line 1', 'Line 2', 'Line 3', 'Vertical axis', 'Horizontal axis']` with focus on `viewport`. `Backspace`, `Delete`, `F`, `W`, `Cmd+Z`, `Tab`, `Return` changed nothing (`Sketch 1` kept, list stayed open). `Escape` closed list and showed `Revolve cancelled`.
   - `f4b_revolve_cut_list`: `Revolve Cut` opened the same 5-item list; `Backspace` and `Delete` changed nothing (`Sketch 1` kept); `Escape` closed list and showed `Revolve Cut cancelled`.
5. **Finding 5 (`conflict_name` refusal, `cd2-box.solid`):**
   - `f5a_conflict_empty_ret`: empty `conflict_name` + `Return` kept focus on `text_field conflict_name` (`Enter a new filename or a full path`); `Backspace` and `Delete` did not touch `Box 1`.
   - `f5b_conflict_empty_btn`: empty `conflict_name` + `Save Copy` kept focus on `text_field conflict_name`; `Backspace` and `Delete` did not touch `Box 1`.
   - `f5c_conflict_taken`: `"taken.solid"` refused on disk by both `Return` and `Save Copy` (`taken.solid already exists. Choose its full name to replace it.`); focus stayed on `text_field conflict_name`, and `Backspace` edited `"taken.solid"` -> `"taken.soli"` without touching `Box 1`.

---

## Item 2: Take-outs (each alone, red on a named test, restored, green)

Every take-out was applied alone in `app/src`, run under the `ps <= 1` guard with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, confirmed red, restored via `git checkout -- app/src` with `git status --short` empty, and verified green on the restored tree (`LH2` was run last).

| Take-out | Code taken out | Named test | Start (`date`) | `ps` | Exit | Seconds | Panic line |
| --- | --- | --- | --- | --- | --- | --- | --- |
| LA | `app/src/main.rs`: disable `self.tree_menu_open(cx) && !cx.key_focus_takes_text()` | `tests::focus_held::lists::an_open_list_keeps_the_keys_from_the_part_and_closes_with_its_turn` | 2026-12-22 03:35:09 PST | 0 | 101 | 21.34 | `panicked at app/src/tests/focus_held/lists.rs:253:5: 320 red: A param1 by Click, Hole form, First showing, Body, the keys on View: Backspace on the view changed the document...` |
| LB1 | `app/src/tree_menu.rs`: disable `end_list_turn` | `tests::focus_held::lists::an_open_list_keeps_the_keys_from_the_part_and_closes_with_its_turn` | 2026-12-22 03:35:37 PST | 0 | 101 | 21.31 | `panicked at app/src/tests/focus_held/lists.rs:253:5: 43 red: B param1 by Click, Hole form, First showing, Body: Choice(2, param1) still open after Return, the keys on the view` |
| LB2 | `app/src/tree_menu.rs`: disable `close_list_of_ended_command` | `tests::focus_held::lists::an_open_list_keeps_the_keys_from_the_part_and_closes_with_its_turn` | 2026-12-22 03:36:04 PST | 0 | 101 | 21.25 | `panicked at app/src/tests/focus_held/lists.rs:253:5: 4 red: B choose_mirror_plane pressed: MirrorPlane still open after Command, the keys on choose_mirror_plane (list)` |
| LC | `app/src/field_choices.rs`: `LIST_BUTTONS` cut back to `[live_id!(choose_mirror_plane)]` | `tests::focus_held::lists::every_list_button_of_the_layout_holds_the_keys` | 2026-12-22 03:36:32 PST | 0 | 101 | 0.00 | `panicked at app/src/tests/focus_held/lists.rs:265:5: assertion left == right failed: the ▾ buttons of layout.rs that are no choice field's, and the window's list` |
| LD1 | `app/src/panel_text.rs`: remove give-back `give_field_keys` in `answer_fields` | `refresh::tests::field_numbers::intent::operations::visits::unheld::law_u_e_refused_entries_keep_their_visit` | 2026-12-22 03:36:38 PST | 0 | 101 | 6.40 | `panicked at app/src/refresh/tests/field_numbers/intent/operations/visits/unheld.rs:850:5: ["law D: the keys on nowhere \| FilletRadius \| Return \| \"-1\" ..."]` |
| LD2 | `app/src/panel_text.rs`: disable one-field rule `keys.len() == 1` in `answer_fields` | `tests::focus_held::a_refused_name_keeps_the_keys` | 2026-12-22 03:36:52 PST | 0 | 101 | 0.34 | `panicked at app/src/tests/focus_held.rs:1039:5: 16 red: "" by Save Copy: the keys on another widget (Enter a new filename or a full path)` |
| LH1 | `app/src/visit/tests/savehand.rs`: disable `frame_for_asked_field` in `Case::start` | `visit::tests::savehand::save_with_work_in_hand` | 2026-12-22 03:37:01 PST | 0 | 101 | 20.22 | `panicked at app/src/visit/tests/savehand.rs:523:5: assertion left == right failed: Pick(Copy(Offset), "one")` |
| LH2 | `app/src/visit/tests/savehand.rs`: disable both `frame_for_asked_field` calls (`Case::start` and `settle`) | `visit::tests::savehand::save_with_work_in_hand` | 2026-12-22 04:09:24 PST | 1 | 101 | 929.96 | `panicked at app/src/visit/tests/savehand.rs:81:9: waiting for edit and file answers: Selected Circle 1. Enter the signed distance in Size and press Return to offset the chain.` |

Restored green runs: `tests::focus_held::lists::` (`2 passed`, `22.48s`), `a_refused_name_keeps_the_keys` (`1 passed`, `0.29s`), `law_u_e_refused_entries_keep_their_visit` (`1 passed`, `6.01s`), and `visit::tests::savehand::save_with_work_in_hand` after `LH2` (`1 passed`, `90.68s`).

---

## Item 3: One step to the side of each law

- **3A (`shortcut(key, modifiers, true)` and keys on the object tree with a list open):**
  - Reading `app/src/commands.rs:8-30`: `shortcut(key_code, modifiers, true)` answers **only one command**, `Command::Save` (`KeyS` with `logo || control` and `!shift`), and returns `None` immediately on line 11 (`if field_focused { return None; }`) for every other key (`Cmd+O` returns `None` and cannot open the system file dialog while a list is open).
  - `p3a_revolve_shortcuts` (`cd2-AtOnce.solid`, `Sketch 1` renamed to `Sketch A`, Revolve axis list open with focus on `viewport`): `Cmd+S` saved `Sketch A` to `part.solid` (`file_changed=True`, `file_has_sketch_a=True`), bar said `Saved ... Revolve is still open and is not in the file.`, and the axis list stayed open without changing the part or losing work. All 14 other shortcuts (`Cmd+Z`, `Cmd+Shift+Z`, `Cmd+Y`, `Cmd+N`, `Cmd+D`, `Cmd+A`, `Cmd+B`, `Shift+Delete`, `Delete`, `Backspace`, `F`, `Q`, `W`, `E`) changed nothing and left the list open.
  - `p3a_mirror_circ_cmd_s` (`cd2-box.solid`, Mirror `"Plane ▾"` list open): `Cmd+S` saved (`Saved ... Mirror is still open and is not in the file.`), list stayed open (`['Front', 'Top', 'Right']`), focus moved to `viewport` (still guarded by Law A while the list is open).
  - `p3a_tree_row_menu` (`cd2-box.solid`, focus on `button Box 1 name` in `object_list`, row menu `['Delete', 'Rename', 'Hide', 'Rebuild']` open) and `p3a_tree_focus_revolve` (`cd2-AtOnce.solid`, Shift+Tab onto `button Sketch 1 name` in `object_list`, row menu `['Edit Sketch', 'Delete', 'Rename']` open): `ArrowDown`, `ArrowUp`, `Backspace`, `Delete`, and `Return` all did nothing (`rows`, `selected_rows`, `menus`, and `bar` unchanged); `Escape` closed the menu cleanly.

- **3B (List lifecycle on 6 transitions):**
  - *Escape in its field (`p3b_escape_in_field`, `angle.solid` `param0`):* list closed (`menus: []`), focus stayed in `text_field param0`, `Backspace` stayed in `param0` (part untouched).
  - *Click on another field (`p3b_click_other_field`, `cd2-box.solid` `section_plane` -> click `section_offset`):* first click dismissed the list (`menus: []`, `focus: none`; no key reached the part before it closed), second click focused `section_offset`. *(Note: after the first click dismissed the list, `focus` was `none` rather than `section_offset`, so `Backspace` before clicking a second time deleted `Box 1` with no list open.)*
  - *Click on the view (`p3b_click_view`, `cd2-box.solid` `section_plane` -> click `(640, 400)`):* list closed (`menus: []`, `focus: none`).
  - *Selection made in the tree (`p3b_tree_select`, `angle.solid` `param0` -> click `Box 1`):* first click closed the list (`menus: []`), second click selected `Box 1` with `menus: []`.
  - *Undo by toolbar button (`p3b_toolbar_undo`, `cd2-box.solid` `section_plane` -> click `Undo`):* first click closed the list (`menus: []`), second click ran `Undo edit to Box 1. Selected Box 1` (`param0: "60"`) with `menus: []`.
  - *Two lists opened in turn (`p3b_two_lists`, `hole.solid` `param1` Depth -> click `param4` Kind -> click `param4` again):* first list `['Blind', 'Through All', 'Up to Next']` closed on first click (`menus: []`); second click opened `['Simple', 'Counterbore', 'Countersink', 'Tapped']` with focus on `text_field param4`; `Backspace` stayed in `param4`, and `Return` closed the second list (`menus: []`).

- **3C (Every place in `app/src/` that opens a list):**
  - Grepping `PopupMenu`, `DropDown`, `ComboBox`, `popup_menu`, `show_popup`, `open_tree_menu`, `open_choices`, `open_mirror_choices`, `open_revolve_choices`, `show_other` shows `TreeMenu` (`app/src/tree_menu.rs`) is the only popup/dropdown widget in `app/src/`.
  - Every non-test caller of `show_popup`:
    1. `field_choices.rs:147` (`open_field_choice` -> `param0..param5` & `choice0..choice5`): all 6 in `CHOICE_BUTTONS`, held by `lists.rs` (`Click` and `Pressed`).
    2. `field_choices.rs:187` (`open_section_planes` -> `section_plane` & `choose_section_plane`): in `CHOICE_BUTTONS`, held by `lists.rs`.
    3. `field_choices.rs:203` (`open_copy_directions` -> `copy_direction` & `choose_copy_direction`): in `CHOICE_BUTTONS`, held by `lists.rs`.
    4. `field_choices.rs:216` (`open_mirror_planes` -> `choose_mirror_plane`): in `LIST_BUTTONS`, held by `lists.rs`.
    5. `patterns.rs:363` (`pattern_choice_actions` -> `choose_circular_axis`): in `LIST_BUTTONS`, held by `lists.rs`.
    6. `revolve_axis.rs:110` (`show_revolve_question` -> `Revolve` & `RevolveCut`): held by `lists.rs` (`Opener::Command`).
    7. Context menus: `actions.rs:405` (`open_tree_menu` on viewport right-click: `Space`, `ViewBody`, `Part`), `actions.rs:561` (`open_tree_menu` on tree right-click: `Row`), and `tree_menu/operation.rs:49` (`show_other` -> `Alternatives`, opened via "Select Other" menu entry). None of these is opened by a layout button, and Law A (`tree_menu_open(cx)`) guards all of them while open.
  - Conclusion for 3C: there is no hidden button in `app/src/` that opens a list without the `▾` glyph; every list-opening button is in `CHOICE_BUTTONS` (8) or `LIST_BUTTONS` (2) and held by `lists.rs`.

- **3D (Refusals in windows):**
  - *Property panel / section bar number fields:* **FAIL (Finding 2 above).** `param0` (`"abc"`, `"-5"`), `driving_value` (`"abc"`), `param5` (`"1"`), and `section_offset` (`"abc"`) all revert their text and send focus to `viewport`, so `Backspace` / `Delete` deletes `Box 1` / `Circular Pattern 1` (each restored by `Cmd+Z`).
  - *Size refused in a sketch (`p3d_sketch_size_refused`, Line tool, `sketch_size="abc"` + `Return`):* **PASS.** Focus stayed on `text_field sketch_size` (`"abc"`), `Backspace` edited `"abc"` -> `"ab"`, `ArrowLeft` + `Delete` edited `"ab"` -> `"a"`, `Sketch 1` unchanged.
  - *Count refused in a pattern:*
    - `p3d_linpat_body_count1` (Linear Pattern with `Box 1` picked, `feature_pick_count="1"` by `Return` and by `Apply`): **PASS.** Bar said `Count must be a whole number from 2 to 200...`, focus stayed on `text_field feature_pick_count` (`"1"`), and `Backspace` edited `"1"` -> `""` with `Box 1` untouched.
    - `p3d_sketch_row_count_refused` (Sketch Row with Circle 1 picked, `copy_count="1"` by `Apply Row`): **PASS.** Bar said `Enter counts that give between 2 and 200 instances, including the original.`, focus stayed on `text_field copy_count` (`"1"`), and `Backspace` edited `"1"` -> `""` with `Sketch 1` untouched.
  - *Copy's name (`p3d_conflict_name_bs_del`, `"taken.solid"` + `Return`, plus `f5a`/`f5b`/`f5c`):* **PASS.** Focus stayed on `text_field conflict_name`; `Backspace` edited `"taken.solid"` -> `"taken.soli"` and `ArrowLeft` + `Delete` edited `"taken.soli"` -> `"taken.sol"` with `Box 1` untouched.

- **Guard whose expectation changed (`law_u_g_a_refused_entry`, `unheld.rs:622`):**
  - From `notes/DECISIONS.md` (N-468, N-481, N-489): Law U (g) originally ruled (N-468) that `UNHELD` fields begin a visit with an empty history when focus comes to them, and *"when the app itself hands the focus back after refusing what was typed, it is the same visit."* Because pre-round-2 code did not hand focus back on refusal (N-481, N-489), `law_u_g_a_refused_entry` asserted `if kept || ...` to ensure focus had genuinely left before `back(&mut v, Way::Click)` re-entered through the door (`open_panel_visit`).
  - Changing `if kept ||` to `if !kept ||` **is Law D** (asserting that the refusal hands focus back, matching N-468's original premise).
  - **What is no longer exercised for Return refusals:** On `Exit::Return` (`FilletRadius`, `PatternCount` in `law_u_g_a_refused_entry`, and all `Exit::Return` rows in `law_u_e`), `answer_fields` sets `next_key_focus` back to `input.area()` in the same turn, so `KeyFocus` never leaves `input.area()` (`text.visit` never clears to `None`) and `open_panel_visit`'s `text.refused` branch is no longer crossed on those rows. That branch IS still held by `Exit::Button` (`RowDirection` via `copy_apply` in `law_u_g_a_refused_entry`, and all button/click refusals in `law_u_e` / `law_u_h_drawing`), where `press_with_focus` / `blur` clears `text.visit` before `give_field_keys` sends `KeyFocus` back. However, **no test holds** leaving a field intentionally after a Law D refusal (e.g. clicking the view or another field) and clicking back.

- **Harness helper (`tests::frame_for_asked_field`, `app/src/tests.rs:49`) in real windows:**
  - Tested scrolled-away and short-window paths where `give_field_keys` runs while the target field is clipped `offscreen` (`bounds: [0,0,0,0]` in the a11y tree):
    - `p3g_scrolled_rename` (`1280x400`, `property_scroll` scrolled down so `name` is `offscreen` above the top, right-click `Box 1` -> `Rename`): `name` still received focus (`states: "focusable,focused,offscreen,editable"`, `focus: "text_field name"`); `Backspace` erased `"Box 1"` -> `""` inside `name` and did not delete `Box 1`.
    - `p3g_scrolled_driving` (`1280x400`, `property_scroll` scrolled down so `driving_value` is `offscreen` above the top, dblclick `Box 1` -> click Width label): `driving_value` received focus; `Backspace` erased `"70"` -> `""` inside `driving_value` and did not delete `Box 1`.
    - `p3g_short_conflict_click` (`1280x200`, `Save Under Another Name` onscreen at `y=165`, clicking it shows `conflict_name` `offscreen` below the window) and `p3g_short_conflict_act` (`1280x160`): `conflict_name` received focus and absorbed `Backspace` (`Box 1` untouched).
    - `p3h_conflict_refused_offscreen` (`1280x200`, empty `Return` refusal while `conflict_name` is `offscreen`): Makepad's unclipped `Area::rect(cx)` stayed valid and non-zero, so `refusal_let_the_keys_go` kept focus in `conflict_name` and `Backspace` did not delete `Box 1`.
  - Code audit of all 12 `give_field_keys` call sites in `app/src/`: every site sets its container visible before asking (or runs on an already-shown panel/bar). In Makepad, scrolled/short-window clipping still runs `TextInput::draw_walk` and yields a valid `Area`, so the window's next frame lands focus and no typed `Backspace` reached the part on any tested path. A real-window fault would occur only if a caller called `give_field_keys` on a field inside a `visible: false` container, in which case `field_keys_frame` takes and drops `self.field_keys` without landing focus and replays deferred input to the document; no reachable call site in `app/src/` does that.

---

## Item 4: Nothing swallowed, nothing lost, and the twelve known rows

- **Twelve known rows (`i4_R01..R12`, 36 hidden windows):** All 12 rows passed with zero bad strays across `Backspace`, `Delete`, `F`, `W`, `Q`, `E`, `Cmd+Z` (+ `A` in sketch):
  - `R01`–`R03` (`conflict_name` first, later, later+click): focus `text_field conflict_name`; strays stayed in field; empty `Return` kept focus on `text_field conflict_name` (`Enter a new filename or a full path`).
  - `R04`–`R05` (`driving_value` first, later): focus `text_field driving_value`; strays stayed in field; `Escape` closed inspector; `Return` committed and moved focus to `viewport`.
  - `R06`–`R08` (`copy_direction` on new Row with Circle 1 outline picked: click, click twice, Tab to `choose_copy_direction`): strays held; `R06` `Escape` closed list (`menus: []`), `Return` applied Row (`Created 1 linked sketch curve`) and closed list (`menus: []`); `R08` `Return` opened list `['X', 'Y', 'Line']`.
  - `R09`–`R10` (`section_plane` click, Shift+Tab to `choose_section_plane`): strays held; `R09` `Escape` and `Return` both closed list (`menus: []`).
  - `R11`–`R12` (`param0` Circular Pattern Axis click, Tab to `choice0`): strays held; `R11` `Escape` and `Return` both closed list (`menus: []`).
- **Nothing swallowed (`i4_nothing_swallowed`, `i4_sketch_esc`):**
  - No field focused: `F` -> `Fit to view`, `W` -> `Move...`, `Escape` -> `Nothing selected`, `Delete` -> `Deleted Part 1 (Box 1)` (`rows: ['Roll Back']`), `Cmd+Z` -> `Undo deletion of Box 1. Selected Box 1` (`rows: ['Roll Back', 'Part 1', 'Box 1']`).
  - Typed values apply: `param0` `70 -> 85` + `Return` -> `Width 85 mm`, focus `viewport`, next `W` -> `Move...`; `param0` `85 -> 90` + `Tab` -> `param0="90"`, focus `text_field param1`.
  - Leaving field by `Escape` -> focus `viewport`, next `W` -> `Move...`; leaving by click elsewhere (`(640, 450)`) -> focus `viewport`, `F` -> `Fit to view`, `Delete` -> `Deleted Part 1 (Box 1)`, `Cmd+Z` -> `Undo deletion of Box 1. Selected Box 1`.
  - Sketch `Escape` leaves Line tool (`Line: click the corners...` -> `Pick: click an outline to edit it`).
  - Every deletion across all windows came back with `Cmd+Z`.

---

## Item 5: Changelog check (`CHANGELOG.md:298-341` and line 364)

Sentence-by-sentence against build `7378f9ab`:

- P1 (*Width 60 mm label -> 7, 5, Return makes 75, saved file holds 75*): **True** (`p5_cl_width_75`: `driving_value="60"`, `param0="75"`, saved JSON holds `75.0`). Historical sentence about `main` before the branch not re-tested on `main`.
- P2 (*copy name; a field that comes up for typing has the keys before anything reaches the part; keys typed before it is drawn wait*): **True** (`R01`–`R05`, `f5a`–`f5c`, `tests::focus_held::`).
- P3 (*choice fields; click gives the field the keys; while its list is open no key reaches the part, Escape closes the list; Return/Tab in field, Tab/Shift+Tab on ▾, click elsewhere, end of command close it*): **True** (`f3a`–`f3d`, `p3b_*`, `lists.rs`, take-outs LB1/LB2).
- P4 (*Mirror "Plane ▾" and Circular Pattern "Axis ▾"; Revolve and Revolve Cut; wherever the keys are while a list is open only the list's field or button takes them; Cmd+S still saves*): **True** (`f2a`, `f2b`, `f4a`, `f4b`, `p3a_revolve_shortcuts`, `p3a_mirror_circ_cmd_s`, `p3a_tree_row_menu`, `p3a_tree_focus_revolve`).
- P5 S1: **FALSE:**
  > *"A field that refuses what you typed keeps the keys."*
  False on this build for property-panel fields (`param0`, `param5`, `driving_value`) and `section_offset` (Finding 2: focus moves to `viewport` and `Backspace`/`Delete` deletes the body or feature).
- P5 S2–S3 (*empty name historical sentence; Now the name keeps the keys after Return, after Save Copy and after a name the disk refuses, and so do Size, a command's value and count and the fields of a new Sketch Row when Return or Apply is refused*): **True** (`f5a`–`f5c`, `p3d_sketch_size_refused`, `p3d_linpat_body_count1`, `p3d_sketch_row_count_1`, `law_u_e`).
- **Still open** (`focusheld1`, lines 338–341):
  - *"Tab stops on a choice field’s ▾ button as well as on the field (in a feature’s panel the button comes first). A key there no longer reaches the part: a letter, Backspace or Cmd+Z does nothing."* — **True** (`R08`, `R10`, `R12`, `f2b`).
  - **Omission:** The toolbar's Tab stops are not listed under `**Still open** (focusheld1)` despite `focusheld1-round2-message.md` and the engineer's report stating they stay in the still-open list.
- `fieldundo1` updated sentence (line 364): *"The refusal gives the field the keys back, and Cmd+Z there brings back the entry before it."* — **True** for the `UNHELD` fields named in the preceding sentence (`law_u_e`, `law_u_g`).

---

## Item 6: Two tests that failed in round 1's whole run

Run `item6_two_tests` (`2026-12-22 03:46:19 PST`, `ps=0`, exit `101`, `482.70s` total):
- `dimension_edit::tests::a_queued_whole_field_replacement_follows_the_pick_and_uses_the_new_field_width`: **GREEN (`ok`)** (finished within the first second of the run).
- `visit::tests::menus::every_row_and_face_menu_command_runs_on_its_menu_target_after_leaving_each_tool`: **RED (`FAILED`)** — `78 failures in 2997 cells` (60 `*/Rename/Delete` + 18 `Tool(Revolve|RevolveCut)/space/*/Delete`, Finding 1), finished in `482.70s`.

---

## Runs (all `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time behind `ps <= 1`)

| # | Run / command | Start (`date`) | `ps` | Exit | Passed / Failed / Ignored | Seconds |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `cargo build --release --offline -p solid -p solid-remote-client` | 2026-12-22 03:29:09 PST | n/a | 0 | build | 29.97 |
| 2 | `visit::tests::savehand::save_with_work_in_hand` (Finding 1 on HEAD) | 2026-12-22 03:32:15 PST | 1 | 0 | 1 / 0 / 0 | 72.34 |
| 3 | Take-out LA (`an_open_list_...`) | 2026-12-22 03:35:09 PST | 0 | 101 | 0 / 1 / 0 | 21.34 |
| 4 | Take-out LB1 (`an_open_list_...`) | 2026-12-22 03:35:37 PST | 0 | 101 | 0 / 1 / 0 | 21.31 |
| 5 | Take-out LB2 (`an_open_list_...`) | 2026-12-22 03:36:04 PST | 0 | 101 | 0 / 1 / 0 | 21.25 |
| 6 | Take-out LC (`every_list_button_...`) | 2026-12-22 03:36:32 PST | 0 | 101 | 0 / 1 / 0 | 0.00 |
| 7 | Take-out LD1 (`law_u_e_refused_entries_keep_their_visit`) | 2026-12-22 03:36:38 PST | 0 | 101 | 0 / 1 / 0 | 6.40 |
| 8 | Take-out LD2 (`a_refused_name_keeps_the_keys`) | 2026-12-22 03:36:52 PST | 0 | 101 | 0 / 1 / 0 | 0.34 |
| 9 | Take-out LH1 (`save_with_work_in_hand`, `Case::start` frame) | 2026-12-22 03:37:01 PST | 0 | 101 | 0 / 1 / 0 | 20.22 |
| 10 | Restored green: `tests::focus_held::lists::` | 2026-12-22 03:37:29 PST | 0 | 0 | 2 / 0 / 0 | 22.48 |
| 11 | Restored green: `a_refused_name_keeps_the_keys` | 2026-12-22 03:37:56 PST | 0 | 0 | 1 / 0 / 0 | 0.29 |
| 12 | Restored green: `law_u_e_refused_entries_keep_their_visit` | 2026-12-22 03:37:57 PST | 0 | 0 | 1 / 0 / 0 | 6.01 |
| 13 | Item 6 two tests (`dimension_edit::...`, `visit::tests::menus::...`) | 2026-12-22 03:46:19 PST | 0 | 101 | 1 / 1 / 0 | 482.70 |
| 14 | `tests::focus_held::` + `field_choices::` whole | 2026-12-22 03:54:54 PST | 0 | 0 | 20 / 0 / 0 (`13` + `7`) | 345.63 |
| 15 | All 25 filters of `notes/app-source-guards.txt` | 2026-12-22 04:00:40 PST | 1 | 0 | 138 / 0 / 0 | 494.56 |
| 16 | Take-out LH2 (`save_with_work_in_hand`, both savehand frames) | 2026-12-22 04:09:24 PST | 1 | 101 | 0 / 1 / 0 | 929.96 |
| 17 | Restored green: `visit::tests::savehand::save_with_work_in_hand` | 2026-12-22 04:25:03 PST | 1 | 0 | 1 / 0 / 0 | 90.68 |

### Per-filter counts of `notes/app-source-guards.txt` (Run 15: 138 passed, 0 failed, `494.56s`)

| # | Filter | Passed / Total |
| --- | --- | --- |
| 1 | `tests::seam::` | 6 / 6 |
| 2 | `tests::clocks::` | 2 / 2 |
| 3 | `tests::temp_places::` | 7 / 7 |
| 4 | `tests::sources::` | 23 / 23 |
| 5 | `tests::new_features::` | 5 / 5 |
| 6 | `tests::window::` | 5 / 5 |
| 7 | `tests::demo_lines::` | 2 / 2 |
| 8 | `refresh::tests::approx1::routes_come_from_the_code_s_list` | 1 / 1 |
| 9 | `edit_gate::tests::the_table_holds_every_input` | 1 / 1 |
| 10 | `refresh::tests::meanings::` | 14 / 14 |
| 11 | `refresh::tests::seed_off::table::the_table_holds_every_entry` | 1 / 1 |
| 12 | `tests::toolbar_wrap::every_toolbar_button_is_whole` | 4 / 4 |
| 13 | `visit::tests::savehand::first_save_without_a_path` | 1 / 1 |
| 14 | `visit::tests::savehand::save_with_work_in_hand` | 1 / 1 |
| 15 | `visit::tests::savehand::size_of_the_inventory` | 1 / 1 |
| 16 | `editor_entry::tests::transition::support_replies_keep_the_tool_ending` | 1 / 1 |
| 17 | `editor_entry::tests::endings::every_end_as_shown` | 1 / 1 |
| 18 | `editor_entry::tests::endings::every_end_with_every_bar_reply` | 1 / 1 |
| 19 | `refresh::tests::field_numbers::intent::operations::text_input_operations_stay_in_the_table` | 1 / 1 |
| 20 | `senders::field_exits` | 1 / 1 |
| 21 | `senders::saves` | 1 / 1 |
| 22 | `senders::held` | 2 / 2 |
| 23 | `senders::replies` | 1 / 1 |
| 24 | `sketch_tools::relations::close_tests::worker::exits::` | 29 / 29 |
| 25 | `refresh::tests::field_numbers::intent::operations::visits::unheld::` | 20 / 20 |

---

## Windows (102 hidden windows opened, 102 ended by `quit`)

All windows ran with `MAKEPAD_HIDE_WINDOWS=1 --remote`, a copied file path, and private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, logged in `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dc/windows.log`. *(Window #1 was the sandboxed smoke attempt where HAL refused a session; windows #2–#102 all ran outside sandbox and returned `{"ok":1}` on `quit`.)*

- **Item 1 (`f2a`–`f5c`, 12 windows, incl. #1 sandbox attempt):** `f2a_circ_axis_pressed`, `f2b_circ_axis_tab`, `f3a_circ_param0_ret`, `f3b_section_ret`, `f3c_section_tab`, `f3d_row_dir_circle_ret`, `f4a_revolve_list`, `f4b_revolve_cut_list`, `f5a_conflict_empty_ret`, `f5b_conflict_empty_btn`, `f5c_conflict_taken` — all five Review CX findings confirmed gone.
- **Item 3 (`p3a_*`, `p3b_*`, `p3d_*`, `p3h*`, `p3g_*`, 51 windows across initial run, follow-up, and targeted scrolled/short-window run):**
  - `p3a_revolve_shortcuts`, `p3a_mirror_circ_cmd_s`, `p3a_tree_row_menu`, `p3a_tree_focus_revolve`: `Cmd+S` saved safely; all other keys and object-tree keys (`ArrowDown`, `ArrowUp`, `Backspace`, `Delete`, `Return`) blocked while list open.
  - `p3b_escape_in_field`, `p3b_click_other_field`, `p3b_click_view`, `p3b_tree_select`, `p3b_toolbar_undo`, `p3b_two_lists`: no list left open after any transition; no key reached part before list closed.
  - `p3d_prop_abc`, `p3d_driving_abc`, `p3d_extra_sec_circ`, `p3g_circ_param5_count`: property-panel and section-offset refusals reverted text and moved focus to `viewport`, so `Backspace`/`Delete` deleted `Box 1` / `Circular Pattern 1` (Finding 2).
  - `p3d_sketch_size_refused`, `p3d_pattern_count_refused`, `p3d_linpat_body_count1`, `p3d_sketch_row_count_refused`, `p3d_conflict_name_bs_del`: `UNHELD` refusals kept focus in the field and let `Backspace`/`Delete` edit the field.
  - `p3g_scrolled_rename`, `p3g_scrolled_driving`, `p3g_short_conflict_act`, `p3g_short_conflict_click`, `p3h_conflict_refused_offscreen`: offscreen scrolled/short-window fields still took focus and absorbed `Backspace`.
- **Item 4 (`i4_R01..R12` × 3 + `i4_nothing_swallowed` + `i4_sketch_esc`, 38 windows):** all 12 known rows held; nothing swallowed; every deletion restored by `Cmd+Z`.
- **Item 5 (`p5_cl_width_75`, 1 window):** verified Width 60 -> 75 saved to disk.

---

## Probes not run

- Whole app test crate, `solid-model`, `solid-engine`, `demos/*.sh`, and `volumes.sh` (not owed per brief; running on another machine).
- Pressing `Cmd+O` (prohibited; verified by reading `app/src/commands.rs:8-30` that `shortcut(KeyCode::KeyO, logo, true)` returns `None`).
- Visible GPU window with physical hardware keyboard/mouse, held-key repeat, and macOS IME composition.
- Opening a choice/Revolve list while focus is already on `object_list` (without clicking the toolbar button that moves focus to `viewport`); `p3a_tree_row_menu` and `p3a_tree_focus_revolve` tested `object_list` focus with `Target::Row` open, which hits the same `self.tree_menu_open(cx) && !cx.key_focus_takes_text()` check in `main.rs:349`.
- `p3g_short_linpat` height where `feature_pick_value` is onscreen and `feature_pick_count` is simultaneously offscreen (at the tested heights both went offscreen together; covered instead by `p3g_short_conflict_click` where `Save Under Another Name` was onscreen and `conflict_name` opened offscreen).
- Re-verifying the changelog's historical claims about `main` prior to `focusheld1`.

---

## Cleanliness

- `git status --short`: empty.
- Running processes of ours: none (verified via `ps`: no `solid`, `solid-remote`, `cargo`, or `target/release/build/solid` process of ours running; no background task or timer left waiting).
