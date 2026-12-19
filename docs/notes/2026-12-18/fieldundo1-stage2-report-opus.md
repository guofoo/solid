# fieldundo1, stage 2: the engineer's hand-back (head `6486a8d2`)

(Saved by the architect from the engineer's final message, 2026-12-18, 22:18; the engineer is an Opus subagent and this message is the only copy of its report.)

Repaired: 0 of 23,868 law U cells now write what nobody typed in the visit; on the unchanged source 1,723 did. That is 1,100 of 22,896 in the table, 100 of 432 across visits, 2 of 8 across rows, 1 of 4 with the meaning changing under the focus, 30 of 72 in the sketch row and 50 of 120 against the Box's hand figure. The 288 Section cells were 0 before and after. The 48 Save As cells were written after the change and were not run on the base; with the exit's break taken out, 20 of them go red.

**Two fields of (iii) are left, under the stop rule.** `sketch_size` and `feature_pick_value` write what nobody typed, through the cross-visit cell only. They need a visit to begin at the door for fields that are not in `panel_text.texts`. Their own exits already empty the history (the app's `set_text("")` and `set_text` when the form opens), so "the same helper at their own exit" would change nothing. `feature_pick_count` and `conflict_name` were not measured (see probes not run). None of the four was changed.

## Section 1 measurements (before any source change; the full tables are in progress.md)

**(i) A binding that changes under the focus.** From the code, the binding changes when:
- the row changes (`props_item`);
- the row's Meaning changes (a choice row, a check box of TOGGLES, the cylinder's other end, or any caption for a row with no list of dependencies);
- the panel changes kind (Edit Sketch, the driving dimension);
- a sketch pattern member is picked, or `forget_pattern` runs after Apply.

Whether the focus stays, measured in hidden windows:
- **Mouse click or remote `press` on a row or a check box:** the focus leaves the field, so law (a) covers it.
- **Remote/VoiceOver `toggle` on "Both sides":** the focus stays in Extrude 1's Depth. I typed "1" and erased it, toggled, and Cmd+Z showed "1001"; Return wrote height 1001.0. A cell reaches (c), so (c) is built at the publish.

**(ii) The ways the focus arrives.** A click, Tab and Shift+Tab, the accessibility FOCUS (the remote's `ui act focus` and `ui type`), and `set_key_focus` in code:
- `edit_gate.rs:282` refuse_field;
- `deferred_input.rs:536` and `:556`;
- `feature_dimensions.rs:181`;
- `tree_menu.rs:421`.

Cross-visit cells before the change (Box 1 X, "1" typed and erased, then away and back):

| Way back | Shown after Cmd+Z | File |
|---|---|---|
| Click | 2.1234571 | 2.1234571 written |
| Shift+Tab | 2.1234571 | 2.1234571 written |
| Accessibility FOCUS | 2.1234571 | 2.1234571 written |
| Code (harness only) | | counted in the 100 of 432 below |

In the harness, 4 ways by 4 follow-ups gave 100 of 432 faults.

**(iii) Fields the door does not hold.** These are `sketch_size`, `feature_pick_value`, `feature_pick_count`, `conflict_name`, and the `copy_*` fields while a row is being created (binding None).
- **feature_pick_value:** the stage 1 cell gives 0 faults (Cmd+Z shows the form's given "2"). The cross-visit cell writes radius 3.0, typed and erased in an earlier visit.
- **sketch_size:** the stage 1 cell gives 0 faults. In the cross-visit cell, Cmd+Z brings back the "7" that had been typed and erased.

Count: 2 write what nobody typed, 2 not run.

## Where the break is, and why no key can pass it

All of it is in `app/src/panel_text.rs`. `break_history` gives the field its own text through `set_text`, which empties the history whatever the text, sends no Changed and keeps the caret and the selection. It is called in three places:
- **At the door.** `dispatch_panel_event` first calls `open_panel_visit`. On every event, the visit closes if its field no longer has the focus, so the door sees the focus leave (the leaving `KeyFocus` passes through here). On KeyFocus, KeyDown, KeyUp, TextInput, TextRangeReplace and TextCut, it opens the focused field's visit before the event reaches the widget. A field with no draft starts that visit with an empty history; a refused draft keeps its own (law (e)).
- **At an exit.** `end_panel_input(cx, key)` runs at every exit (`enter_field`, `hold_field_exits`, and both Section exits).
- **At a new binding.** `publish_panel_text` calls `set_text` whenever the binding differs (law (c)).
- **Accessibility edits.** `apply_panel_request` handles SET_VALUE and REPLACE_TEXT, which do not pass through the door, so it opens its own visit.

`dispatch_panel_event` holds the only `ui.handle_event` (an existing guard), and a new guard, `one_place_puts_a_field_in_the_panels_texts`, keeps `publish_panel_text` as the only place a field enters `texts`.

**Finding: Save and Cmd+S do not keep the focus in the field.** `save_hand.rs:104` gives the focus to the view, so for Return, Tab, a click, Save and Cmd+S the door's break also holds the cells. The exit's own break matters only where the focus stays: Save As's answer (`commit_reply_field`). I removed the visit reset from `end_panel_input` (commit 0220d4d0) so that take-out can show it.

## Table counts after the change (all 0 faults)

| Test | Cells |
|---|---|
| 6 tables: 159 fields × first exits {Return, Tab, Click, Escape, Save, Cmd+S} × 4 follow-ups × 6 next exits | 6 × 3,816 = 22,896 |
| Section | 288 |
| Sketch row (Apply, or Return in Spacing, then Apply last) | 72 |
| Across visits (4 ways) | 432 |
| Across rows | 8 |
| Meaning changes under the focus | 4 |
| Box Width 6.5 against 6.5 × 10 × 40 = 2,600 mm³ (was 24,000) | 120 |
| Save As with the focus staying (Box against 2,600; Position X) | 48 |

The Angle part's 48,000 = 2 × (60 × 10 × 40) is asserted by hand in the controls. 72,000 = 3 × 24,000 can also be said by hand. 35,854.874 (three overlapping copies 5.5° apart) cannot be said by hand, so the typed-11 cell is left to the Box.

## Take-outs (each shown red, then restored; `git status` clean after each)

| Take-out | Result | Panic line |
|---|---|---|
| Break at an exit | RED: focus-staying cells, 20 of 48 ("Save As, Position X UndoOnce Return: X 0 for 2.5") | `visits.rs:969` faults.is_empty() |
| Save's part only | **stayed green**: Save gives the focus to the view, so the door holds those cells | — |
| Exit and visit start together | RED: box 50 of 120; table first=Return 220 of 3,816 | `visits.rs:889`, `visits.rs:421` |
| Break at a visit's start | RED: across visits 100 of 432 | `visits.rs:486` |
| Door's sight of the focus leaving | RED: the trap's cell (across visits, no key between), 100 of 432 | `visits.rs:486` |
| (c) at publish | RED: across rows 1 of 8, meaning 1 of 4 | `visits.rs:537`, `visits.rs:585` |
| (e) break even on a draft | RED | `doors.rs:298` "the refused draft's own Undo after the focus came back" |
| A second insert into `texts` | RED | `sources.rs:371` assertion left == right |

## Controls (pass before and after)

- **(d)** "1" then Cmd+Z writes nothing; "11", Cmd+Z, Cmd+Shift+Z writes 11.
- **(e)** `edit_gate::tests::doors::a_refused_draft_keeps_its_own_undo`: after Return, and after the focus is taken away and given back.
- **(f)** By all 4 ways, the break sends no Changed and a field only visited is not written.
- **Accessibility** SET_VALUE and REPLACE_TEXT still write 11.
- **Caret** after a click and after Tab is 2..1, the same before and after.
- **Composition open at Save:** writes 12 and the field keeps "12", before and after. No difference, so no stop.

## Runs (CARGO_BUILD_JOBS=4, RUST_TEST_THREADS=4)

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---|---|---|---|---|
| `-- field_numbers:: fields:: edit_gate:: bar_answers::` (includes my table) | 0 | 123 | 0 | 0 | 2,851 |
| Guards (seam, clocks, temp_places, sources, new_features, window, demo_lines) plus 2 visits tests | 0 | 45 | 0 | 0 | 129 |
| `tools/gate/demos.sh` | 0 | 34 | 0 did not | — | 1,345 |

- The owed run was on 0220d4d0, where the app code is final. The three commits after it change only tests; I ran those tests on their own (all pass) and ran the guards after them.
- My first guards run failed: `selection_fields` flagged `v.input.selection()` in `visits.rs`. Fixed in 6486a8d2, then the run above passed.

## Windows

25 hidden private windows in stage 2, every one ended with quit and confirmed gone (`windows.tsv`, "s2-*": 25 × "quit 0 gone").

Before the change:
- The two reproductions: the angle saved as 360 (72,000), and the Position X fault.
- Click, Shift+Tab and FOCUS cross-visit cells: wrote 2.1234571.

After the change:
- The angle stays 11 (35,854.874).
- X: Cmd+Z undid only what was typed in that visit ("2.12345").
- Click, Tab and FOCUS cross-visit cells: file unchanged.
- Check box toggle under the focus: Cmd+Z shows "100", height 100.
- Cmd+S then Cmd+Z: the focus had gone to the view, so this was the document's Undo, back to exactly 359.9999996 (48,000). With a click back into the field, Cmd+Z shows "11" and the file says 11.
- Remote `ui type` writes 11.
- In-visit Undo and Redo give 360, then 11.

## Probes not run

- `conflict_name` and `feature_pick_count` cells.
- A feature's reply as an exit with the focus staying (only Save As's answer is tabled).
- Exits taken while input is held (`hold_field_exits`), as a table.
- `Way::Code` in a real window (harness only).
- The platform's own `a11y.rs` FOCUS code in the harness (the harness uses `set_key_focus_from_user`; the real-window FOCUS was run).
- A real IME composition in a window.
- Escape as the first exit in the Box test.
- Not mine: the whole app crate merged with main, and the volumes.

## Commits and state

```
6486a8d2 fieldundo1 stage 2: read the field's selection without the name the selection guard keeps for State
524d66be fieldundo1 stage 2: the Save As cells read the file Save As wrote, with the focus still in the field; Position X, which means itself, beside the Box
bc323b4b fieldundo1 stage 2: cells for an exit with the focus staying (Save As's answer) and a refused blur
0220d4d0 fieldundo1 stage 2: an exit empties the history and leaves the visit as the door sees it
00c25fe0 fieldundo1 stage 2: law U, a field's Undo reaches only what was typed in the present visit
8c2301c5 fieldundo1 stage 2: the law U table and its controls, measured on the unchanged source
```

`git status --short` is empty. Started at 20:14:59 PST; finished Fri Dec 18 22:17:57 PST 2026.

Files changed: `app/src/panel_text.rs`, `deferred_input.rs`, `inspect_view.rs`, `tests/sources.rs`, `edit_gate/tests/doors.rs`, `refresh/tests/field_numbers/intent/operations.rs`, the new `.../operations/visits.rs`, and `CHANGELOG.md`. The changelog has the brief's words and the known problem. I also removed the old known-problem bullet about a field's Undo, since it is now repaired.

Everything is in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/fieldundo1/`:
- `progress.md` (the section 1 tables and the before-counts)
- `stage2-windows-before.tsv`, `stage2-windows-after.tsv`
- `takeouts.txt`, `takeouts2.txt`, `takeouts3.txt`, with logs in `takeouts/`
- `s2-run-owed.log`, `s2-guards.log`, `s2-demos.log`, `s2-measure-before*.log`

One slip: a scratch file I wrote to `/tmp/x1` has been deleted.
