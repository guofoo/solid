Measured: 40 of 105 cells in real windows, and 320 of 660 cells in the app's test harness, write a number nobody typed. Separately, 16 window cells and 32 harness cells write back the old exact Count or Name through the field's Undo after a write; none of those is a wrong number. In addition, 3 of 6 window probes across visits write a number that was typed and erased in an earlier visit, and in one of them it lands in another row.

(Saved by the architect from the engineer's final message, 2026-12-18. `fieldundo1`, stage 1, a fresh Opus engineer.)

Times (from `date`): started 19:51:59 PST, ended 20:06:01 PST, 2026-12-18. Tree: `runE` at 1fb6c961 (the trial merge of finishsay1 with main 9f8136dc). Built release, offline, with 4 jobs. No source file is changed and nothing is committed.

## 1. Where the history lives (platform: `/Users/edwardtan/git/mp/makepad` at 57c69fb0, `widgets/core/src/text_input.rs`)

- **The field:** `TextInput` holds `#[rust] history: History` (line 1027).
- **The struct:** `struct History { current_edit_kind, undo_stack: EditStack, redo_stack: EditStack }` (4665-4669).
- **Edits:** `History::apply_edit` pushes the inverse onto `undo_stack` and runs `self.redo_stack.clear()` (4686-4690).
- **Undo and redo:** `History::undo` and `History::redo` pop a group and push it onto the other stack (4692-4720).
- **The only thing that clears it:** `History::clear()`, "Forgets every edit; true when there were any" (4722-4729). Its only caller is `fn set_text` (3134): `let history_changed = self.history.clear();` at **3149**.
  - It clears always, even when the text is the same.
  - It emits no `Changed`.
  - It keeps the selection on identical text.
  - It ends any composition (`place_selection`, 1350-1367).
- **What does not clear it:**
  - Focus gain: `Hit::KeyFocus` (3429-3452).
  - Focus loss: `Hit::KeyFocusLost` and `handle_focus_lost` (3453, 2370-2386).
  - `force_new_edit_group` (2244, and in `place_selection` at 1366). It only starts a new group.
- **Saved state:** `save_state` and `restore_state` (4501-4523) copy the history whole. `TextInputState`'s fields are private, so the app cannot write a history of its own into it.
- **Cmd+Z and Cmd+Shift+Z** (3820-3841) call `undo` or `redo` and `emit_change` only when something came back.

**Why the fault happens (app):** `app/src/panel_text.rs:344-346` reads `if input.text() != value { input.set_text(cx, value); }`.
1. After a write the field already shows the new value ("11", "2.12345"), so `set_text` is skipped and the history from before the exit stays.
2. Cmd+Z brings back the old rounded text. The door marks it as a write: `value.change` (192) and `note_panel_changes` (251), because the text is not the given text.
3. The next exit writes it.

Cmd+Z in a focused field never reaches the document's Undo, because `commands.rs:11` has `if field_focused { return None; }`.

**The platform does give the app a way:** `TextInputRef::set_text` always clears the history. No platform change is needed.

## 2. The two reproductions (hidden private windows, bytes read after Save)

- **Angle** (`w/angle-Return-undo1-Return/`):
  - Start file: `"angle": 359.9999996`, 48000 mm³, field shows "360".
  - Click Angle, Cmd+A, type 11, Return. The bar reads "Angle 11 degrees".
  - Click Angle again, Cmd+Z: the field shows "360". Return, Save.
  - The file holds `"angle": 360.0`. The bar reads "Angle 360 degrees (full circle)" and "212.321 x 10 x 245.167 mm, volume 72000 mm3".
  - sha256 prefixes: start c30de2d5fa434df3, final 37b774271519649b.
- **Position** (`w/posx-Tab-undo1-Return/`, the two-box file):
  - Box 1 X 2.123456789. Cmd+A, Right, Backspace gives "2.12345". Tab writes it ("Position X 2.12345 mm").
  - Shift+Tab back, Cmd+Z: the field shows "2.123457". Return, Save.
  - The file holds `"position": [2.123457, 3.987654321, 0.0]`. Box 2 keeps 2.123456711.
  - sha256 prefixes: start 2092a786d229093f, final ea9200ee9c316ea8.

## 3. The reach

**Windows: `table-windows.tsv`, 105 cells.**
- Kinds:
  - angle (shown rounded)
  - count (shown whole)
  - Position X (rounded)
  - name (text)
  - Hole Diameter (5.123456789, shown 5.123457)
  - sketch Length (dimension Value, synchronous)
  - Diameter on the 64-circle sketch (dimension Value on the worker route: the ask)
- First exits: Return, Tab, a click away, Cmd+S, Escape.
- After coming back: Cmd+Z once; Cmd+Z until nothing changes; Cmd+Z then Cmd+Shift+Z. The next exit is Return.
- Results:

| Kind | Cells that write | What they write |
|---|---|---|
| The 5 rounded kinds | 40 of 75 | a number nobody typed (8 per kind; Return, Tab, click and Cmd+S all give it) |
| count and name | 16 | the old exact value, back by the field's Undo |

- Every Escape cell (15) writes nothing: Escape refills with a different text, so `set_text` clears.
- Every Undo-then-Redo cell (34 in all) ends on the given text, and nothing is written.
- In none of the cells is the shown text one the person typed in that visit.
- Angle volumes: 8 cells at 72000 mm³, 4 at 35854.874 mm³ (angle 11), 3 at 48000 mm³.

**Harness: `table-harness.tsv`, rows `CELL`, 660 cells.**
- This is the real `TextInput` reached through `app.handle_event`, which passes `dispatch_panel_event`. A probe module was added beside `operations.rs` and has been taken out; a copy is kept as `fieldundo_probe.rs.txt` in my folder.
- Kinds: the 22 seeds are angle, count, X at 9e-7, name, Length, Diameter-worker, and the 16 generated `rows()`. Those rows are Box, Chamfer, Circular Pattern, Cone, Cylinder, Extrude, Fillet, Hole, Mirror, Plane, Revolve, Shell, Sketch, Sphere, Torus and Union.
- Each seed runs 5 first exits × 3 afters × 2 next exits (Return, click).
- Results: 320 write a number nobody typed; 32 restore the old exact Count or Name; 308 write nothing a second time.

**Emulation of the rule** (rows `EMUL`, same 660 cells, with the field's history cleared by `set_text(its own text)` after the first exit): 0 of 660 write.

**Item 5 operations** (rows `OPS`, angle). Set (a11y `SET_VALUE`), Remote (`REPLACE_TEXT`), paste and typing each put "11", exit, then one Cmd+Z brings back "360" and it is written. A committed composition is undone one step at a time and came back to "11", so nothing was written after one Cmd+Z.

## 4. Redo and the field that was never edited

- **Redo:** Cmd+Shift+Z after the stray Cmd+Z brings back the given text, and nothing is written (all Undo-then-Redo cells, windows and harness).
- **Never edited:**
  - A fresh field: click in, Cmd+Z, then Return, Tab, a click or Save. Nothing comes back and the file is unchanged: 24 of 24 in the harness (`table-unedited-harness.tsv`) and the fresh window (`table-crossvisit.tsv`).
- **History carried across visits** (`table-crossvisit.tsv`, two-box file):
  - In Box 1's X, type "1" and Backspace, so there is no write. Select the Box 2 row, click X (shows 2.123457, the same text, so `set_text` is skipped), Cmd+Z: it shows "2.1234571". Return writes **Box 2 X = 2.1234571** (it was 2.123456711). This is text erased in another row's visit, written into this row.
  - The same typing and erasing in Box 1, then a click away (or Tab) and back, then Cmd+Z: "2.1234571". Return writes 2.1234571 into Box 1.
  - If Box 1 is written first (text "2.12345"), Box 2's different text triggers `set_text`, Cmd+Z does nothing, and Box 2 stays.
- **So the reach is wider than "after an exit".** History also crosses a visit that ended with no exit and no refill, including into another row. It is still a field's Undo, so I read it as inside the stop rule and did not stop.

## 5. What else touches a field's text between fills

All of these are recorded in the history:
- Typing, paste and composition (`EditKind::Insert` or `Other`, about lines 4009-4096).
- Full-state IME sync (3886-3890).
- `TextRangeReplace` (4113-4152).
- Cut (4180-4184).
- The accessibility `SET_VALUE` and `REPLACE_TEXT` go through `handle_action` (3004, 3021) to `replace_range(..., UndoGroup::New)` (2268-2317). The remote's `ui type` uses `REPLACE_TEXT` (`platform/hal/src/a11y/remote.rs:350-362`).

Only `set_text` (and `restore_state`) replace the history rather than add to it.

## Proposal: everything in `app/src/panel_text.rs`

**Recommended:** one helper, `break_field_history(cx, key)`, which runs `let t = input.text(); input.set_text(cx, &t);`. It relies on line 3149: it clears the history, emits no `Changed`, and keeps the selection. It is called from two places:
1. **In `end_panel_input`** (which gains `cx`). Every exit that takes a field's text passes through it:
   - `enter_field`, for every `commit_fields` and Save exit, Escape included
   - `hold_field_exits`
   - `section_actions`
   - `enter_save_section`

   This covers the Cmd+S and Save exits, where focus stays in the field.
2. **In `dispatch_panel_event`,** when an event gives the key focus to a field in `panel_text.texts` whose value is not `edited` (start of a visit). This covers the cross-visit and cross-row cases, which pass no exit and no refill. The `!edited` guard keeps a refused draft's own history when `refuse_field` gives it its focus back.

**Why a new field cannot miss it:** every panel field becomes a key of `panel_text.texts` only through `publish_panel_text`, and every exit goes through `end_panel_input`. A source check in `tests::sources` would assert two things:
- `end_panel_input` calls `break_field_history`.
- `panel_text.texts.insert` appears only in `publish_panel_text`.

**Table that would hold it** (generated from the same lists: the 22 seed kinds × 5 exits × 3 afters × next exits). Each cell asserts the saved bytes equal the bytes after the first exit, against hand figures:
- Angle 11.0 after "11" Return. After Escape, 359.9999996 stays at 48000 mm³ (exact build).
- X 2.12345, and Box 2 keeps 2.123456711.
- Count 5; name "Plate".
- Cross-visit cells: Box 1 2.123456789 and Box 2 2.123456711 stay.
- Kept as controls: inside one visit, type "1" then Cmd+Z writes nothing, and "11", Cmd+Z, Cmd+Shift+Z writes 11.

Take-out:
- Without call 1, the exit cells go red (320 of 660 here).
- Without call 2, the cross-visit cells go red.

**What it could break:**
- **Undo of typing inside one visit:** kept. The history is cleared only at an exit or at a visit's start.
- **The document's Undo:** unchanged. Cmd+Z in a field it has returned to now does nothing.
- **N-437 laws:** unchanged. `set_text` emits no `Changed`, and a `Changed` that differs from the given text still records a write.
- **The dimension's ask:** the break runs in `enter_field` before `start_dimension_edit`, and the answer's publish is untouched. BV's worker-route cases happen inside the visit after the fill.
- **Refusals:** the history of a refused held exit is already cleared by `refuse_typed_exit`'s `set_text` (`edit_gate.rs:304`). That is how the code is today, and this change does not alter it.
- **IME:** a composition still in progress at a Cmd+S exit is ended.

**Alternatives inside the app, and what each leaves open:**
- **(A) Drop the guard at `panel_text.rs:344`.** One line. It only covers an exit that a publish follows; it does not cover the cross-visit cases. A background refresh during a visit, while the field is not `edited`, would also clear undo and redo of typing that came back to the given text.
- **(B) Swallow Cmd+Z in `dispatch_panel_event` while the visit has no change.** Fails once one change is made: Undo walks past it into the old history.
- **(C) Revert an Undo whose text this visit never showed.** Needs a record of every text the visit showed; the field flickers, and redo is left odd.
- **(D) Send a field Undo that finds nothing to the document's Undo.** It is detectable: no `Changed` follows Cmd+Z (3825-3829). But it changes `commands.rs`'s rule and the test `shortcuts_belong_to_the_document_only_outside_a_text_field`. It is a larger change to behaviour; not recommended for now.

## Probes not run

- **The proposed hooks were not built** (stage 1). Only `set_text` after the first exit was emulated in the harness; the placement in `end_panel_input` and on focus is not proven by a run, and the cross-visit cases were not emulated.
- **Kinds:** Section fields, Rotation, Density, and a Hole's other fields (only Diameter; the harness took the first fractional field of each of 16 kinds).
- **Next exits:** Tab as the next exit in windows; Escape or Save as the next exit anywhere.
- **Redo alone** after an exit, without an Undo first.
- **Input routes in a window:** real IME composition, clipboard paste and accessibility `SET_VALUE` (harness only).
- **Paths:** held and queued exits, and a refused exit with the editor's gate closed.
- **Fields outside panel_text:** `sketch_size`, `feature_pick_*`, `copy_direction`.
- **A `main` build** (BV did it).

## Windows started

180 hidden private windows (`MAKEPAD_HIDE_WINDOWS=1`, each with its own `SOLID_DATA_DIR` and `SOLID_LOCK_DIR` under `w/<case>/`). Each was ended with `solid-remote <pid> quit`, exit code 0, and confirmed gone by pgrep (`windows.tsv`: 180 × "quit 0 gone"). No `solid` process is left running.

## Files (all in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/fieldundo1/`)

- `table-windows.tsv`
- `table-harness.tsv` (rows `CELL`, `EMUL`, `OPS`)
- `table-unedited-harness.tsv`
- `table-crossvisit.tsv`
- `probe-run1.log` (the harness run: 4 passed, 17.86 s)
- `fu.py`, `xrow.py`, `r.py` (the window harness)
- `fieldundo_probe.rs.txt`
- `w/<case>/` (each window's saved bytes and log)
- `windows-cells-first.tsv` is an earlier 60-cell run. It is superseded: its harness misread the file for the Cmd+S plus Undo-then-Redo cells.

`git status --short` in `/Users/edwardtan/git/solid-new/.worktrees/new/runE`: empty.
