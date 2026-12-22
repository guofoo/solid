# `focusheld1` round 3: the engineer's hand-back (Opus), 2026-12-22

Saved by the architect on its arrival (about 08:03), verbatim: the hand-back is the only copy of an Opus engineer's report. Branch `focusheld1`, head `980d2d29`, worktree `.worktrees/new/trialB`.

---

focusheld1 round 3: hand-back (worktree `/Users/edwardtan/git/solid-new/.worktrees/new/trialB`, branch `focusheld1`, head `980d2d29`)

Every owed filter is green on the final head: 476 passed, 0 failed, 1 ignored (on main's record), 2571.68 s. Three tables went red in the first run of all the owed filters on this round's head (06:42 below), and all three are fixed by test changes only.

## 1. What I found myself

**a. Round 2 broke the visit table, and the first repair was wrong.**
- `every_tool_at_every_stage_left_by_every_exit_leaves_only_what_the_person_selected` was red with 56 failures, all Revolve or Revolve Cut with the axis list open. Round 2's law A swallowed the cell's Delete.
- My first repair (`e5e08a02`) was wrong in 60 cells. In those cells an exit (Select, Plane, Undo, a row press, ...) had already ended Revolve. The window then closes the list by law B (`close_list_of_ended_command` runs after every event). The harness gives the exit by `app.command`, so its list stayed open.
- Fixed in `072cdd2f`: `end()` calls `close_list_of_ended_command` first. Then, only while a list is still open, Delete must change nothing and leave the list open; then the list is closed as a click closes it, and the cell's Delete follows.
- Green now.

**b. This round's worker-refusal change made the operations table hang** (`refresh::tests::field_numbers::intent::operations::operation_by_selection_row_and_exit`).
- It waited out its 900 s every time: Diameter seed (64 circles, so the edit goes to the worker), Cut, caret 0, selection 2, Return.
- A temporary readout found it (since removed): queue = 3 entries held behind the worker, `settling_focus` stuck on true, and nothing else held.
- What happens:
  1. The worker refuses `""`.
  2. `finish_dimension_edit` calls `keep_refused_field`, which gives `param0` the keys, so the next focus differs from the current one.
  3. `replay_deferred_input` sets `settling_focus` and raises `ResumeInput`.
  4. The module's `send` handed that back, but it never gives the platform's turn that lands the focus. The replay raised a second `ResumeInput` outside any capture, which was lost.
- The window gives that turn after every event, and the `Win` harness's R3W rows go through this same path green.
- Fixed in the test (`072cdd2f`): the module's own `send` now gives the platform's turn after each event (the focus lands, `Event::KeyFocus`, the window's actions until nothing moves).
- The whole module is green: 43 passed, 579.72 s. The product step is as intended: input typed during the worker's wait plays into the kept field after the keys land.

**c. Round 2 turned `dimensions::ask_ends::wait::corrections` red, and nobody had run it.**
- 6 of 252 cells: after an answered ask, Size takes 40 and Return with no first point gives "Click the first point before entering a size". Size now keeps the keys where the table expected "none".
- It is just as red on round 2 + main (`e14b128e`), so it is round 2's law D on `sketch_size`. Round 2 did not run `dimensions::`.
- Moved by reason in `980d2d29`: the focus is expected on "Size", and the field's text stays "40" as before.

**d. Smaller things.**
- An existing Row's Direction field takes typing, and Apply ignores it ("The sketch pattern already has these settings.").
- With a choice list open, a click on a button (Apply Row) only closes the list.
- Pressing Revolve again after the space menu reopens the axis list, and the bar adds "Revolve cancelled".
- After the space menu's Fit, with Revolve waiting and no list open, Delete deletes the selected sketch: "Deleted Sketch 1. Revolve cancelled". Main does the same.

## 2. The merge
- `git merge main` made merge commit `e14b128e`, with no conflicts.
- Only `CHANGELOG.md` was changed both by my commits and by main. It merged by itself: main's shell entries sit above, and my focusheld1 entry is whole.
- Main's app changes: `export.rs`, `export/step.rs`, `mass_properties/about/walls.rs`, and `sketch_tools/chain_exit_tests.rs` (the record now names `sketch_command_result`).
- The build after the merge was OK. The unused `show_number` warning in `mass_properties.rs` is main's.

## 3. Finding 1: the menus table (`visit::tests::menus::every_row_and_face_menu_command_runs_on_its_menu_target_after_leaving_each_tool`), green

**Rename then Delete (60 cells).**
- Before: Rename gave `name` the keys, but the harness never gave the platform's turn. Delete reached the document as a shortcut, and both walks deleted the row. The cell compared the two walks.
- Now: after Rename the cell requires `renaming`. Delete keeps it renaming, empties the name's draft, and leaves the saved bytes as before. Return or Escape ends renaming with the draft equal to the name. `agree()` accepts the draft while `name` holds the keys.
- No cell dropped.

**Revolve or Revolve Cut with the space menu (18 cells).**
- Before: the expected walk kept the axis list open, so law A swallowed its Delete, while the actual walk's Delete acted.
- Now: the expected walk closes the list first (`close_tree_menu`, then the command), as the window does. The first right-click closes the list, and the second opens the space menu. The two walks agree.

**Can a person still give Revolve its axis?** Yes, in a hidden window (`r3_revolve_space_menu`):
- the list is closed by the first right-click;
- Fit is chosen from the space menu, and Revolve is still waiting;
- Revolve pressed again reopens the list (the bar also says "Revolve cancelled", item 1d);
- choosing Line 1 gives "Created Revolve 1 about Line 1".

## 4. The text fields (28 declared in `layout.rs`)
The fields: `sketch_size`, `section_plane`, `section_offset`, `copy_count`, `copy_spacing`, `copy_direction`, `copy_second_count`, `copy_second_spacing`, `name`, `feature_pick_value`, `feature_pick_count`, `driving_value`, `param0`..`param7`, `pos_x/y/z`, `rot_x/y/z`, `density`, `conflict_name`.

Every one can refuse, so `CANNOT` is empty. Texts refused:

| Field | Refused texts |
| --- | --- |
| `name` | `""`, and another row's name |
| `conflict_name` | `""` |
| counts | "abc", "1" |
| `density` | "abc", "0" |
| Circular Count (`param5`) | "abc", "1" |
| Body sizes (`param0..2`) | "abc", "-5" |
| every other field | "abc" |
| an existing Row's Direction | nothing (Apply ignores it, item 1d) |

**On a refusal by Return or by the form's button:**
- The field keeps the keys.
- A field the panel republishes goes back to its old value with that text selected whole (Width "abc" shows 70, selected). A form field keeps what was typed, with the caret kept.
- The paths:
  - Properties: `commit_fields` + `keep_refused_field`;
  - the section: `section_actions`;
  - the sketch worker's answer: `WorkerExit::Keys` → `finish_dimension_edit`;
  - forms: round 2's `held`, which now covers the texts of an existing Row too.

**On the way out by Tab:** the keys go where Tab sends them, the same as Tab from that field holding its own text (tested against a twin window). By kind:
- A field with a next field or choice button passes the keys to it (`param0` → `param1`, `rot_z` → `density`, `section_plane` → its ▾, `copy_spacing` → Direction ▾). Backspace there changes no document.
- The last field of a form passes them to the next Tab stop outside the form: Hole `param7`, Circular `param5`, Linear `param2`, `density`, `section_offset`, `sketch_size`, Fillet's value, `conflict_name`, a Row's last field. There, with a body selected, Backspace deletes it, exactly as from that field with no refusal. This is the toolbar's Tab stops, now in the still-open list. The refusal itself sends no key to the part.
- The ask keeps its field on Tab.

**On the way out by a click elsewhere:** the keys go where the click sends them. A click on the view gives them to the view; a click on another field gives them to that field. No document changed in the windows or the rows.

## 5. The table (`app/src/tests/focus_held/refusals.rs`, new)
- Every field, every form that shows it, every text it refuses, by Return, by the form's button and by Tab, plus Held rows (a Return held behind the large sketch's worker). After a Return or button refusal:
  - the field is shown, holds the keys and takes text;
  - Backspace and Delete change the field and not `seen()`;
  - the keys are then sent to the view and the field clicked again (keys back);
  - another field is clicked (it holds the keys) and then this one again (keys back).
- Rows held, 0 red: Panel + Driving 44; feature panels 48; forms 31; sketch 44. Total 167. `every_text_field_that_can_refuse_is_in_the_table` is green.
- `lists.rs` gains `End::ClickField`: 20 owners, 128 cells, 0 red.
- **Red on round 2's product files** (`e14b128e`, with these tests):
  - Panel 22 of 44; feature panels 24 of 48; forms 4 of 31; sketch 9 of 38 (before the held name row was added). 59 rows in all.
  - The every-field test named 19 fields with no refusal held.
  - lists: 20 red (ClickField).
  - Panic line: `refusals.rs:239:5: 22 rows red: name "" by Return, Panel form, Body: ... after the refusal: the keys on the view`.
- **The reviewer's four windows, replayed in hidden windows on head `8727c4bf`; each kept the keys, and Backspace edited the field, not the part:**
  - Width "abc": "is not a number"; with "-5": "Width cannot be "-5"; it stays 70";
  - the label's value "abc" (Driving);
  - Circular Count 1: "Count must be a whole number from 2 to 200";
  - Offset "abc": "Section Offset must be a number".
- Leave-and-return in a window: a click on the view, then on the field, gives the field the keys again; a click on another field and back does the same. No document change.

## 6. Item 3: it was the app's, and it is fixed
- `dismiss_tree_menu` swallowed the click that closed a list.
- Now a click on a text field closes the list and goes on to the field, and on to its own list if it is a choice field.
- Held by the lists table's `ClickField` rows. In a window: with the Plane list open, a click on Offset gives Offset the keys, and Backspace edits it; Box 1 stays.

## 7. The changelog's draft (committed in `CHANGELOG.md`, for the architect to word)
- "A field that refuses what you typed keeps the keys" is true of every text field. It covers the copy name, Size, a command's value and count, a Sketch Row's fields, Properties (name, sizes, counts, position, rotation, density), a dimension's value, and the section's Plane and Offset. The old text is selected; Tab or a click away takes the keys where sent.
- The choice paragraph: a click on another field closes the list and goes on to the field.
- Still open:
  - Shift+Tab from Properties goes through the tree rows to the toolbar buttons, and a key there still reaches the part ("with the keys on Intersect, Backspace deleted Box 1");
  - with a list open, a click on a button only closes the list;
  - an existing Row's Direction takes typing that Apply ignores;
  - Revolve pressed again after the space menu says "Revolve cancelled".

## 8. Take-outs (each alone, then restored and green)

**Round 3's:**

| Take-out | Result | Panic line |
| --- | --- | --- |
| R3P (Properties) | red | `refusals.rs:241:5`, 22 rows, first `name "" by Return, Panel form, Body` |
| R3S (section) | red | 4 rows, `section_plane "abc" by Return, Section form, Body` |
| R3C (click on a field with a list open) | red | `lists.rs:275:5`, 20 red, "...name clicked with the list open: the keys on none" |
| R3H (existing Row's texts) | red | 4 rows: RowEdit `copy_count` "abc" and "1" by Button, `copy_spacing` by Return and by Button |
| R3W (worker refusal) | red | 2 rows: AskLarge `param1` "abc" by Return and by Held |
| R3R, R3K (held Return replay in `deferred_input`) | green | unreached by any input, so that change was reverted (`8727c4bf`) |

- The visit and menus test changes are test moves, not repairs. They have no take-out; the menus table's (R3N) was not run.
- The hang in item 1b is shown by the old `send`: 905.29 s, `operations.rs:385:13: waiting for the dimension before Save: Cut ... caret=0 selection=2 case=0`.

**Round 2's eight, on the new head, all red:**

| Take-out | Panic line |
| --- | --- |
| LA | `lists.rs:275`, 320 red |
| LB | 43 red, "still open after Return" |
| LB2 | 4 red, "MirrorPlane still open after Command" |
| LC | `lists.rs:287` and `:275` |
| LD | `unheld.rs:850`, "law D: the keys on nowhere \| FilletRadius \| Return" |
| LD1 | `focus_held.rs:1040`, 16 red |
| LH1 | `savehand.rs:522` |
| LH | `savehand.rs:81`, 959.39 s |

## 9. Runs
Every run had `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, release, offline, one at a time, with the count read first. The log is `/private/tmp/claude-501/s/283008210176/scratchpad/opus/focusheld1/runs.log`.

| Start-end | Count | Filters | Exit | Result |
| --- | --- | --- | --- | --- |
| 05:03 to 05:27 | | refusals and lists iterations | | see the log |
| 05:08:10-05:21:22 | 0 | `visit::tests::` | 101 | 28 passed, 1 failed (the visit table, item 1a), 791 s |
| 05:28 to 05:54 | | the take-outs above | | |
| 05:55:12-06:42:13 | 0 | all owed filters | 101 | 473 passed, 3 failed (items 1a, 1b, 1c), 2794.95 s |
| 06:45:57-07:01:12 | 0 | `operation_by_selection_row_and_exit` | 101 | the hang, 905.29 s |
| 07:01 to 07:04 | 0 | the same, with the temporary readout | 101 | three runs, about 5 s each |
| 07:05:21-07:15:14 | 0 | `refresh::tests::field_numbers::intent::operations::` | 0 | 43 passed, 579.72 s |
| 07:15:43-07:18:07 | 0 | `dimensions::ask_ends::wait::corrections` on `e14b128e`'s `app/src` | 101 | 6 of 252 red, 108.52 s; restored |
| 07:18:24-08:01:48 | 0 | all owed filters, final head | 0 | 476 passed, 0 failed, 1 ignored, 2571.68 s |
| 08:02:08-08:02:25 | 1 | `tests::focus_held::refusals:: --nocapture` (Tab destinations) | 0 | 5 passed, 16.28 s |

Per filter in the final run (all 0 failed):

| Filter | Passed |
| --- | --- |
| `visit::tests::` | 29 |
| `tests::focus_held::` | 18 |
| `field_choices::` | 7 |
| `refresh::tests::field_numbers::` | 45 |
| `dimension_edit::` | 16 |
| `edit_gate::` | 22 |
| `commands::tests::` | 30 |
| `inspect_view::tests::` | 10 |
| `tree_menu::tests::` | 5 |
| `dimensions::` | 186, plus 1 ignored (`law_u_e_the_asks_refused_text_keeps_its_visit`, main's ignore) |

All 25 guard filters were green, among them `tests::sources::` (23 passed) and `savehand` (3 of 3). My counting script sums 470 across the filters; cargo's line says 476.

Windows: 25 hidden windows were opened and all 25 quit with `{"ok":1}`. The last two (07:06) found that a sketch's Properties show no dimension field.

## 10. Not run
- The app's whole crate, the engine and model crates, the demos.
- The menus take-out (R3N).
- A window for an existing Row's refusal.
- A real-window large-sketch worker refusal: it needs the sketch editor's label coordinates. It is held by the AskLarge rows in `Win`, and R3W goes red without the change.
- Replay windows for `deferred_input`.

## 11. `git log --oneline --first-parent 5af3020c..HEAD`
(102 commits with main's)
```
980d2d29 the ask's corrections: Size refusing a size with no first point keeps the keys (law D on Size, from round 2)
072cdd2f the visit table closes a list whose command ended before its Delete (law B, ...); the operations table gives the platform's turn after each event (...)
8727c4bf focusheld1 round 3: the held Return's replay as it was (...)
2db4774d focusheld1 round 3: the refusal table's held rows include a name the window answers itself, played after the worker
e5e08a02 focusheld1 round 3: a worker's or a held Return's refusal keeps the keys; the visit table closes an open list ...; the changelog's draft
1de0f63f focusheld1 round 3: a refusal in the panel, the section and an existing Row keeps the keys; a click on a field closes a list and goes on to it; the menu table moves by reason
e14b128e Merge branch 'main' into focusheld1
```

## 12. `git status --short`
Clean (empty).

## 13. Nothing of mine is still running
- No test binary, window or script of mine is running.
- The background runs ended, and the monitor I started was stopped.
- The app-test run counted at 08:02 belonged to someone else, not me.

Run outputs are in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/focusheld1/r3/`: `final-run.txt`, `final-run-2.txt`, `opsel-*.txt`, `ops-1.txt`, `corrections-on-e14b.txt`, `refusals-tab.txt`, `red-on-round2.txt`, `windows.log`, `probes-*.json`.
