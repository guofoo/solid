# Review DC, the second read: `focusheld1` round 3 (`980d2d29`) on the trial `0e1c23ac` (the batch `ready19m` with it): the report (agy, Gemini Neon), 2026-12-22

Saved by the architect at its end (the reviewer of rounds 1 and 2 in its own conversation, 08:13 to 09:29), verbatim from its `report2.md`. Its window records, take-out logs and run logs are in `review-dc-focusheld1-round3-evidence/` beside this note. The message it answers is `review-dc-focusheld1-round3-message.md`.

---

Clean

# Review DC (round 3): `focusheld1` round 3 on trial `0e1c23ac` (before: `ee569082`)

Worktree: `/Users/edwardtan/git/solid-new/.worktrees/new/trialC` (HEAD `0e1c23ac`, `ready19m` `ee569082` + `focusheld1` round 3 `980d2d29`; round 3 own diff `e14b128e..980d2d29`, 16 files).
Review folder: `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dc/`.
Verdict: **Clean** — no loss of work and no wrong part or number. All round 2 findings are fixed, all three moved tests match real hidden-window behaviour, all 8 take-outs (`R3P`, `R3S`, `R3C`, `R3H`, `R3W`, `R3N`, `LA`, `LD2`) failed on their named tests and passed when restored, the Tab-from-last-field comparison on `ee569082` confirms no new key leaks to the part, the changelog draft is accurate, and every owed filter (368 passed + 1 main-ignored on item 9's filters; 138 passed on all 25 source guards) passed with 0 failures.

---

## Findings

None.

*(Two minor observations noted for completeness, neither losing work nor causing a wrong part or number: (1) Because `dismiss_tree_menu` now lets a `MouseDown` on a text field pass through to `click_choice_field`, clicking the **same** choice field twice (`r3_i4e_choice_click_twice`: `section_plane` clicked twice) closes and immediately re-opens its list rather than toggling it closed as in round 2; no key reaches the part and `Escape` still closes the list while keeping focus in the field. (2) Under `Still open`, the toolbar-Tab bullet mentions Shift+Tab from Properties to the toolbar, whereas forward Tab from a form's last field onto a non-text control such as `color0`, `section_flip`, `suppressed`, or `roll_back` also lets `Backspace` act on the document—identical to `ee569082`, restored by `Cmd+Z`.)*

---

## Item 1: Round 2 findings replayed

1. **Menus test (`visit::tests::menus::every_row_and_face_menu_command_runs_on_its_menu_target_after_leaving_each_tool`):**
   - **Green on `0e1c23ac`:** `menu table: 2997 cells`, `1 passed; 0 failed` in `411.80s` (`r3_item1_menus`). Zero cells dropped (`2,997` before, `2,997` now).
   - **The 60 `Rename` + `Delete` cells** (`app/src/visit/tests/menus/walk.rs:88-98`, `app/src/visit/tests/agreement.rs:16`): assert **more** than before, not less. Right after `Rename`, `walk.rs` now requires `first.renaming` to be `true`; after `KeyCode::Delete`, it requires `renaming && draft.is_empty() && saved(&mut app) == first.bytes` (keys stay on `name`, draft emptied, document unchanged); after `Return`/`Escape`, it requires `!renaming && draft == named`. `agree()` relaxes `props == expected` only while `name` actively holds key focus (`cx.has_key_focus(name.area()) && props.is_some() && expected.is_some()`), while `walk.rs` checks the exact draft text.
   - **The 18 `Tool(Revolve|RevolveCut)/space/{Fit..Perspective}/Delete` cells** (`walk.rs:63`): `expected` now calls `app.close_tree_menu(&mut cx); app.command(&mut cx, cmd);` so both `actual` and `expected` run the view command with no axis list open (matching the real window where opening the space menu replaces the axis list) and compare every field of `Outcome` before and after `Delete`. No cell dropped and nothing asserts less.

2. **Four Finding 2 windows + `p3b_click_other_field` replayed in hidden windows (`r3_item1.json`):**
   - `r3_i1_param0_abc_neg` (`cd2-box.solid`, Box 1 Width 70): `"abc"` + `Return` -> bar `"\"abc\" is not a number"`, focus `text_field param0`, `param0="70"`, `Backspace` -> `param0=""` (`Box 1` kept); `"-5"` + `Return` -> bar `"Width cannot be \"-5\"; it stays 70"`, focus `text_field param0`, `param0="70"`, `Delete` -> `param0=""` (`Box 1` kept).
   - `r3_i1_driving_abc` (`cd2-box.solid`, Box 1 Width label): `"abc"` + `Return` -> bar `"\"abc\" is not a number"`, focus `text_field driving_value`, `driving_value="70"`, `Backspace` -> `""`; second `"abc"` + `Return` -> `Delete` -> `""` (`Box 1` kept).
   - `r3_i1_circ_count1` (`angle.solid`, Circular Pattern 1 `param5`): `"1"` + `Return` -> bar `"Count must be a whole number from 2 to 200"`, focus `text_field param5`, `param5="3"`, `Backspace` -> `""`; second `"1"` + `Return` -> `Delete` -> `""` (`Circular Pattern 1` kept).
   - `r3_i1_section_offset_abc` (`cd2-box.solid`, Section `section_offset`): `"abc"` + `Return` -> bar `"Section Offset must be a number"`, focus `text_field section_offset`, `section_offset="0"`, `Backspace` -> `""`; second `"abc"` + `Return` -> `Delete` -> `""` (`Box 1` kept).
   - `r3_i1_click_other_field` (`cd2-box.solid`, `section_plane` list `['Front', 'Top', 'Right']` open -> single click on `section_offset`): list closed (`menus=[]`), focus moved directly to `text_field section_offset`, `Backspace` -> `""`, typing `"12"` + `ArrowLeft` + `Delete` -> `"1"`, `Box 1` untouched.

---

## Item 2: Three tests moved in round 3, verified in hidden windows (`r3_item2.json` & `r3_item4.json`)

Each real hidden window matched what the moved test now expects:

1. **Revolve with its axis list open, left by an exit that ends Revolve, then `Delete`:**
   - `r3_i2a_revolve_esc_del` (`cd2-AtOnce.solid`): `Delete` while list open did nothing (`Sketch 1` kept, list open); `Escape` closed list and cancelled Revolve (`Revolve cancelled`); next `Delete` deleted `Sketch 1`, and `Cmd+Z` restored `Sketch 1`.
   - `r3_i2a_revolve_box_del`: clicking `Box` (1st click closed list, 2nd click added `Box 1` and showed `Added Box 1. Revolve cancelled`) left no list open; `Delete` deleted `Box 1`, and `Cmd+Z` restored `Box 1`.
   - `r3_i2a_revolve_undo_del`: after renaming `Sketch 1` -> `Sketch A` and opening Revolve, clicking `Undo` (1st click closed list, 2nd click undid rename and showed `Revolve cancelled`) left no list open; `Delete` deleted `Sketch 1`, and `Cmd+Z` restored `Sketch 1`.
2. **Sketch of 64 circles (`sketch64.solid`): Diameter emptied + Return, with keys typed while the worker has it:**
   - `r3_i2b_64circles_diameter` (Circle 1 `param2` Diameter `"16"` emptied, `Return` sent non-blocking, `"25"` typed immediately while worker solves): nothing hung; bar showed `Diameter 1 stays 16 mm. "" is not a number...`, focus stayed on `text_field param2`, `"25"` landed cleanly in `param2` (`param2="25"`), and `Backspace` edited `param2` to `"2"` without touching `Sketch 1`.
   - `r3_i2b_64circles_worker_refusal` (same on `param0` Centre X `"15"`): bar showed `'' is not a number`, focus stayed on `text_field param0`, `"25"` landed in `param0` (`param0="25"`), `Backspace` -> `"2"`.
3. **After an answered ask, Size 40 and Return with no first point (`r3_i2c_answered_ask_size_40`):**
   - On `cd2-AtOnce.solid`, placed `Diameter 1` on `Circle 1` (`param0="20"`), typed `"24"` + `Return` (bar `Diameter 1 = 24 mm...`, focus `viewport`), switched to `Line` tool (no first point clicked), typed `"40"` in `sketch_size` and pressed `Return`: bar showed `Click the first point before entering a size`, focus stayed on `text_field sketch_size`, `sketch_size` showed `"40"`, and `Backspace` edited `"40"` -> `"4"` without touching `Sketch 1`.

---

## Item 3: Take-outs (each alone, red on named test, restored, green)

- **Menus table (`R3N`):** Round 3's edits in `walk.rs` and `agreement.rs` are test moves, not product lines; the underlying product line that `walk.rs:88-98` holds is `app/src/tree_menu.rs:453` (`self.give_field_keys(cx, live_id!(name), crate::field_keys::Caret::All)`, from round 1; the 18 Revolve space-menu cells depend on Law A, `main.rs:349`, tested as `LA` below). Replacing `tree_menu.rs:453` with `self.ui.text_input(cx, ids!(name)).set_key_focus(cx)` (`R3N`) failed all 180 `Rename` cells (`180 failures in 2997 cells`, `409.50s`), proving the moved assertion holds the product line.

| Take-out | Code taken out | Named test | Start (`date`) | `ps` | Exit | Seconds | Panic line |
| --- | --- | --- | --- | --- | --- | --- | --- |
| R3P | `app/src/commands.rs:153`: disable `keep_refused_field` | `tests::focus_held::refusals::a_refusal_in_the_panel_keeps_the_keys` | 2026-12-22 08:24:42 PST | 0 | 101 | 6.26 | `panicked at app/src/tests/focus_held/refusals.rs:241:5: 22 rows red: name "" by Return, Panel form, Body: (the bar said: Name cannot be empty. Kept Box 1) after the refusal: the keys on the view` |
| R3S | `app/src/inspect_view.rs:373`: disable `keep_refused_field` | `tests::focus_held::refusals::a_refusal_in_a_form_keeps_the_keys` | 2026-12-22 08:24:54 PST | 1 | 101 | 4.20 | `panicked at app/src/tests/focus_held/refusals.rs:241:5: 4 rows red: section_plane "abc" by Return, Section form, Body: (the bar said: Section Plane must be Front, Top or Right) after the refusal: the keys on the view` |
| R3C | `app/src/tree_menu.rs:307`: `return true;` in `dismiss_tree_menu` | `tests::focus_held::lists::an_open_list_keeps_the_keys_from_the_part_and_closes_with_its_turn` | 2026-12-22 08:25:07 PST | 1 | 101 | 26.96 | `panicked at app/src/tests/focus_held/lists.rs:275:5: 20 red: B param1 by Click, Hole form, First showing, Body: name clicked with the list open: the keys on none` |
| R3H | `app/src/panel_text.rs:414`: remove `text.held.set(Some(key))` in `texts` loop | `tests::focus_held::refusals::a_refusal_in_a_sketch_keeps_the_keys` | 2026-12-22 08:25:42 PST | 1 | 101 | 6.08 | `panicked at app/src/tests/focus_held/refusals.rs:241:5: 4 rows red: copy_count "abc" by Button(copy_apply), RowEdit form, Sketch: (the bar said: Count must be a whole number from 2 to 200) after the refusal: the keys on another widget` |
| R3W | `app/src/dimension_edit.rs:290`: disable `keep_refused_field` on worker refusal | `tests::focus_held::refusals::a_refusal_in_a_sketch_keeps_the_keys` | 2026-12-22 08:25:56 PST | 1 | 101 | 5.57 | `panicked at app/src/tests/focus_held/refusals.rs:241:5: 2 rows red: param1 "abc" by Return, AskLarge form, Sketch: (the bar said: 'abc' is not a number) after the refusal: the keys on the view` |
| R3N | `app/src/tree_menu.rs:453`: `give_field_keys(name)` -> `set_key_focus(cx)` | `visit::tests::menus::every_row_and_face_menu_command_runs_on_its_menu_target_after_leaving_each_tool` | 2026-12-22 08:29:00 PST | 1 | 101 | 409.50 | `panicked at app/src/visit/tests/menus.rs:54:5: 180 failures in 2997 cells: Tool(Fillet)/row/Rename/ReturnKey: Rename then ReturnKey: renaming true/true, the name "Fillet 1" then "Fillet 1"` |
| LA | `app/src/main.rs`: disable open-list guard | `tests::focus_held::lists::an_open_list_keeps_the_keys_from_the_part_and_closes_with_its_turn` | 2026-12-22 08:26:09 PST | 1 | 101 | 34.69 | `panicked at app/src/tests/focus_held/lists.rs:275:5: 320 red: A param1 by Click, Hole form, First showing, Body, the keys on View: Backspace on the view changed the document...` |
| LD2 | `app/src/panel_text.rs`: disable one-field rule `keys.len() == 1` | `tests::focus_held::a_refused_name_keeps_the_keys` | 2026-12-22 08:26:51 PST | 1 | 101 | 0.76 | `panicked at app/src/tests/focus_held.rs:1040:5: 16 red: "" by Save Copy: the keys on another widget (Enter a new filename or a full path)` |

Restored green verification after take-outs: `tests::focus_held::refusals::` (`5 passed`, `17.32s`), `tests::focus_held::lists::` (`2 passed`, `50.42s`), `tests::focus_held::a_refused_name_keeps_the_keys` (`1 passed`, `0.32s`), and `visit::tests::` in Item 6 (`29 passed`, including `every_row_and_face_menu_command_runs_on_its_menu_target_after_leaving_each_tool`).

---

## Item 4: One step to the side

1. **All text fields in `app/src/layout.rs` vs `refusals.rs`:**
   - Grepped `TextInput` and `Field{` across `app/src/layout.rs` and `app/src/`: exactly **28** text fields are declared (`sketch_size`, `section_plane`, `section_offset`, `copy_count`, `copy_spacing`, `copy_direction`, `copy_second_count`, `copy_second_spacing`, `name`, `feature_pick_value`, `feature_pick_count`, `driving_value`, `param0`..`param7`, `pos_x/y/z`, `rot_x/y/z`, `density`, `conflict_name`).
   - All 28 are held by `every_text_field_that_can_refuse_is_in_the_table` (`CANNOT` is empty). The only `(form, field)` pair excluded is `(Form::RowEdit, copy_direction)` because Apply ignores an existing Row's Direction (listed in Still open; new Row's `copy_direction` IS held).
2. **Untested texts (`r3_i4b_untested_texts`, `r3_i4b_count_201_and_second`):**
   - Empty `""`, spaces `"   "`, `"0"`, `"-999999"`, 200-char `"xxx..."`, and a second refusal `"stillbad"` straight after the first on Box 1 `param0`; spaces-only `"   "` on `name`; out-of-range `"201"` followed immediately by `"0"` on Circular Pattern `param5`: every single one kept focus on the field with the old value selected whole, and `Backspace`/`Delete` cleared the field (`""`) without touching the part.
3. **Tab from the last field of a form — HEAD (`0e1c23ac`) vs tree before (`ee569082`):**
   Checked out `ee569082` over `app` and `crates`, built `solid`, ran the exact 7-field script (`r3_item4_tab_compare.py before`), then restored `git checkout HEAD -- app crates` and rebuilt HEAD.

   | Field | `ee569082` (before): unchanged / refused Tab target & Backspace | `0e1c23ac` (HEAD): unchanged / refused Tab target & Backspace | Verdict |
   | --- | --- | --- | --- |
   | `density` (`"0"`) | `button color0`, `del=True` / `del=True` (Undo ok) | `button color0`, `del=True` / `del=True` (Undo ok) | Identical to before |
   | `section_offset` (`"abc"`) | `check_box Flip section_flip`, `del=True` / `del=True` (Undo ok) | `check_box Flip section_flip`, `del=True` / `del=True` (Undo ok) | Identical to before |
   | `circ_param5` (`"1"`) | `check_box Suppressed suppressed`, `del=True` / `del=True` (Undo ok) | `check_box Suppressed suppressed`, `del=True` / `del=True` (Undo ok) | Identical to before |
   | `conflict_name` (`""`) | `button Roll Back roll_back`, `del=True` / `del=True` (Undo ok) | `button Roll Back roll_back`, `del=True` / `del=True` (Undo ok) | Identical to before |
   | `fillet_value` (`"abc"`) | `button Apply feature_pick_apply`, `del=False` / `del=False` | `button Apply feature_pick_apply`, `del=False` / `del=False` | Identical to before |
   | `sketch_size` (`"abc"`) | `button Finish Sketch finish_sketch`, `del=False` / `del=False` | `button Finish Sketch finish_sketch`, `del=False` / `del=False` | Identical to before |
   | `row_direction` (`"Q"`) | `button Offset sketch_offset`, `del=False` / `del=False` *(on `ee569082`, clicking `copy_direction` did not focus it and `Q` leaked to viewport!)* | `check_box Second direction copy_grid`, `del=False` / `del=False` | HEAD fixed the click-focus leak |

   Round 3 sends no key to the part on Tab where `ee569082` did not, and every deletion restored cleanly with `Cmd+Z`.
4. **Narrow window with `propswrap1` (`r3_i4d_narrow_wrap`):**
   - At `720x700`, Box 1 `param0` `"abc"` + `Return` kept focus on `text_field param0` with `"70"` selected whole: typing `"85"` without `Cmd+A` replaced `"70"` -> `"85"` and `Return` applied `Width 85 mm`.
   - At `580x650`, `"-5"` + `Return` kept focus on `text_field param0` with `"85"` selected whole: a single `Backspace` cleared `"85"` -> `""` with `Box 1` kept.
5. **Escape, Undo/Redo, choice-list refusal, duplicate name (`r3_i4e_*`):**
   - *Escape after refusal (`r3_i4e_escape_after_refusal`, `r3_i4e_sketch_size_undo_redo_esc`):* `param0` -> `Edit cancelled`, focus `viewport`, `param0="70"`; `section_offset` -> focus `viewport`, `section_offset="0"`; `driving_value` -> closes inspector, focus `viewport`; `sketch_size` -> empties Size, focus `viewport`. Document untouched.
   - *Undo/Redo in refused field (`r3_i4e_undo_redo_refused`, `r3_i4e_sketch_size_undo_redo_esc`):* in `param0` (reverted `"70"`), `Cmd+Z` / `Cmd+Shift+Z` kept focus in `param0` and did NOT undo Box 1's Width 70 -> 60; in `conflict_name` (`"good.solid"` -> `"taken.solid"` refused), `Cmd+Z` brought back `"good.solid"` and `Cmd+Shift+Z` brought back `"taken.solid"`; in `sketch_size` (`"7"` -> `"abc"` refused), `Cmd+Z` brought back `"7"` and `Cmd+Shift+Z` brought back `"abc"`.
   - *Refusal while choice list of same form is open (`r3_i4e_choice_list_refusal_and_dup_name`, `r3_i4e_choice_click_twice`):* on `angle.solid` `param0` (`['X','Y','Z','Use Pick']` open) and `cd2-box.solid` `section_plane` (`['Front','Top','Right']` open), typing `"abc"` + `Return` closed the list (`menus=[]`), refused (`Axis must be X, Y or Z` / `Section Plane must be Front, Top or Right`), kept keys on the field with the old value selected whole, and `Backspace` cleared the field without touching the part.
   - *Name refused because another row has it (`r3_i4e_choice_list_refusal_and_dup_name`):* renaming `Circular Pattern 1` to `"Box 1"` + `Return` showed `Another row is named Box 1. Each row needs a name of its own. Kept Circular Pattern 1`, kept focus on `text_field name` with `"Circular Pattern 1"` selected whole, and `Backspace` cleared `name` to `""` without touching `Circular Pattern 1`.
6. **Engineer's four smaller things (item 1d, `r3_i4f_*`):**
   - *Existing Row's Direction (`r3_i4f_existing_row_real` on `cd2-three.solid`):* typing `"Q"` in `copy_direction` and clicking `Apply Row` showed `The sketch pattern already has these settings.` (`copy_direction="Q"`, no work lost). Also verified existing Row's `copy_count="1"` + `Apply Row` refusal in this same window: kept focus on `text_field copy_count` and `Backspace` cleared `"1"` -> `""`.
   - *Choice list open + click on button (`r3_i4f_row_1d`):* with `copy_direction` list open, 1st click on `Apply Row` closed the list (`menus=[]`); 2nd click applied the Row (`Created 1 linked sketch curve`). No work lost.
   - *Revolve after space menu's `Fit` (`r3_i4f_revolve_space_1d3`):* 1st right-click closed axis list, 2nd right-click opened space menu, `Fit` ran, clicking `Revolve` reopened the 5-item axis list with bar adding `. Revolve cancelled`, and choosing `Line 1` built `Created Revolve 1 about Line 1`. No work lost.
   - *Delete after space menu's `Fit` (`r3_i4f_revolve_space_1d4`):* with Revolve waiting and no list open, `Delete` showed `Deleted Sketch 1. Revolve cancelled`, and `Cmd+Z` immediately restored `Sketch 1`. No permanent loss of work.

---

## Item 5: Changelog draft (`CHANGELOG.md:490-555`)

Checked every sentence of the `focusheld1` entry on `0e1c23ac` against hidden windows:
- **P1–P2 (Width label 60 -> 75, copy name, keys wait before draw):** True (verified in round 2 and `r3_i1_driving_abc`, `r3_i4e_undo_redo_refused`).
- **P3 (choice fields; click on another field closes list and goes on to the field):** True (`r3_i1_click_other_field`, `r3_i4e_choice_list_refusal_and_dup_name`, `r3_i4e_choice_click_twice`, `lists.rs`).
- **P4 (Mirror `"Plane ▾"`, Circular Pattern `"Axis ▾"`, Revolve/Revolve Cut, `Cmd+S`):** True (verified in round 2 + `r3_i2a_*`, `r3_i4f_revolve_space_*`).
- **P5 (`"A field that refuses what you typed keeps the keys."` through `"Tab or a click away from a refused field takes the keys where you sent them, as it does from any field."`):** True of every text field of the window that can refuse (all 28 declared fields of `layout.rs`; the one non-refusing pair `(RowEdit, copy_direction)` is explicitly listed in Still open), verified across `r3_i1_*`, `r3_i2b_*`, `r3_i2c_*`, `r3_i4b_*`, `r3_i4d_*`, `r3_i4e_*`, `r3_i4f_existing_row_real`, and `r3_tab_*`.
- **Still open (`focusheld1`, 5 bullets):** All 5 bullets match the build and cover everything from items 2 and 4 that stays open (choice ▾ Tab stops; Shift+Tab toolbar stops; click on button with choice list open; existing Row Direction ignored by Apply; Revolve pressed again after space menu adding `"Revolve cancelled"`). *(As noted above, the toolbar-Tab bullet could mention forward Tab onto non-text controls like `color0` / checkboxes / `Roll Back` alongside Shift+Tab to the toolbar.)*

---

## Item 6 & All Runs (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, foreground, `ps` counted before every test run)

| # | Run / command | Start (`date`) | `ps` | Exit | Passed / Failed / Ignored | Seconds |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `cargo build --release --offline -p solid -p solid-remote-client` (HEAD `0e1c23ac`) | 2026-12-22 08:14:11 PST | n/a | 0 | build | 36.92 |
| 2 | `visit::tests::menus::every_row_and_face_menu_command_runs_on_its_menu_target_after_leaving_each_tool --nocapture` | 2026-12-22 08:16:23 PST | 1 | 0 | 1 / 0 / 0 (`2997 cells`) | 411.80 |
| 3 | Take-out R3P (`a_refusal_in_the_panel_keeps_the_keys`) | 2026-12-22 08:24:42 PST | 0 | 101 | 0 / 1 / 0 | 6.26 |
| 4 | Take-out R3S (`a_refusal_in_a_form_keeps_the_keys`) | 2026-12-22 08:24:54 PST | 1 | 101 | 0 / 1 / 0 | 4.20 |
| 5 | Take-out R3C (`an_open_list_...`) | 2026-12-22 08:25:07 PST | 1 | 101 | 0 / 1 / 0 | 26.96 |
| 6 | Take-out R3H (`a_refusal_in_a_sketch_keeps_the_keys`) | 2026-12-22 08:25:42 PST | 1 | 101 | 0 / 1 / 0 | 6.08 |
| 7 | Take-out R3W (`a_refusal_in_a_sketch_keeps_the_keys`) | 2026-12-22 08:25:56 PST | 1 | 101 | 0 / 1 / 0 | 5.57 |
| 8 | Take-out LA (`an_open_list_...`) | 2026-12-22 08:26:09 PST | 1 | 101 | 0 / 1 / 0 | 34.69 |
| 9 | Take-out LD2 (`a_refused_name_keeps_the_keys`) | 2026-12-22 08:26:51 PST | 1 | 101 | 0 / 1 / 0 | 0.76 |
| 10 | Restored green: `tests::focus_held::refusals::` | 2026-12-22 08:27:01 PST | 1 | 0 | 5 / 0 / 0 | 17.32 |
| 11 | Restored green: `tests::focus_held::lists::` | 2026-12-22 08:27:26 PST | 1 | 0 | 2 / 0 / 0 | 50.42 |
| 12 | Restored green: `tests::focus_held::a_refused_name_keeps_the_keys` | 2026-12-22 08:28:16 PST | 1 | 0 | 1 / 0 / 0 | 0.32 |
| 13 | Take-out R3N (`every_row_and_face_menu_command_...`, `tree_menu.rs:453`) | 2026-12-22 08:29:00 PST | 1 | 101 | 0 / 1 / 0 (`180/2997 failed`) | 409.50 |
| 14 | `cargo build --release --offline -p solid` (`ee569082` checked out for Tab comparison) | 2026-12-22 08:36:33 PST | n/a | 0 | build | ~10 |
| 15 | `cargo build --release --offline -p solid` (`0e1c23ac` restored) | 2026-12-22 08:36:53 PST | n/a | 0 | build | ~9 |
| 16 | Item 6 Run 1: Engineer's 10 Item-9 filters | 2026-12-22 08:37:59 PST | 0 | 0 | 368 / 0 / 1 | 2463.34 |
| 17 | Item 6 Run 2: All 25 filters of `notes/app-source-guards.txt` | 2026-12-22 09:20:29 PST | 0 | 0 | 138 / 0 / 0 | 425.82 |

### Per-filter counts — Item 6 Run 1 (Engineer's item 9 filters: `368 passed; 0 failed; 1 ignored`, `2463.34s`)

| Filter | Passed / Failed / Ignored |
| --- | --- |
| `visit::tests::` | 29 / 0 / 0 |
| `tests::focus_held::` | 18 / 0 / 0 |
| `field_choices::` | 7 / 0 / 0 |
| `refresh::tests::field_numbers::` | 45 / 0 / 0 |
| `dimension_edit::` | 16 / 0 / 0 |
| `edit_gate::` | 22 / 0 / 0 |
| `commands::tests::` | 30 / 0 / 0 |
| `inspect_view::tests::` | 10 / 0 / 0 |
| `tree_menu::tests::` | 5 / 0 / 0 |
| `dimensions::` | 186 / 0 / 1 (`dimensions::ask_ends::undo::law_u_e_the_asks_refused_text_keeps_its_visit`, main's ignore) |

### Per-filter counts — Item 6 Run 2 (`notes/app-source-guards.txt`, 25 filters: `138 passed; 0 failed`, `425.82s`)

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

## Windows (53 hidden windows opened, 53 ended cleanly with `{"ok":1}` on `quit`)

All 53 windows ran with `MAKEPAD_HIDE_WINDOWS=1 --remote`, a copied/generated `.solid` file path, and private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`, logged in `/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dc/windows_r3.log`:
- **Item 1 (5 windows):** `r3_i1_param0_abc_neg`, `r3_i1_driving_abc`, `r3_i1_circ_count1`, `r3_i1_section_offset_abc`, `r3_i1_click_other_field`.
- **Item 2 (6 windows):** `r3_i2a_revolve_esc_del`, `r3_i2a_revolve_box_del`, `r3_i2a_revolve_undo_del`, `r3_i2b_64circles_worker_refusal`, `r3_i2b_64circles_diameter`, `r3_i2c_answered_ask_size_40`.
- **Item 4 on HEAD (28 windows):** `r3_i4b_untested_texts`, `r3_i4b_count_201_and_second`, `r3_i4d_narrow_wrap`, `r3_i4e_escape_after_refusal`, `r3_i4e_undo_redo_refused`, `r3_i4e_undo_redo_sketch_size`, `r3_i4e_choice_list_refusal_and_dup_name`, `r3_i4e_choice_click_twice`, `r3_i4f_row_1d`, `r3_i4f_revolve_space_1d3`, `r3_i4f_revolve_space_1d4`, `r3_i4f_existing_row_dir`, `r3_i4f_existing_row_real`, `r3_tab_head_density_unchanged` (initial failed click on scrolled `density`), plus the 14 `r3_tab_head_*` windows (7 fields × unchanged/refused).
- **Item 4 on `ee569082` (14 windows):** 14 `r3_tab_before_*` windows (7 fields × unchanged/refused).

---

## Probes not run

- The app's whole crate, `solid-model`, `solid-engine`, `demos/*.sh`, and `volumes.sh` (not owed; running on another machine).
- Round 2's other six take-outs beyond `LA` and `LD2` (brief asked for two of round 2's eight; all eight were run in round 2).
- Visible GPU window with physical hardware keyboard/mouse, held-key repeat, and macOS IME composition.
- Clicking `Open`, `Import STEP`, `Save As`, `Export STL`, `Export STEP`, or saving a pathless document (prohibited).

---

## Cleanliness

- `git status --short`: empty.
- Running processes of ours: none (verified via `ps`: no `solid`, `solid-remote`, `cargo`, or `trialC` test binary running; no background task or timer left waiting).
