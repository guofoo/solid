# dimvalue1, stage 2: stopped a second time at the demos (hand-back of the Opus engineer), 2026-12-15, 15:17

Kept as it came. Ruled in decision N-385.

---

dimvalue1, stage 2: stopped again at the demos under N-381. Two steps fail once the laws are built, and I have not changed either.

**Why I stopped: the two failing steps**

1. **demos/v0.30.sh:270–271.**
   - The steps: `key(w,'Escape')`, then `w.expect('Dimension cancelled')`. This is in the "picks" section, after `dimension(w,(28,16),(0,0))` and `w.expect('Distance 1 =')`.
   - With law 4, the first Escape ends the ask that is still open and nothing is typed. The bar says "Distance 1 kept at 32.249 mm. Sketch 1 has 1 degree of freedom left. Point 1 can still move", and the step waits out its 900 s.
   - Run 14:25:02–14:41:40 (`tools/gate/demos.sh` with v0.5, v0.8, v0.10, v0.12, v0.30, v0.31): 5 passed, v0.30 did not. The trace is at stdin line 260, which is file line 271.
   - Second run 14:42:37–15:13:10: same failure. The trace is kept in /var/folders/jc/crb52tzx581g0jnxmdw0c87r0000gn/T/solid-gate-demos.jZWbmx/v0.30.mPY13Z.
2. **demos/v0.22.sh:193.**
   - The step: `w.expect('Added D'); w.field(2,v)`. It runs twice in a loop: a part edge picked, the circle's centre shift-clicked, then Dimension.
   - This line checked the placement's replaced sentence, but v0.22 is not one of N-381's six demos. I missed it in stage 1.
   - The bar now says "Distance Point 1 to Line 1 = 20 mm. Type its value and press Return, or Escape to keep 20. Sketch 1 has 1 degree of freedom left. Point 1 can still move".
   - Run 14:42:37–15:13:10 (v0.22, v0.25, v0.30): v0.22 did not pass, v0.25 passed, v0.30 did not. The trace is at stdin line 182 and is kept in /var/folders/jc/crb52tzx581g0jnxmdw0c87r0000gn/T/solid-gate-demos.jZWbmx/v0.22.7I9HUT.

**Probes in private copies (nothing under demos/ was touched).** The copies are in /private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1/stage2/probe-demos/demos/; the target, tools and lib folders are symlinks into the worktree.
- v0.30 with only line 271's text changed to `'Distance 1 kept at'`: all four sections ok, then PASS v0.30 (14:49:50–14:50:10, and again at the end of the second run). That copy includes my line-372 change.
- v0.22 with only line 193's text changed to `'Type its value and press Return'`: PASS v0.22 (14:50:27–14:51:04).
- So in each demo that one line is the only failure, and changing its expected text alone is enough. Line 271 tests the Escape that now steps back once; in the probe the tool is still in hand when the demo presses Centreline, which works.

I need your ruling on both lines.

**Where I am**
- Branch `dimvalue1`, head `08db03e6`, tree clean.
- Commits on top of main:
  - `02b17231`: the table, red on main.
  - `9402e13a`: merge of main (N-381).
  - `525086f1`: the eight laws.
  - `bda11048`: demos, the expected text under N-381.
  - `08db03e6`: v0.30:372, the name its ask gives.
- Main has since moved by docs only (N-382, N-383). There is no code difference, and I have not merged it again.
- No model, engine, kernel or `edit_gate.rs` file changed.

**The laws and where each is built** (all in app/src; the main piece is the new dimensions/ask.rs)

| Law | Where it is built |
| --- | --- |
| 1, every placement asks | `App::open_ask`, called from dimensions/tool.rs `dimension_at` (the tool), the end of sketch_ui.rs `sketch_command` (picks then Dimension), and actions.rs (double click on a label). Bar: "<label>. Type its value and press Return, or Escape to keep <full value>." then the freedoms, with Value focused and selected. |
| 2, no key lost | deferred_input.rs `hold_for_value_focus` holds keys while Value is taking the focus and refuses clipboard, IME and drop input with a sentence. `ask_from_size` (from sketch_ui.rs `size_action`) sends a Size number to the ask. Digits typed on the canvas go to Value (`ask_window_event`). |
| 3, Return or Tab | commands.rs `commit_fields` passes the exit to `ask_answered`. When the value is not reached, the text goes back into Value, focused and selected. Tab goes to `ask_take`. Not-reached words come from fields.rs through `dimensions::ask::stays`, then `fields::stays`. |
| 4, Escape steps back once | `ask_kept` (field Escape in `commit_fields`, canvas Escape in `ask_window_event`); the second Escape is the tool's. |
| 5, a click elsewhere | `commit_fields` takes the text on blur and `ask_said` holds the words. refresh.rs `publish_answer` puts them at the head of the click's own answer. |
| 6, Save | No piece of its own: Save already took the text on main, and its not-reached words come from law 3's `stays`. |
| 7, reference dimensions | `reference_key`. |
| 8, one function decides the kind | `tool::dimension_kind`, used by both routes in dimensions.rs. |

**The table** (app/src/dimensions/ask_table.rs)
- Lists:
  - 21 makers: 8 shapes by 2 routes, the axis and the part edge by 2 routes, and the double click.
  - 5 states: Free, Last, Over, Reference, Unreachable.
  - 15 keys: None, Digits, DigitsReturn, Return, Tab, Escape, ClickEmpty, ClickNextLine, SizeReturn, EscapeTwice, SaveTyped, SaveUntyped, DigitsBeforeFrame, SizeAfterDigits, ClickTyped.
- Size: 1,575 cells, of which 1,380 are made.
- Plus four tests: the three gate orders and canvas Escape/digits.
- At head, 15:13:49–15:16:32: `cargo test --release --offline -p solid -- dimensions::ask_table:: tests::sources::` gave 37 passed, 0 failed, 0 ignored, 162.24 s.
- Red count on main: 981 of 1,380, measured 13:36 with the earlier table. It was **not re-measured** with the final table (the harness's settle and click order, the Points Last recipe and the drawn-label check changed since).

**The 195 cells not made**, each with its reason in `not_made`:
- Double click × Over (15 cells): "a double click places nothing, so there is no second of it".
- ToPartEdge × Reference, by 2 routes (30 cells): "a part point to a part edge is the point-and-line kind's reference cell".
- Reference for AcrossCentreline, Arc, Lines, Circle and ToAxis, by 2 routes (150 cells): "the table's part has no part edge of that kind".

DistanceToRound is listed as not in the table. It was shown once on a hidden window, on a Disc cylinder's top face: a point, then the rim, gave "Distance Point 1 to the centre of the round rim at Disc edge (top / wall) = 10 mm. Type its value…". 12 + Return was reached, and the file saved distance_to_round 12.

**The three gate orders**, all green in the 15:13 run:
- (a) `no_ask_opens_on_a_placement_the_gate_refuses`: with the check started by an Undo, the tool, picks then the command, and a double click each give the CHECKING sentence. No ask opens and nothing is placed.
- (b) `an_ask_open_when_the_check_starts_follows_the_gate_and_keeps_its_text`: Return, Tab, a click elsewhere and Cmd+S are each refused with CHECKING. "14" stays in Value, the value stays 12 and no file is written. After the answer the ask is still open with "14", and Return sets 14.
- (c) `keys_held_for_the_value_meet_the_gate_at_its_door`: the held "14" and Return land in Value, the gate refuses the Return, and nothing is set after the answer.

**Door table:** CALLERS went from 22 to 23 with one row: `("app/src/dimensions/ask.rs", "ask_take", …Tab or the Size field's number…)`. The 7-row door table is unchanged.

**Every sentence the bar can now say, and what ends it**
- The ask's sentence, "kept at", the stays sentence, the reference's "it measures the part", and the held-input refusal: each lasts until the next answer.
- The click-receipt prefix: taken up by the click's own answer, or dropped at the next key or at the next mouse press after a release.

**Hidden windows** (all ended with `quit` and seen gone; the results file is /private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1/stage2/hw-results.txt)
- By-hand steps: a line of 10 set to 12 by three clicks and three keys (1, 2, Return). The bar showed the ask, then "Length 1 = 12 mm…", and the file saved length 12.
- Each law once in a plain sketch:
  - picks then the command: asks;
  - double click on the label: asks;
  - Size field: 12, saved;
  - Tab: 12;
  - 0 then Return: "Length 1 stays 12 mm. Related constraints: Horizontal: Line 1. Length must be finite and positive. …", with "0" left selected in Value; then 15 was taken;
  - Escape: "kept at 10", then "Dimension cancelled";
  - a click elsewhere: "Length 1 = 12 mm. … Nothing to dimension here. …";
  - Save: "Length 1 = 12 mm. … Saved …";
  - two parallel lines: Distance 20, 25 was reached and saved distance_to_line 25.
- The same on a plate's top face: placement, Return, Tab, Escape twice, a click elsewhere, Save, Size and 0 all gave the same results. A reference on two plate edges ("Added … (reference)") does not ask; digits or Return after it say it measures the part.
- Lost digits: 13 of 13 runs saved 12 (stage 1 lost 2 of 13).

Pictures, all in /private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1/stage2/:
- ask-open-top.png
- ask-open-face.png
- ask-refused-top.png
- ask-refused-face.png
- reference-face.png
- ask-round-edge.png

**Demos diff against main, line by line** (expected text only)

v0.5:
- 466: "Length 1 = 60 mm. Type its value and press Return, or Escape to keep 60. Sketch 1 has 1 degree of freedom left. Point 3 can still move"
- 472: "Length 2 = 40 mm. … keep 40. Sketch 1 is fully constrained"
- 502: "Distance Point 6 to Line 4 = 15 mm. … keep 15. Sketch 1 has 1 degree of freedom left. Point 6 can still move"
- 507: "Distance Point 6 to Line 1 = 15 mm. … keep 15. Sketch 1 is fully constrained"

v0.8 (each line is the label, then ". Type its value and press Return, or Escape to keep N.", then the old freedoms text):
- 531: Length 1 = 40 mm
- 537: Distance Point 1 to Line 2 = 60 mm
- 543: Radius 3 = 3 mm
- 550: Distance 1 = 20 mm
- 555: Distance Point 17 to Line 4 = 20 mm
- 560: Distance Point 17 to Line 1 = 20 mm

v0.10:
- 537: "Length 1 = 20 mm. … keep 20. Sketch 2 is fully constrained"

"Dimension added" changed to "Type its value and press Return" on:
- v0.12 344, 348 and 368
- v0.30 182
- v0.31 179

v0.30 372: `'Added Distance Point'` changed to `'Distance Point 1 to Line 2 = 30 mm. Type its value'`. The name was read from a hidden window of the same steps, followed by words only the ask says.

v0.30 376 (`'Added Distance Origin'`) is unchanged: the origin-to-edge dimension is a reference ("Added Distance Origin to Line 3 = 60 mm (reference)") and asks nothing.

**Runs**
- The build: within the 14:21 run, finished in 7.51 s.
- Table and sources guard: 14:21:40 run, 34 passed, 3 failed, 99.73 s. The failures were the test harness lacking keys 4 and 6. After that fix and a click-harness fix (a refused blur gives no pick), the four new tests passed. Then the whole table plus sources: 37 passed, 0 failed, 162.24 s.
- Module run 13:57–14:21 (dimensions::, dimension_edit::, fields::, sketch_ui::, sketch_tools::, edit_gate::, the bar's tables, finish::reach_table::, the seven source guards): 535 passed, 1 failed, 0 ignored, 1448.20 s. The failure was `tests::sources::the_walk_reads_every_folder_of_tests` on ask.rs `.operands`, since fixed. Only `tests::sources::` was run again after the fix, not the whole module set.
- Demos: as above.

**Not run, because of the stop:**
- the take-outs (the script is ready at /private/tmp/claude-501/s/283008210176/scratchpad/dimvalue1/stage2/takeouts.py, 11 pieces);
- main's red count with the final table;
- the module set and source guards at this head;
- the whole `tools/gate/demos.sh`;
- the merge of main.

The changelog piece is written under v0.34.6.

The tree is clean, every hidden window was ended with `quit` and seen gone, and nothing of mine is running.
