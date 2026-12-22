# focusheld1, stage 1: the measurement (a field the app gives the keys to holds them): the engineer's report (Opus, 11:41:02 to 12:01:30), 2026-12-20

(Saved whole by the architect from the engineer's hand-back, which is its only copy. The
brief it answers is `focusheld1-stage1-brief.md`.)

focusheld1 stage 1: the measurement is done. No source was changed and nothing was committed. The worktree is /Users/edwardtan/git/solid-new/.worktrees/new/trialB on branch focusheld1 at a503bf01.
Started 11:41:02 PST and finished 12:01:30 PST (times from `date`).

## Counts (first)

**The class.** It has 28 text fields. The list was generated from the `TextInput`/`Field` entries in `app/src/layout.rs`:
- `sketch_size`, `section_plane`, `section_offset`
- `copy_count`, `copy_spacing`, `copy_direction`, `copy_second_count`, `copy_second_spacing`
- `name`, `feature_pick_value`, `feature_pick_count`, `driving_value`
- `param0`–`param7` (the dimension's ask uses `param0`)
- `pos_x/y/z`, `rot_x/y/z`, `density`
- `conflict_name`

**The 44 `set_key_focus` calls outside test files:**
- 2 are test code inside non-test files: `dimension_edit.rs:431` (under `#[cfg(test)] mod tests`, :308) and `dimensions/ask_table.rs:664`.
- Of the 42 real calls, 28 give the keys to the viewport and 2 to buttons (`close_prompt.rs:44`, `file_commands.rs:376`).
- 12 give them to text fields: `tree_menu.rs:421`, `edit_gate.rs:282`, `deferred_input.rs:541` and `:561`, `sketch_ui/picking.rs:248`, `sketch_ui.rs:882`, `feature_dimensions.rs:181`, `disk/recovery.rs:152`, `commands/picking.rs:478`, `dimensions/ask.rs:359`, `:409`, `:544`.
- There are 2 more focus calls under other names: `dimensions/tool.rs:302` and `sketch_copies/panel.rs:267`.

**Route rows.** I measured 54 route rows in 108 hidden windows, plus 62 windows that tried stray keys one key at a time.

**Fields that hold the keys by every route I measured: 16.**
- `sketch_size`: click, line entry, Offset pick.
- `section_offset`.
- `copy_count`, `copy_spacing`, `copy_second_count`, `copy_second_spacing`: click, Tab, Return chain, Ring too.
- `name`: click, Tab, Rename.
- `feature_pick_value`, `feature_pick_count`: click, Tab, Return.
- `pos_x/y/z`, `rot_x/y/z`, `density`: click and Tab.
- `param6` and `param7` were never shown in my runs. By the code they would also hold, which would make 18.

**Fields that do not hold, by route (12 failing rows):**
- **The app's own request** (2 fields, 4 rows): `conflict_name` on its first showing, `conflict_name` on a later showing, `driving_value` on its first showing, `driving_value` after it is shown again. A click into `conflict_name` while it already holds that hollow focus also fails.
- **Click** (3 kinds of field): `copy_direction` on a new Row, `section_plane`, and `param0`–`param5` whenever the feature gives the field a choice. I measured that last one on a Circular Pattern's Axis. In each case the click opens the menu and the focus stays where it was.
- **Tab** (the same 3 kinds): the first Tab stops on the field's ▾ button. On the button the keys go to the document. The second Tab reaches the field. For `section_plane` I measured Shift+Tab.

**Where a stray key changes the document:** in every failing row that has a selection.
- Backspace or Delete deletes what is selected: a body, a feature, a sketch curve, or a Row's seed.
- Cmd+Z undoes the last edit to the model instead of the field's text.
- In a sketch, Return applied a Row with Direction X.

**What Undo does not bring back:** every document change was brought back by Undo or Cmd+Z, and Cmd+Shift+Z brought back what a stray Cmd+Z had undone. The changes Undo does not touch are not document edits: Fit to view, the Move or Arc tool switched on, the selection or picks cleared, and the Row form or inspector closed. While a choice menu is open, a click on the toolbar's Undo only closes the menu.

The table, scripts and logs are in /private/tmp/claude-501/s/283008210176/scratchpad/opus/focusheld1/. The table is table.txt, the driver is fd.py, the stray-key loop is stray.sh, and every window is listed in windows.log.

## The two sightings, reproduced

**1. The copy's name** (run s1). Steps: cd2-box, click the Box 1 row, Width 70 and Return, replace the file on disk, Cmd+S, "Save Under Another Name".
- The focus is on nothing. A letter key does nothing.
- Backspace gives "Deleted Part 1 (Box 1)". Cmd+Z gives "Undo deletion of Box 1. Selected Box 1".
- The second time the bar opens (after Cancel and Cmd+S again), the UI reports the focus in the field and a caret is drawn. Even so, Backspace again deletes Box 1.
- Clicking the field at that point changes nothing: "abc" lands in it, then Backspace deletes the body and the field keeps "abc".
- A click as the first move, while the focus is on nothing, does work.

Stray keys on the first showing:
- With the body selected: Delete also deletes. Return does nothing. Escape gives "Nothing selected". Cmd+Z gives "Undo edit to Box 1" (Width 70 back to 60). "f" fits the view. "w" switches on the Move tool.
- With nothing selected: Backspace gives "Select something to delete". Cmd+Z undoes the Width edit and Cmd+Shift+Z redoes it.
- With a sketch open and Line 2 picked: Backspace gives "Deleted Line 2", and Undo brings it back. "a" switches on the Arc tool. Escape gives "Picks cleared". Return gives "A line outline needs at least three corners".

Stray keys on the second showing:
- Letters land in the field. "f" and "w" also fire Fit and Move.
- Delete deletes the body. Escape and Cmd+Z act on the document. Return reaches the field.

**2. The Row's Direction** (runs r1, r3a–d, kr3).
- On a new Row, a click anywhere in Direction opens the X/Y/Line menu and the focus does not move.
- The first Tab from Spacing lands on "Choose direction". Return from Spacing does reach Direction and holds.
- With Circle 1 picked and the menu open, Backspace or Delete gives "Deleted Circle 1". Return gives "Created 1 linked sketch curve" (applied with X). "a" switches to Arc and drops the form. Cmd+Z brings each one back.
- On an existing Row the Direction field looks disabled, yet it takes the focus and typed text. That is a side note, not a focus fault.

**New, the same class:** a feature's dimension (double-click Box 1, click the "Width 60 mm" label; runs d1–d4d, kd1, kd4, kd1-digits).
- The field shows 60 selected, but the focus is on nothing. Typing 7, 5, Return changes nothing. Backspace deletes Box 1.
- After the inspector is closed and opened again, the focus is reported in the field and digits land in it, but Backspace still deletes Box 1.

## Causes, with file and line

**A. Shown and focused in the same event, never drawn before: the focus is on nothing.**
- The app sites are `disk/recovery.rs:149-152` (`set_visible`, then `set_key_focus`) and `feature_dimensions.rs:156` (driving row shown) followed by `:180-181` (focus).
- In the platform, `TextInput::take_key_focus` calls `cx.set_key_focus(self.draw_bg.area())` (`widgets/core/src/text_input.rs:1232-1233`). For a field never drawn, that area is `Area::Empty`.
- The first draw does not hand the focus over, because `Cx::update_area_refs` returns early when the old area is Empty (`platform/src/cx_api.rs:3189-3191`).

**B. The same sites when the field was drawn before: the focus is reported but the field does not take text.**
- The area is stale. The KeyFocus event goes out when the event settles (`platform/src/os/cx_shared.rs:1845`), before the next draw.
- The hit test returns Nothing for an area that is not valid (`platform/src/event/finger.rs:2090`, `area.rs:225-242`). So the field's own focus handling never runs, and that is where it would mark itself as taking text (`text_input.rs:3429-3430`).
- Every focus move first clears that mark (`event/keyboard.rs:275-284`). The next draw then moves the focus onto the new area (`keyboard.rs:255-268`) without setting the mark again.
- The app asks for its shortcuts before the panel sees the key: `main.rs:438` `shortcut(…, cx.key_focus_takes_text())` (table at `commands.rs:8-31`) and `main.rs:417` `sketch_key`, both ahead of `dispatch_panel_event` at `main.rs:469`. So Backspace, Delete, Escape, Cmd+Z, F, W, Q, E and the sketch's A and Return go to the document. Text events still land in the field.
- Contrast: the close prompt has the same focus fault (measured: focus on nothing), but `main.rs:353-363` routes every key to the panel while it asks, so stray keys changed nothing. The copy bar has no such guard.

**C. Choice fields take the click to open their menu.**
- `field_choices.rs:252-257` (`copy_direction`; `menu_target_selected(CopyDirection)` means "a new Row is pending", `tree_menu.rs:41`), `:261-271` (`section_plane`), `:272-284` (`param0`–`param5` with choices).
- Each returns true at `main.rs:325` before the field sees the press. This is not disabled-field behaviour: `set_disabled` on a TextInput only changes its look and blocks accessibility actions (`text_input.rs:3230`, `:2961`).

**D. Tab order.** A Fill-width child in a row is laid out after its fixed-width siblings (`widgets/core/src/view.rs:1561`, `:1576`). So the field's tab stop (`text_input.rs:3226`) comes after its ▾ button's stop (`button.rs:2050`, which always adds one). This is the platform's layout behaviour.

## What a person with a real mouse would meet, and how sure

- **How the remote client's input arrives.** A remote click is injected as Move, Down, Up through `dispatch_studio_msg` at layout points (`platform/src/remote.rs:2578-2622`). From there it takes the same `Event::MouseDown/Up` dispatch and hit testing as the hardware. A key press is KeyDown, then the letter's text, then KeyUp (`remote_core.rs:1395-1435`), as a keyboard sends.
- **The reviewer's `text` command sends no KeyDown.** That is why "letters go nowhere" there. A real letter also fires the F, W, Q, E and A shortcuts, as my key presses did.
- **Causes A and B do not depend on timing.** The focus is decided inside the click's own event, before any frame. I am highly confident a person meets the same thing. For B a caret is drawn and digits land, which invites exactly the Backspace that deletes. For the dimension, the selected 60 invites typing straight over it.
- **Likelihood, causes A and B.** I think it likely for anyone editing a feature's dimension the way SolidWorks works. For the copy's name it is less common, but the cost is high.
- **Cause C is just as certain** (the press is taken at `main.rs:325` the same way). Whether people type rather than pick from the menu is unknown; the Direction field's hint "X, Y or Line" invites typing.
- **Cause D:** certain for keyboard users.
- **What needs a hand on a mouse:** whether macOS's IME or a held key with repeats changes anything (the remote client cannot repeat a key), and whether a person really sees the caret or selection and acts on it.

## Repairs and their costs (none built)

1. **A and B.** Focus the field after the next Draw and hold keys until the focus lands, as the app already does for the ask's Value field. That pattern is `dimensions/tool.rs:292-305`, `main.rs:472`, and the hold and replay at `deferred_input.rs:344` and `:740`. Use it at `recovery.rs:152` and `feature_dimensions.rs:181`.
   - The cheapest form is a second flag beside `dimension_value_focus`, about 40–80 lines with two tests per site (first showing and later showing) checking that the focus is on the field and takes text, and that Backspace leaves the body. Generalising the flag itself touches the ask's tables.
   - Add as well a guard like the close prompt's for the copy bar: about 6 lines and one test.
   - A platform fix would mend every such site: a focus given to an empty or stale area is taken at that field's next draw. That is a change to the platform, which only the owner makes.
2. **C.** When a click opens a choice menu, also give the focus to the field. It is drawn, so the focus would take. That is 3 sites and a few lines each, plus a check that typed words are accepted when the field loses focus (they are for the plane and for Direction, `inspect_view.rs:150`, `save_hand.rs:357`). Alternatively, send keys only to the menu while it is open (medium cost).
3. **D.** Give the choice fields a fixed width, or move the ▾ out of the tab order. Button has no option for the second (`button.rs:2050`), so the first is a layout change in 3 rows. Or leave it for the platform's owner.

## The rule in one sentence

While the app shows a field for typing and means the next keys for it, the field holds them: the key focus is on it and it takes text, and until then no key changes the document.

## Windows

I opened 108 hidden windows, every one with `MAKEPAD_HIDE_WINDOWS=1 --remote` and private `SOLID_DATA_DIR` and `SOLID_LOCK_DIR`. All 108 were ended with `solid-remote <pid> quit` and confirmed gone (windows.log: 108 starts, 108 quits gone). Afterwards `pgrep` finds none of mine. I used no kill.
- I pressed no Open, Import STEP, Save As or Export.
- Every Save went to a document that has a path, in my own case folders.
- I made no copy: Save Copy was never pressed with a name.
- I ran no cargo command and no run of the app's test binary.

## What I did not try

- Size by Tab (Z5).
- Return chain in an edited Row (R6e).
- Forward Tab into `section_plane`.
- A digit typed on the canvas while a label asks (`ask.rs:544`).
- `deferred_input.rs:541` and `:561` (accessibility and queued focus; `:561` checks `is_valid` first).
- `edit_gate.rs:282`.
- `dimensions/ask.rs:359` and `:409`.
- The open-elsewhere bar (`file_commands.rs:376`).
- `param6` and `param7`.
- Stray keys other than Backspace on the ▾ button for Direction and for the section plane.
- The number of Tabs it takes to reach `conflict_name` (the first Tab goes to the toolbar's New).
- A real mouse and keyboard.

## `git status --short` (trialB)

Empty.
