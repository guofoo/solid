# fieldundo1 round 7, turn 1

**Built, awaiting execution.** On 20 December 2026 PST I started at 08:02:39 and checked the final tree at 08:17:14. Five release offline builds with `--no-run` and both four-thread caps exited 0. Cargo reported 34.58, 15.61, 18.53, 21.69 and 15.77 seconds. Zero test executions, windows or demos. The counts below come from source.

## Exit inventory

I grouped diagnostics by the branch that decides the field’s outcome. Across 13 routes I count 39 endings, with 21 explicit answers, six widget or lifecycle endings and 12 gaps before the repair. At head I count 36 explicit answers and three widget or lifecycle endings. The ask is separate. These are code counts, pending verification.

| Route | What happens to the text |
|---|---|
| 1. `viewport_actions`, drawing click | Size taken into a corner, join, outline or slot cleared the widget. Bad syntax, range, impossible end, repeated corner or invalid close left it unanswered. So did a click that ignored it, including a first point, Slot centre, Arc, Centreline, Path, Point, Trim or wait for support. Now `drawing_click` returns Took or Refused. |
| 2. `size_action` or `sketch_key`, Return | `size_returned` answers Took for Add, Slot, Path, Preview or CheckJoin and Refused for other effects, including missing start, wrong stage, bad value or geometry. |
| 3. `begin_sketch_picks`, command button | Opening a size command with insufficient selection, including a line for Fillet, missed Size. Now `sketch_command_result` returns Refused. |
| 4. `sketch_command`, button or pending copy Return | Clearing Size takes it. Fillet or `open_sketch_copy` making nothing refused nonblank Size for bad radius, chain, direction, count, distance, picks or geometry. Now blank or erased Size gets the answer too. |
| 5. `complete_sketch_pick`, view pick | Wrong, incomplete or missed pick and Offset waiting for distance missed Size. Now `pick_exit` answers Refused. Ready picks go on to Apply. |
| 6. `apply_sketch_picks`, Return, Apply or ready pick | Fillet and nonpattern Copy already answered by revision. Missing immediate picks and ignored Size in Convert or Relation now get Refused. Stale session closes. Row and Ring use their own fields. |
| 7. `refuse_unchecked_edit` | TypedSize, Picks and ApplyPattern already answered. Drawing Click, Fillet or Copy Command and waiting Pick now answer too. Drag, Delete, ordinary Key and Properties Field carry no unheld entry. |
| 8. `apply_pattern_fields`, Apply or last Return | Count, Spacing, Direction and both second fields get Refused for selection, layout, parse, range, seed, pivot or model failure, Unchanged for identical settings and Took for creation or edit. Earlier Returns advance. |
| 9. Pattern cancellation | `cancel_sketch_pattern` and `cancel_sketch_picks` close the pattern fields on Cancel, Escape or command switch. |
| 10. `apply_feature_pick_with_axis`, Return, Apply or axis pick | Value and Count get Refused for empty selection or rejected start, including operands, ids, value, count, plane or axis, and Took for pending build or pattern. Now one caller answers. Stale and cancelled forms end before submission. Sweep can defer before reading. |
| 11. `handle_save_choices`, Return or Save Copy | Empty name refused immediately, disk error refused in `apply_file_result`, success or cancellation closed by `close_save_choices`. |
| 12. `enter_form`, Save or Cmd+S | Unchanged and valid changed feature, pattern or Fillet/Offset drafts stayed unapplied without an answer. Now both keep their visit. Replacing invalid text with the last accepted text closes the discarded entry. |
| 13. Escape | `size_action` or `sketch_key` clears Size by widget replacement unless cancelling a form. |

Select alone, the first Dimension pick, Tab, tree selection, Fit and toolbar Undo leave without taking Size. Cue, menu, visibility and receipt reads only describe state. Disabled placement has no submitting exit. Blocked input has no text yet. The ask adopts standing Size in `open_ask`, mirrors it in `ask_exit` and ends through the panel and `clear_size`. N-616 and its changelog bullet are unchanged.

## Table and expected results

I count **174 planned cases** under `law_u_h_`. Forms 38, drawing 26, first point 10, Fillet and Offset picks 13, other pick commands 11, support 9, gate input kinds 29, departures 4, projected picks 2, open forms 6, Row 3, Save 22 and the refused Size record 1. That is 147 recovery cases, 23 deliberate departures or unrelated inputs, three replacement controls and one branch-only record check.

The table uses the field lists, tool list, gate inputs, relations and copies. It checks Undo and the saved figure without correcting a failed Undo. The gate classification cells present inputs directly and retry a guide line. The F3 cells drive the actual exits with the check held closed. For clicks that ignore Size the file check covers the geometry the click itself made.

At `ac506024` I expect failures for F1 Line, F2 missing picks, F3 support, F4 Circle, F5 both rectangles, F6 Slot, F7 and F9 wrong picks and F8 Fillet pressed with a line selected. I expect head to recover 7 mm, radius 7, radii 4 and 11, diameter or width 7, a 30 × 20 rectangle and the guide end near (−54.176, −56.117). The earlier tables should stay green.

## Mechanism and checks remaining

Rust requires an outcome at each return from the drawing and pick helpers. Command and feature helpers return optional answers for delegation or deferral. The gate matches every input kind. A drawing takes text when the draft consumes it, before a possible worker commit. A later gesture cannot claim a previous departure just because the same field was last. The guard follows module declarations and paths and keys exemptions by file and function. Its two new tests await execution. Aliased ids remain a text guard limitation.

I prepared `main-tests.diff` in the hand-back folder. It passed an isolated index applicability check on `c7a7539c`. It omits the branch-only record check and expects main’s earlier text on projected picks. I have not built that comparison. Actual red and green results, harness and figure corrections, the three measured counts, take-outs, guards and requested module runs all await turn 2.

`git diff --check c11e1b9d HEAD` passed. `git status --short` was empty. Local commits only.

```
8c0341cf Describe field departures, refused entries and what Save keeps in an open form
b693e05d Check every module declaration and scope field reader exemptions by source file
fce67bbf Answer for Size from the click, command and pick outcome and keep unapplied form drafts
ac506024 Exercise unheld field exits through Undo, retry and Save before the repair
```
