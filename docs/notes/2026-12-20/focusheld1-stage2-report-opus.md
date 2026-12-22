# focusheld1, stage 2 (the repair): the engineer's report (Opus), 2026-12-20

The hand-back as it came (its only copy), saved by the architect on receipt.

---

focusheld1 stage 2 (the repair, N-633): report. Engineer: Opus subagent. Worktree /Users/edwardtan/git/solid-new/.worktrees/new/trialB, branch focusheld1, head b5dc19e9. Stage 2 began before my first run at 12:43:53 and ended at 15:22:51 (times from `date`, 2026-12-20).

## Findings of my own (first)

1. **The six "held input" rows were a harness fault, not the app's.**
   - In the table at d03556b3, a press given straight to the window in a test left the platform's mouse capture open. The host ends that capture at the release (`fingers.mouse_up`), and the test never went through the host.
   - So a second press in the same window went to the widget the first press had captured (Centre u instead of Centre v).
   - Fixed in the harness at 056bfed8: presses now go through `dispatch_studio_msg` MouseDown/MouseUp, as `dimensions/tests.rs` does. At that commit the rows hold with no change to the app.
   - My earlier claim of a held-input fault is withdrawn.
2. **My first ▾-button guard was wrong, and `dimensions::tests` caught it.**
   - The guard compared the focus with every choice button's area. A button never drawn has `Area::Empty`, so a focus on nothing counted as being on a button, and every key went to the panel: Delete and Cmd+Z did nothing.
   - Fixed: the focus must be non-empty.
   - Held by `tests::focus_held::with_no_field_for_typing_the_keys_reach_the_part` (take-out E below).
3. **Two of my harness edits were wrong or missing, and the whole runs caught both.**
   - I had made the ask table's `after_input` draw at once for a field waiting for its frame. That gave Value the keys before the first key, and 96 of 576 cells of `ask_ends::product` went red: canvas path, standing Value, "awaiting Value was false" and "focus at first key was Value". I put the harness back to ready6's rule (af082a2b); the ask tables are green.
   - fieldundo1's `visits` harness sent keys and Signals but never a frame. The copy's name now takes the keys at the frame that draws it, so in that harness its keys stayed held, and five `unheld` laws went red ("waiting for held input to clear", ConflictName ""). The harness now draws the frame the window asks for when a field is waiting (65d66069); `unheld::` and `field_numbers::` are green.
4. **Thin first: three parts of the repair were removed because no row needed them.**
   - Two guards for a stale focus (B, B2): no row went red without them, including a new "Held" showing (555 held, 0 red).
   - The hold on every key while a choice list is open (C2): it was green when taken out. I added a row that presses the ▾ with the mouse from the view (Route::Pressed). It also holds without C2, because the press gives the button the focus and D's guard covers it.
5. **Not covered:**
   - Mirror's "Plane ▾" (`choose_mirror_plane`) is not a choice field's button, so a key on it still reaches the part, as on main.
   - Shift+Tab can stop on a toolbar button (`add_plane`). Keys there reach the part, as on main; Cmd+Z there answered "Nothing to undo".

## Table counts

| Commit | Rows | Held | Red | Not shown |
| --- | --- | --- | --- | --- |
| d03556b3 (its own commit, 12:45:52–12:48:36, ps=1) | 332 | 282 | 50 | 150 |
| 056bfed8 (harness fixed, still before the repair; the red rows of record, 13:10:50–13:14:04, ps=0) | 330 | 286 | 44 | 150 |
| e19dd6ae, the head's app code (13:50:41–13:55:42, ps=1) | 906 | 582 | 0 | 324 |

- **Red at d03556b3 by cause (50):**
  - A/B, 12: `conflict_name` by Recovery, First and Later, × Body/Sketch/Nothing; `conflict_name` by Click, Later, × 3; `driving_value` by DrivingLabel, First and Later; `driving_value` by Click, Later.
  - C, 16: Circular `param0`, Hole `param1`/`param4`/`param5`, `section_plane`, `copy_direction`, by Click.
  - D, 16: the same fields by their ▾ button.
  - Held input, 6: the harness fault in finding 1.
- **At 056bfed8:** the same A/B 12, C 16, D 16, and no held-input rows.
- **At the head, by group:** AskLarge 8, Driving/Conflict/Bars 48, Extrude/Linear 48, Fillet/LinearPattern/Section 63, sketch forms 129, Panel/Hole/Circular 286.
- **Rows added after the red commit, never run before the repair as a set:**
  - forms Extrude and Linear (the Extrude's choice fields are "not shown" in that form);
  - the Held and Undrawn showings;
  - Route::Pressed;
  - `with_no_field_for_typing_the_keys_reach_the_part`;
  - `a_field_given_the_keys_late_begins_its_visit`.

## The mechanism (app/src/field_keys.rs)

- Every place in the app that gives a text field the keys calls `App::give_field_keys(cx, key, caret)`. Variants:
  - `give_field_keys_from_user`, where the person's press or Return moved the focus;
  - `give_field_keys_next_frame(.., meant)`, for the ask's Value, which must land after the label's click.
- **If the field's area is the one the last frame drew** (`Area::is_valid`), it takes the focus now (`take_key_focus` or its user form), then the caret: select all, end, or keep.
- **Otherwise the request waits** in `App::field_keys`, one slot, which replaces `dimension_value_focus`. While it waits:
  - the window asks for a frame;
  - `deferred_input::hold_for_field_keys` holds every key and text event, and refuses clipboard, composition and drop with a status;
  - at the next Draw (`main.rs` → `field_keys_frame`), the field takes the keys and `replay_deferred_input` gives it what was typed.
- Because the field is focused only where it is drawn, the platform's KeyFocus reaches it. It marks itself as taking text, and fieldundo1's door opens a visit with an empty history, as a click does. That is held by `a_field_given_the_keys_late_begins_its_visit` and the `unheld` laws.
- **Why a new field gets it without its author knowing:** `tests::sources::a_field_takes_the_keys_in_one_place` fails if any app code outside `field_keys.rs` calls `set_key_focus`, `set_key_focus_from_user`, `take_key_focus*` or `restore_key_focus`. The only exceptions are the view, the two bars' buttons, and an area the window itself held in `deferred_input.rs`. So the helper is the only way to focus a field.
- **Sites moved onto it:**
  - Rename (`tree_menu`)
  - `refuse_field` (`edit_gate`)
  - Offset and line entry (`sketch_ui`)
  - `driving_value` (`feature_dimensions`)
  - `conflict_name` (`disk/recovery`)
  - `feature_pick_count` (`commands/picking`)
  - the ask's sites (`dimensions/ask`)
  - the Return chain (`sketch_copies/panel`)
  - `deferred_input`'s text action and its held focus

## C and D

- **C:** after a click in a choice field opens its list (`click_choice_field` in `field_choices.rs`), `choice_field_takes_keys` gives that field the keys (user focus, caret kept). Escape is still taken first by `dismiss_tree_menu` and closes the list.
- **D:** the Tab order is kept and no layout change was made. In `main.rs`, while the key focus is on a choice field's ▾ button (`field_choices::CHOICE_BUTTONS`, which the table checks against layout.rs's ChoiceButton list), a KeyDown goes only to the panel, plus the shortcuts allowed in a field. So a key there does only what a button does. The changelog lists the Tab stop as still open.

## The three sightings as they now go (hidden windows on the release build of the head)

1. **The copy's name**
   - First showing: the focus is on `conflict_name`. "a" goes into the field; Backspace removes it in the field; Cmd+Z brings "a" back in the field. Box 1 stays and its Width stays 70.
   - Later showing (Cancel, Cmd+S, Save Under Another Name again): the focus is on the name. After Backspace, Delete, Cmd+Z and Escape, Box 1 is still there. Clicking in, typing "abc" and pressing Backspace leaves "ab".
2. **A new Row's Direction**
   - By click: Direction has the focus and the list is open (picture). "a" then Backspace act in the field (it reads X) and the list stays open. Escape closes the list (picture). Backspace, Delete, A and Cmd+Z act only in the field; Sketch 1 is unchanged.
   - By Tab from Spacing: the first stop is the ▾ button. Backspace, Delete, A and Cmd+Z change nothing, fields and rows included. The next Tab reaches Direction, and typing "Y" gives "YX".
3. **The dimension's label**
   - Double-click Box 1, click "Width 60": `driving_value` has the focus with 60 selected. Typing 7, 5 gives 75; Return shows "Width 75 mm"; Cmd+S saves; the saved file has `"width": 75.0`.
   - With the strays instead (Backspace, Delete, F, W, Cmd+Z): they act in the field. Box 1 stays and its Width stays 60.

Every other row that was red was also checked in a window, each with the strays (Backspace, Delete, F, W, Cmd+Z):
- the Circular Axis by click and by its ▾ (`choice0`);
- the section's Plane by click and by its ▾ (`choose_section_plane`, which Tab reaches after the field);
- the Hole's Depth, Kind and Size by click, and their buttons `choice1`, `choice4` and `choice5`.

The field took the keys, or the button did nothing, and the part's rows and values were unchanged. One check along the way: the Hole row's caption changing to "(2 of 2 cut)" during one of these windows arrived on its own about 200 ms after opening, with no keys pressed (window v-holewait).

## Changelog (CHANGELOG.md, under v0.34.6, before fieldundo1's entry)

> **A field that comes up for typing takes the keys at once** (`focusheld1`, N-633)
>
> Double-click Box 1 and click its "Width 60 mm" label in the view. The bar shows the width for you to type over. The field used to come up without the keys: typing 7 and 5 changed nothing, and Backspace deleted the box. Now the 60 is selected and takes what you type: 7, 5, Return makes the width 75, and the saved file holds 75.
>
> The name asked for a copy when the file changed on disk did the same, the first time it came up and every time after. Clicking into that name let letters in, but Backspace still deleted the body. Now a field that comes up for you to type in has the keys before anything you type can reach the part. Keys typed before it is drawn wait and then go into it.
>
> Clicking a choice field opened its list but left the keys with the part. Among them are a Sketch Row's Direction, the section's Plane, a pattern's Axis and a Hole's Depth, Kind and Size. A letter could switch the tool, and Backspace or Cmd+Z could change the part. Now the click gives the field the keys. While its list is open no key reaches the part, and Escape closes the list.
>
> **Still open** (`focusheld1`)
> - Tab stops on a choice field's ▾ button as well as on the field (in a feature's panel the button comes first). A key there no longer reaches the part: a letter, Backspace or Cmd+Z does nothing.

I removed "an Extrude's End" from the list because neither the table nor a window showed it.

## Platform note (for the owner of /Users/edwardtan/git/mp; nothing in the platform was edited)

For the platform's owner (focusheld1, N-633): a text field given the focus before it is drawn.
- What a caller meets: `TextInput::take_key_focus` asks the focus for `draw_bg.area()`. A field shown in the same event has no area yet (never drawn: `Area::Empty`) or a stale one (hidden since). The focus then goes to nothing or to the stale area, the field gets no `Hit::KeyFocus`, and `key_focus_takes_text` stays false, so shortcuts take Backspace, Delete, letters and Cmd+Z.
- Place 1, widgets/core/src/text_input.rs, `take_key_focus` (about line 1232): it uses an area that may be Empty or stale, with no check.
- Place 2, platform/src/cx_api.rs, `update_area_refs` (about line 3189): it returns early when the old area is Empty, so the first draw cannot hand a focus on Empty over to the field.
- Place 3, platform/src/event/keyboard.rs, `update_area` (about lines 255–284): a stale focus is moved onto the redrawn area with no KeyFocus event, so the field never says it takes text.
- What would mend it there: a focus asked for a widget whose area is Empty or not valid is kept pending for that widget and given at its next draw, with the KeyFocus event then; and a focus that follows a widget through `update_area` is announced to it (KeyFocus, so takes_text is set again).
- With that, the app's `field_keys.rs` could drop its wait for the frame and keep only its hold of keys until the focus lands.

## Runs

All runs were release, offline, with `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, one at a time, through t.sh. "ps" is the count read before each run.

**Runs at or after the head's app code:**

| Time | ps | Run | Exit | Passed / failed / ignored | Seconds |
| --- | --- | --- | --- | --- | --- |
| 13:50:41–13:55:42 | 1 | `tests::focus_held::` + `tests::sources::` | 0 | 36 / 0 / 0 | 292.14 |
| 13:56:33–14:07:36 | 0 | `dimensions::` | 101 | 185 / 1 / 1 | 656.69 |
| 14:07:56–14:15:39 | 0 | `dimensions::ask_ends::` + the new test | 101 | 71 / 1 / 1 | 453.06 |
| 14:15:52–14:15:56 | 0 | `tests::focus_held::a_field_given` | 0 | 1 / 0 / 0 | 0.09 |
| 14:16:54–14:28:36 | 0 | the seven guards + `tests::focus_held::` + `commands::` `disk::` `edit_gate::` `feature_dimensions::` `field_choices::` `sketch_copies::` `sketch_ui::` `tree_menu::` | 0 | 205 / 0 / 0 | 701.67 |
| 14:28:49–15:03:37 | 0 | `editor_entry::` `deferred_input::` `refresh::tests::field_numbers::` | 101 | 85 / 5 / 0 | 2088.28 |
| 15:04:23–15:05:08 | 0 | the `unheld::` tree | 0 | 20 / 0 / 0 | 29.60 |
| 15:05:19–15:16:24 | 0 | `refresh::tests::field_numbers::` (includes unheld) | 0 | 45 / 0 / 0 | 665.40 |
| 15:19:12–15:22:46 | 0 | `dimensions::ask_table::` | 0 | 28 / 0 / 0 | 208.75 |
| 15:18:56–15:22:24 | 0 | demos v0.5, v0.9, v0.11, v0.12, v0.19, v0.25, v0.28, v0.33 | 0 | 8 passed, 0 did not | — |

- The `dimensions::` failure was `ask_ends::product` (finding 3). The `ask_ends::` failure was the new test, which used the letter "z" that the harness has no key for; fixed by using "x".
- `editor_entry::` and `deferred_input::` were all green in the 14:28 run; the five failures were the `unheld` laws (finding 3).
- `dimensions::` at the head is therefore the 13:56 run for every module except `ask_ends` and `ask_table`, plus the reruns of those two after the harness was put back.

**Earlier runs:**
- 12:45:52–12:48:36, ps=1: the table at its own commit, red (exit 101, 1 passed, 5 failed, 163.68 s).
- 13:10:50–13:14:04, ps=0: the table at the harness fix, red (exit 101, 2 passed, 4 failed, 161.19 s).
- 13:17:09–13:27:32, ps=0: `dimensions::` on the first form, 6 red (exit 101, 180 passed, 6 failed, 1 ignored, 622.91 s); fixed as in finding 2.
- Every iteration run is logged in /private/tmp/claude-501/s/283008210176/scratchpad/opus/focusheld1/runs.log.

**Builds:** `cargo build --release --offline -p solid` and `-p solid-remote-client` (15:16:35–15:16:40). The 4 warnings are not mine: a `makepad_os` cfg and an unused import in `mass_properties.rs`.

## Windows opened and ended

All windows were hidden: `MAKEPAD_HIDE_WINDOWS=1`, `--remote`, a part path, and a private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`. Each was ended by the remote client's quit and confirmed gone ({"ok":1}). None was killed.

| Window | pid | Opened | Ended |
| --- | --- | --- | --- |
| v-label | 23569 | about 15:16:58 | 15:16:59 |
| v-label2 | 23668 | 15:17:03 | 15:17:04 |
| v-copy1 | 23736 | 15:17:10 | 15:17:11 |
| v-copy2 | 23806 | 15:17:16 | 15:17:17 |
| v-rowclick | 23943 | 15:17:21 | 15:17:22 |
| v-rowtab | 24019 | 15:17:22 | 15:17:23 |
| v-rowlist | 24358 | 15:17:36 | 15:17:37 |
| v-circ | 24532 | 15:17:49 | 15:17:49 |
| v-sect | 24572 | 15:17:50 | 15:17:51 |
| v-hole | 24612 | 15:17:51 | 15:17:51 |
| v-holebtn | 24652 | 15:17:52 | 15:17:52 |
| v-holebtn2 | 24734 | 15:18:03 | 15:18:04 |
| v-hole15 | 24852 | 15:18:15 | 15:18:16 |
| v-circbtn | 24948 | 15:18:16 | 15:18:17 |
| v-sectbtn | 24998 | 15:18:17 | 15:18:18 |
| v-sectbtn2 | 25225 | 15:18:33 | 15:18:33 |
| v-holewait | 25260 | 15:18:34 | 15:18:34 |
| v-sectbtn3 | 25595 | 15:18:41 | 15:18:42 |
| v-sectbtn4 | 25941 | 15:18:47 | 15:18:48 |

- The log is /private/tmp/claude-501/s/283008210176/scratchpad/opus/focusheld1/windows.log; the outputs are v-*.txt in that folder.
- The pictures are in /private/tmp/claude-501/s/283008210176/scratchpad/opus/focusheld1/v-rowlist/ (open.png, keys.png, closed.png).
- I never pressed Open, Import STEP, Save As or Export, and never saved a pathless document. "Save Under Another Name" was pressed only to show the name field; no name was submitted.

## Take-outs

Each was taken out alone and restored with `git checkout`; the status was clean after each. Every take-out run had ps=1 except D and E at 13:55–13:56, which had ps=0. "Restored, green" is the set of head runs above; there was no separate rerun after each take-out.

| Take-out | What was taken out | Result | Run | Panic line |
| --- | --- | --- | --- | --- |
| A | the wait for the frame (land at once) | red, 20 rows | `bar_and_dimension`, 13:46:47–13:47:08, exit 101 | `focus_held.rs:814:5`: "20 rows red: conflict_name by Click, Conflict form, Held showing, Body ..." |
| C | the choice click gives the field no keys | red, 3 rows | 13:47:08–13:47:29, exit 101 | "3 rows red: param0 by Click, Linear form, First/Held/Later showing, Body" |
| D | the ▾-button guard, at e19dd6ae | red, 6 rows | 13:55:54–13:56:16, exit 101 | `focus_held.rs:827:5`: "6 rows red: param0 by Button, Linear form, First/Held/Later showing; param0 by Pressed, Linear form, First/Held/Later showing" |
| E | the guard as first written | red | 13:56:17–13:56:23, exit 101 | `focus_held.rs:884:5`: "Delete with the focus on nothing: Selected Box 1 / left: 1" |
| G | `recovery.rs` back to `field.set_key_focus(cx)` | red | 13:48:05–13:48:12, exit 101 | `sources.rs:436:5`: "disk/recovery.rs: set_key_focus( (give_field_keys gives a field the keys)" |
| C2 | the hold of keys while a list is open | green, so removed | 13:48:18 and again 13:49:48–13:50:18 with the Pressed rows (48 + 63 held, 0 red) | none |
| B, B2 | the two stale-focus guards | never red, so removed | — | none |

## Not run

- The whole app crate (as told), and the `tests::` modules of `main.rs` other than the seven guards and `focus_held`.
- Demos other than the eight listed.
- The new rows at the red commit.
- An Extrude's End choice field: not shown in the table's Extrude form and not tried in a window.
- Mirror's Plane ▾ and the toolbar's Tab stops, which are out of scope and unchanged.
- No visible window on the GPU: hidden windows and their pictures only.
- No separate "restored, green" rerun after each take-out.

## git log --oneline ready6..HEAD (22 lines)

```
b5dc19e9 focusheld1: the changelog's open item as Tab goes (the section's button comes after its field)
65d66069 focusheld1: the visits harness draws the frame the window asks for when a field waits for it
af082a2b focusheld1: the ask table's harness draws as before; a late focus begins its visit afresh (a test); the changelog names the choice fields the table holds
e19dd6ae focusheld1: the open list's own hold taken out; a row for the ▾ pressed
23369c56 focusheld1: thinner, as the table holds it; a held showing in the table
8b28a168 focusheld1: a field shown for typing holds the keys (N-633)
056bfed8 focusheld1: the table's presses end as the host ends them, before the repair
ec5a5b47 focusheld1: the table's held-input rows on a curve's fields, before the repair
d03556b3 focusheld1: the table of fields that hold the keys (N-633), red before the repair
d18e76bd Merge branch 'ready6' into focusheld1
```

followed by main's commits a503bf01 … 1c6df673, which are not in ready6 (12 commits).

## git status --short

(empty)
