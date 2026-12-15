# dimvalue1, stage 1: the hand-back (Opus engineer, 2026-12-14, 21:08 to 21:41)

The engineer's last message, as received. Worktree `.worktrees/new/reviewP`, branch
`dimvalue1` at `2a39d314` (`main`); no source changed, nothing committed. The tables it
names are kept in `dimvalue1-stage1-evidence/`; the parts and pictures stay in the
session's folder `dimvalue1/`.

# dimvalue1, stage 1: measurement and proposal

I changed no source file and committed nothing. The tree is clean (`git status --short` is empty; HEAD is `2a39d314`). The release build was already current: the rebuild took 0.18 s. I ran about 680 hidden windows. Each one ended with `quit`, and pgrep finds none of mine running.

Everything is in /private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1/:
- **Main tables:** `table-placement.tsv` (66 placements), `table-keys.tsv` (594 cells), `table-summary.txt` (counts), `table-fewest-steps.tsv`.
- **Other probes:** `routes-beyond-table.tsv` (routes outside the table), `typed-after-last-click.json`.
- **Raw data:** `results.jsonl`.
- **Scripts:** `table.py`, `dv.py`, `explore*.py`, `analyse.py`.
- **Parts:** `parts/cells/` (one saved part per cell).

## 1. The class (from the code)

Kinds, all made in `Command::constraints` (`dimensions.rs:395-424`) unless noted. Each measures the geometry as it stands, cleaned by `fields::dimension_from_geometry`, and is **driving** unless all its operands are part edges:
- a line's length (`Length`)
- two points (`Distance`)
- a point and a line (`DistanceToLine`)
- two parallel lines: only the tool route makes a gap (`tool::parallel_distance` puts `DistanceToLine` + `Parallel` through `sketch_constrain_dimension`)
- an angle (`Angle`)
- a circle (`Diameter`)
- an arc (`Radius`)
- a point and the origin (`Distance`)
- a line and a circle (`DistanceToLine` from the centre)
- a point and a centreline or axis (`tool::place_axis_dimension`: `DistanceToLine` or `DiameterToLine`, chosen by which side the placement click is on)
- to a part edge (`part_sketch::dimension_to_source`):
  - edge + empty space: `Length`/`Diameter`/`Radius` of the converted edge, a **reference**
  - two edges: a reference
  - sketch point + edge: `DistanceToLine`, driving
  - rim: `DistanceToRound`

Routes:
- the tool first, then clicks (`App::dimension_at`, `tool.rs:261`)
- picks first, then the Dimension button (`sketch_command` → `constrain_picked`)
- a double click on a label (`actions.rs:721-747`: sets `dimension_value_focus`)
- a click on the panel's row

Other makers:
- a typed circle or line leaves `Diameter`/`Length` (`relations.rs:924,982`), driving, with nothing selected
- Sketch Fillet's `Radius` (`dimensions.rs:819`), driving, selected, with "Change Value to resize it"

## 2. The table

11 kinds × 2 routes × 3 states (free, last freedom, one too many) × 9 keys = 594 cells. The keys are: none, digits, digits+Return, Return, Tab, Escape, a click on empty canvas, a click on the next line, and the Size field with 12 and Return. Every cell then pressed Save and read the file.

**Placements:** 42 placed, 24 refused. A reference only arises with part edges (probed separately).
- **Tool route (22 placed):** the Value field takes the focus with the whole value selected. The bar says only "Dimension added. Sketch 1 has N degrees of freedom left", which does not say where to type.
- **Picks route (20 placed):** the focus stays on the canvas and Value is shown unfocused.
- **Last freedom:** placed, and the bar says "is fully constrained", in all 22 tool cells.
- **One too many:** refused, with "The driving dimension is redundant. Conflicts with Length 1 = 10 mm". Nothing is placed and no driven dimension is offered. The tool route clears the picks; the picks route keeps them, with the focus on the Dimension button.

**Keys after a placement:**

| route | digits+Return | Return | Tab | Escape | click empty / next line | Size 12 Return |
|---|---|---|---|---|---|---|
| tool (22) | 12 set in 21; 1 unreachable | keeps value | focus to the panel's next row button | "Dimension cancelled": typed text dropped, tool down | applies typed text unsaid; the click acts | "Click the first point before entering a size": 22 of 22 lost |
| picks (20) | digits dropped silently; Return says "A line outline needs at least three corners": 20 of 20 lost | that same Line sentence | nothing | "Picks cleared" | selects / "No outline selected" | lost, 20 of 20 |

**Cells that surprise:**
- **Parallel lines by the picks route are refused in every state.** Without the tool, two parallel lines become an `Angle`: "The driving dimension is redundant. Conflicts with Horizontal: Line 1, Horizontal: Line 2". The tool route measures the gap (`pairs` holds only while the tool is in hand, `dimensions.rs:478`).
- **Digits sent straight after the placing click are lost silently in 2 of 13 runs.** `input_is_held` (`deferred_input.rs:141`) does not include `dimension_value_focus`, so text that arrives before the frame that moves the focus goes to the canvas and is dropped.
- **An unreachable value breaks N-352:**
  - "-5": "Length must be finite and positive. Conflicts with Length 1 = -5 mm"
  - point–origin set to 12 with x held: "Refused: the constraints cannot all hold. Conflicts with Fix: Point 1, … Distance 1 = 12 mm"
  - Neither says the value it stays at, and the ask closes.
- **Typed text applied on blur is not said.** A click on the next line or on the canvas applies the typed 12, and the bar shows only the tool's prompt.
- **One Escape steps back twice:** it drops the typed text and puts the tool down.
- **Undo is two steps:** the first returns the value to 10, the second removes the dimension.
- **Save tells the truth today.** With 12 typed, Cmd-S applies it and says "Length 1 = 12 mm … Saved".
- **A "space" click on an axis** after picking a line places a distance to the axis instead of the length (seen once, in my own probe).
- **Reference dimensions** ("Added Length 1 = 100 mm (reference)") get no Value field, and digits and Return after them are dropped with no words.

## 3. Fewest steps today (a line 10 long set to 12)

- **Tool route:** 3 clicks + 3 keys; one fewer click with the tool already in hand. The same as SolidWorks.
- **Picks route:** pick, Dimension, double-click Value, 1 2, Return. A single click on Value puts the cursor at the end, so typing gives "1012" and Cmd-A is needed.
- **Double click on the label:** 1 double click + 3 keys.
- **The Size field** (what the tester used): never works.

## 4. The path of the refusal

- **Size field:** `size_action` → `size_returned` → `Drawing::typed_with`, which answers "not in progress" with the words at `sketch_tools.rs:385`.
- **Who shares that path:** Line, Rectangle, Centre Rectangle, Circle, Slot, Centreline, Point, Pick and Dimension all answer those words after their last click (`typed-after-last-click.json`). Path and Arc chains take the number as their next segment.
- **Digits on the canvas:** `start_line_entry` (`main.rs:405`) only accepts them where `takes_line_size`, so they are dropped.
- **Return on the canvas:** `sketch_key` returns early with the Dimension tool in hand (`sketch_ui.rs:762`). With Pick in hand it falls to `close_with`, which says "A line outline needs at least three corners" (`sketch_tools.rs:353`).

## 5. SolidWorks (from memory, not checked)

At the placing click a Modify box opens beside the dimension, its value selected. Digits replace it:
- **Enter or ✓** applies it and closes the box; Smart Dimension stays in hand.
- **Escape or ✗** closes the box and keeps the value the dimension was placed at.
- **A click outside** accepts the value.

A dimension that would over-define the sketch asks "Make this dimension driven / Leave this dimension driving". A driven dimension is grey, measures only, and has no Modify box. With the option "Input dimension value" off, the dimension is placed at its measured value with no box, and a double click edits it later.

## 6. The proposal, as laws (Value field in Properties = the Modify box)

1. **Every driving placement asks.** This covers the tool, picks then Dimension, an axis, a point to a part edge, Sketch Fillet, and a double click on a label. The dimension is selected alone, Value holds the focus with the whole value selected, and the bar says "Length 1 = 10 mm. Type a value and press Return; Escape keeps 10".
2. **No input is lost.** A key or text that arrives before the focus has moved is held and replayed into the ask (N-348). While the ask is open, a number typed on the canvas or in Size lands in the ask.
3. **Return or Tab:** if the value is reached, it is applied, the receipt is said, and the focus returns to the canvas with the tool still in hand. If not, nothing changes, the bar says "Length 1 stays 10 mm. Held by …" (N-352 laws 1–2, using rectsize1's `fields::stays`), and the ask stays open with the text selected.
4. **Escape steps back once.** The first Escape ends the ask at the placed value; the next puts the tool down.
5. **A click elsewhere** applies the typed text first and says it, then does what a click there does; it is never eaten. A next placement therefore ends the previous ask and opens its own.
6. **Save during an ask** takes the typed text first and says "Length 1 = 12 mm. Saved …". With nothing typed it says "Saved; Length 1 is in the file at 10 mm".
7. **A reference dimension asks nothing.** Digits or Return then say "Length 1 = 100 mm is a reference: it measures the part".
8. **One too many is refused with nothing changed:** the picks and the tool are kept, and the bar names what already holds it. A driven sketch dimension would need a model flag and a file change, so I suggest it goes to Later.
9. **Undo takes back the placement and the asked value as one step** (via `begin_group`/`end_group`). This is the riskiest law; you may prefer two steps with named receipts.
10. **Picks then Dimension on two parallel lines measures the gap,** as the tool does.

## 7. Where it would be built, and beside whom

**Functions:**
- `dimensions/tool.rs`: `dimension_at`, `focus_dimension_value`, `cancel_dimension_tool`
- `sketch_ui.rs`: `sketch_command` (~181–232), `sketch_key`, `size_returned`, `size_action`
- `main.rs`: 404–413
- `deferred_input.rs`: `input_is_held`
- `commands.rs`: field exits ~60–70, Save
- `fields.rs`: `apply_field` `Field::Dimension`
- `dimensions.rs`: `constrain_picked`, `sketch_fillet`
- `save_hand.rs`: `sketch_omission`

**Size:** about 200–250 lines of app code, and 500 or so for the table.

**Shared with `editwait1`:**
- its gate before `dimension_at` (`actions.rs` ~717)
- `sketch_key` (gate at the top and before Escape/Return)
- the top of `size_returned`, and `size_action` on Size Return
- `commands.rs` field exits and Save (`refuse_field`)
- `fields.rs` `finish_displayed`
- `dimensions.rs` `picked_words`

**Shared with `rectsize1`:**
- `fields.rs` `stays` and `apply_field`, right next to `Field::Dimension`
- `dimension_edit.rs` `start_field_edit`

**The table that would hold the repair:** generated from makers (the 11 kinds × routes, plus axis, edge, Fillet and double-click) × states (free, last, one too many, reference, unreachable) × keys (the nine above, plus Escape twice, Save typed and untyped, Undo, digits before the frame). It would enter through `App::handle_event` with real `KeyDown`/`TextInput` events and the window's click path, as `click_table.rs` does. It would assert on the saved file's value, the selection, the key focus, the sentence and the drawn label. A table that calls `apply_field` directly would miss the lost digits.

## Not measured

- Sketch on Face (the tester's own setting).
- Part-edge kinds and rims in the last-freedom and one-too-many states, and by every key.
- The panel-row and double-click routes for kinds other than length.
- Large sketches on the dimension worker.
- Driving the real window by hand: everything went through the remote client.
- The rate of the lost digits on an idle machine: the 13 runs were made while the table ran beside them.
- An incidental, outside the brief, not pinned down: a semicircle with both ends fixed answered its radius with "The driving dimension is redundant".
