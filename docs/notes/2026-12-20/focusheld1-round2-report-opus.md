# `focusheld1`, round 2: the engineer's report (Opus), 2026-12-20

The engineer's hand-back of 2026-12-20 (its last run ended 19:22), verbatim. Saved by the
architect on 2026-12-22 at 02:05; the session stood idle between.

---

focusheld1 round 2 (N-656): hand-back. Worktree /Users/edwardtan/git/solid-new/.worktrees/new/trialB, branch focusheld1, head 5af3020c. I changed only app/ and nothing under docs/, vendor/, crates/ or the platform. I merged nothing.

## git log --oneline d7f0fcaa..HEAD
5af3020c focusheld1 round 2: law U (g)'s refused entry keeps the keys (law D)
d9ac32eb focusheld1 round 2: the focus table's window takes the platform's turn after a file's answer
ad240c48 focusheld1 round 2: law D in the window's press, a one-field form's refusal
5d213415 focusheld1 round 2: four laws of an open list and a refusal, the harnesses draw

git status --short: empty.

Nothing of mine is running. ps shows no solid window and no trialB test binary. The only processes found are the three devhub offload jobs (ready9b, ready10, ready11b), which are yours, not mine.

## What each law became, and where (all app/src)

**Law A**
- main.rs `dispatch_window_event`, inside the `Event::KeyDown` block, after `dismiss_tree_menu || click_choice_field`, law B's call and the choice-button guard. It is one check with no list of owners:
  `if self.tree_menu_open(cx) && !cx.key_focus_takes_text() { if let Some(cmd) = shortcut(key.key_code, key.modifiers, true) { self.command(cx, cmd); } return; }`
- If the list's field or the ▾ button has the focus, the earlier field and button paths take the key first.
- Escape is taken before this check, as on main:
  - `dismiss_tree_menu` closes the list;
  - `cancel_question` cancels Revolve, Revolve Cut, Mirror and Circular, as it did.
- Every other key does nothing, with one exception: Cmd+S passes, as it does in a field. savehand::save_with_work_in_hand requires this: Save by button and by Cmd+S must agree while Revolve's list is open. Without the exception, the `Visit(Revolve, Question) files` row went red.

**Law B**
- main.rs, before the button guard: `if let Event::KeyDown(key) = event { self.end_list_turn(cx, key); }`.
- End of `handle_event`: `self.close_list_of_ended_command(cx);`.
- tree_menu.rs:
  - `Target::chooses()` holds for every target except Space, ViewBody, Row and Part.
  - `end_list_turn` closes the list on Tab or Shift+Tab from a field or from the ▾ that holds the keys, and on Return or NumpadEnter in a field.
  - `close_list_of_ended_command` closes a list whose command has ended (a choosing target not `menu_target_selected`). It skips while input is held.
- A click elsewhere still closes the list through `dismiss_tree_menu`, as on main.

**Law C**
- field_choices.rs: `LIST_BUTTONS = [choose_mirror_plane, choose_circular_axis]`.
- tests/focus_held.rs `declared()` finds a "list" kind in layout.rs: a `ButtonOutline{` or `Button{` whose text has ▾ before its first `}`.
- `every_list_button_of_the_layout_holds_the_keys` asserts that the list found equals LIST_BUTTONS. `choose_circular_axis` came in by itself.
- **There is no third.** layout.rs has only these two (lines 296 and 347), plus the ChoiceButton template, which is already covered as CHOICE_BUTTONS.

**Law D**
- panel_text.rs:
  - `answer_fields` now takes `&mut self`.
  - A new `held: Cell<Option<LiveId>>` is set with `last` in the UNHELD door loop, and cleared on Took, Closed or Unchanged.
  - On Refused, the field that keeps the keys is `held` if it is among the keys answered, or else the only key when the form has one field.
  - After the loop, if `refusal_let_the_keys_go(cx, key)`, the app calls `give_field_keys(cx, key, Caret::Keep)`.
- `refusal_let_the_keys_go` reads `cx.next_key_focus()` and returns:
  - true when the focus is going nowhere, or to some other non-text widget outside the object list (for example the Save Copy button);
  - false when it is going to the viewport, to the field itself, to the current text focus, to any UNHELD or shown text field, or into the object list.
- edit_gate::refuse_field already gave the keys back.

## D: the search and the list

`git grep -n "answer_fields("` (every path that answers fields and can refuse):
- actions.rs:446
- commands/picking.rs:522
- disk/recovery.rs:136,163
- edit_gate.rs:242
- file_commands.rs:414
- save_hand.rs:389
- sketch_copies/panel.rs:145,234
- sketch_ui.rs:184,886
- sketch_ui/picking.rs:260,380

`git grep -n "Answer::Refused"` outside tests: each such fn either goes through `answer_fields` or returns the Answer to a caller that does. `ClickAnswer::Refused` in edge_edit is a different type and is excluded.

The guard is tests/sources.rs `a_refusal_keeps_the_keys_in_its_field`. It checks that:
- `answer_fields` calls `give_field_keys`, and so does `edit_gate::refuse_field`;
- `refused.borrow_mut().insert(` appears only in panel_text.rs;
- every non-test fn naming `Answer::Refused` calls `answer_fields` or returns an Answer.

## Harnesses that settle on input_is_held() without drawing

The list comes from `git grep -n "input_is_held()"` over app/src.

**Fixed: each settle loop now calls the new `tests::frame_for_asked_field(cx, app)`.** The helper draws the asked widget at 170×32, runs `field_keys_frame`, then takes the platform's turn (action/handle_actions, KeyFocus, Actions) up to 100 times. The loops:
- dimension_edit.rs settle
- edge_edit/tests.rs (2)
- finish/reach_table.rs settle
- finish/tests.rs (3)
- refresh/tests/bar_answers.rs, bar_answers/finish.rs, bar_answers/support.rs
- refresh/tests/field_numbers/intent/operations.rs (2)
- sketch_tools/stay_tests.rs
- visit/tests.rs
- visit/tests/body_timing.rs `until`
- visit/tests/savehand.rs settle
- savehand `Case::start` also draws the window's frame after `set_up()`, before any press.

Other harness fixes:
- senders.rs:169: draws when `field_keys_waiting()`.
- visits/unheld.rs `answered`: `v.frame()`.
- visits.rs `Visit::settle`: flushes after `wait_for_file`.
- tests/focus_held/win.rs `Win::settle`: after a file's answer, `wait_for_file` and then a settle.

**Already drawing:**
- dimensions/ask_table.rs:611 (`after_input`)
- focus_held/win.rs:114 (`release`)
- visits.rs:272

**Shown not to need it: assertion-only uses with no settle loop:**
- ask_ends/wait/press/input.rs:19,23
- edge_edit/tests.rs:441,1089
- edit_gate/tests/doors.rs:159,214
- finish/tests.rs:2131,2177
- the asserts in sketch_tools/*_tests
- savehand.rs:187,626

## Take-outs

Each was made alone, run, then restored with `git checkout -- app/src`. All restored runs were green afterwards.

| Take-out | Run | Exit | Panic line |
| --- | --- | --- | --- |
| LA (law A check removed) | 18:46:30, 25.7 s | 101 | lists.rs:253, 320 red. First: "A param1 by Click, Hole … Backspace on the view changed the document" |
| LB (`end_list_turn` removed) | 18:47:10, 26.1 s | 101 | lists.rs:253, 43 red: "B param1 by Click … Choice(2, param1) still open after Return" |
| LB2 (end-of-command close removed) | 18:47:43, 26.5 s | 101 | lists.rs:253, 4 red: Mirror, Circular, Revolve, RevolveCut "still open after Command" |
| LC (LIST_BUTTONS = Mirror only) | 18:48:27, 23.6 s | 101, 2 failed | lists.rs:265 (the layout's list does not equal LIST_BUTTONS), and lists.rs:253 (choose_circular_axis still open after Tab and ShiftTab) |
| LD (give-back removed) | 18:48:58, 7.0 s | 101 | visits/unheld.rs:849 law_u_e, 34 of 38 broken (the law D rows) |
| LD1 (one-field rule removed) | 18:57:33, 0.32 s | 101 | tests/focus_held.rs:1039, 16 red: '"" by Save Copy: the keys on another widget' |
| LH1 (Case::start frame removed) | 18:49:13, 17.8 s | 101 | savehand.rs:522, Pick(Copy(Offset), "one"): the Button route and the Cmd+S route differ |
| LH (both savehand frames removed) | 19:07:30-19:22:50, 915.97 s | 101 | savehand.rs:81: "waiting for edit and file answers: Selected Circle 1. Enter the signed distance in Size and press Return to offset the chain." This is the original finding 1, back. |

## Runs

Every run used CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4, release, offline, one at a time, each behind the ps count. ps is that count at the start.

**Early runs:**
- 18:22:46-18:38:05, ps 1, savehand:: exit 101: 5 passed, 1 failed, 917 s. The first helper had no platform turn.
- 18:38:50 save_with_work_in_hand, exit 101, 17.6 s.
- 18:39:57 savehand::, exit 101: 5 passed, 1 failed, 47.9 s.
- 18:41:20-18:42:34 savehand::, exit 0: 6 passed, 73.0 s.
- 18:42:39 lists:: and the source guard, exit 101: 2 passed, 1 failed, 25.1 s. The guard matched ClickAnswer; fixed.
- 18:43:25, 18:44:03, 18:44:39, 18:45:18 law_u_e, exit 101 each, about 7 s each, while I fixed rows.
- 18:45:47 law_u_e, exit 0: 1 passed, 6.9 s (38 cells, 0 broken).
- 18:52:33: refused, ps 2. I waited it out.
- 18:56:50 a_refused_name, law_u_e and the guard, exit 101: 2 passed, 1 failed, 6.0 s. The Win harness lacked a turn after the file's answer; fixed.
- 18:57:19 the same three, exit 0: 3 passed, 6.6 s.

**Whole owed run, 18:57:45-19:06:14, ps 1, exit 101: 156 passed, 2 failed, 502.62 s.** It covered `tests::focus_held::`, `field_choices::` and all 25 guard filters. Per filter, run/passed:
- tests::seam:: 6/6
- tests::clocks:: 2/2
- tests::temp_places:: 7/7
- tests::sources:: 23/23
- tests::new_features:: 5/5
- tests::window:: 5/5
- tests::demo_lines:: 2/2
- approx1 routes 1/1
- edit_gate table 1/1
- meanings:: 14/14
- seed_off table 1/1
- toolbar_wrap 4/4
- savehand first_save 1/1
- savehand save_with_work_in_hand 1/1
- savehand size_of_the_inventory 1/1
- editor_entry transition 1/1
- every_end_as_shown 1/1
- every_end_with_every_bar_reply 1/1
- text_input_operations 1/1
- senders::field_exits 1/1
- senders::saves 1/1
- senders::held 2/2
- senders::replies 1/1
- close_tests::worker::exits:: 29/28, 1 failed
- unheld:: 20/19, 1 failed
- tests::focus_held:: 13/13 (in the same run)
- field_choices:: 7/7 (in the same run)

The two failures:
1. **`chain_commit_callers`**: the known stale fieldundo1 record. The record says "sketch_command finish_sketch"; the code now says "sketch_ui.rs sketch_command_result finish_sketch". It is the same failure as in the go-on round, not mine, and I left it as it is.
2. **`law_u_g_a_refused_entry`**: this test asserted the old behaviour (a refused entry lets the focus go). Law D reverses that, so I changed it from `if kept ||` to `if !kept ||` and updated its doc. **It is a guard whose expectation I changed, so please review it.** Rerun 19:06:46-19:07:13, ps 1, unheld::, exit 0: 20 passed, 25.3 s.

**Builds:** 18:46:03 `cargo build --release -p solid -p solid-remote-client` ok, plus later app rebuilds for the windows, ok.

## Windows

Hidden windows on my head, using the reviewer's winlib.py. Each had --remote, a file path and a private SOLID_DATA_DIR and SOLID_LOCK_DIR. 26 were opened and 26 ended by remote quit.

- **f2 circular axis by press (cd2 box):** focus on choose_circular_axis, list X/Y/Z open. Backspace, Delete, F, W and Cmd+Z changed nothing and the list stayed open. Escape: "Circular Pattern cancelled", list closed.
- **f2 by Shift+Tab:** the stops were cancel_circular, axis_z, axis_y, axis_x, choose_circular_axis. Strays did nothing.
- **f3a (angle.solid, click param0, Return):** the list closed and the focus went to the viewport. A Backspace then removed Circular Pattern 1. No list or field was open by then, which is main's behaviour after any Return in a property field.
- **f3b (section_plane, Return):** the list closed and the focus went to the view. A Backspace deleted Box 1, with no list open.
- **f3c (section_plane, Tab ×3):** the list closed at the first Tab and the focus reached the section_flip checkbox. A Backspace deleted Box 1, as on main.
- **f3d (Row Direction click, Return):** the list closed and the focus stayed in copy_direction. My click did not pick Circle 1 as the reviewer's did: the bar asked to "Pick only points that stand on their own…", so the Row was not applied. This one is only partly reproduced.
- **f4 Revolve and Revolve Cut lists (cd2 AtOnce):** the list of 5 axes was open with the focus on the view. Backspace, Delete, F, W, Cmd+Z, X, Return and Tab did nothing and the list stayed open. Escape: "Revolve cancelled" and "Revolve Cut cancelled", list closed.
- **f5 (empty conflict name, Return):** focus on conflict_name, bar "Enter a new filename or a full path". Strays did nothing and Box 1 was kept.
- **D path: Save Copy on an empty name.** Before the held/one-field fix the focus was on the Save Copy button and a Backspace deleted Box 1. That was a real fault, fixed in ad240c48. After the fix the focus is on conflict_name and strays do nothing.
- **D path: a name that fails on disk ("taken.solid"), by Return and by Save Copy:** "taken.solid already exists. Choose its full name to replace it.", focus on conflict_name, strays did nothing.

## Changelog (v0.34.6 focusheld1 entry)

- The choice-field paragraph now says that Return or Tab closes the list, and so do Tab and Shift+Tab on the ▾, a click elsewhere and the end of the command.
- The Mirror paragraph now covers the Circular Pattern's Axis ▾ and the Revolve and Revolve Cut lists. A key does nothing; Escape closes the list and cancels, as before. "Wherever the keys are while a list is open, only the list's field or button takes them; Cmd+S still saves."
- A new law D paragraph: the copy's name keeps the keys after Return, after Save Copy and after a name the disk refuses, and so do Size, a command's value and count, and the Sketch Row fields.
- The fieldundo sentence now reads "The refusal gives the field the keys back, and Cmd+Z there brings back the entry before it."
- The two sentences you gave are true of the code above. The toolbar's Tab stops are unchanged, and they stay in the open list, as the f2 Shift+Tab window showed.

## New and changed tests

- **tests/focus_held/lists.rs (new):**
  - `an_open_list_keeps_the_keys_from_the_part_and_closes_with_its_turn`: 20 openers and 108 cells, generated from every CHOICE_BUTTON by Click and by Pressed, every list button of the layout, and Revolve and Revolve Cut.
  - `every_list_button_of_the_layout_holds_the_keys`.
- **tests/focus_held.rs:** the old Mirror-only test is gone (lists.rs covers it). New: `a_refused_name_keeps_the_keys`, with "" and "taken.solid", each by Return and by Save Copy.
- **tests/sources.rs:** `a_refusal_keeps_the_keys_in_its_field`.
- **visits/unheld.rs:**
  - the law_u_e R4 rows add a law D column check;
  - the law_u_g change described above.

## Not run

- The app's whole crate, model, engine, demos and volumes (not owed).
- A property-panel field refusal (such as "abc" in param0) in a window.
- A test with the focus on the object tree while a list is open. Law D's code treats the object list as letting the keys go, but no test drives it.
- The toolbar's Tab stops beyond the f2 probe.
- A check of the review's sentences about main's history.
- f3d's Row with Circle 1 actually picked.

The scratch evidence is in /private/tmp/claude-501/s/283008210176/scratchpad/opus/focusheld1/: runs.log, big-run.txt, the takeout-*.txt files and cx/windows.log.
