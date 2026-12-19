# Review BV, third read of finishsay1 at bf063ea3 (Opus, 2026-12-18, 15:54 to 17:51)

The reviewer's report (`report.md` in its folder), kept as it came. Its loose evidence files are in `review-bv-evidence/`; of its 92 windows the folders of the item it lists apart are kept (no pictures, no locks; parts as `.solid.unchecked`). Its private copy of the tree (240 MB) is not kept.

---

Clean by N-101

Review BV, third read of `finishsay1` at `bf063ea3` (worktree `.worktrees/new/port1`, clean). Opus reviewer, wrote none of the code. 2026-12-18, 15:54 to 17:51 (times from `date`). I found no loss of work and no wrong part or number against laws N (c), N (c) (1) by construction, or N (d) with F. One behaviour that `main` has too is listed apart below, with its saved bytes. The changelog does not cover it.

## Findings against this branch

None.

## Listed apart: `main` does the same (main build at `9e8a4efe`; its app, crates and vendor match `main` `2100aba6` with no diff)

**A field's own Undo, used after an exit, writes the rounded text.**
- Angle case: Circular Pattern of 3 at 359.9999996 degrees, 48000 mm3, field reads 360. Click Angle, Cmd+A, type 11, Return. The file goes to "Angle 11 degrees". Click Angle again and press Cmd+Z: the field reads 360. Return, then Save. The file holds `"angle": 360.0`, 212.321 x 10 x 245.167 mm, 72000 mm3.
  - Branch bar: "Angle 360 degrees (full circle)".
  - `main` bar: "Angle 360 degrees". `main` saves the same 360.0 and 72000 mm3.
- Position case: two-box file, Box 1 X 2.123456789. Click X, Cmd+A, Right, Backspace gives 2.12345. Tab writes it. Shift+Tab back, Cmd+Z: the field reads 2.123457. Return, then Save. The file holds X 2.123457. Both builds give the same bytes.
- Why: after a write, the text the field was given is the new value ("11" or "2.12345"). The field's undo history still holds the earlier rounded display. That text is not the given text, so law (c) (1) writes it. This is lawful as written, and `main` does it too.
- If Cmd+Z is pressed without clicking back into the field, it goes to the document's Undo ("Undo edit to Circular Pattern 1"). The file then keeps 359.9999996 on both builds.
- The changelog says "If you undo the typing in the field ... the stored value stays as it was." That holds only within one edit, before any exit. I suggest a "Still open" line. Evidence: `w/replay4-undo-reclick/`, `w/main-replay4-undo-reclick/`, `w/replay4-rows-edit-tab-back-undo/` and their `main-` twins; table in `replay4.tsv`.

## Cosmetic, not counted

- In the construction receipts, `direction_name` always cuts a long name to 14 + 6 characters, even at 1320 points where the whole name would fit. Example: "3 of Front axle mou…casing about Y ..." at 1320.
- With an emoji the cut can leave a lone skin-tone modifier: "…🏽 end😀". With combining accents it drops a mark: "Résumé plate…fé é". There was no wrong word and no panic at 1320, 760, 600, 517 or 483 (`replay5.tsv`).

## What held (by my hand, hidden private windows, every text read with json=1, saved bytes read)

- **BT's second read, finding 1: 48 of 48 cases held** (`replay1.tsv`).
  - Three empty operations: Cmd+A, Left, Backspace; Cmd+A, Right, Delete; an empty remote insertion at 0..0.
  - Four exits each: Return, Tab, a real click into another field, Save.
  - Four values: Angle 359.9999996 (shown 360), Length 19.987654322 (shown 19.987654), X 9e-7 (shown 0), Diameter 2.123456789 on the 64-circle sketch (shown 2.123457).
  - Every case saved byte-identical files. The pattern stayed at 48000 mm3.
  - The harness waits for a new mtime, a "Saved" status and the dirty mark cleared before reading.
- **Controls, so the exits are known to be live:**
  - Typing the shown text over itself writes on all four values: 360.0 (72000 mm3, "(full circle)"), 19.987654, 0.0 and 2.123457.
  - A real X edit writes through Return, Tab, a click and Save (5.0, 6.0, 7.0, 8.0).
  - The remote SET of the same text writes: Angle 360.0, X 0.0.
- **Cmd-S as the exit** (the key, not the button), for Angle and X (`replay6.tsv`):
  - The three empty operations stay byte-identical.
  - A real Backspace writes 36 and 12.34567.
  - Same text typed writes 360.0 and 12.345679.
- **The close prompt's Save** with the same text typed writes 12.345679.
- **BT's second read, finding 2.** The 150-character source at 483 points gives "Circular Pattern 1: 3 of Front axle mou…casing about Y through the world origin, over 360 degrees (stops short)". At 360 it ends "(full circle)". At 517 points with " of the truck" it reads "Front axle mou… truck ... (stops short)" and "(full circle)". The files hold 359.9999996 and 360.0.
- **BT's first read, all four findings** (`replay3.tsv`):
  - 11 then the shown text, Return: X 9e-7 saves 0.0 and Length 19.987654322 saves 19.987654.
  - Pattern creation receipts say "(stops short)" or "(full circle)".
  - The failed Extrude 1, by both routes at 760, says "... Click a flat face or a plane to start a sketch on it. ..." and a sketch opened.
  - The 121-character hidden name, at 483 and 760 and by both routes, says "The housing that ho…g plate is hidden. Show The housing that ho…g plate, then press Sketch on Face and click a flat face." The sketch opened after Show.
- **N-437's loss** (`replay2.tsv`; Box 1 X 12.3456789 shown 12.345679, and the document dirty from Y = 5):
  - Close prompt up, X clicked again, Backspace: the prompt's Save writes 12.34567.
  - A digit typed then undone with Cmd+Z: the prompt's Save keeps 12.3456789.
  - The same two with the "changed on disk" save question up (button Overwrite): 12.34567 and 12.3456789.
  - The prompt dismissed with Cancel, then Return: 12.34567 is written. The undone digit leaves 12.3456789.
- **A row's decision stays with its row** (`replay4.tsv`, the same on `main`):
  - X edited and brought back by type-then-Backspace, then Box 2 selected and Return: neither box changes.
  - X edited to 2.12345, then the Box 2 row clicked: Box 1 is written, Box 2 is unchanged.
  - Tab then Shift+Tab with no edit: no write.
  - X edited and Tab, then Y typed-and-erased and Tab: X is written as 2.12345, Y keeps 3.987654321.
- **Diameter after Return on the worker route** (`replay4.tsv`):
  - Return on 2.12345, click back in, a second Backspace, Save: 2.1234.
  - The same with an empty Backspace instead: 2.12345.
  - The same with a typed digit undone instead: 2.12345.
  - The worker answered before my next remote command each time, so no exit was actually queued. See "Not run".
- **The door, by reading** `dispatch_panel_event`, `apply_panel_request`, `note_panel_changes`, `apply_actions` and the platform's `text_input.rs`.
  - Every `emit_change` site in the platform reaches one of the observed events or `replace_range`: KeyDown Backspace, Delete, Undo, Redo; TextInput typing, paste, composition, full-state sync and iOS range; TextRangeReplace; TextCut; the accessibility SET_VALUE and REPLACE_TEXT. The newline branches are multi-line only.
  - `main.rs` now hands every event through `dispatch_panel_event`. The source guard allows one `ui.handle_event` call.
  - Held exits capture their text when held (`hold_field_exits`). A replayed batch already had `note_panel_changes` applied before it was held. Queued events replay through `dispatch_window_event`.
  - One small asymmetry: the door judges "put characters in" from the raw TextInput, before the field's control-character filter. A lone control character with `replace_last` during a composition could count as an insertion. I could not drive it and it is not realistic for these fields.
- **Law N (d).**
  - Construction words reach the bar only from `patterns.rs` (creation `Circular` and `AboutPick`, the feature-copies receipt, the angle edit) and from `fields.rs` (Revolve angle, draft, cone radii).
  - The table's routes are written by hand (`patterns/tests.rs::sweep_receipts` and the case list in `numbers.rs`), but every cell calls the production producer.
  - I found no receipt carrying a word that the table lacks. The Revolve Cut parent receipt (`features.rs::turn_note`) carries no word at all, and the changelog lists it.

## Take-outs (each alone, in a private `git archive` copy of the head with its own target; restored; the restored copy passed 6 of 6)

| # | What I took out | Failing line | Content |
|---|---|---|---|
| T1 | Empty operations count as edits: `if !inserted && before == after { self.edited.set(true); return; }` | `operations.rs:479` | 48 of 48 cells wrong. Angle: `held="360" write=false bytes unchanged=false volume=Some(71999.99999999997)`. Same on X, Length and Diameter. |
| T2 | The field's Undo and Redo (KeyZ) count as insertion | `operations.rs:584` | Sequences "undo" and "redo": 4 faults each, 8 of 65. Angle volume 71999.99999999997. |
| T3 | `construction_names` leaves the names whole | `numbers.rs:188` | 92 of 540 cells. At 150 characters and 483 points: world, centred and picked receipts end at the name with "…"; the repeat receipt reads "Circular Pattern 1: 2 copies of…". |
| T4 | The three hand-overs in `main.rs` go back to `ui.handle_event` | `handover.rs:185`, `handover.rs:269`, `sources.rs:351` | Close, Elsewhere and SaveAnyway with Undo: "held=12.345679 saved=12.345679 expected=12.3456789". 6 of 156 hand-overs wrong. |
| T5 | The `note_panel_changes` call in `apply_actions` | `handover.rs:304` | "Ordinary held=12.34567 saved=12.3456789" and "held=12.3456791 saved=12.3456789". |

## What the tables prove

**Operation table** (`operation_by_selection_row_and_exit`, 16 seeds × 31 operations × 3 carets × 3 selections × 9 cases = 40,176 cells).
- Each cell sends real events through `App::handle_event` and `handle_actions`, so it passes the door, the accessibility path and Save through the file worker. It does not use `type_into_field`.
- Selection is set through the field's own SET_TEXT_SELECTION.
- The expected answer is the law written again in the test (`edit = held != shown || last_insert`). `last_insert` comes from a hand table per operation.
- Expected bytes come from `apply_field` on a fresh document, the same function the app uses, so a fault inside `apply_field` would not show. Unchanged bytes are compared with the seed's JSON. The Angle seed also checks its built volume (48000 against 72000).
- What it would not catch:
  - The "click" exit is a programmatic focus move, not a mouse click.
  - Save is `Command::Save`, not the button or Cmd-S.
  - Each case resets the widget's undo history, so Undo across a write is never seen (the behaviour listed above).
  - Only the Diameter seed goes through the queue.

**The 65 sequences.** The same harness. Thirteen ways back to "360" × Return, Tab, Click, Save and Escape, with the volume.

**The 156 hand-overs** (31 operations × Ordinary, Close, Elsewhere and SaveAnyway, plus 31 during an editor drag, plus Escape during the drag).
- Real events, a real mouse-down and mouse-up on the field, and the questions raised through the app's own functions.
- The question's button is sent as a widget action. The expected file is the seed with X set to the held text.
- `changed_without_the_event` delivers `Changed` straight to the widget and holds the general rule.

**`type_into_field`** (which sets the decision by hand) is still used in 54 places in other modules. It is used in the field-numbers display test (`field_numbers.rs::commit`), but not in the operation, sequence or hand-over tables.

## Runs (`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`, offline, release, in the worktree; seconds from `date`)

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| `cargo build --release --offline -p solid -p solid-remote-client` (cached) | 0 | — | — | — | 2 |
| T `field_numbers::` | 0 | 9 | 0 | 0 | 1944 |
| T `bar_answers:: bar_fit:: bar_history:: finish::` | 0 | 153 | 0 | 0 | 1040 |
| T `fields:: panel_text:: patterns:: dimensions:: dimension_edit:: deferred_input:: edit_gate:: actions:: close_prompt:: save_hand::` | 0 | 253 | 0 | 0 | 1997 |
| T guards (`tests::seam:: … tests::demo_lines::`) | 0 | 40 | 0 | 0 | 227 |
| `tools/gate/demos.sh demos/v0.7.sh demos/v0.11.sh demos/v0.14.sh demos/v0.20.sh demos/v0.31.sh demos/v0.34.sh` | 0 | 6 | 0 | — | 1301 |
| Copy T1 `bt_empty_operations` (includes the copy's build) | 101 | 0 | 1 | 0 | 271 |
| Copy T2 `changes_back_to_the_given_text` | 101 | 0 | 1 | 0 | 12 |
| Copy T3 `every_construction_word_survives_the_bar` | 101 | 0 | 1 | 0 | 11 |
| Copy T4 `handover::` + `one_place_hands_events_to_the_widgets` | 101 | 1 | 3 | 0 | 29 |
| Copy T5 `changed_without_the_event` | 101 | 0 | 1 | 0 | 13 |
| Copy restored, the six tests above | 0 | 6 | 0 | 0 | 13 |

T means `cargo test --release --offline -p solid --`. The machine's load average was 17 to 49 throughout, from other workers.

## Not run

- Paste and composition by hand. The remote has no paste or IME command, and the system clipboard is off limits. They are held only by the tables' synthetic events.
- An exit actually queued behind a solve, by hand. The 64-circle worker answered before each next remote command. That path is held by the Diameter seed and by the `deferred_input::` and `edit_gate::` modules, which passed.
- The open-elsewhere question by hand. It needs Open or Recent on a held file, and the rules forbid Open. The SaveAnyway route likewise needs Save As. Both are held by `handover.rs`.
- A native IME, physical keys, drag-and-drop of text, a long name before a construction word in a receipt with two long names at once (the table covers it synthetically), and a revision-free support callback.
- The whole crate, the volumes, the full demo set and the head merged with `main` (the architect's).

## Windows and end state

- 92 private hidden windows: 76 on the branch's build and 16 on the `main` build. Each was ended with the remote `quit` (exit 0) and confirmed gone with `pgrep`; the ledger is `windows.tsv`. The gate managed its own demo windows.
- Nothing of mine is running. The private copy's target is deleted; its sources are kept in `copy/head`.
- `git status --short` of the worktree is empty, at `bf063ea3`. No commits, no edits outside my folder.
- Evidence (scripts, TSVs, window folders with their saved files) is in `/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-bv/`.
